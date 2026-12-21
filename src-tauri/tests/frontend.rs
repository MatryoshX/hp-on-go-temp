//! Checks on the window's files in `src/`: no HTML injection, no outside sources, the `hidden`
//! attribute works, colors are readable, and the window asks Rust for nothing it may not.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

type Rgb = (u8, u8, u8);

fn src_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src")
}

fn read(name: &str) -> String {
    fs::read_to_string(src_dir().join(name)).unwrap_or_else(|e| panic!("cannot read {name}: {e}"))
}

/// Every `.js` file in `src/`, so a new script cannot dodge the checks.
fn scripts() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(src_dir()).expect("src/ exists") {
        let path = entry.expect("readable entry").path();
        if path.extension().is_some_and(|ext| ext == "js") {
            let name = path
                .file_name()
                .expect("file name")
                .to_string_lossy()
                .into_owned();
            let text = fs::read_to_string(&path).expect("readable script");
            found.push((name, text));
        }
    }
    assert!(!found.is_empty(), "no script found in src/");
    found
}

// ---- no HTML injection, no network from the window ----

const FORBIDDEN_IN_JS: [&str; 11] = [
    "innerHTML",
    "outerHTML",
    "insertAdjacentHTML",
    "document.write",
    "eval(",
    "new Function",
    "fetch(",
    "XMLHttpRequest",
    "WebSocket",
    "importScripts",
    "import(",
];

fn forbidden_in(text: &str) -> Vec<&'static str> {
    FORBIDDEN_IN_JS
        .into_iter()
        .filter(|word| text.contains(word))
        .collect()
}

#[test]
fn the_scanner_catches_what_it_should() {
    // Guards against a scanner that passes because it looks for nothing.
    assert_eq!(forbidden_in("el.innerHTML = x"), ["innerHTML"]);
    assert_eq!(forbidden_in("fetch(url); eval(code)"), ["eval(", "fetch("]);
    assert!(forbidden_in("el.textContent = x").is_empty());
}

#[test]
fn scripts_never_build_html_or_use_the_network() {
    for (name, text) in scripts() {
        let bad = forbidden_in(&text);
        assert!(bad.is_empty(), "{name} uses {bad:?}");
    }
}

#[test]
fn files_name_no_outside_source() {
    let mut files = scripts();
    files.push(("index.html".into(), read("index.html")));
    files.push(("style.css".into(), read("style.css")));
    for (name, text) in files {
        for marker in ["http:", "https:", "@import", "=\"//"] {
            assert!(!text.contains(marker), "{name} contains {marker}");
        }
    }
}

#[test]
fn the_page_has_no_inline_script_style_or_handler() {
    let html = read("index.html");
    assert!(!html.contains("<style"), "inline <style>");
    assert!(!html.contains(" style="), "inline style attribute");
    assert!(!html.contains("javascript:"), "javascript: URL");
    for attribute in [" onclick=", " onload=", " onerror=", " onsubmit="] {
        assert!(!html.contains(attribute), "inline handler {attribute}");
    }
    let tags: Vec<_> = html.split("<script").skip(1).collect();
    assert!(!tags.is_empty(), "the page loads no script");
    for tag in tags {
        let head = tag.split('>').next().expect("tag end");
        assert!(head.contains(" src=\""), "inline <script>");
    }
}

// ---- what the window may ask Rust ----

fn invoked_commands(js: &str) -> Vec<String> {
    let mut names = Vec::new();
    for part in js.split("invoke(").skip(1) {
        let literal = part
            .trim_start()
            .strip_prefix('"')
            .and_then(|rest| rest.split('"').next())
            .expect("invoke() must be given a string literal command name");
        names.push(literal.to_owned());
    }
    names
}

#[test]
fn the_window_asks_only_for_allowed_commands() {
    let capability: serde_json::Value =
        serde_json::from_str(include_str!("../capabilities/default.json")).expect("valid JSON");
    let allowed: Vec<_> = capability["permissions"]
        .as_array()
        .expect("permissions list")
        .iter()
        .map(|p| p.as_str().expect("permission name").to_owned())
        .collect();
    let mut seen = Vec::new();
    for (_, text) in scripts() {
        seen.extend(invoked_commands(&text));
    }
    seen.sort();
    assert_eq!(
        seen,
        ["launch_app", "list_apps", "running_apps", "stop_app"]
    );
    for command in seen {
        let permission = format!("allow-{}", command.replace('_', "-"));
        assert!(allowed.contains(&permission), "{command} is not allowed");
    }
}

// ---- the `hidden` attribute ----

#[test]
fn hidden_attribute_really_hides() {
    let css: String = read("style.css").split_whitespace().collect();
    assert!(
        css.contains("[hidden]{display:none!important;}"),
        "missing the [hidden] rule"
    );
    // The elements the script reveals must start hidden.
    let html = read("index.html");
    for id in ["problem", "empty", "search", "no-match"] {
        let start = html.find(&format!("id=\"{id}\"")).expect("element exists");
        let tag = html[start..].split('>').next().expect("tag end");
        assert!(tag.contains(" hidden"), "#{id} does not start hidden");
    }
}

// ---- color contrast, computed from the CSS tokens ----

/// Reads lines like `--bg: #f4f5f7;`. Only `#rrggbb` is accepted so the math below is exact.
fn tokens(section: &str) -> HashMap<String, Rgb> {
    let mut map = HashMap::new();
    for line in section.lines() {
        let Some(rest) = line.trim().strip_prefix("--") else {
            continue;
        };
        let (name, value) = rest.split_once(':').expect("token has a value");
        let value = value.trim().trim_end_matches(';').trim();
        let hex = value
            .strip_prefix('#')
            .unwrap_or_else(|| panic!("--{name} is not a #rrggbb color"));
        assert_eq!(hex.len(), 6, "--{name} is not a #rrggbb color");
        let n = u32::from_str_radix(hex, 16).expect("hex digits");
        map.insert(
            name.trim().to_owned(),
            ((n >> 16) as u8, (n >> 8) as u8, n as u8),
        );
    }
    map
}

fn luminance((r, g, b): Rgb) -> f64 {
    let linear = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[test]
fn the_contrast_formula_matches_known_values() {
    assert!((contrast((0, 0, 0), (255, 255, 255)) - 21.0).abs() < 0.01);
    // #767676 on white is the well-known darkest gray that still reaches 4.5:1.
    let gray = contrast((0x76, 0x76, 0x76), (255, 255, 255));
    assert!((4.5..4.6).contains(&gray), "got {gray}");
}

/// (text color, background it is drawn on), as used in `style.css`.
const TEXT_ON_BACKGROUND: [(&str, &str); 15] = [
    ("fg", "bg"),
    ("fg", "card-bg"),
    ("muted", "card-bg"),
    ("accent", "card-bg"),
    ("error", "card-bg"),
    ("error", "bg"),
    ("muted", "bg"),
    ("accent", "bg"),
    ("ok", "card-bg"),
    ("on-badge", "badge-0"),
    ("on-badge", "badge-1"),
    ("on-badge", "badge-2"),
    ("on-badge", "badge-3"),
    ("on-badge", "badge-4"),
    ("on-badge", "badge-5"),
];

#[test]
fn text_has_at_least_4_5_to_1_contrast_in_both_themes() {
    let css = read("style.css");
    let (light_part, dark_part) = css
        .split_once("prefers-color-scheme: dark")
        .expect("a dark theme block");
    let light = tokens(light_part);
    let mut dark = light.clone();
    dark.extend(tokens(dark_part));
    assert_ne!(light["bg"], dark["bg"], "the dark block changes nothing");
    for (theme, colors) in [("light", &light), ("dark", &dark)] {
        for (text, background) in TEXT_ON_BACKGROUND {
            let ratio = contrast(colors[text], colors[background]);
            assert!(
                ratio >= 4.5,
                "{theme}: {text} on {background} is {ratio:.2}:1"
            );
        }
    }
}

#[test]
fn every_color_token_in_use_is_defined() {
    let css = read("style.css");
    let defined = tokens(
        css.split("prefers-color-scheme: dark")
            .next()
            .expect("light part"),
    );
    // `border` is a non-text color, so it is defined but not in the text pairs above.
    for part in css.split("var(--").skip(1) {
        let name = part.split(')').next().expect("closing parenthesis");
        assert!(defined.contains_key(name), "undefined token --{name}");
    }
}

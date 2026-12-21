use serde_json::Value;

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("valid JSON")
}

#[test]
fn csp_allows_no_external_source() {
    let config = parse(include_str!("../tauri.conf.json"));
    let csp = config["app"]["security"]["csp"]
        .as_str()
        .expect("CSP is set");
    assert!(csp.contains("default-src 'self'"));
    // `ipc:` and `http://ipc.localhost` are Tauri's in-process bridge, not the network.
    let allowed = ["'self'", "'none'", "ipc:", "http://ipc.localhost"];
    for directive in csp.split(';') {
        for source in directive.split_whitespace().skip(1) {
            assert!(allowed.contains(&source), "unexpected CSP source: {source}");
        }
    }
}

#[test]
fn window_may_only_list_launch_and_stop_apps() {
    let capability = parse(include_str!("../capabilities/default.json"));
    assert_eq!(
        capability["permissions"],
        serde_json::json!([
            "allow-launch-app",
            "allow-list-apps",
            "allow-stop-app",
            "allow-running-apps"
        ])
    );
}

#[test]
fn only_the_four_commands_are_registered() {
    // rustfmt may split these lists over several lines, so whitespace is ignored.
    let squeeze = |text: &str| text.split_whitespace().collect::<String>();
    let build = squeeze(include_str!("../build.rs"));
    assert!(
        build.contains(r#".commands(&["launch_app","list_apps","stop_app","running_apps",]);"#)
            || build
                .contains(r#".commands(&["launch_app","list_apps","stop_app","running_apps"]);"#)
    );
    let lib = squeeze(include_str!("../src/lib.rs"));
    let handler = "generate_handler![launch_app,list_apps,stop_app,running_apps";
    let after = lib.split(handler).nth(1).expect("the command list changed");
    assert!(
        after.starts_with(']') || after.starts_with(",]"),
        "more commands"
    );
}

#[test]
fn the_global_tauri_bridge_is_on_for_the_plain_script() {
    // The script has no bundler, so it reaches Rust through `window.__TAURI__`. Scripts from
    // outside are still blocked by the CSP test above, and the capability test limits commands.
    let config = parse(include_str!("../tauri.conf.json"));
    assert_eq!(config["app"]["withGlobalTauri"], serde_json::json!(true));
}

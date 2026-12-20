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
fn window_may_only_list_and_launch_apps() {
    let capability = parse(include_str!("../capabilities/default.json"));
    assert_eq!(
        capability["permissions"],
        serde_json::json!(["allow-launch-app", "allow-list-apps"])
    );
}

#[test]
fn only_the_two_commands_are_registered() {
    let build = include_str!("../build.rs");
    assert!(build.contains(r#".commands(&["launch_app", "list_apps"])"#));
    let lib = include_str!("../src/lib.rs");
    assert!(lib.contains("generate_handler![launch_app, list_apps]"));
}

#[test]
fn the_global_tauri_bridge_is_on_for_the_plain_script() {
    // The script has no bundler, so it reaches Rust through `window.__TAURI__`. Scripts from
    // outside are still blocked by the CSP test above, and the capability test limits commands.
    let config = parse(include_str!("../tauri.conf.json"));
    assert_eq!(config["app"]["withGlobalTauri"], serde_json::json!(true));
}

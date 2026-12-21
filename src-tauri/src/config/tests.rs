use super::*;

/// An absolute folder that is valid on the OS running the tests.
const DIR: &str = if cfg!(windows) {
    r"C:\dev\my tools"
} else {
    "/dev/my tools"
};

fn program(id: &str) -> String {
    format!(
        "[[apps]]\nid = '{id}'\nname = 'A'\nkind = 'program'\ncommand = 'python'\ncwd = '{DIR}'\n"
    )
}

fn with_version(body: &str) -> String {
    format!("version = 1\n{body}")
}

fn invalid(body: &str) -> String {
    match parse(&with_version(body)) {
        Err(error) => error.to_string(),
        Ok(config) => panic!("accepted: {config:?}"),
    }
}

#[test]
fn reads_all_three_kinds() {
    let text = with_version(&format!(
        "[[apps]]\nid = 'avatar'\nname = 'アバター Générateur'\nkind = 'program'\n\
         command = 'python'\nargs = ['main.py', 'a b & c']\ncwd = '{DIR}'\n\
         [[apps]]\nid = 'docs'\nname = 'Docs'\nkind = 'url'\nurl = 'https://example.com'\n\
         [[apps]]\nid = 'web'\nname = 'Web'\nkind = 'server'\ncommand = 'cargo'\n\
         cwd = '{DIR}'\nurl = 'http://127.0.0.1:8000'\n"
    ));
    let apps = parse(&text).expect("valid").apps;
    assert_eq!(apps.len(), 3);
    assert_eq!(apps[0].name, "アバター Générateur");
    let launch = Launch {
        command: "python".into(),
        args: vec!["main.py".into(), "a b & c".into()],
        cwd: DIR.into(),
    };
    assert_eq!(apps[0].kind, Kind::Program(launch));
    assert_eq!(apps[1].kind, Kind::Url("https://example.com".into()));
    assert!(matches!(&apps[2].kind, Kind::Server { url, .. } if url == "http://127.0.0.1:8000"));
}

#[test]
fn accepts_an_empty_list_and_a_byte_order_mark() {
    assert!(parse("version = 1\n").expect("valid").apps.is_empty());
    assert!(parse("\u{feff}version = 1\n").is_ok());
}

#[test]
fn accepts_a_thousand_entries() {
    let body: String = (0..1000).map(|i| program(&format!("app-{i}"))).collect();
    assert_eq!(parse(&with_version(&body)).expect("valid").apps.len(), 1000);
}

#[test]
fn rejects_duplicate_id() {
    let body = program("a") + &program("a");
    assert!(invalid(&body).contains("duplicate id"));
}

#[test]
fn rejects_bad_id_and_blank_name() {
    assert!(invalid(&program("Has Space")).contains("id"));
    assert!(invalid(&program("")).contains("id"));
    assert!(invalid(&program("a").replace("name = 'A'", "name = '  '")).contains("name"));
}

#[test]
fn rejects_unknown_kind_and_unknown_field() {
    let kind = program("a").replace("'program'", "'script'");
    assert!(invalid(&kind).contains("unknown kind"));
    assert!(invalid(&(program("a") + "shell = true\n")).contains("shell"));
}

#[test]
fn rejects_missing_or_misplaced_fields() {
    let no_command = program("a").replace("command = 'python'\n", "");
    assert!(invalid(&no_command).contains("needs 'command'"));
    let stray_url = program("a") + "url = 'https://example.com'\n";
    assert!(invalid(&stray_url).contains("does not use 'url'"));
}

#[test]
fn rejects_relative_cwd_and_non_web_url() {
    let relative = program("a").replace(DIR, "tools");
    assert!(invalid(&relative).contains("absolute"));
    let file = "[[apps]]\nid = 'a'\nname = 'A'\nkind = 'url'\nurl = 'file:///x'\n";
    assert!(invalid(file).contains("http"));
}

#[test]
fn rejects_newer_version_even_with_unknown_fields() {
    let error = parse("version = 2\nnew_section = true\n").unwrap_err();
    assert!(matches!(error, ConfigError::UnsupportedVersion(2)));
}

#[test]
fn empty_broken_and_truncated_text_are_errors_not_panics() {
    assert!(matches!(parse(""), Err(ConfigError::MissingVersion)));
    assert!(matches!(
        parse("version = 'one'"),
        Err(ConfigError::MissingVersion)
    ));
    assert!(matches!(
        parse("version = 0"),
        Err(ConfigError::UnsupportedVersion(0))
    ));
    let full = with_version(&program("a"));
    for (end, _) in full.char_indices() {
        let _ = parse(&full[..end]);
    }
    assert!(matches!(
        parse("version = 1\n[[apps"),
        Err(ConfigError::Syntax { line: 2, .. })
    ));
}

#[test]
fn errors_do_not_echo_values() {
    let text = program("a") + "args = 'hunter2'\n";
    assert!(!invalid(&text).contains("hunter2"));
    assert!(!invalid("key = hunter2\n").contains("hunter2"));
}

#[test]
fn missing_file_and_non_utf8_file_are_reported() {
    let dir = std::env::temp_dir().join(format!("homepage-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("config.toml");
    assert!(matches!(load(&path), Err(ConfigError::NotFound)));
    std::fs::write(&path, [0xff, 0xfe, 0x00]).expect("write");
    assert!(matches!(load(&path), Err(ConfigError::Read(_))));
    std::fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn default_path_is_in_the_repository_root() {
    let path = default_path();
    assert!(path.ends_with("config.local.toml"));
    assert!(path.parent().expect("parent").join("src-tauri").is_dir());
}

#[test]
fn example_file_is_valid_on_windows() {
    let text = include_str!("../../../config.example.toml");
    if cfg!(windows) {
        assert_eq!(parse(text).expect("valid example").apps.len(), 3);
    }
}

#[test]
fn a_category_is_optional_and_trimmed() {
    let text = with_version(&format!(
        "{}category = '  Tools '\n{}",
        program("a"),
        program("b")
    ));
    let apps = parse(&text).expect("valid").apps;
    assert_eq!(apps[0].category.as_deref(), Some("Tools"));
    assert_eq!(apps[1].category, None);
}

#[test]
fn a_blank_category_is_rejected_by_id() {
    let message = invalid(&format!("{}category = '  '\n", program("a")));
    assert_eq!(message, "app 'a': category is empty");
}

#[test]
fn a_category_of_the_wrong_type_does_not_echo_the_value() {
    let message = invalid(&format!("{}category = 123456\n", program("a")));
    assert!(!message.contains("123456"), "{message}");
}

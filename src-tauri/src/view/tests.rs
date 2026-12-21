use super::*;
use crate::config::parse;

/// An absolute folder that is valid on the OS running the tests.
const DIR: &str = if cfg!(windows) {
    r"C:\dev\my tools"
} else {
    "/dev/my tools"
};

fn sample() -> Config {
    parse(&format!(
        "version = 1\n\
         [[apps]]\nid = 'avatar'\nname = 'アバター Générateur'\ncategory = 'Tools'\nkind = 'program'\n\
         command = 'python'\nargs = ['--token', 'SECRET-ARG']\ncwd = '{DIR}'\n\
         [[apps]]\nid = 'docs'\nname = 'Docs'\nkind = 'url'\nurl = 'https://example.com/?key=SECRET-URL'\n\
         [[apps]]\nid = 'web'\nname = 'Web'\nkind = 'server'\ncommand = 'cargo'\n\
         cwd = '{DIR}'\nurl = 'http://127.0.0.1:8000'\n"
    ))
    .expect("valid sample")
}

#[test]
fn lists_id_name_category_and_kind_in_file_order() {
    let list = summaries(&sample());
    let seen: Vec<_> = list
        .iter()
        .map(|a| {
            (
                a.id.as_str(),
                a.name.as_str(),
                a.category.as_deref(),
                a.kind,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("avatar", "アバター Générateur", Some("Tools"), "program"),
            ("docs", "Docs", None, "url"),
            ("web", "Web", None, "server"),
        ]
    );
}

#[test]
fn an_empty_config_gives_an_empty_list() {
    let config = parse("version = 1\n").expect("valid");
    assert!(summaries(&config).is_empty());
}

#[test]
fn what_leaves_rust_has_no_command_argument_folder_or_url() {
    let json = serde_json::to_string(&summaries(&sample())).expect("serializes");
    for hidden in [
        "python",
        "SECRET-ARG",
        "SECRET-URL",
        "example.com",
        "8000",
        "my tools",
    ] {
        assert!(!json.contains(hidden), "leaked: {hidden}");
    }
}

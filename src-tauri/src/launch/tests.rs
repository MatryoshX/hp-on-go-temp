use std::net::TcpListener;

use super::*;
use crate::config;

fn addr(text: &str) -> SocketAddr {
    text.parse().expect("valid address")
}

fn closed_port() -> u16 {
    // The listener is dropped at the end of this function, which frees the port.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.local_addr().expect("address").port()
}

#[test]
fn find_returns_the_entry_or_names_the_unknown_id() {
    let dir = if cfg!(windows) { r"C:\dev" } else { "/dev" };
    let text = format!(
        "version = 1\n[[apps]]\nid = 'a'\nname = 'A'\nkind = 'program'\ncommand = 'x'\ncwd = '{dir}'\n"
    );
    let config = config::parse(&text).expect("valid");
    assert_eq!(find(&config, "a").expect("found").name, "A");
    let error = find(&config, "nope").expect_err("unknown");
    assert_eq!(error, LaunchError::UnknownId("nope".into()));
    assert_eq!(error.to_string(), "no app with id 'nope'");
    let long = "x".repeat(500);
    assert!(LaunchError::UnknownId(long).to_string().len() < 80);
}

#[test]
fn accepts_only_plain_http_and_https_urls() {
    for good in [
        "http://a",
        "https://example.com/p?a=1&b=2#f",
        "http://127.0.0.1:8000",
    ] {
        assert_eq!(check_url(good), Ok(()), "{good}");
    }
    let bad = [
        "",
        "http://",
        "https://",
        "ftp://example.com",
        "file:///c:/windows/system32/calc.exe",
        "javascript:alert(1)",
        "HTTP://example.com",
        " http://example.com",
        "http://exa mple.com",
        "http://example.com\n",
        "http://example.com\u{0}",
        "http://example.com/\"x",
        "calc.exe",
        "-k http://example.com",
    ];
    for url in bad {
        assert_eq!(check_url(url), Err(LaunchError::BadUrl), "{url:?}");
    }
}

#[test]
fn the_bad_url_message_does_not_repeat_the_url() {
    let message = check_url("ftp://host/?token=s3cr3t")
        .unwrap_err()
        .to_string();
    assert!(!message.contains("s3cr3t"));
}

#[test]
fn probes_only_loopback_addresses() {
    assert_eq!(
        loopback_addrs("http://127.0.0.1:8000"),
        Some(vec![addr("127.0.0.1:8000")])
    );
    assert_eq!(
        loopback_addrs("http://localhost:3000/p?x=1#f"),
        Some(vec![addr("127.0.0.1:3000"), addr("[::1]:3000")])
    );
    assert_eq!(
        loopback_addrs("HTTP://x").map(|_| ()),
        None,
        "the scheme is case sensitive here, as in check_url"
    );
    assert_eq!(
        loopback_addrs("https://LocalHost"),
        loopback_addrs("https://localhost:443")
    );
    assert_eq!(
        loopback_addrs("http://localhost"),
        Some(vec![addr("127.0.0.1:80"), addr("[::1]:80")])
    );
    assert_eq!(
        loopback_addrs("http://[::1]:9000/"),
        Some(vec![addr("[::1]:9000")])
    );
    assert_eq!(loopback_addrs("http://[::1]"), Some(vec![addr("[::1]:80")]));
}

#[test]
fn never_probes_other_hosts() {
    for url in [
        "http://example.com:8000",
        "http://192.168.1.5:80",
        "http://0.0.0.0:80",
        "http://user:pw@127.0.0.1:80",
        "http://127.0.0.1:notaport",
        "http://127.0.0.1:99999",
        "http://::1:80",
        "http://localhost.example.com",
        "ftp://127.0.0.1",
    ] {
        assert_eq!(loopback_addrs(url), None, "{url}");
    }
}

#[test]
fn ready_at_once_when_the_port_answers() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let result = wait_until_ready(
        &[addr(&format!("127.0.0.1:{port}"))],
        Duration::from_secs(5),
        || None,
    );
    assert_eq!(result, Ok(()));
}

#[test]
fn times_out_when_nothing_listens() {
    let limit = Duration::from_millis(300);
    let target = addr(&format!("127.0.0.1:{}", closed_port()));
    assert_eq!(
        wait_until_ready(&[target], limit, || None),
        Err(LaunchError::ServerTimeout(limit))
    );
}

#[test]
fn waits_for_a_server_that_starts_late() {
    let port = closed_port();
    let late = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind late");
        std::thread::sleep(Duration::from_secs(3));
        drop(listener);
    });
    let result = wait_until_ready(
        &[addr(&format!("127.0.0.1:{port}"))],
        Duration::from_secs(10),
        || None,
    );
    assert_eq!(result, Ok(()));
    late.join().expect("thread");
}

#[test]
fn stops_waiting_when_the_server_has_failed() {
    let target = addr(&format!("127.0.0.1:{}", closed_port()));
    let started = Instant::now();
    let result = wait_until_ready(&[target], Duration::from_secs(30), || {
        Some(LaunchError::ServerExited(Some(2)))
    });
    assert_eq!(result, Err(LaunchError::ServerExited(Some(2))));
    assert!(started.elapsed() < Duration::from_secs(5));
}

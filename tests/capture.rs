use occipital::capture::{capture_target, is_localhost};
use occipital::core::evaluate;
use occipital::core::types::Thresholds;
use std::fs;
use std::path::PathBuf;

fn page(name: &str, html: Option<&str>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("occ-test-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");
    if let Some(h) = html { fs::write(dir.join("index.html"), h).expect("write"); }
    dir
}

fn capture_err(target: &str) -> String {
    capture_target(target, 1440, 900, None).err().unwrap_or_else(|| panic!("{target} should not be graded"))
}

fn nested(outer: &str, inner: &str) -> String {
    format!("<!doctype html><style>body{{margin:0;background:#fff}}div{{padding:60px}}.a{{margin:100px;background:{outer}}}.b{{background:{inner}}}</style><div class=a><div class=b>Hello</div></div>")
}

#[test]
fn folder_without_index_is_an_error() {
    let dir = page("empty", None);
    assert!(capture_err(dir.to_str().unwrap()).contains("no index.html"));
    fs::remove_dir_all(dir).ok();
}

#[test]
fn only_real_local_hosts_are_local() {
    for u in ["http://localhost", "http://localhost:3000/a", "https://127.0.0.1/?q", "http://[::1]:8080/"] {
        assert!(is_localhost(u), "{u}");
    }
    for u in ["http://localhost.example.com", "http://127.0.0.1.example.com/", "http://localhost:80@example.com/", "https://example.com/localhost"] {
        assert!(!is_localhost(u), "{u}");
    }
}

#[test]
#[ignore = "needs Chromium"]
fn unreachable_server_is_an_error() {
    assert!(capture_err("http://localhost:1/").contains("ERR_"));
}

#[test]
#[ignore = "needs Chromium"]
fn http_error_page_is_an_error() {
    let dir = page("missing", Some("<p>Hello"));
    let srv = occipital::capture::server::StaticServer::start(&dir).unwrap();
    assert!(capture_err(&format!("{}/nope.html", srv.base_url())).contains("HTTP 404"));
    fs::remove_dir_all(dir).ok();
}

#[test]
#[ignore = "needs Chromium"]
fn modern_colours_match_hex() {
    let th = Thresholds::default();
    let depth = |name: &str, html: String| {
        let dir = page(name, Some(&html));
        let (fb, tree) = capture_target(dir.to_str().unwrap(), 1440, 900, None).unwrap();
        fs::remove_dir_all(dir).ok();
        evaluate(name, &fb, &tree, &th).metrics.style_depth
    };
    assert_eq!(depth("white", nested("oklch(1 0 0)", "#fff")), 0);
    assert_eq!(depth("hex", nested("#ddd", "#fff")), 2);
    assert_eq!(depth("lab", nested("oklch(0.8975 0 0)", "color(srgb 1 1 1)")), 2);
}

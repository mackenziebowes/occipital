pub mod cdp;
pub mod extract;
pub mod server;
pub mod session;

use crate::core::types::{ComputedBoxTree, Framebuffer};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

pub fn capture_target(
    target: &str,
    width: u32,
    height: u32,
    snapshot_tree: Option<&str>,
) -> Result<(Framebuffer, ComputedBoxTree), String> {
    if target.ends_with(".png") {
        let tree_path = snapshot_tree.ok_or("--snapshot-tree is required for .png")?;
        let img = image::open(target).map_err(|e| format!("open {target}: {e}"))?.to_rgba8();
        let fb = Framebuffer { width: img.width(), height: img.height(), rgba: img.into_raw() };
        let raw = fs::read_to_string(tree_path).map_err(|e| format!("read {tree_path}: {e}"))?;
        let tree: ComputedBoxTree = serde_json::from_str(&raw).map_err(|e| format!("json {tree_path}: {e}"))?;
        return Ok((fb, tree));
    }
    if target.starts_with("http://") || target.starts_with("https://") {
        return cdp::capture_url(target, width, height, is_localhost(target));
    }
    let path = Path::new(target);
    if path.is_dir() {
        if !path.join("index.html").is_file() { return Err(format!("no index.html in {target}")); }
        let srv = server::StaticServer::start(path)?;
        return cdp::capture_url(&srv.base_url(), width, height, true);
    }
    if path.is_file() {
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let name = path.file_name().and_then(|n| n.to_str()).ok_or("bad file name")?;
        let srv = server::StaticServer::start(parent)?;
        return cdp::capture_url(&format!("{}/{}", srv.base_url(), name), width, height, true);
    }
    Err(format!("unsupported target: {target}"))
}

pub fn is_localhost(url: &str) -> bool {
    let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")).unwrap_or("");
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    ["127.0.0.1", "localhost", "[::1]"].iter().any(|h| {
        host_port.strip_prefix(h).is_some_and(|r| r.is_empty() || r.starts_with(':'))
    })
}

pub(crate) fn is_local_url(u: &str) -> bool {
    is_localhost(u) || ["data:", "about:", "blob:"].iter().any(|p| u.starts_with(p))
}

pub(crate) fn wait_port(dir: &Path) -> Result<u16, String> {
    let f = dir.join("DevToolsActivePort");
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        if let Some(p) = fs::read_to_string(&f).ok().and_then(|s| s.lines().next()?.trim().parse().ok()) {
            return Ok(p);
        }
        thread::sleep(Duration::from_millis(25));
    }
    Err("Chromium did not start within 8 s. As root or in a container, try OCCIPITAL_NO_SANDBOX=1".into())
}

pub(crate) fn discover_ws(port: u16) -> Result<String, String> {
    let url = format!("http://127.0.0.1:{port}/json/list");
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if let Some(ws) = ureq::get(&url).call().ok().and_then(|r| r.into_json::<Value>().ok()).and_then(|v| {
            v.as_array()?.iter().find_map(|x| {
                (x["type"].as_str() == Some("page"))
                    .then(|| x["webSocketDebuggerUrl"].as_str())
                    .flatten()
                    .map(str::to_string)
            })
        }) {
            return Ok(ws);
        }
        thread::sleep(Duration::from_millis(25));
    }
    Err("timeout page ws".into())
}

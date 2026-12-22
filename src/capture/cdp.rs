use crate::capture::extract::EXTRACT_JS;
use crate::capture::session::Session;
use crate::capture::{discover_ws, wait_port};
use crate::core::types::{ComputedBoxTree, Framebuffer};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::json;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static NEXT_DIR: AtomicU64 = AtomicU64::new(1);

struct Guard { child: Child, dir: PathBuf }
impl Drop for Guard {
    fn drop(&mut self) {
        for _ in 0..80 {
            if !matches!(self.child.try_wait(), Ok(None)) { break; }
            thread::sleep(Duration::from_millis(25));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        for _ in 0..80 {
            if fs::remove_dir_all(&self.dir).is_ok() || !self.dir.exists() { break; }
            thread::sleep(Duration::from_millis(25));
        }
    }
}

pub fn capture_url(url: &str, w: u32, h: u32, blk: bool) -> Result<(Framebuffer, ComputedBoxTree), String> {
    let guard = launch()?;
    let mut s = Session::open(&discover_ws(wait_port(&guard.dir)?)?, blk)?;
    s.call("Page.enable", json!({}))?;
    s.call("Network.enable", json!({}))?;
    if blk { s.call("Fetch.enable", json!({"patterns":[{"urlPattern":"*"}]}))?; }
    s.call("Emulation.setDeviceMetricsOverride", json!({"width":w,"height":h,"deviceScaleFactor":1,"mobile":w<600}))?;
    s.call("Emulation.setEmulatedMedia", json!({"media":"screen","features":[{"name":"prefers-reduced-motion","value":"reduce"}]}))?;
    s.navigate(url)?;
    let ev = s.call("Runtime.evaluate", json!({"expression":EXTRACT_JS,"awaitPromise":true,"returnByValue":true}))?;
    let raw = ev["result"]["value"].as_str().ok_or("missing tree")?;
    let tree: ComputedBoxTree = serde_json::from_str(raw).map_err(|e| format!("tree: {e}"))?;
    let shot = s.call("Page.captureScreenshot", json!({"format":"png"}))?;
    let bytes = STANDARD.decode(shot["data"].as_str().ok_or("missing png")?).map_err(|e| format!("b64: {e}"))?;
    let img = image::load_from_memory(&bytes).map_err(|e| format!("png: {e}"))?.to_rgba8();
    Ok((Framebuffer { width: img.width(), height: img.height(), rgba: img.into_raw() }, tree))
}

fn launch() -> Result<Guard, String> {
    let bin = std::env::var("OCCIPITAL_CHROME").unwrap_or_else(|_| "/usr/bin/chromium".into());
    let dir = std::env::temp_dir().join(format!("occ-cdp-{}-{}", std::process::id(), NEXT_DIR.fetch_add(1, Ordering::Relaxed)));
    let mut cmd = Command::new(&bin);
    cmd.args(["--headless=new", "--disable-gpu", "--no-first-run", "--disable-background-networking", "--disable-component-update", "--remote-debugging-port=0"]);
    if std::env::var("OCCIPITAL_NO_SANDBOX").is_ok_and(|v| v == "1") { cmd.arg("--no-sandbox"); }
    cmd.arg(format!("--user-data-dir={}", dir.display())).arg("about:blank").stdout(Stdio::null()).stderr(Stdio::null());
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir: {e}"))?;
    match cmd.spawn() {
        Ok(child) => Ok(Guard { child, dir }),
        Err(e) => {
            let _ = fs::remove_dir_all(&dir);
            Err(format!("could not start Chromium at {bin}: {e}. Set OCCIPITAL_CHROME to your Chrome or Chromium binary"))
        }
    }
}

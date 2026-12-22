# Capture and troubleshooting

Capture code is in [src/capture/](../../../src/capture). Each width starts a fresh headless Chromium with a temporary profile, asks for reduced motion, loads the page, waits for the load event, fonts and two animation frames, reads the layout tree and screenshots the first screen.

## Errors (exit 2)

| Message | Cause and fix |
|---|---|
| `could not start Chromium at ...` | Set `OCCIPITAL_CHROME` to the browser binary. |
| `Chromium did not start within 8 s` | Often the sandbox, see below. |
| `timeout page ws` | The browser started but offered no page to drive. Retry, then try running the binary by hand with `--headless=new`. |
| `could not load ...: net::ERR_...` | Server down, wrong address, or a port Chromium refuses (`ERR_UNSAFE_PORT`). |
| `could not load ...: HTTP 4xx/5xx` | The page itself returned an error status. |
| `no index.html in ...` | Folder targets need one. Point at the HTML file or the build output. |
| `unsupported target` | Not a folder, file or `http(s)` URL. `file://` isn't accepted. |
| `--snapshot-tree is required for .png` | See the last section. |
| `missing tree` | The in-page script threw or returned nothing. |

## Sandbox

Chromium's sandbox is on. Containers and root users often can't use it:

```sh
OCCIPITAL_NO_SANDBOX=1 occipital check <target>
```

Only do this for pages you trust, because the page's JavaScript runs in that browser.

## A run that hangs

There is no page-load timeout yet. A request that never finishes, a script that loops forever, or a dialog opened during load will hang the run. Wrap it:

```sh
timeout 60 occipital check <target>    # exit 124 means it didn't finish
```

## Leftover temp folders

Each run deletes its browser profile when it ends, but a run that is killed, including by `timeout`, can leave an `occ-cdp-<pid>-<n>` folder in the system temp directory. Remove old ones when no run is active.

## A pass you don't believe

Check `VP=` against what is on the page, and look at `-o shot.png`. Today these aren't read by the text and layout checks:

- Anything inside an element with no size of its own, including `height: 0` and `display: contents` wrappers. The whole subtree is skipped.
- Anything inside `display: none`, `visibility: hidden`, opacity of 0.02 or less, or `aria-hidden="true"`, including children that override it.
- Shadow DOM and iframe contents.
- Text drawn in images or canvas, and CSS `::before` and `::after` content. SVG `<text>` is read.
- Input values and placeholders.

A blank page passes. So does a client-rendered page that is still empty when the load event fires.

## External requests are blocked

For folders, files and local URLs, other hosts are blocked silently. A failed stylesheet, script or font doesn't fail the run, and neither does a missing local file other than the page itself: you get a grade for the broken version. Fix it by serving assets locally, or by checking a deployed URL, where nothing is blocked.

The built-in server knows the types for HTML, CSS, JS, MJS, SVG, PNG, JPEG, JSON and WOFF2. Other files (WebP, GIF, WOFF) are sent as `application/octet-stream`. If something renders differently than on your own server, run that server and pass its URL.

## Pages that render late

Capture doesn't wait for data fetched after load. Options: check a server-rendered or static build, or in a fork wait for a marker your app sets. In [src/capture/extract.rs](../../../src/capture/extract.rs), before the two animation frames:

```js
for(let i=0;!document.querySelector('[data-ready]');i++){if(i>=100)throw new Error('no [data-ready]');await new Promise(r=>setTimeout(r,100));}
```

After 10 s the run fails with `missing tree` and exit `2`. Every page checked with this build then needs the attribute.

## Pages behind a login

There is no option for cookies or headers yet, and each run starts with an empty profile. Options:

- Run a local or preview build with a test user already signed in.
- Save the rendered page with its assets to a folder and check that.
- In a fork, set a cookie in [src/capture/cdp.rs](../../../src/capture/cdp.rs), just before `s.navigate(url)?`:

```rust
if let Ok(pair) = std::env::var("OCCIPITAL_COOKIE") {
    let (name, value) = pair.split_once('=').ok_or("OCCIPITAL_COOKIE must be name=value")?;
    s.call("Network.setCookie", json!({"name":name,"value":value,"url":url}))?;
}
```

Use a short-lived test account, since a killed run can leave its profile folder behind. Prefer a cookie to an extra header: a header set on the whole session would also go to third-party hosts.

## Dumping the layout tree

This maps a report's `node_ids` to elements, shows what was and wasn't read, and produces input for `.png` targets. The CLI can't print the tree yet, so add `examples/dump_tree.rs` to your clone:

```rust
use occipital::capture::capture_target;
use occipital::core::render::encode_rgb_png;
use std::{env, fs};

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [target, width, height, out] = args.as_slice() else {
        return Err("usage: dump_tree <target> <width> <height> <out-prefix>".into());
    };
    let w = width.parse().map_err(|e| format!("width: {e}"))?;
    let h = height.parse().map_err(|e| format!("height: {e}"))?;
    let (fb, tree) = capture_target(target, w, h, None)?;
    let json = serde_json::to_string_pretty(&tree).map_err(|e| e.to_string())?;
    fs::write(format!("{out}.json"), json).map_err(|e| e.to_string())?;
    let png = encode_rgb_png(&fb, &[], &[], false)?;
    fs::write(format!("{out}.png"), png).map_err(|e| e.to_string())
}
```

```sh
cargo run --release --example dump_tree -- examples/job-lists/plain 1440 900 plain
occipital check plain.png --snapshot-tree plain.json
```

The second command gives the same result as checking the folder at 1440. Node ids are positions in document order, so they match only while the page is unchanged. The shape is `ComputedBoxTree` in [src/core/types.rs](../../../src/core/types.rs).

With `.png` targets, `--widths` is ignored and the size comes from the tree. `diff` takes a single `--snapshot-tree` for both sides, so don't use it to compare two screenshots; run `check` on each.

Back to [running.md](running.md) for options, or [changing-checks.md](changing-checks.md) to use the tree in a new check.

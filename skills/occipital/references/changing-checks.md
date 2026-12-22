# Adding or changing a check

Read [AGENTS.md](../../../AGENTS.md) first. The rules that shape this work: `src/core` stays pure (no files, network, processes or environment variables), a failed run never exits `0`, source files stay under 5,000 characters, and docs match the code.

## The path through the code

```text
capture/extract.rs    page -> ComputedBoxTree (JavaScript)
core/types.rs         ComputedNode, TextFragment, Framebuffer, Rect
core/<check>.rs       (tree and/or screenshot, thresholds) -> score + Vec<Violation>
core/report.rs        Thresholds, Violation, CwvMetrics, CwvReport, MetricDelta, DiffReport
core/mod.rs           evaluate() joins the checks; diff_reports() compares two reports
core/render.rs        text output and PNG overlay
```

A `Violation` is `{ rule, measured, budget, node_ids, rect, detail }`. `evaluate()` sorts them by rule, then node ids, and `passed` means the list is empty. `--json` output and the overlay pick up new violations with no extra work.

To change an existing check, edit its module and follow the same list for tests and docs.

## Worked example: too many controls on the first screen

The limit of 20 is a placeholder to show the wiring. It has no evidence behind it.

### 1. The module: `src/core/controls.rs`

```rust
use crate::core::types::{ComputedBoxTree, Thresholds, Violation};

pub struct ControlsResult {
    pub count: usize,
    pub violations: Vec<Violation>,
}

/// Counts controls that are at least partly on the first screen.
pub fn evaluate(tree: &ComputedBoxTree, thresholds: &Thresholds) -> ControlsResult {
    let (vw, vh) = (tree.viewport_width as f32, tree.viewport_height as f32);
    let ids: Vec<usize> = tree
        .nodes
        .iter()
        .filter(|n| n.interactive)
        .filter(|n| n.rect.right() > 0.0 && n.rect.bottom() > 0.0 && n.rect.x < vw && n.rect.y < vh)
        .map(|n| n.id)
        .collect();
    let count = ids.len();
    let mut violations = Vec::new();
    if count > thresholds.max_controls {
        violations.push(Violation {
            rule: "cwv-control-count".to_string(),
            measured: count as f64,
            budget: thresholds.max_controls as f64,
            node_ids: ids,
            rect: None,
            detail: format!("{count} controls on the first screen (budget {})", thresholds.max_controls),
        });
    }
    ControlsResult { count, violations }
}
```

Rects are relative to the top of the unscrolled page. The tree covers the whole page and the screenshot only the first screen, so decide which your check means and say so in the docs.

### 2. `src/core/report.rs`

- `Thresholds`: add `pub max_controls: usize,` and `max_controls: 20,` in `default()`.
- `CwvMetrics`: add `pub controls: usize,`.
- `MetricDelta`: add `pub controls: i64,`.

`core/types.rs` re-exports these, so nothing changes there.

### 3. `src/core/mod.rs`

```rust
pub mod controls;
// in evaluate()
let ctl = controls::evaluate(tree, thresholds);
violations.extend(ctl.violations);
// in CwvMetrics { .. }
controls: ctl.count,
// in diff_reports()
let d_ctl = hm.controls as i64 - bm.controls as i64;
// add to the `regressed` expression
|| d_ctl > 0
// in MetricDelta { .. }
controls: d_ctl,
```

Decide which direction is worse. A score that isn't in `regressed` is reported but never fails a `diff` (a new violation still does, by count).

### 4. `src/core/render.rs`

Add ` Ctl={}` and `m.controls` to `format_table`, and ` dCtl={:+}` and `dt.controls` to `format_diff_table`.

### 5. A test: `tests/controls.rs`

```rust
#[allow(dead_code)]
mod helpers;

use helpers::{eval, has_rule, node, rect, root, solid};

#[test]
fn too_many_controls_on_the_first_screen() {
    let page = |n: usize, y: f32| {
        let mut ns = vec![root(400, 300)];
        for i in 0..n {
            let mut a = node(i + 1, Some(0), "a", rect(10.0, y, 20.0, 10.0));
            a.interactive = true;
            ns.push(a);
        }
        eval("controls", &solid(400, 300), ns)
    };
    assert!(!has_rule(&page(20, 10.0), "cwv-control-count"));
    assert!(has_rule(&page(21, 10.0), "cwv-control-count"));
    assert!(!has_rule(&page(21, 900.0), "cwv-control-count"));
}
```

Test just under the limit, just over it, and a case that must not count. `tests/helpers/mod.rs` builds trees by hand, so most checks need no browser. `#[allow(dead_code)]` is there because a new test file uses only some helpers and clippy runs with `-D warnings`. Tests that need Chromium go in `tests/capture.rs` with `#[ignore = "needs Chromium"]`.

### 6. Docs

Update the check table in `README.md`, the rule table and layout in `SPEC.md`, and [fixing-results.md](fixing-results.md), [calibrating.md](calibrating.md) and the output table in [running.md](running.md).

### 7. Verify

```sh
cargo test -- --include-ignored   # ignored tests need Chromium
cargo clippy --all-targets -- -D warnings
cargo run --release -- check examples/job-lists/plain    # exit 1
cargo run --release -- check examples/job-lists/marked   # exit 1
cargo run --release -- check examples/job-lists/short    # exit 0
```

If an example's result changes, find out why before accepting it.

## If the check needs something new from the page

Add the field to `ComputedNode` in `core/types.rs`, fill it in `capture/extract.rs`, and add it to `node()` in `tests/helpers/mod.rs`. Saved snapshot trees without the field will stop loading unless you mark it `#[serde(default)]`.

`visual_primitive`, `border_radius_px` and `font_weight` are already extracted and no check reads them yet.

How capture works and how to dump a real tree to look at: [capture-troubleshooting.md](capture-troubleshooting.md).

pub mod pixel;
pub mod style;

use crate::core::types::{ComputedBoxTree, Framebuffer, Thresholds, Violation};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnclosureResult {
    pub depth: usize,
    pub style_depth: usize,
    pub pixel_depth: usize,
    pub violations: Vec<Violation>,
}

pub fn analyze(
    fb: &Framebuffer,
    tree: &ComputedBoxTree,
    thresholds: &Thresholds,
) -> EnclosureResult {
    let style_res = style::analyze_style(tree);
    let (pixel_depth, pixel_rect) = pixel::analyze_pixel(fb);
    let depth = style_res.depth.max(pixel_depth);
    let mut violations = Vec::new();
    if depth > thresholds.max_enclosure_depth {
        let rect = style_res.deepest_rect.or(pixel_rect);
        violations.push(Violation {
            rule: "cwv-enclosure-depth".to_string(),
            measured: depth as f64,
            budget: thresholds.max_enclosure_depth as f64,
            node_ids: style_res.chain,
            rect,
            detail: format!(
                "enclosure depth {} (style {}, pixel {}) exceeds budget {}",
                depth, style_res.depth, pixel_depth, thresholds.max_enclosure_depth
            ),
        });
    }
    EnclosureResult {
        depth,
        style_depth: style_res.depth,
        pixel_depth,
        violations,
    }
}

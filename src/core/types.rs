pub use crate::core::report::{
    CwvMetrics, CwvReport, DiffReport, MetricDelta, Thresholds, Violation,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn area(&self) -> f32 {
        self.w.max(0.0) * self.h.max(0.0)
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn contains_point(&self, px: f32, py: f32, pad: f32) -> bool {
        px >= self.x - pad
            && px <= self.right() + pad
            && py >= self.y - pad
            && py <= self.bottom() + pad
    }

    pub fn strictly_contains(&self, inner: &Rect) -> bool {
        inner.x >= self.x - 1.0
            && inner.y >= self.y - 1.0
            && inner.right() <= self.right() + 1.0
            && inner.bottom() <= self.bottom() + 1.0
            && inner.area() < 0.92 * self.area()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TextFragment {
    pub text: String,
    pub rect: Rect,
    pub font_size_px: f32,
    pub line_height_px: f32,
    pub font_weight: u16,
    pub color: Rgba,
    pub tabular_nums: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ComputedNode {
    pub id: usize,
    pub parent_id: Option<usize>,
    pub tag: String,
    pub role: Option<String>,
    pub interactive: bool,
    pub primary_target: bool,
    pub cue_target: bool,
    pub visual_primitive: bool,
    pub rect: Rect,
    pub bg_color: Rgba,
    pub border_widths: [f32; 4],
    pub border_color: Rgba,
    pub border_radius_px: f32,
    pub has_box_shadow: bool,
    pub text_align: String,
    pub text_fragments: Vec<TextFragment>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ComputedBoxTree {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub nodes: Vec<ComputedNode>,
}

#[derive(Clone, Debug)]
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Framebuffer {
    pub fn new_solid(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        let len = (width as usize).saturating_mul(height as usize);
        let mut buf = Vec::with_capacity(len.saturating_mul(4));
        for _ in 0..len {
            buf.extend_from_slice(&rgba);
        }
        Self {
            width,
            height,
            rgba: buf,
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if self.width == 0 || self.height == 0 {
            return [0, 0, 0, 255];
        }
        let cx = x.min(self.width - 1) as usize;
        let cy = y.min(self.height - 1) as usize;
        let idx = (cy * self.width as usize + cx) * 4;
        if idx + 3 < self.rgba.len() {
            [
                self.rgba[idx],
                self.rgba[idx + 1],
                self.rgba[idx + 2],
                self.rgba[idx + 3],
            ]
        } else {
            [0, 0, 0, 255]
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fixation {
    pub x: f32,
    pub y: f32,
    pub salience: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TextCluster {
    pub node_ids: Vec<usize>,
    pub fragments: Vec<(usize, usize)>,
    pub rect: Rect,
    pub word_count: usize,
    pub centered: bool,
    pub text: String,
}

use crate::core::types::{Fixation, Rect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Thresholds {
    pub max_saliency_entropy: f64,
    pub min_greeked_survival: f64,
    pub max_enclosure_depth: usize,
    pub max_cluster_words: usize,
    pub max_control_words: usize,
    pub max_viewport_words: usize,
    pub max_centered_words: usize,
    pub max_buried_numbers: usize,
    pub max_alignment_sigma_px: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            max_saliency_entropy: 0.86,
            min_greeked_survival: 0.75,
            max_enclosure_depth: 2,
            max_cluster_words: 35,
            max_control_words: 12,
            max_viewport_words: 250,
            max_centered_words: 8,
            max_buried_numbers: 0,
            max_alignment_sigma_px: 1.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Violation {
    pub rule: String,
    pub measured: f64,
    pub budget: f64,
    pub node_ids: Vec<usize>,
    pub rect: Option<Rect>,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CwvMetrics {
    pub saliency_entropy: f64,
    pub ffa3_hit: bool,
    pub fixations: Vec<Fixation>,
    pub greeked_survival: f64,
    pub enclosure_depth: usize,
    pub style_depth: usize,
    pub pixel_depth: usize,
    pub max_cluster_words: usize,
    pub viewport_words: usize,
    pub buried_numbers: usize,
    pub alignment_violations: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CwvReport {
    pub target: String,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub passed: bool,
    pub metrics: CwvMetrics,
    pub violations: Vec<Violation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MetricDelta {
    pub saliency_entropy: f64,
    pub greeked_survival: f64,
    pub enclosure_depth: i64,
    pub max_cluster_words: i64,
    pub viewport_words: i64,
    pub buried_numbers: i64,
    pub alignment_violations: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiffReport {
    pub base_target: String,
    pub head_target: String,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub regressed: bool,
    pub delta: MetricDelta,
    pub base_violations: usize,
    pub head_violations: usize,
}

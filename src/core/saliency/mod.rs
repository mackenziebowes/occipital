pub mod fixations;
pub mod gabor;
pub mod pyramid;

use crate::core::saliency::fixations::{check_ffa3, extract_fixations};
use crate::core::saliency::gabor::{
    center_surround_conspicuity, itti_normalize, orientation_conspicuity,
};
use crate::core::saliency::pyramid::{build_pyramid, extract_opponent, Plane};
use crate::core::types::{ComputedBoxTree, Fixation, Framebuffer, Thresholds, Violation};

#[derive(Clone, Debug)]
pub struct SaliencyResult {
    pub entropy: f64,
    pub fixations: Vec<Fixation>,
    pub ffa3_hit: bool,
    pub map_width: u32,
    pub map_height: u32,
    pub map: Vec<f32>,
    pub violations: Vec<Violation>,
}

pub fn saliency_only(fb: &Framebuffer) -> (f64, Vec<Fixation>, u32, u32, Vec<f32>) {
    let opp = extract_opponent(fb, 360);
    if opp.width == 0 || opp.height == 0 {
        return (0.0, Vec::new(), 0, 0, Vec::new());
    }
    let l_pyr = build_pyramid(&opp.l);
    let rg_pyr = build_pyramid(&opp.rg);
    let by_pyr = build_pyramid(&opp.by);

    let i_map = itti_normalize(&center_surround_conspicuity(&l_pyr, opp.width, opp.height));
    let rg_cs = center_surround_conspicuity(&rg_pyr, opp.width, opp.height);
    let by_cs = center_surround_conspicuity(&by_pyr, opp.width, opp.height);
    let mut c_raw = Plane::zeros(opp.width, opp.height);
    for idx in 0..c_raw.data.len() {
        c_raw.data[idx] = 0.5 * (rg_cs.data[idx] + by_cs.data[idx]);
    }
    let c_map = itti_normalize(&c_raw);
    let o_map = orientation_conspicuity(&l_pyr, opp.width, opp.height);

    let n = (opp.width as usize).saturating_mul(opp.height as usize);
    let mut combined = vec![0.0_f32; n];
    let mut total = 0.0_f64;
    for idx in 0..n {
        let v = (i_map.data[idx] + c_map.data[idx] + o_map.data[idx]) / 3.0;
        combined[idx] = v;
        total += v as f64;
    }

    if !total.is_finite() || total <= 1e-9 || n <= 1 {
        return (0.0, Vec::new(), opp.width, opp.height, vec![0.0; n]);
    }

    let mut dist = vec![0.0_f32; n];
    let mut h_sum = 0.0_f64;
    for idx in 0..n {
        let p = combined[idx] as f64 / total;
        dist[idx] = p as f32;
        if p > 1e-12 {
            h_sum -= p * p.log2();
        }
    }
    let max_h = (n as f64).log2();
    let entropy = if max_h > 0.0 {
        (h_sum / max_h).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let fixes = extract_fixations(&dist, opp.width, opp.height, opp.scale_x, opp.scale_y);
    (entropy, fixes, opp.width, opp.height, dist)
}

pub fn analyze(
    fb: &Framebuffer,
    tree: &ComputedBoxTree,
    thresholds: &Thresholds,
) -> SaliencyResult {
    let (entropy, fixations, map_width, map_height, map) = saliency_only(fb);
    let (ffa3_hit, ffa3_nodes, ffa3_rect) = check_ffa3(&fixations, tree);
    let mut violations = Vec::new();
    if entropy > thresholds.max_saliency_entropy {
        violations.push(Violation {
            rule: "cwv-saliency-entropy".to_string(),
            measured: entropy,
            budget: thresholds.max_saliency_entropy,
            node_ids: Vec::new(),
            rect: None,
            detail: format!(
                "Saliency entropy {:.3} exceeds budget {:.3}",
                entropy, thresholds.max_saliency_entropy
            ),
        });
    }
    if !ffa3_hit {
        violations.push(Violation {
            rule: "cwv-first-fixation-miss".to_string(),
            measured: 0.0,
            budget: 1.0,
            node_ids: ffa3_nodes,
            rect: ffa3_rect,
            detail: "Top-3 fixations missed primary/cue target or f1 hit non-interactive border"
                .to_string(),
        });
    }
    SaliencyResult {
        entropy,
        fixations,
        ffa3_hit,
        map_width,
        map_height,
        map,
        violations,
    }
}

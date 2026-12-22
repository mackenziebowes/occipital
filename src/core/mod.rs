pub mod alignment;
pub mod enclosure;
pub mod greek;
pub mod lexical;
pub mod render;
pub mod report;
pub mod saliency;
pub mod types;

use crate::core::types::{
    ComputedBoxTree, CwvMetrics, CwvReport, DiffReport, Framebuffer, MetricDelta, Thresholds,
    Violation,
};

pub fn evaluate(
    target: &str,
    fb: &Framebuffer,
    tree: &ComputedBoxTree,
    thresholds: &Thresholds,
) -> CwvReport {
    let clusters = lexical::cluster_fragments(tree);
    let sal = saliency::analyze(fb, tree, thresholds);
    let grk = greek::analyze(fb, tree, &clusters, &sal.fixations, thresholds);
    let enc = enclosure::analyze(fb, tree, thresholds);
    let lex = lexical::evaluate(tree, &clusters, thresholds);
    let alg = alignment::evaluate(tree, thresholds);

    let mut violations: Vec<Violation> = Vec::new();
    violations.extend(sal.violations);
    violations.extend(grk.violations);
    violations.extend(enc.violations);
    violations.extend(lex.violations);
    violations.extend(alg.violations);
    violations.sort_by(|a, b| a.rule.cmp(&b.rule).then_with(|| a.node_ids.cmp(&b.node_ids)));

    let passed = violations.is_empty();
    let metrics = CwvMetrics {
        saliency_entropy: sal.entropy,
        ffa3_hit: sal.ffa3_hit,
        fixations: sal.fixations,
        greeked_survival: grk.survival,
        enclosure_depth: enc.depth,
        style_depth: enc.style_depth,
        pixel_depth: enc.pixel_depth,
        max_cluster_words: lex.max_cluster_words,
        viewport_words: lex.viewport_words,
        buried_numbers: lex.buried_numbers,
        alignment_violations: alg.violation_count,
    };

    CwvReport {
        target: target.to_string(),
        viewport_width: tree.viewport_width,
        viewport_height: tree.viewport_height,
        passed,
        metrics,
        violations,
    }
}

pub fn diff_reports(base: &CwvReport, head: &CwvReport) -> DiffReport {
    let bm = &base.metrics;
    let hm = &head.metrics;
    let d_sal = hm.saliency_entropy - bm.saliency_entropy;
    let d_grk = hm.greeked_survival - bm.greeked_survival;
    let d_enc = hm.enclosure_depth as i64 - bm.enclosure_depth as i64;
    let d_clu = hm.max_cluster_words as i64 - bm.max_cluster_words as i64;
    let d_vpw = hm.viewport_words as i64 - bm.viewport_words as i64;
    let d_bur = hm.buried_numbers as i64 - bm.buried_numbers as i64;
    let d_alg = hm.alignment_violations as i64 - bm.alignment_violations as i64;

    let eps = 1e-6;
    let regressed = head.violations.len() > base.violations.len()
        || d_sal > eps
        || d_grk < -eps
        || d_enc > 0
        || d_clu > 0
        || d_vpw > 0
        || d_bur > 0
        || d_alg > 0;

    DiffReport {
        base_target: base.target.clone(),
        head_target: head.target.clone(),
        viewport_width: head.viewport_width,
        viewport_height: head.viewport_height,
        regressed,
        delta: MetricDelta {
            saliency_entropy: d_sal,
            greeked_survival: d_grk,
            enclosure_depth: d_enc,
            max_cluster_words: d_clu,
            viewport_words: d_vpw,
            buried_numbers: d_bur,
            alignment_violations: d_alg,
        },
        base_violations: base.violations.len(),
        head_violations: head.violations.len(),
    }
}

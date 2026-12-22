use crate::core::lexical::buried;
use crate::core::types::{ComputedBoxTree, Rect, Thresholds, Violation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AlignmentResult {
    pub violation_count: usize,
    pub violations: Vec<Violation>,
}

pub fn evaluate(tree: &ComputedBoxTree, thresholds: &Thresholds) -> AlignmentResult {
    let mut violations = Vec::new();
    check_tabular_nums(tree, &mut violations);
    check_saccadic_alignment(tree, thresholds, &mut violations);
    AlignmentResult { violation_count: violations.len(), violations }
}

fn check_tabular_nums(tree: &ComputedBoxTree, violations: &mut Vec<Violation>) {
    let mut peer_counts: HashMap<Option<usize>, usize> = HashMap::new();
    for node in &tree.nodes {
        if node.text_fragments.iter().any(|f| digits(&f.text) >= 2) {
            *peer_counts.entry(node.parent_id).or_insert(0) += 1;
        }
    }
    for node in &tree.nodes {
        let peers = peer_counts.get(&node.parent_id).copied().unwrap_or(0);
        let own = node.text_fragments.iter().filter(|f| digits(&f.text) >= 2).count();
        let has_peers = peers >= 2 || own >= 2;
        for frag in &node.text_fragments {
            if digits(&frag.text) >= 2 && !frag.tabular_nums && (has_peers || !buried::scan(&frag.text).is_empty()) {
                violations.push(Violation {
                    rule: "cwv-missing-tabular-nums".to_string(),
                    measured: 1.0,
                    budget: 0.0,
                    node_ids: vec![node.id],
                    rect: Some(frag.rect.clone()),
                    detail: format!("numeric fragment '{}' lacks tabular-nums", frag.text.trim()),
                });
            }
        }
    }
}

fn digits(s: &str) -> usize {
    s.bytes().filter(|b| b.is_ascii_digit()).count()
}

type GroupKey = (Option<usize>, String, Option<String>, usize);

fn check_saccadic_alignment(tree: &ComputedBoxTree, thresholds: &Thresholds, violations: &mut Vec<Violation>) {
    let mut cmap: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, n) in tree.nodes.iter().enumerate() {
        if let Some(pid) = n.parent_id {
            cmap.entry(pid).or_default().push(i);
        }
    }
    let mut groups: HashMap<GroupKey, Vec<usize>> = HashMap::new();
    for (i, n) in tree.nodes.iter().enumerate() {
        let cc = cmap.get(&n.id).map_or(0, Vec::len);
        if cc >= 2 {
            groups.entry((n.parent_id, n.tag.clone(), n.role.clone(), cc)).or_default().push(i);
        }
    }
    for ((_, _, _, cc), mut idxs) in groups {
        if idxs.len() < 2 {
            continue;
        }
        idxs.sort_by(|&a, &b| tree.nodes[a].rect.y.partial_cmp(&tree.nodes[b].rect.y).unwrap_or(std::cmp::Ordering::Equal));
        if !idxs.windows(2).all(|w| tree.nodes[w[0]].rect.bottom() <= tree.nodes[w[1]].rect.y + 1.0) {
            continue;
        }
        for slot in 0..cc {
            let xs: Vec<f64> = idxs.iter().filter_map(|&i| cmap.get(&tree.nodes[i].id)?.get(slot).map(|&c| tree.nodes[c].rect.x as f64)).collect();
            if xs.len() < 2 {
                continue;
            }
            let mean = xs.iter().sum::<f64>() / xs.len() as f64;
            let sigma = (xs.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / xs.len() as f64).sqrt();
            if sigma > thresholds.max_alignment_sigma_px {
                violations.push(Violation {
                    rule: "cwv-saccadic-misalignment".to_string(),
                    measured: sigma,
                    budget: thresholds.max_alignment_sigma_px,
                    node_ids: idxs.iter().map(|&i| tree.nodes[i].id).collect(),
                    rect: union_rect(tree, &idxs),
                    detail: format!("slot {} x stddev {:.2}px exceeds {:.2}px", slot, sigma, thresholds.max_alignment_sigma_px),
                });
            }
        }
    }
}

fn union_rect(tree: &ComputedBoxTree, idxs: &[usize]) -> Option<Rect> {
    let (mut mx, mut my, mut mr, mut mb) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for &i in idxs {
        let r = &tree.nodes[i].rect;
        mx = mx.min(r.x);
        my = my.min(r.y);
        mr = mr.max(r.right());
        mb = mb.max(r.bottom());
    }
    Some(Rect { x: mx, y: my, w: (mr - mx).max(0.0), h: (mb - my).max(0.0) })
}

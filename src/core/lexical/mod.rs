pub mod buried;
pub mod cluster;

use crate::core::types::{ComputedBoxTree, TextCluster, Thresholds, Violation};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LexicalResult {
    pub clusters: Vec<TextCluster>,
    pub max_cluster_words: usize,
    pub viewport_words: usize,
    pub buried_numbers: usize,
    pub violations: Vec<Violation>,
}

pub fn cluster_fragments(tree: &ComputedBoxTree) -> Vec<TextCluster> {
    cluster::cluster_fragments(tree)
}

pub fn evaluate(
    tree: &ComputedBoxTree,
    clusters: &[TextCluster],
    thresholds: &Thresholds,
) -> LexicalResult {
    let mut max_cluster_words = 0usize;
    let mut buried_numbers = 0usize;
    let mut violations = Vec::new();
    let mut buried_hits: Vec<(&TextCluster, Vec<String>)> = Vec::new();
    for c in clusters {
        if c.word_count > max_cluster_words {
            max_cluster_words = c.word_count;
        }
        if c.word_count > thresholds.max_cluster_words {
            violations.push(Violation {
                rule: "cwv-prose-cluster-budget".to_string(),
                measured: c.word_count as f64,
                budget: thresholds.max_cluster_words as f64,
                node_ids: c.node_ids.clone(),
                rect: Some(c.rect.clone()),
                detail: format!(
                    "cluster has {} words (budget {})",
                    c.word_count, thresholds.max_cluster_words
                ),
            });
        }
        if c.centered && c.word_count > thresholds.max_centered_words {
            violations.push(Violation {
                rule: "cwv-centered-prose".to_string(),
                measured: c.word_count as f64,
                budget: thresholds.max_centered_words as f64,
                node_ids: c.node_ids.clone(),
                rect: Some(c.rect.clone()),
                detail: format!(
                    "centered cluster has {} words (budget {})",
                    c.word_count, thresholds.max_centered_words
                ),
            });
        }
        let found = buried::scan_cluster(c);
        if !found.is_empty() {
            buried_numbers += found.len();
            buried_hits.push((c, found));
        }
    }
    if buried_numbers > thresholds.max_buried_numbers {
        for (c, found) in buried_hits {
            violations.push(Violation {
                rule: "cwv-prose-buried-number".to_string(),
                measured: found.len() as f64,
                budget: thresholds.max_buried_numbers as f64,
                node_ids: c.node_ids.clone(),
                rect: Some(c.rect.clone()),
                detail: format!("buried quantitative tokens: {}", found.join(", ")),
            });
        }
    }
    let mut viewport_words = 0usize;
    for node in &tree.nodes {
        let node_words: usize = node
            .text_fragments
            .iter()
            .map(|f| f.text.split_whitespace().count())
            .sum();
        viewport_words += node_words;
        if node.interactive && node_words > thresholds.max_control_words {
            violations.push(Violation {
                rule: "cwv-control-word-budget".to_string(),
                measured: node_words as f64,
                budget: thresholds.max_control_words as f64,
                node_ids: vec![node.id],
                rect: Some(node.rect.clone()),
                detail: format!(
                    "interactive control has {} words (budget {})",
                    node_words, thresholds.max_control_words
                ),
            });
        }
    }
    if viewport_words > thresholds.max_viewport_words {
        violations.push(Violation {
            rule: "cwv-viewport-word-budget".to_string(),
            measured: viewport_words as f64,
            budget: thresholds.max_viewport_words as f64,
            node_ids: Vec::new(),
            rect: None,
            detail: format!(
                "viewport has {} words (budget {})",
                viewport_words, thresholds.max_viewport_words
            ),
        });
    }
    LexicalResult {
        clusters: clusters.to_vec(),
        max_cluster_words,
        viewport_words,
        buried_numbers,
        violations,
    }
}

use crate::core::types::{ComputedBoxTree, ComputedNode, Rect, TextCluster};
use std::collections::{HashMap, HashSet, VecDeque};

struct FragRef<'a> {
    node_idx: usize,
    frag_idx: usize,
    surface_id: usize,
    rect: &'a Rect,
    lh: f32,
    text: &'a str,
}

pub fn cluster_fragments(tree: &ComputedBoxTree) -> Vec<TextCluster> {
    let id_to_idx: HashMap<usize, usize> = tree.nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
    let mut frags: Vec<FragRef<'_>> = Vec::new();
    for (node_idx, node) in tree.nodes.iter().enumerate() {
        if node.text_fragments.is_empty() {
            continue;
        }
        let surface_id = nearest_surface(tree, &id_to_idx, node_idx);
        for (frag_idx, f) in node.text_fragments.iter().enumerate() {
            if !f.text.trim().is_empty() {
                frags.push(FragRef {
                    node_idx,
                    frag_idx,
                    surface_id,
                    rect: &f.rect,
                    lh: f.line_height_px.max(f.font_size_px).max(1.0),
                    text: &f.text,
                });
            }
        }
    }
    let n = frags.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in (i + 1)..n {
            if frags[i].surface_id == frags[j].surface_id && connected(&frags[i], &frags[j]) {
                adj[i].push(j);
                adj[j].push(i);
            }
        }
    }
    let mut vis = vec![false; n];
    let mut out = Vec::new();
    for s in 0..n {
        if vis[s] {
            continue;
        }
        let mut comp = Vec::new();
        let mut q = VecDeque::from([s]);
        vis[s] = true;
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for &v in &adj[u] {
                if !vis[v] {
                    vis[v] = true;
                    q.push_back(v);
                }
            }
        }
        out.push(build_cluster(tree, &frags, comp));
    }
    out
}

fn nearest_surface(tree: &ComputedBoxTree, id_to_idx: &HashMap<usize, usize>, start: usize) -> usize {
    let mut cur = start;
    for step in 0..tree.nodes.len() {
        let node = &tree.nodes[cur];
        if (step > 0 && is_surface(node)) || (step == 0 && (node.interactive || node.parent_id.is_none())) {
            return node.id;
        }
        match node.parent_id.and_then(|pid| id_to_idx.get(&pid).copied()) {
            Some(p) => cur = p,
            None => return node.id,
        }
    }
    tree.nodes[start].id
}

fn is_surface(n: &ComputedNode) -> bool {
    let mb = n.border_widths.iter().copied().fold(0.0_f32, f32::max);
    n.bg_color.a > 0.05 || (mb >= 0.5 && n.border_color.a > 0.05) || n.has_box_shadow || n.interactive || n.parent_id.is_none()
}

fn connected(a: &FragRef<'_>, b: &FragRef<'_>) -> bool {
    if a.rect.right().min(b.rect.right()) - a.rect.x.max(b.rect.x) <= 0.0 {
        return false;
    }
    let v_gap = (a.rect.y - b.rect.bottom()).max(b.rect.y - a.rect.bottom()).max(0.0);
    v_gap <= 1.85 * a.lh.max(b.lh)
}

fn build_cluster(tree: &ComputedBoxTree, frags: &[FragRef<'_>], mut comp: Vec<usize>) -> TextCluster {
    comp.sort_by(|&a, &b| {
        frags[a].rect.y.partial_cmp(&frags[b].rect.y).unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| frags[a].rect.x.partial_cmp(&frags[b].rect.x).unwrap_or(std::cmp::Ordering::Equal))
    });
    let (mut node_ids, mut seen, mut fragments, mut texts) = (Vec::new(), HashSet::new(), Vec::with_capacity(comp.len()), Vec::with_capacity(comp.len()));
    let (mut mx, mut my, mut mr, mut mb) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut centered = !comp.is_empty();
    for i in comp {
        let f = &frags[i];
        let n = &tree.nodes[f.node_idx];
        if seen.insert(n.id) {
            node_ids.push(n.id);
        }
        if n.text_align != "center" && n.text_align != "-webkit-center" {
            centered = false;
        }
        fragments.push((f.node_idx, f.frag_idx));
        texts.push(f.text.trim());
        mx = mx.min(f.rect.x);
        my = my.min(f.rect.y);
        mr = mr.max(f.rect.right());
        mb = mb.max(f.rect.bottom());
    }
    let text = texts.join(" ");
    let word_count = text.split_whitespace().count();
    let rect = Rect { x: mx, y: my, w: (mr - mx).max(0.0), h: (mb - my).max(0.0) };
    TextCluster { node_ids, fragments, rect, word_count, centered, text }
}

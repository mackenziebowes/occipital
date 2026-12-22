use crate::core::types::{ComputedBoxTree, ComputedNode, Rect, Rgba};
use std::collections::HashMap;

pub struct StyleAnalysis {
    pub depth: usize,
    pub chain: Vec<usize>,
    pub deepest_rect: Option<Rect>,
}

pub fn analyze_style(tree: &ComputedBoxTree) -> StyleAnalysis {
    let n = tree.nodes.len();
    if n == 0 {
        return StyleAnalysis { depth: 0, chain: Vec::new(), deepest_rect: None };
    }
    let mut id_to_idx = HashMap::with_capacity(n);
    for (i, node) in tree.nodes.iter().enumerate() {
        id_to_idx.insert(node.id, i);
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut roots = Vec::new();
    for (i, node) in tree.nodes.iter().enumerate() {
        match node.parent_id.and_then(|pid| id_to_idx.get(&pid).copied()) {
            Some(p) => children[p].push(i),
            None => roots.push(i),
        }
    }
    let white = Rgba { r: 255, g: 255, b: 255, a: 1.0 };
    let mut best = StyleAnalysis { depth: 0, chain: Vec::new(), deepest_rect: None };
    for r in roots {
        let root = &tree.nodes[r];
        if in_vp(root, tree.viewport_width, tree.viewport_height) {
            let bg = composite(&root.bg_color, &white);
            walk(tree, &children, r, &bg, 0, &[], &mut best);
        }
    }
    best
}

fn walk(
    tree: &ComputedBoxTree,
    children: &[Vec<usize>],
    idx: usize,
    parent_bg: &Rgba,
    depth: usize,
    chain: &[usize],
    best: &mut StyleAnalysis,
) {
    let node = &tree.nodes[idx];
    if depth > best.depth {
        best.depth = depth;
        best.chain = chain.to_vec();
        best.deepest_rect = Some(node.rect.clone());
    }
    for &cidx in &children[idx] {
        let child = &tree.nodes[cidx];
        if !in_vp(child, tree.viewport_width, tree.viewport_height) {
            continue;
        }
        let cbg = composite(&child.bg_color, parent_bg);
        let inc = increments(node, child, &cbg, parent_bg, children[cidx].is_empty());
        let mut next_chain = chain.to_vec();
        if inc {
            next_chain.push(child.id);
        }
        walk(tree, children, cidx, &cbg, depth + usize::from(inc), &next_chain, best);
    }
}

fn increments(p: &ComputedNode, c: &ComputedNode, cbg: &Rgba, pbg: &Rgba, leaf: bool) -> bool {
    if c.rect.area() >= 0.92 * p.rect.area() {
        return false;
    }
    let tag = c.tag.to_ascii_lowercase();
    if leaf && (tag == "button" || tag == "input") && c.rect.h <= 56.0 {
        return false;
    }
    let mb = c.border_widths.iter().copied().fold(0.0_f32, f32::max);
    (mb >= 0.5 && c.border_color.a > 0.05) || c.has_box_shadow || delta_e(cbg, pbg) > 3.0
}

fn in_vp(n: &ComputedNode, vw: u32, vh: u32) -> bool {
    if n.rect.w < 1.0 || n.rect.h < 1.0 {
        return false;
    }
    if vw == 0 || vh == 0 {
        return true;
    }
    n.rect.right() > 0.0 && n.rect.bottom() > 0.0 && n.rect.x < vw as f32 && n.rect.y < vh as f32
}

fn composite(fg: &Rgba, bg: &Rgba) -> Rgba {
    let a = fg.a.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    Rgba {
        r: (fg.r as f32 * a + bg.r as f32 * inv).round().clamp(0.0, 255.0) as u8,
        g: (fg.g as f32 * a + bg.g as f32 * inv).round().clamp(0.0, 255.0) as u8,
        b: (fg.b as f32 * a + bg.b as f32 * inv).round().clamp(0.0, 255.0) as u8,
        a: 1.0,
    }
}

fn delta_e(c1: &Rgba, c2: &Rgba) -> f32 {
    let (l1, a1, b1) = to_lab(c1);
    let (l2, a2, b2) = to_lab(c2);
    let (dl, da, db) = (l1 - l2, a1 - a2, b1 - b2);
    (dl * dl + da * da + db * db).sqrt()
}

fn to_lab(c: &Rgba) -> (f32, f32, f32) {
    let r = lin(c.r as f32 / 255.0);
    let g = lin(c.g as f32 / 255.0);
    let b = lin(c.b as f32 / 255.0);
    let fx = lab_f((0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047);
    let fy = lab_f(0.2126729 * r + 0.7151522 * g + 0.0721750 * b);
    let fz = lab_f((0.0193339 * r + 0.119_192 * g + 0.9503041 * b) / 1.08883);
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

fn lin(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn lab_f(t: f32) -> f32 {
    if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 }
}

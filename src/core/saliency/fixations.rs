use crate::core::types::{ComputedBoxTree, ComputedNode, Fixation, Rect};

pub fn extract_fixations(
    map: &[f32],
    w: u32,
    h: u32,
    scale_x: f32,
    scale_y: f32,
) -> Vec<Fixation> {
    if w == 0 || h == 0 || map.is_empty() {
        return Vec::new();
    }
    let mut work = map.to_vec();
    let max_init = work.iter().copied().fold(0.0_f32, f32::max);
    if !max_init.is_finite() || max_init <= 1e-6 {
        return Vec::new();
    }
    let radius = 0.12_f32 * (w.min(h) as f32);
    let r_sq = radius * radius;
    let mut fixations = Vec::with_capacity(3);
    for _ in 0..3 {
        let mut best_val = 0.0_f32;
        let mut best_x = 0_u32;
        let mut best_y = 0_u32;
        for y in 0..h {
            let row = (y * w) as usize;
            for x in 0..w {
                let v = work.get(row + x as usize).copied().unwrap_or(0.0);
                if v > best_val {
                    best_val = v;
                    best_x = x;
                    best_y = y;
                }
            }
        }
        if best_val <= 1e-6 {
            break;
        }
        fixations.push(Fixation {
            x: (best_x as f32 + 0.5) * scale_x,
            y: (best_y as f32 + 0.5) * scale_y,
            salience: best_val,
        });
        let r_ceil = radius.ceil() as i32;
        let y0 = (best_y as i32 - r_ceil).max(0) as u32;
        let y1 = (best_y as i32 + r_ceil).min(h as i32 - 1) as u32;
        let x0 = (best_x as i32 - r_ceil).max(0) as u32;
        let x1 = (best_x as i32 + r_ceil).min(w as i32 - 1) as u32;
        for py in y0..=y1 {
            let dy = py as f32 - best_y as f32;
            for px in x0..=x1 {
                let dx = px as f32 - best_x as f32;
                if dx * dx + dy * dy <= r_sq {
                    if let Some(cell) = work.get_mut((py * w + px) as usize) {
                        *cell = 0.0;
                    }
                }
            }
        }
    }
    fixations
}

pub fn is_on_non_interactive_border(fx: f32, fy: f32, node: &ComputedNode) -> bool {
    if node.interactive || node.primary_target || node.cue_target {
        return false;
    }
    let [bt, br, bb, bl] = node.border_widths;
    if bt <= 0.0 && br <= 0.0 && bb <= 0.0 && bl <= 0.0 {
        return false;
    }
    let r = &node.rect;
    let pad = 4.0_f32;
    let in_x = fx >= r.x - pad && fx <= r.right() + pad;
    let in_y = fy >= r.y - pad && fy <= r.bottom() + pad;
    if !in_x || !in_y {
        return false;
    }
    (bt > 0.0 && fy <= r.y + bt + pad)
        || (bb > 0.0 && fy >= r.bottom() - bb - pad)
        || (bl > 0.0 && fx <= r.x + bl + pad)
        || (br > 0.0 && fx >= r.right() - br - pad)
}

pub fn check_ffa3(
    fixations: &[Fixation],
    tree: &ComputedBoxTree,
) -> (bool, Vec<usize>, Option<Rect>) {
    let targets: Vec<&ComputedNode> = tree
        .nodes
        .iter()
        .filter(|n| n.primary_target || n.cue_target)
        .collect();
    if targets.is_empty() {
        return (true, Vec::new(), None);
    }
    let mut target_ids: Vec<usize> = targets.iter().map(|n| n.id).collect();
    let target_hit = fixations
        .iter()
        .take(3)
        .any(|f| targets.iter().any(|t| t.rect.contains_point(f.x, f.y, 16.0)));
    let f1_border = fixations
        .first()
        .and_then(|f1| {
            tree.nodes
                .iter()
                .find(|n| is_on_non_interactive_border(f1.x, f1.y, n))
        });
    if target_hit && f1_border.is_none() {
        return (true, target_ids, targets.first().map(|t| t.rect.clone()));
    }
    let rect = if let Some(b) = f1_border {
        if !target_ids.contains(&b.id) {
            target_ids.push(b.id);
        }
        Some(b.rect.clone())
    } else {
        targets.first().map(|t| t.rect.clone())
    };
    (false, target_ids, rect)
}

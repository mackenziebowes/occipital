use crate::core::saliency;
use crate::core::types::{
    ComputedBoxTree, Fixation, Framebuffer, TextCluster, Thresholds, Violation,
};

#[derive(Clone, Debug)]
pub struct GreekResult {
    pub greeked: Framebuffer,
    pub survival: f64,
    pub violations: Vec<Violation>,
}

fn is_pure_numeric(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty()
        && t.chars().any(|c| c.is_ascii_digit())
        && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-' | '%' | '$' | ' '))
}

fn blur_pass(src: &[f32], w: i32, h: i32, k: &[f32], r: i32, horiz: bool) -> Vec<f32> {
    let mut dst = vec![0.0_f32; src.len()];
    for y in 0..h {
        for x in 0..w {
            let mut rgb = [0.0_f32; 3];
            for (ki, &wt) in k.iter().enumerate() {
                let d = ki as i32 - r;
                let (sx, sy) = if horiz { ((x + d).clamp(0, w - 1) as usize, y as usize) } else { (x as usize, (y + d).clamp(0, h - 1) as usize) };
                let i = (sy * w as usize + sx) * 3;
                (0..3).for_each(|c| rgb[c] += src[i + c] * wt);
            }
            dst[(y as usize * w as usize + x as usize) * 3..][..3].copy_from_slice(&rgb);
        }
    }
    dst
}

fn gaussian_blur_rgb(fb: &mut Framebuffer, sigma: f32) {
    let (w, h) = (fb.width as i32, fb.height as i32);
    if w == 0 || h == 0 || fb.rgba.len() < (w * h * 4) as usize { return; }
    let r = (3.0 * sigma).ceil() as i32;
    let mut k: Vec<f32> = (-r..=r).map(|d| (-(d * d) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let ks: f32 = k.iter().sum();
    k.iter_mut().for_each(|wt| *wt /= ks);
    let n = (w * h) as usize;
    let rgb: Vec<f32> = (0..n).flat_map(|i| [fb.rgba[i * 4] as f32, fb.rgba[i * 4 + 1] as f32, fb.rgba[i * 4 + 2] as f32]).collect();
    let out = blur_pass(&blur_pass(&rgb, w, h, &k, r, true), w, h, &k, r, false);
    for i in 0..n { (0..3).for_each(|c| fb.rgba[i * 4 + c] = out[i * 3 + c].round().clamp(0.0, 255.0) as u8); }
}

pub fn build_greeked(fb: &Framebuffer, tree: &ComputedBoxTree, clusters: &[TextCluster]) -> Framebuffer {
    let mut out = fb.clone();
    let (w, h) = (out.width, out.height);
    if w == 0 || h == 0 || out.rgba.len() < (w as usize * h as usize * 4) { return out; }
    for cluster in clusters.iter().filter(|c| c.word_count > 3) {
        for &(ni, fi) in &cluster.fragments {
            let Some(f) = tree.nodes.get(ni).and_then(|n| n.text_fragments.get(fi)) else { continue };
            if f.tabular_nums && is_pure_numeric(&f.text) { continue; }
            let ins = 0.18 * f.line_height_px;
            let (x0, x1) = ((f.rect.x.floor().max(0.0) as u32).min(w), (f.rect.right().ceil().max(0.0) as u32).min(w));
            let (y0, y1) = (((f.rect.y + ins).floor().max(0.0) as u32).min(h), ((f.rect.bottom() - ins).ceil().max(0.0) as u32).min(h));
            let fg = [f.color.r as f32, f.color.g as f32, f.color.b as f32];
            for py in y0..y1 {
                for px in x0..x1 {
                    let i = (py as usize * w as usize + px as usize) * 4;
                    (0..3).for_each(|c| out.rgba[i + c] = (0.55 * fg[c] + 0.45 * out.rgba[i + c] as f32).round() as u8);
                }
            }
        }
    }
    gaussian_blur_rgb(&mut out, 2.0);
    out
}

pub fn analyze(
    fb: &Framebuffer,
    tree: &ComputedBoxTree,
    clusters: &[TextCluster],
    orig: &[Fixation],
    thresholds: &Thresholds,
) -> GreekResult {
    let greeked = build_greeked(fb, tree, clusters);
    let (_, gf, _, _, _) = saliency::saliency_only(&greeked);
    let diag = ((fb.width as f64).powi(2) + (fb.height as f64).powi(2)).sqrt();
    let survival = if orig.is_empty() && gf.is_empty() { 1.0 }
    else if orig.is_empty() || gf.is_empty() || diag <= 1e-6 { 0.0 }
    else {
        let s: f64 = orig.iter().take(3).map(|fk| gf.iter().map(|fj| (((fk.x - fj.x) as f64).powi(2) + ((fk.y - fj.y) as f64).powi(2)).sqrt()).fold(f64::MAX, f64::min) / diag).sum();
        (1.0 - s / 3.0).clamp(0.0, 1.0)
    };
    let mut violations = Vec::new();
    if survival < thresholds.min_greeked_survival {
        violations.push(Violation {
            rule: "cwv-greeked-collapse".into(), measured: survival, budget: thresholds.min_greeked_survival,
            node_ids: Vec::new(), rect: None,
            detail: format!("Greeked survival {:.3} < {:.3}", survival, thresholds.min_greeked_survival),
        });
    }
    GreekResult { greeked, survival, violations }
}

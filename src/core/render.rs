use crate::core::types::{CwvReport, DiffReport, Fixation, Framebuffer, Rect, Violation};
use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder};

pub fn format_table(r: &CwvReport) -> String {
    let st = if r.passed { "PASS" } else { "FAIL" };
    let m = &r.metrics;
    let mut s = format!(
        "occipital | {} | {}x{} | {st}\n  H_sal={:.4} FFA3={} GSS_200={:.4} TED={}({}/{}) Clu={}w VP={}w Bur={} Alg={}\n",
        r.target, r.viewport_width, r.viewport_height, m.saliency_entropy, m.ffa3_hit,
        m.greeked_survival, m.enclosure_depth, m.style_depth, m.pixel_depth,
        m.max_cluster_words, m.viewport_words, m.buried_numbers, m.alignment_violations,
    );
    for v in &r.violations {
        s.push_str(&format!("  - [{}] {:.4}>{:.4} {:?} {}\n", v.rule, v.measured, v.budget, v.node_ids, v.detail));
    }
    s
}

pub fn format_diff_table(d: &DiffReport) -> String {
    let st = if d.regressed { "REGRESSED" } else { "CLEAN" };
    let dt = &d.delta;
    format!(
        "occipital diff | {} -> {} | {}x{} | {st}\n  dH={:+.4} dGSS={:+.4} dTED={:+} dClu={:+} dVP={:+} dBur={:+} dAlg={:+} viol={}->{}\n",
        d.base_target, d.head_target, d.viewport_width, d.viewport_height,
        dt.saliency_entropy, dt.greeked_survival, dt.enclosure_depth,
        dt.max_cluster_words, dt.viewport_words, dt.buried_numbers, dt.alignment_violations,
        d.base_violations, d.head_violations,
    )
}

pub fn encode_heatmap_png(width: u32, height: u32, map: &[f32]) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("zero dims".into());
    }
    let exp = (width as usize).checked_mul(height as usize).ok_or("overflow")?;
    if map.len() != exp {
        return Err(format!("len {} != {}x{}", map.len(), width, height));
    }
    let max_v = map.iter().copied().fold(0.0_f32, f32::max);
    let scale = if max_v > 1.0 { max_v } else { 1.0 };
    let mut rgba = Vec::with_capacity(exp * 4);
    for &raw in map {
        let t = (raw / scale).clamp(0.0, 1.0);
        let r = ((t - 0.35) / 0.45).clamp(0.0, 1.0);
        let g = if t < 0.5 { t / 0.5 } else { 1.0 - (t - 0.5) / 0.5 }.clamp(0.0, 1.0);
        let b = (1.0 - t / 0.45).clamp(0.0, 1.0);
        rgba.extend_from_slice(&[(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 255]);
    }
    encode_rgba(width, height, &rgba)
}

pub fn encode_rgb_png(
    fb: &Framebuffer,
    fixations: &[Fixation],
    violations: &[Violation],
    overlay: bool,
) -> Result<Vec<u8>, String> {
    if fb.width == 0 || fb.height == 0 {
        return Err("zero dims".into());
    }
    let exp = (fb.width as usize).checked_mul(fb.height as usize).and_then(|n| n.checked_mul(4)).ok_or("overflow")?;
    let mut rgba = vec![0_u8; exp];
    let n = fb.rgba.len().min(exp);
    rgba[..n].copy_from_slice(&fb.rgba[..n]);
    if overlay {
        for v in violations {
            if let Some(r) = &v.rect {
                draw_rect(&mut rgba, fb.width, fb.height, r, [239, 68, 68, 255]);
            }
        }
        for f in fixations {
            draw_cross(&mut rgba, fb.width, fb.height, f.x.round() as i32, f.y.round() as i32);
        }
    }
    encode_rgba(fb.width, fb.height, &rgba)
}

fn encode_rgba(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    PngEncoder::new(&mut out).write_image(rgba, w, h, ColorType::Rgba8.into()).map_err(|e| format!("png: {e}"))?;
    Ok(out)
}

fn put(b: &mut [u8], w: u32, h: u32, x: i32, y: i32, c: [u8; 4]) {
    if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
        let i = ((y as usize) * (w as usize) + (x as usize)) * 4;
        if i + 3 < b.len() { b[i..i + 4].copy_from_slice(&c); }
    }
}

fn draw_rect(b: &mut [u8], w: u32, h: u32, r: &Rect, c: [u8; 4]) {
    let (x0, y0, x1, y1) = (r.x.round() as i32, r.y.round() as i32, r.right().round() as i32, r.bottom().round() as i32);
    for t in 0..2 {
        for x in x0..=x1 { put(b, w, h, x, y0 + t, c); put(b, w, h, x, y1 - t, c); }
        for y in y0..=y1 { put(b, w, h, x0 + t, y, c); put(b, w, h, x1 - t, y, c); }
    }
}

fn draw_cross(b: &mut [u8], w: u32, h: u32, cx: i32, cy: i32) {
    for d in -10..=10 {
        for t in -1..=1 { put(b, w, h, cx + d, cy + t, [34, 211, 238, 255]); put(b, w, h, cx + t, cy + d, [34, 211, 238, 255]); }
    }
}

use crate::core::types::{Framebuffer, Rect};

struct Seg {
    pos: usize,
    a: usize,
    b: usize,
}

pub fn analyze_pixel(fb: &Framebuffer) -> (usize, Option<Rect>) {
    let (w, h) = (fb.width as usize, fb.height as usize);
    if w < 48 || h < 36 {
        return (0, None);
    }
    let edges = sobel_edges(fb, w, h);
    let hs = extract_segs(&edges, w, h, true, 48);
    let vs = extract_segs(&edges, w, h, false, 36);
    longest_path(&dedup(find_rects(&edges, w, h, &hs, &vs)))
}

fn sobel_edges(fb: &Framebuffer, w: usize, h: usize) -> Vec<bool> {
    let lum: Vec<f32> = (0..w * h)
        .map(|i| {
            let p = fb.pixel((i % w) as u32, (i / w) as u32);
            (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0
        })
        .collect();
    let thresh = 18.0_f32 / 255.0;
    let mut edges = vec![false; w * h];
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let i = y * w + x;
            let gx = -lum[i - w - 1] + lum[i - w + 1] - 2.0 * lum[i - 1] + 2.0 * lum[i + 1] - lum[i + w - 1] + lum[i + w + 1];
            let gy = -lum[i - w - 1] - 2.0 * lum[i - w] - lum[i - w + 1] + lum[i + w - 1] + 2.0 * lum[i + w] + lum[i + w + 1];
            edges[i] = (gx * gx + gy * gy).sqrt() > thresh;
        }
    }
    edges
}

fn extract_segs(edges: &[bool], w: usize, h: usize, horiz: bool, min_len: usize) -> Vec<Seg> {
    let (outer, inner) = if horiz { (h, w) } else { (w, h) };
    let mut segs = Vec::new();
    for o in 0..outer {
        let mut i = 0;
        while i < inner {
            let idx = if horiz { o * w + i } else { i * w + o };
            if edges[idx] {
                let s = i;
                while i < inner && edges[if horiz { o * w + i } else { i * w + o }] {
                    i += 1;
                }
                if i - s >= min_len {
                    segs.push(Seg { pos: o, a: s, b: i - 1 });
                }
            } else {
                i += 1;
            }
        }
    }
    segs
}

fn find_rects(edges: &[bool], w: usize, h: usize, hs: &[Seg], vs: &[Seg]) -> Vec<Rect> {
    let mut rects = Vec::new();
    for t in hs {
        for l in vs {
            if l.pos > t.a + 4 || t.a > l.pos + 12 || l.a > t.pos + 12 || t.pos > l.a + 4 {
                continue;
            }
            for r in vs {
                if r.pos <= l.pos + 47 || r.pos > t.b + 12 || t.b > r.pos + 4 || r.a > t.pos + 12 || t.pos > r.a + 4 {
                    continue;
                }
                let y2 = l.b.min(r.b);
                if y2 >= t.pos + 36 && support(edges, w, h, l.pos, t.pos, r.pos, y2) >= 0.80 {
                    rects.push(Rect { x: l.pos as f32, y: t.pos as f32, w: (r.pos - l.pos) as f32, h: (y2 - t.pos) as f32 });
                }
            }
        }
    }
    rects
}

fn support(edges: &[bool], w: usize, h: usize, x1: usize, y1: usize, x2: usize, y2: usize) -> f32 {
    let mut hits = 0usize;
    let total = 2 * (x2 - x1 + 1) + 2 * (y2 - y1 + 1);
    for x in x1..=x2 {
        for &yy in &[y1, y2] {
            hits += usize::from((yy.saturating_sub(1)..=(yy + 1).min(h - 1)).any(|y| edges[y * w + x]));
        }
    }
    for y in y1..=y2 {
        for &xx in &[x1, x2] {
            hits += usize::from((xx.saturating_sub(1)..=(xx + 1).min(w - 1)).any(|x| edges[y * w + x]));
        }
    }
    if total == 0 { 0.0 } else { hits as f32 / total as f32 }
}

fn dedup(rects: Vec<Rect>) -> Vec<Rect> {
    let mut out: Vec<Rect> = Vec::new();
    for r in rects {
        if !out.iter().any(|e| {
            (e.x - r.x).abs() <= 4.0 && (e.y - r.y).abs() <= 4.0 && (e.right() - r.right()).abs() <= 4.0 && (e.bottom() - r.bottom()).abs() <= 4.0
        }) {
            out.push(r);
        }
    }
    out
}

fn longest_path(rects: &[Rect]) -> (usize, Option<Rect>) {
    if rects.is_empty() {
        return (0, None);
    }
    let mut ord: Vec<usize> = (0..rects.len()).collect();
    ord.sort_by(|&a, &b| rects[a].area().total_cmp(&rects[b].area()));
    let mut dp = vec![1usize; rects.len()];
    let mut best = (1usize, Some(rects[ord[0]].clone()));
    for (i, &idx) in ord.iter().enumerate() {
        for &inner in &ord[..i] {
            if rects[idx].strictly_contains(&rects[inner]) && dp[inner] + 1 > dp[idx] {
                dp[idx] = dp[inner] + 1;
            }
        }
        if dp[idx] > best.0 {
            best = (dp[idx], Some(rects[idx].clone()));
        }
    }
    best
}

use crate::core::saliency::pyramid::{upsample_to, Plane};

const KERNELS: [[f32; 9]; 4] = [
    [-1.0, -2.0, -1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 1.0],
    [0.0, 1.0, 2.0, -1.0, 0.0, 1.0, -2.0, -1.0, 0.0],
    [-1.0, 0.0, 1.0, -2.0, 0.0, 2.0, -1.0, 0.0, 1.0],
    [-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0],
];

pub fn itti_normalize(plane: &Plane) -> Plane {
    let (w, h) = (plane.width as i32, plane.height as i32);
    if w == 0 || h == 0 || plane.data.is_empty() {
        return Plane::zeros(plane.width, plane.height);
    }
    let max_val = plane.data.iter().copied().fold(0.0_f32, f32::max);
    if !max_val.is_finite() || max_val <= 1e-6 {
        return Plane::zeros(plane.width, plane.height);
    }
    let mut norm = Plane::zeros(plane.width, plane.height);
    for (i, &v) in plane.data.iter().enumerate() {
        norm.data[i] = (v / max_val).clamp(0.0, 1.0);
    }
    let (mut sum_other, mut count_other, mut skipped) = (0.0_f64, 0_usize, false);
    for y in 0..h {
        for x in 0..w {
            let v = norm.get(x, y);
            if v <= 1e-6 {
                continue;
            }
            let is_max = (-1..=1).all(|dy| {
                (-1..=1).all(|dx| (dx == 0 && dy == 0) || norm.get(x + dx, y + dy) <= v)
            });
            if is_max {
                if !skipped && (v - 1.0).abs() <= 1e-5 {
                    skipped = true;
                } else {
                    sum_other += v as f64;
                    count_other += 1;
                }
            }
        }
    }
    let mean = if count_other > 0 { (sum_other / count_other as f64) as f32 } else { 0.0 };
    let weight = (1.0 - mean).clamp(0.0, 1.0).powi(2);
    for v in &mut norm.data {
        *v *= weight;
    }
    norm
}

pub fn center_surround_conspicuity(pyr: &[Plane], tw: u32, th: u32) -> Plane {
    let mut acc = Plane::zeros(tw, th);
    for &(ci, si) in &[(1_usize, 3_usize), (1, 4), (2, 4), (2, 5)] {
        if let (Some(c), Some(s)) = (pyr.get(ci - 1), pyr.get(si - 1)) {
            let s_up = upsample_to(s, c.width, c.height);
            let mut diff = Plane::zeros(c.width, c.height);
            for i in 0..diff.data.len() {
                diff.data[i] = (c.data[i] - s_up.data[i]).abs();
            }
            let norm_up = upsample_to(&itti_normalize(&diff), tw, th);
            for i in 0..acc.data.len() {
                acc.data[i] += norm_up.data[i];
            }
        }
    }
    acc
}

fn convolve_abs(plane: &Plane, k: &[f32; 9]) -> Plane {
    let (w, h) = (plane.width as i32, plane.height as i32);
    if w == 0 || h == 0 {
        return Plane::zeros(0, 0);
    }
    let mut out = Plane::zeros(plane.width, plane.height);
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0_f32;
            let mut ki = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    sum += plane.get(x + dx, y + dy) * k[ki];
                    ki += 1;
                }
            }
            out.data[(y * w + x) as usize] = sum.abs();
        }
    }
    out
}

pub fn orientation_conspicuity(l_pyr: &[Plane], tw: u32, th: u32) -> Plane {
    let mut total = Plane::zeros(tw, th);
    for kernel in &KERNELS {
        let o_pyr: Vec<Plane> = l_pyr.iter().map(|lvl| convolve_abs(lvl, kernel)).collect();
        let norm = itti_normalize(&center_surround_conspicuity(&o_pyr, tw, th));
        for i in 0..total.data.len() {
            total.data[i] += norm.data[i];
        }
    }
    itti_normalize(&total)
}

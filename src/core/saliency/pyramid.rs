use crate::core::types::Framebuffer;

#[derive(Clone, Debug)]
pub struct Plane {
    pub width: u32,
    pub height: u32,
    pub data: Vec<f32>,
}

impl Plane {
    pub fn zeros(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0.0; (width as usize).saturating_mul(height as usize)] }
    }

    pub fn get(&self, x: i32, y: i32) -> f32 {
        if self.width == 0 || self.height == 0 || self.data.is_empty() {
            return 0.0;
        }
        let cx = x.clamp(0, self.width as i32 - 1) as usize;
        let cy = y.clamp(0, self.height as i32 - 1) as usize;
        self.data.get(cy * self.width as usize + cx).copied().unwrap_or(0.0)
    }
}

pub struct OpponentChannels {
    pub width: u32,
    pub height: u32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub l: Plane,
    pub rg: Plane,
    pub by: Plane,
}

pub fn extract_opponent(fb: &Framebuffer, max_w: u32) -> OpponentChannels {
    if fb.width == 0 || fb.height == 0 || fb.rgba.len() < 4 {
        let z = Plane::zeros(0, 0);
        return OpponentChannels { width: 0, height: 0, scale_x: 1.0, scale_y: 1.0, l: z.clone(), rg: z.clone(), by: z };
    }
    let tw = fb.width.min(max_w.max(1));
    let th = if fb.width > tw { ((fb.height as f64 * tw as f64 / fb.width as f64).round() as u32).max(1) } else { fb.height };
    let (sx, sy) = (fb.width as f32 / tw as f32, fb.height as f32 / th as f32);
    let (mut l, mut rg, mut by) = (Plane::zeros(tw, th), Plane::zeros(tw, th), Plane::zeros(tw, th));
    for y in 0..th {
        let sy_i = (((y as f32 + 0.5) * sy - 0.5).round().max(0.0) as u32).min(fb.height - 1);
        for x in 0..tw {
            let sx_i = (((x as f32 + 0.5) * sx - 0.5).round().max(0.0) as u32).min(fb.width - 1);
            let px = fb.pixel(sx_i, sy_i);
            let (r, g, b) = (px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0);
            let i = (y * tw + x) as usize;
            l.data[i] = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            rg.data[i] = r - g;
            by.data[i] = b - 0.5 * (r + g);
        }
    }
    OpponentChannels { width: tw, height: th, scale_x: sx, scale_y: sy, l, rg, by }
}

fn blur_axis(src: &Plane, horiz: bool) -> Plane {
    let k = [1.0_f32 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    let (w, h) = (src.width as i32, src.height as i32);
    let mut dst = Plane::zeros(src.width, src.height);
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0_f32;
            for (i, &wt) in k.iter().enumerate() {
                let d = i as i32 - 2;
                acc += if horiz { src.get(x + d, y) } else { src.get(x, y + d) } * wt;
            }
            dst.data[(y * w + x) as usize] = acc;
        }
    }
    dst
}

pub fn downsample2(src: &Plane) -> Plane {
    let (nw, nh) = ((src.width / 2).max(1), (src.height / 2).max(1));
    let b = blur_axis(&blur_axis(src, true), false);
    let mut dst = Plane::zeros(nw, nh);
    for y in 0..nh {
        let sy = (y * 2).min(src.height.saturating_sub(1)) as i32;
        for x in 0..nw {
            dst.data[(y * nw + x) as usize] = b.get((x * 2).min(src.width.saturating_sub(1)) as i32, sy);
        }
    }
    dst
}

pub fn build_pyramid(base: &Plane) -> Vec<Plane> {
    let mut pyr = Vec::with_capacity(5);
    pyr.push(base.clone());
    for _ in 1..5 {
        if let Some(prev) = pyr.last() { pyr.push(downsample2(prev)); }
    }
    pyr
}

pub fn upsample_to(src: &Plane, tw: u32, th: u32) -> Plane {
    if src.width == 0 || src.height == 0 || tw == 0 || th == 0 { return Plane::zeros(tw, th); }
    if src.width == tw && src.height == th { return src.clone(); }
    let mut dst = Plane::zeros(tw, th);
    let (sx, sy) = (src.width as f32 / tw as f32, src.height as f32 / th as f32);
    for y in 0..th {
        let fy = ((y as f32 + 0.5) * sy - 0.5).clamp(0.0, (src.height - 1) as f32);
        let (y0, y1, wy) = (fy.floor() as i32, (fy.floor() as i32 + 1).min(src.height as i32 - 1), fy.fract());
        for x in 0..tw {
            let fx = ((x as f32 + 0.5) * sx - 0.5).clamp(0.0, (src.width - 1) as f32);
            let (x0, x1, wx) = (fx.floor() as i32, (fx.floor() as i32 + 1).min(src.width as i32 - 1), fx.fract());
            let top = src.get(x0, y0) * (1.0 - wx) + src.get(x1, y0) * wx;
            let bot = src.get(x0, y1) * (1.0 - wx) + src.get(x1, y1) * wx;
            dst.data[(y * tw + x) as usize] = top * (1.0 - wy) + bot * wy;
        }
    }
    dst
}

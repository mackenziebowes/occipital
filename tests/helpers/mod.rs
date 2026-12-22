use occipital::core::evaluate;
use occipital::core::types::{
    ComputedBoxTree, ComputedNode, CwvReport, Framebuffer, Rect, Rgba, TextFragment, Thresholds,
};

pub fn rgb(r: u8, g: u8, b: u8) -> Rgba { Rgba { r, g, b, a: 1.0 } }

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }

pub fn solid(w: u32, h: u32) -> Framebuffer { Framebuffer::new_solid(w, h, [255, 255, 255, 255]) }

pub fn frag(text: &str, r: Rect, tabular_nums: bool) -> TextFragment {
    TextFragment { text: text.to_string(), rect: r, font_size_px: 14.0, line_height_px: 20.0, font_weight: 400, color: rgb(17, 24, 39), tabular_nums }
}

pub fn node(id: usize, pid: Option<usize>, tag: &str, r: Rect) -> ComputedNode {
    ComputedNode {
        id, parent_id: pid, tag: tag.to_string(), role: None, interactive: false,
        primary_target: false, cue_target: false, visual_primitive: false, rect: r,
        bg_color: rgb(255, 255, 255), border_widths: [0.0; 4],
        border_color: Rgba { r: 0, g: 0, b: 0, a: 0.0 }, border_radius_px: 0.0,
        has_box_shadow: false, text_align: "left".to_string(), text_fragments: Vec::new(),
    }
}

pub fn root(w: u32, h: u32) -> ComputedNode { node(0, None, "main", rect(0.0, 0.0, w as f32, h as f32)) }

pub fn tnode(id: usize, pid: usize, tag: &str, r: Rect, txt: &str, tab: bool) -> ComputedNode {
    let mut n = node(id, Some(pid), tag, r.clone()); n.text_fragments.push(frag(txt, r, tab)); n
}

pub fn tree(w: u32, h: u32, nodes: Vec<ComputedNode>) -> ComputedBoxTree { ComputedBoxTree { viewport_width: w, viewport_height: h, nodes } }

pub fn eval(name: &str, fb: &Framebuffer, nodes: Vec<ComputedNode>) -> CwvReport { evaluate(name, fb, &tree(fb.width, fb.height, nodes), &Thresholds::default()) }

pub fn paint_fill(fb: &mut Framebuffer, r: Rect, c: [u8; 4]) {
    let (w, h) = (fb.width, fb.height);
    for y in (r.y.max(0.0) as u32).min(h)..(r.bottom().max(0.0) as u32).min(h) {
        for x in (r.x.max(0.0) as u32).min(w)..(r.right().max(0.0) as u32).min(w) {
            let i = ((y * w + x) * 4) as usize;
            fb.rgba[i..i + 4].copy_from_slice(&c);
        }
    }
}

pub fn paint_border(fb: &mut Framebuffer, r: Rect, t: u32, c: [u8; 4]) {
    let f = t as f32;
    for b in [rect(r.x, r.y, r.w, f), rect(r.x, r.bottom() - f, r.w, f), rect(r.x, r.y, f, r.h), rect(r.right() - f, r.y, f, r.h)] { paint_fill(fb, b, c); }
}

pub fn has_rule(report: &CwvReport, rule: &str) -> bool { report.violations.iter().any(|v| v.rule == rule) }

pub fn clean_fixture() -> (Framebuffer, Vec<ComputedNode>) {
    let mut fb = solid(390, 844);
    paint_fill(&mut fb, rect(24.0, 28.0, 120.0, 16.0), [17, 24, 39, 255]);
    paint_fill(&mut fb, rect(24.0, 80.0, 160.0, 44.0), [29, 78, 216, 255]);
    let h = tnode(1, 0, "h1", rect(24.0, 24.0, 120.0, 20.0), "Dose Summary", true);
    let mut cta = node(2, Some(0), "button", rect(24.0, 80.0, 160.0, 44.0));
    (cta.interactive, cta.primary_target, cta.bg_color) = (true, true, rgb(29, 78, 216));
    cta.text_fragments.push(frag("Confirm Dose", rect(44.0, 92.0, 120.0, 20.0), true));
    (fb, vec![root(390, 844), h, cta])
}

pub fn peer_nodes(horiz: bool) -> Vec<ComputedNode> {
    let mut nodes = vec![root(400, 300)];
    for i in 0..3 {
        let id = i * 3 + 1;
        let (x, y, w, h, x2) = if horiz {
            let x = 10.0 + (i as f32) * 120.0;
            (x, 20.0, 100.0, 40.0, x + 44.0)
        } else {
            (20.0, 20.0 + (i as f32) * 40.0, 300.0, 30.0, 120.0 + (i as f32) * 8.0)
        };
        nodes.push(node(id, Some(0), "div", rect(x, y, w, h)));
        nodes.push(node(id + 1, Some(id), "span", rect(x + 4.0, y, 30.0, 16.0)));
        nodes.push(node(id + 2, Some(id), "span", rect(x2, y, 30.0, 16.0)));
    }
    nodes
}

pub fn box_node(id: usize, pid: usize, tag: &str, r: Rect, shadow: bool) -> ComputedNode {
    let mut n = node(id, Some(pid), tag, r);
    if shadow { n.has_box_shadow = true; } else { n.border_widths = [1.0; 4]; n.border_color = rgb(30, 30, 30); }
    n
}

pub fn distractor_fixture() -> (Framebuffer, Vec<ComputedNode>) {
    let mut fb = Framebuffer::new_solid(400, 300, [240, 240, 240, 255]);
    paint_fill(&mut fb, rect(240.0, 160.0, 140.0, 120.0), [255, 40, 0, 255]);
    let mut t = node(1, Some(0), "button", rect(20.0, 20.0, 100.0, 36.0));
    (t.interactive, t.primary_target, t.bg_color) = (true, true, rgb(235, 235, 235));
    (fb, vec![root(400, 300), t, node(2, Some(0), "div", rect(240.0, 160.0, 140.0, 120.0))])
}

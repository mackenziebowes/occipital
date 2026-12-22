mod helpers;

use helpers::{
    box_node, clean_fixture, distractor_fixture, eval, has_rule as has, paint_border, peer_nodes,
    rect as rc, root as r0, solid, tnode, tree,
};
use occipital::core::diff_reports;
use occipital::core::greek::build_greeked;
use occipital::core::lexical::cluster_fragments;
use occipital::core::types::Framebuffer;

#[test]
fn clean_flat_passes() {
    let (fb, nodes) = clean_fixture();
    let r = eval("clean", &fb, nodes);
    assert!(r.passed && r.violations.is_empty(), "{:?}", r.violations);
    assert!(r.metrics.enclosure_depth <= 2 && r.metrics.greeked_survival >= 0.75);
}

#[test]
fn p_splitting_cluster_budget() {
    let mut ns = vec![r0(400, 300)];
    let w10 = "w ".repeat(10);
    for i in 0..4 {
        ns.push(tnode(i + 1, 0, "div", rc(20.0, 20.0 + (i as f32) * 24.0, 320.0, 20.0), w10.trim(), true));
    }
    let r = eval("split", &solid(400, 300), ns);
    assert!(!r.passed && has(&r, "cwv-prose-cluster-budget"));
}

#[test]
fn word_budgets_control_centered_viewport() {
    let w = |n| "w ".repeat(n);
    let mut btn = tnode(1, 0, "button", rc(20.0, 20.0, 320.0, 44.0), w(14).trim(), true);
    btn.interactive = true;
    let mut ctr = tnode(2, 0, "p", rc(40.0, 85.0, 300.0, 20.0), w(10).trim(), true);
    ctr.text_align = "center".to_string();
    let mut ns = vec![r0(400, 600), btn, ctr];
    for i in 0..9 {
        ns.push(tnode(i + 3, 0, "div", rc(20.0, 160.0 + (i as f32) * 50.0, 320.0, 20.0), w(30).trim(), true));
    }
    let r = eval("b", &solid(400, 600), ns);
    assert!(has(&r, "cwv-control-word-budget") && has(&r, "cwv-centered-prose") && has(&r, "cwv-viewport-word-budget"));
}

#[test]
fn buried_numbers_caught() {
    let fb = solid(400, 300);
    for s in ["Give 0.125 mg digoxin over 15 min", "In the cohort 3 of 4 patients improved"] {
        let p = tnode(1, 0, "p", rc(20.0, 20.0, 320.0, 20.0), s, true);
        assert!(has(&eval("b", &fb, vec![r0(400, 300), p]), "cwv-prose-buried-number"));
    }
}

#[test]
fn nested_enclosures_style_pixel_leaf() {
    let (fb, mut sn, mut pfb) = (solid(400, 300), vec![r0(400, 300)], solid(400, 300));
    for i in 0..4 {
        let p = 10.0 + (i as f32) * 15.0;
        let r = rc(p, p, 400.0 - 2.0 * p, 300.0 - 2.0 * p);
        sn.push(box_node(i + 1, i, "div", r.clone(), false));
        paint_border(&mut pfb, r, 2, [30, 30, 30, 255]);
    }
    let rs = eval("style", &fb, sn);
    assert!(rs.metrics.style_depth >= 4 && has(&rs, "cwv-enclosure-depth"));
    let rp = eval("pixel", &pfb, vec![r0(400, 300)]);
    assert!(rp.metrics.pixel_depth >= 4 && has(&rp, "cwv-enclosure-depth"));

    let d1 = box_node(1, 0, "div", rc(10.0, 10.0, 360.0, 260.0), false);
    let d2 = box_node(2, 1, "div", rc(25.0, 25.0, 300.0, 200.0), true);
    let mut leaf = box_node(3, 2, "button", rc(40.0, 40.0, 140.0, 44.0), false);
    leaf.interactive = true;
    assert!(eval("leaf", &fb, vec![r0(400, 300), d1, d2, leaf]).metrics.style_depth <= 2);
}

#[test]
fn alignment_tabular_and_peers() {
    let fb = solid(400, 300);
    let n1 = tnode(1, 0, "span", rc(20.0, 20.0, 60.0, 20.0), "120 mg", false);
    let n2 = tnode(2, 0, "span", rc(20.0, 50.0, 60.0, 20.0), "85 mg", false);
    assert!(has(&eval("tab", &fb, vec![r0(400, 300), n1, n2]), "cwv-missing-tabular-nums"));
    assert!(has(&eval("vstack", &fb, peer_nodes(false)), "cwv-saccadic-misalignment"));
    assert!(!has(&eval("hrow", &fb, peer_nodes(true)), "cwv-saccadic-misalignment"));
}

#[test]
fn saliency_solid_and_distractor() {
    let sfb = Framebuffer::new_solid(320, 240, [240, 240, 240, 255]);
    let t = tree(320, 240, vec![]);
    let g = build_greeked(&sfb, &t, &cluster_fragments(&t));
    assert_eq!((g.width, g.height), (320, 240));
    let rs = eval("solid", &sfb, vec![]);
    assert!(!rs.metrics.saliency_entropy.is_nan() && !rs.metrics.greeked_survival.is_nan());

    let (fb, nodes) = distractor_fixture();
    let rd = eval("distract", &fb, nodes);
    assert!(!rd.metrics.ffa3_hit && has(&rd, "cwv-first-fixation-miss"));
}

#[test]
fn diff_self_idempotency() {
    let (fb, nodes) = clean_fixture();
    let r = eval("clean", &fb, nodes);
    let d = diff_reports(&r, &r);
    assert!(!d.regressed && d.base_violations == d.head_violations);
    assert_eq!((d.delta.saliency_entropy, d.delta.greeked_survival), (0.0, 0.0));
    assert_eq!((d.delta.enclosure_depth, d.delta.max_cluster_words, d.delta.viewport_words, d.delta.buried_numbers, d.delta.alignment_violations), (0, 0, 0, 0, 0));
}

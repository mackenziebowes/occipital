use clap::{Args, Parser, Subcommand};
use occipital::capture::capture_target;
use occipital::core::render::{encode_rgb_png, format_diff_table, format_table};
use occipital::core::types::{CwvReport, DiffReport, Thresholds};
use occipital::core::{diff_reports, evaluate, greek, lexical, saliency};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "occipital", version, about = "Cortical Web Vitals (CWV-1..5)")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args)]
struct Common {
    #[arg(long, value_delimiter = ',', default_value = "390,1440")]
    widths: Vec<u32>,
    #[arg(long)]
    json: bool,
    #[arg(long)]
    overlay: bool,
    #[arg(long)]
    snapshot_tree: Option<String>,
}

#[derive(Subcommand)]
enum Cmd {
    Check { target: String, #[command(flatten)] c: Common, #[arg(short, long)] out: Option<PathBuf> },
    Greek { target: String, #[command(flatten)] c: Common, #[arg(short, long, default_value = "occipital-greek.png")] out: PathBuf },
    Diff { base: String, head: String, #[command(flatten)] c: Common },
}

fn main() {
    match run(Cli::parse()) {
        Ok(code) => std::process::exit(code),
        Err(e) => { eprintln!("error: {e}"); std::process::exit(2); }
    }
}

fn vps(target: &str, widths: &[u32]) -> Result<Vec<(u32, u32)>, String> {
    if target.ends_with(".png") { return Ok(vec![(0, 0)]); }
    if widths.is_empty() { return Err("widths cannot be empty".into()); }
    Ok(widths.iter().map(|&w| (w, if w < 600 { 844 } else { 900 })).collect())
}

fn run(cli: Cli) -> Result<i32, String> {
    let th = Thresholds::default();
    match cli.cmd {
        Cmd::Check { target, c, out } => {
            let list = vps(&target, &c.widths)?;
            let mut reps: Vec<CwvReport> = Vec::with_capacity(list.len());
            for (i, &(w, h)) in list.iter().enumerate() {
                let (fb, tree) = capture_target(&target, w, h, c.snapshot_tree.as_deref())?;
                let rep = evaluate(&target, &fb, &tree, &th);
                if let Some(ref p) = out {
                    if i + 1 == list.len() {
                        let png = encode_rgb_png(&fb, &rep.metrics.fixations, &rep.violations, c.overlay)?;
                        fs::write(p, png).map_err(|e| format!("{}: {e}", p.display()))?;
                    }
                }
                reps.push(rep);
            }
            let fail = reps.iter().any(|r| !r.passed);
            if c.json { println!("{}", serde_json::to_string_pretty(&reps).map_err(|e| e.to_string())?); }
            else { for r in &reps { print!("{}", format_table(r)); } }
            Ok(if fail { 1 } else { 0 })
        }
        Cmd::Greek { target, c, out } => {
            let (w, h) = vps(&target, &c.widths)?[0];
            let (fb, tree) = capture_target(&target, w, h, c.snapshot_tree.as_deref())?;
            let clu = lexical::cluster_fragments(&tree);
            let sal = saliency::analyze(&fb, &tree, &th);
            let grk = greek::analyze(&fb, &tree, &clu, &sal.fixations, &th);
            let png = encode_rgb_png(&grk.greeked, &sal.fixations, &grk.violations, c.overlay)?;
            fs::write(&out, png).map_err(|e| format!("{}: {e}", out.display()))?;
            if c.json {
                let v = serde_json::json!({"target":target,"out":out.display().to_string(),"survival":grk.survival,"violations":grk.violations});
                println!("{}", serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?);
            } else {
                println!("greeked {} -> {} | GSS_200={:.4}", target, out.display(), grk.survival);
            }
            Ok(if grk.violations.is_empty() { 0 } else { 1 })
        }
        Cmd::Diff { base, head, c } => {
            let list = vps(&head, &c.widths)?;
            let mut diffs: Vec<DiffReport> = Vec::with_capacity(list.len());
            for (w, h) in list {
                let (bf, bt) = capture_target(&base, w, h, c.snapshot_tree.as_deref())?;
                let (hf, ht) = capture_target(&head, w, h, c.snapshot_tree.as_deref())?;
                diffs.push(diff_reports(&evaluate(&base, &bf, &bt, &th), &evaluate(&head, &hf, &ht, &th)));
            }
            let reg = diffs.iter().any(|d| d.regressed);
            if c.json { println!("{}", serde_json::to_string_pretty(&diffs).map_err(|e| e.to_string())?); }
            else { for d in &diffs { print!("{}", format_diff_table(d)); } }
            Ok(if reg { 1 } else { 0 })
        }
    }
}

# Changing limits and calibrating on real users

The shipped numbers are the author's choices. Nothing shows that 35 words is better than 45, and the attention model hasn't been compared with eye-tracking. In a fork, the job is to find out which scores track what your users do, and to remove the rest.

## Where limits live

`Thresholds::default()` in [src/core/report.rs](../../../src/core/report.rs):

| Field | Default | Rule |
|---|---|---|
| `max_saliency_entropy` | 0.86 | `cwv-saliency-entropy` |
| `min_greeked_survival` | 0.75 | `cwv-greeked-collapse` |
| `max_enclosure_depth` | 2 | `cwv-enclosure-depth` |
| `max_cluster_words` | 35 | `cwv-prose-cluster-budget` |
| `max_centered_words` | 8 | `cwv-centered-prose` |
| `max_control_words` | 12 | `cwv-control-word-budget` |
| `max_viewport_words` | 250 | `cwv-viewport-word-budget` |
| `max_buried_numbers` | 0 | `cwv-prose-buried-number` (total across the page) |
| `max_alignment_sigma_px` | 1.0 | `cwv-saccadic-misalignment` |

Other choices are written into the modules, and they shape the scores as much as the limits do:

| Choice | Where, under [src/](../../../src) |
|---|---|
| Cluster join: 1.85 line heights, what counts as a surface | `core/lexical/cluster.rs` |
| Measurement units; only blocks over 6 words | `core/lexical/buried.rs` |
| Numbers need tabular digits from 2 digits up | `core/alignment.rs` |
| Nesting: 92% of parent, colour difference 3, leaf controls up to 56 px | `core/enclosure/style.rs` |
| Rectangle and edge detection sizes | `core/enclosure/pixel.rs` |
| Greying: blocks over 3 words, 55% text colour, blur 2 px | `core/greek.rs` |
| Screenshot shrunk to 360 px wide | `core/saliency/mod.rs` |
| First looks: 3 of them, blanking radius 0.12 | `core/saliency/fixations.rs` |
| Target hit padding 16 px, border padding 4 px | `core/saliency/fixations.rs` |
| Automatic primary target (largest button) | `capture/extract.rs` |

There are no flags or config files for limits yet. Edit the code and rebuild. A Rust program that depends on the crate can instead pass its own `Thresholds` to `occipital::core::evaluate`.

## Compare scores with behaviour

You don't need to change limits first. Calibrate on the raw scores, then choose limits.

1. **Pick one outcome** you already measure that a clearer page should move: task completion, abandonment, time to the main action, error rate, help requests.
2. **Pick pages with comparable jobs.** Checkout screens against checkout screens. Comparing a settings page with a landing page mostly measures what the pages are for.
3. **Score them as users saw them:** the widths from your analytics, the same states, the same fonts. Record the occipital commit, the Chromium version and the date.

   ```sh
   occipital check <url> --widths 390,1440 --json > scores/<page>.json
   ```

   Exit `1` still writes the JSON. Discard runs that exit `2`, and any where `viewport_words` shows the page wasn't read ([capture-troubleshooting.md](capture-troubleshooting.md)).
4. **Join** each report's `metrics` with that page's outcome, keeping widths separate.
5. **Look at each score on its own.** Plot it against the outcome. Is there a direction? Is there a value where things change? Check obvious other explanations first: traffic source, device, page age, what the page asks of people.

`metrics` doesn't include the longest control label or centred block. To collect those, set `max_control_words` and `max_centered_words` to `0` in a measurement build, then read `measured` from the violations.

A correlation across different pages is a lead, not proof. Where you can, change only the thing the score points at and A/B test it. With few pages or little traffic, say the sample is small and don't draw a line through it.

## Keep, move or drop

| What your data shows | Do |
|---|---|
| Score tracks the outcome, change happens near the default | Keep it |
| Score tracks the outcome, change happens elsewhere | Move the limit to where your data puts it |
| No relationship, or the wrong direction | Drop the check |
| Too little data to tell | Keep it as advice if useful, label it untested, and don't gate a release on it |

Next to each number you change, write the evidence: what was measured, on how many pages and users, when. If there is none, say that.

## Dropping a check

In `evaluate()` in [src/core/mod.rs](../../../src/core/mod.rs), filter the rule out, or remove its module's `violations.extend` line if the module has only rules you don't want:

```rust
violations.retain(|v| v.rule != "cwv-saliency-entropy");
```

Put that before `let passed`. Then also remove the score's line from the `regressed` expression in `diff_reports()`, or `diff` will still fail on it. Keeping the score in the report lets you go on collecting it.

Tests that expect the rule will fail; change or remove them. Update `README.md`, `SPEC.md` and this skill. Deleting a whole module or changing what a score means is covered in [changing-checks.md](changing-checks.md).

# Running occipital

## Install

You need Rust and Chromium or Chrome. From a clone of the repo:

```sh
cargo build --release
./target/release/occipital --version        # occipital 0.1.0
```

Or run without a separate step: `cargo run --release -- check <target>`. To put it on your PATH, the README gives `cargo install --git https://github.com/mackenziebowes/occipital`.

The browser is looked up at `/usr/bin/chromium`. Anywhere else, set `OCCIPITAL_CHROME` to the binary. It has only been run on Linux.

## Commands

```sh
occipital check <target>          # grade a page
occipital diff <before> <after>   # did any score get worse?
occipital greek <target>          # save the blurred, text-free view as a PNG
```

## Targets

| Target | What happens |
|---|---|
| Folder | Must contain `index.html`. Served from a temporary server on 127.0.0.1. |
| HTML file | Its parent folder is served, so paths that start with `/` resolve from that folder. |
| `http://` or `https://` URL | Loaded directly. `localhost:3000` without a scheme is not a URL. |
| Path ending `.png` | A saved screenshot. Needs `--snapshot-tree`, see [capture-troubleshooting.md](capture-troubleshooting.md). |

For folders, files and `localhost` or `127.0.0.1` URLs, requests to other hosts are blocked, so CDN fonts, styles and scripts don't load. Other URLs load everything.

## Options

| Option | Effect |
|---|---|
| `--widths 390,1440` | Screen widths, these by default. Height is 844 under 600 px wide, otherwise 900. `greek` uses only the first. |
| `--json` | Full results on stdout |
| `-o shot.png` | `check`: screenshot of the **last** width. `greek`: output path, default `occipital-greek.png`. `diff` has no `-o`. |
| `--overlay` | On a saved PNG, draw red boxes for violations that have a position and cyan crosses for predicted first looks. Does nothing without `-o` on `check`. |
| `--snapshot-tree <file>` | Layout tree for a `.png` target |

Widths under 600 use mobile emulation. A page with no viewport meta tag then lays out about 980 px wide, and the report header shows that size.

There are no options or config files for the limits. They are in code, see [calibrating.md](calibrating.md).

## Output

```console
$ occipital check examples/job-lists/marked --widths 1440
occipital | examples/job-lists/marked | 1440x900 | FAIL
  H_sal=0.8439 FFA3=true GSS_200=0.9944 TED=1(1/1) Clu=54w VP=54w Bur=0 Alg=0
  - [cwv-prose-cluster-budget] 54.0000>35.0000 [4, 5, 7, 8, ...] cluster has 54 words (budget 35)
```

(The id list is shortened here.) The first three scores can shift with fonts and browser version.

| Field | Meaning |
|---|---|
| `H_sal` | How evenly predicted attention is spread, 0 to 1 |
| `FFA3` | A predicted first look landed on a target (also `true` when there is no target) |
| `GSS_200` | How well those spots survive greying and blurring the text, 0 to 1 |
| `TED=d(s/p)` | Box nesting depth: overall (from styles / from pixels) |
| `Clu` | Words in the largest text block |
| `VP` | Words on the whole page |
| `Bur` | Measurements buried in text |
| `Alg` | Number of alignment violations |

A violation line is `[rule] measured>budget [node ids] detail`. The `>` is printed for every rule, including ones that are minimums, so read the rule name and detail. What each rule means: [fixing-results.md](fixing-results.md).

## JSON

`check --json` prints an array, one report per width:

```json
[{
  "target": "examples/job-lists/short",
  "viewport_width": 390, "viewport_height": 844,
  "passed": true,
  "metrics": {
    "saliency_entropy": 0.8229, "ffa3_hit": true,
    "fixations": [{ "x": 34.1, "y": 92.6, "salience": 0.0002 }],
    "greeked_survival": 0.9825,
    "enclosure_depth": 1, "style_depth": 1, "pixel_depth": 1,
    "max_cluster_words": 16, "viewport_words": 16,
    "buried_numbers": 0, "alignment_violations": 0
  },
  "violations": []
}]
```

Each violation has `rule`, `measured`, `budget`, `node_ids`, `rect` (`x y w h` in CSS px, or `null`) and `detail`. `node_ids` index into the layout tree, which the CLI doesn't print. To map them to elements, dump the tree as shown in [capture-troubleshooting.md](capture-troubleshooting.md).

`diff --json` prints an array of `{base_target, head_target, viewport_width, viewport_height, regressed, delta, base_violations, head_violations}`. `greek --json` prints one object with `target`, `out`, `survival` and `violations`.

## diff

`diff` grades both pages and prints `REGRESSED` (exit `1`) if the new page has more violations or any score is worse by any amount. Otherwise `CLEAN` (exit `0`). There is no tolerance yet: in the examples, `diff examples/job-lists/plain examples/job-lists/short` reports `REGRESSED` at 1440 because `GSS_200` fell by 0.011, although violations went from 2 to 0.

`CLEAN` does not mean passing. A page that fails both before and after can be `CLEAN`, and so can swapping one violation for another. Use `check` for pass or fail and `diff` to see what moved.

## In an agent loop

1. Run `check` with `--json` at the widths your users have.
2. Exit `2`: fix the run, not the page. See [capture-troubleshooting.md](capture-troubleshooting.md).
3. Exit `0` or `1`: confirm `viewport_words` matches roughly what the page shows.
4. Exit `1`: fix one cause at a time ([fixing-results.md](fixing-results.md)), then run again.
5. Stop after a few rounds. If a rule doesn't suit the page (the word limit on an article, say), tell the person that. Don't contort the page, and don't change limits without saying so.

There is no page-load timeout yet, so wrap unattended runs:

```sh
timeout 60 occipital check ./dist --json
```

Exit `124` from `timeout` means the run didn't finish. Treat it like `2`.

An error at any width exits `2` and prints no reports.

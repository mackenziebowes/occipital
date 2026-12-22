# occipital v0.1: how it works

This describes what the code does today. It's an experimental prototype. The limits are design choices that haven't been tested on users, and the attention model hasn't been compared with eye-tracking. See [README.md](README.md) for a plain-language version.

## Layout

```text
src/
├── main.rs            command line: check, greek, diff
├── capture/           everything that touches the outside world
│   ├── mod.rs         picks a capture route for a folder, file, URL or PNG
│   ├── server.rs      temporary web server on 127.0.0.1 for local files
│   ├── cdp.rs         starts Chromium and takes the capture
│   ├── session.rs     DevTools connection, page-load errors, request blocking
│   └── extract.rs     JavaScript that reads the layout from the page
└── core/              pure functions: a screenshot and a layout tree in, a report out
    ├── mod.rs         evaluate() and diff_reports()
    ├── types.rs       ComputedNode, TextFragment, Framebuffer
    ├── report.rs      Thresholds, CwvReport, DiffReport
    ├── saliency/      CWV-1
    ├── greek.rs       CWV-2
    ├── enclosure/     CWV-3
    ├── lexical/       CWV-4
    ├── alignment.rs   CWV-5
    └── render.rs      text tables and PNG output
```

## Capture

1. Start Chromium headless with a temporary profile. The sandbox is on unless `OCCIPITAL_NO_SANDBOX=1`.
2. Set the screen size: 844 px high for widths under 600, otherwise 900 px. Scale is 1. Widths under 600 use mobile emulation, so a page without a viewport meta tag gets a wider layout.
3. Ask for reduced motion. For folders, files and localhost, block requests to other hosts.
4. Load the page. A navigation error or an HTTP status of 400 or more stops the run with exit code 2.
5. Turn off CSS animations and transitions, then wait for fonts and two animation frames.
6. Read the layout tree and take a screenshot of the first screen.

The tree covers every element that is displayed, at least 1x1 px, more than 2% opaque and not `aria-hidden="true"`. An element that fails takes its children with it. Text is stored one fragment per rendered line, using `Range.getClientRects()`, so splitting a paragraph into several elements doesn't hide its length.

Colours in newer CSS formats such as `oklch()` are painted to a 1x1 canvas and read back as sRGB.

`ComputedNode` in `src/core/types.rs` defines the tree. To grade a saved screenshot, pass a `.png` target with `--snapshot-tree tree.json` in that shape.

## Checks

| Rule | Fails when |
|---|---|
| `cwv-saliency-entropy` | Saliency entropy is over 0.86 |
| `cwv-first-fixation-miss` | None of the top 3 fixations is on a target, or the first is on a border |
| `cwv-greeked-collapse` | Greeked survival is under 0.75 |
| `cwv-enclosure-depth` | Nesting is over 2 |
| `cwv-prose-cluster-budget` | A text cluster is over 35 words |
| `cwv-centered-prose` | A centred cluster is over 8 words |
| `cwv-control-word-budget` | An interactive element has over 12 words directly inside it |
| `cwv-viewport-word-budget` | The whole page has over 250 words |
| `cwv-prose-buried-number` | A cluster of over 6 words contains a measurement |
| `cwv-missing-tabular-nums` | Comparable numbers don't use equal-width digits |
| `cwv-saccadic-misalignment` | Matching slots in stacked siblings vary by over 1 px (standard deviation) |

### CWV-1: attention

Loosely based on Itti, Koch and Niebur (1998).

- Shrink the screenshot to at most 360 px wide and split it into lightness, red-green and blue-yellow.
- Build 5 pyramid levels. Take centre-surround differences between levels (1,3), (1,4), (2,4) and (2,5). Orientation uses four 3x3 edge filters on lightness.
- Normalise each map by its peak, then weight it by `(1 - mean of the other local peaks)²`. Average the intensity, colour and orientation maps.
- **Entropy (`H_sal`)** is the Shannon entropy of the result, divided by its maximum. Higher means attention is more spread out.
- **Fixations (`FFA3`)** are the 3 highest points, each blanking a circle of `0.12 x` the shorter side before the next is picked. A hit is within 16 px of an element marked `data-occipital-target="primary"` or `"cue"`. If nothing is marked `primary`, the largest `button` or `role="button"` also counts. With no target at all, the check passes.

### CWV-2: greeked survival (`GSS_200`)

Text in clusters of over 3 words is replaced by bars at 55% of the text colour, except pure numbers with equal-width digits. The image is blurred (sigma 2 px) and CWV-1 is run again. The score is 1 minus the average distance from each original fixation to its nearest new one, as a share of the screen diagonal.

### CWV-3: enclosure depth (`TED`)

The larger of two counts:

- **Style:** walk the layout tree, adding a level when a box covers less than 92% of its parent and has a visible border, a shadow or a different background (CIE76 colour difference over 3). Leaf `button` and `input` elements up to 56 px tall don't count.
- **Pixels:** find closed rectangles of at least 48x36 px among strong edges, and take the longest chain of one inside another.

`TED=2(2/0)` means 2 overall, 2 by style and 0 by pixels.

### CWV-4: text

Fragments join a cluster when they share a surface (the nearest ancestor with a background, border or shadow, or that's interactive), overlap horizontally, and the vertical gap is at most 1.85 line heights. Words are split on whitespace.

A measurement is a number with a unit (`mmHg units mmol mEq mcg USD min sec bpm mg kg mL hr px ms g L % $`), a dollar amount, or a ratio such as `3/4` or `3 of 4`.

### CWV-5: alignment

- A fragment with 2 or more digits needs `tabular-nums` or a font whose name contains "mono" if it sits beside similar numbers or includes a measurement.
- Siblings with the same tag, role and child count (at least 2) that stack vertically must have each child slot at the same `x`.

## Diff

`diff` grades both pages and reports `REGRESSED` if there are more violations or any score is worse by any amount. A page compared with itself gives zero differences.

## Exit codes

`0` pass, `1` over a limit or regressed, `2` couldn't run. A failed run must never exit `0`.

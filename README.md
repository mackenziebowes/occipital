# occipital

A prototype that checks a web page for things that make it hard to take in: walls of text, boxes inside boxes, numbers buried in sentences, and a main action that's easy to miss.

**This is a starting point, not a product.** It's version 0.1, it's experimental, and it isn't production grade. The limits are our own choices, and they haven't been checked against real users. Use it as a jig: if you have users and an agent that builds interfaces, take this apart, fit it to your system, and replace our numbers with ones your data supports.

It opens the page in headless Chromium, measures the layout and a screenshot, and exits `0` for pass or `1` for fail, so an agent can run it in a loop.

![How occipital is used: capture a page, run checks CWV-1 to CWV-5, and loop on FAIL (exit 1) until PASS (exit 0)](docs/hero-jig.png)

## Install

You need [Rust](https://rustup.rs) and Chromium or Chrome.

```sh
cargo install --git https://github.com/mackenziebowes/occipital
```

It looks for the browser at `/usr/bin/chromium`. If yours is somewhere else, which it will be on a Mac or Windows, set `OCCIPITAL_CHROME`:

```sh
export OCCIPITAL_CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
```

We've only run it on Linux.

## Try it

[`examples/job-lists`](examples/job-lists) shows one list of ten background jobs, two of which need your approval, designed three ways.

| Example | Design | Result |
|---|---|---|
| `plain` | Every job, all in the same style | Fails |
| `marked` | Every job, with the two that need you highlighted | Fails |
| `short` | The two that need you, then "8 others are fine" | Passes |

![plain, marked, and short job lists compared: at desktop width, plain misses the jobs that need you; marked draws the eye to them but fails the 35-word limit at 54 words; short passes](docs/try-it-triptych.png)

```console
$ git clone https://github.com/mackenziebowes/occipital && cd occipital
$ occipital check examples/job-lists/marked --widths 1440
occipital | examples/job-lists/marked | 1440x900 | FAIL
  H_sal=0.8439 FFA3=true GSS_200=0.9944 TED=1(1/1) Clu=54w VP=54w Bur=0 Alg=0
  - [cwv-prose-cluster-budget] 54.0000>35.0000 [4, 5, 7, ...] cluster has 54 words (budget 35)
```

The highlight works, but 54 words in one block is still over the limit of 35. The first three scores can shift a little with your fonts and browser version.

## What it checks

The rule names start with `cwv`, for "Cortical Web Vitals". They have nothing to do with Google's Core Web Vitals.

![Cortical Web Vitals visual field guide across CWV-1 attention, CWV-2 greeked blur survival, CWV-3 enclosure depth, CWV-4 prose and buried measurements, and CWV-5 alignment](docs/cwv-field-guide.png)

| Check | In plain words | Limit | Shown as |
|---|---|---|---|
| CWV-1 | Attention isn't spread evenly over the whole screen. | 0.86 out of 1 | `H_sal` |
| CWV-1 | One of the three spots predicted to draw the eye first is on the main action. | 1 of 3 | `FFA3` |
| CWV-2 | The same spots still stand out when the text is blurred into grey bars. | at least 0.75 out of 1 | `GSS_200` |
| CWV-3 | Boxes aren't nested too deeply. | 2 levels | `TED` |
| CWV-4 | No block of text is too long. | 35 words, or 8 if centred | `Clu` |
| CWV-4 | No button, link or field has too many words directly inside it. | 12 words | |
| CWV-4 | The page doesn't have too many words. | 250 words | `VP` |
| CWV-4 | Measurements such as `15 min` or `3 of 4` aren't buried in a block of more than 6 words. | 0 | `Bur` |
| CWV-5 | Numbers you'd compare use equal-width digits, and repeated rows line up. | within 1 px | `Alg` |

**The 250-word limit counts the whole page**, including what's below the fold, despite the rule's name (`cwv-viewport-word-budget`). Most articles will fail it. It suits app screens and dashboards.

**Mark your main action** with `data-occipital-target="primary"`, or `"cue"` for something that needs attention. If nothing is marked `primary`, the tool also counts the largest button. With no mark and no button, that check passes automatically.

[SPEC.md](SPEC.md) has the exact method behind each check.

## Commands

```sh
occipital check <target>        # grade a page
occipital diff <before> <after> # did any score get worse?
occipital greek <target>        # save the blurred, text-free view as a PNG
```

A target is a folder with an `index.html`, an HTML file, or a URL.

| Option | Effect |
|---|---|
| `--widths 390,1440` | Screen widths to test. These are the defaults; `greek` uses only the first. |
| `--json` | Full results for another program to read |
| `-o shot.png` | With `check`, save a screenshot of the last width |
| `--overlay` | Draw the predicted eye positions and problem areas on the saved PNG |

| Exit code | Meaning |
|---|---|
| `0` | Passed |
| `1` | Over a limit, or worse than before |
| `2` | Couldn't run: no browser, a page that didn't load, a bad path |

For local targets, requests to other sites are blocked, so web fonts from a CDN won't load.

The browser's sandbox is on. Containers and root users often can't use it; set `OCCIPITAL_NO_SANDBOX=1` there, and only for pages you trust.

## What we don't know

- **Whether it predicts where people look.** The attention checks use a simplified version of a published model ([Itti, Koch and Niebur, 1998](https://doi.org/10.1109/34.730558)). We haven't tested ours against eye-tracking.
- **Whether the limits are right.** We picked them. Nobody has shown that 35 words is better than 45.
- **Whether passing helps anyone.** A pass means a page is under these limits, not that it's clear, useful or accessible. This isn't an accessibility checker.

## Known gaps

- `diff` has no tolerance: a tiny drop in one score reports `REGRESSED`, even if everything else improved.
- There's no time limit on page loads, so a page that never finishes loading, or opens a dialog, will hang the run.
- Some content isn't read: iframes, shadow DOM, and anything inside a `display: contents` or zero-height wrapper. A blank page passes, so check that `VP` roughly matches the words you see.
- A missing stylesheet or script doesn't stop the run. You get a grade for the broken page.
- Words are split on spaces, so text in languages such as Chinese or Japanese is undercounted.
- On a line with bold text or links, each piece can count as its own block, which hides some long blocks.
- The attention, blur and nesting checks only see the first screen. The text and alignment checks cover the whole page.

## Make it yours

1. **Change the limits.** They're all in `Thresholds::default()` in [`src/core/report.rs`](src/core/report.rs).
2. **Drop the checks you don't believe.** Each one is its own module under [`src/core`](src/core), joined together in `evaluate()` in [`src/core/mod.rs`](src/core/mod.rs).
3. **Test the rest on your users.** Run it with `--json` on pages you have analytics for, and see whether the scores track what people do: finishing a task, giving up, asking for help. Keep the ones that do.

If you use a coding agent, point it at [`skills/occipital`](skills/occipital/SKILL.md). It covers running the tool, reading the results and changing the checks.

If you test these limits on real users, I'd like to compare notes: mackenzie@mackenziebowes.com.

## Licence

[MIT](LICENSE)

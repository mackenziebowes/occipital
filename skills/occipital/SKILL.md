---
name: occipital
description: Check a web page for reading load and visual clutter with the occipital CLI, a prototype that grades text blocks, box nesting, buried numbers, alignment and predicted attention. Use when asked to run occipital, to grade or compare a page or UI build with it, to fix a failing cwv-* rule, to change or calibrate its limits, to add or remove a check in a fork, or when an occipital run errors, hangs or passes a page it shouldn't.
---

# occipital

occipital opens a page in headless Chromium, measures the layout and a screenshot of the first screen, and reports rules named `cwv-*` ("Cortical Web Vitals", unrelated to Google's Core Web Vitals).

It is a prototype and a jig: teams with real users are meant to take it apart, fit it to their own agent system and replace its limits with ones their data supports.

## What every reader needs

- **The limits are the author's choices, not findings.** The attention model has never been compared with eye-tracking. Say this when you report a result to a person.
- **A pass means "under these limits".** It does not mean the page is clear, useful or accessible.
- **Exit codes:** `0` pass, `1` over a limit (or worse, for `diff`), `2` couldn't run. `2` is never a pass.
- **A pass can be hollow.** Some content isn't read at all, so a blank or half-loaded page passes. If `VP=` (words on the page) is `0w` or far below what you can see, don't trust the result.
- **The goal is a page that is easier to use.** Don't split text, hide content or move target marks just to turn a check green.
- The code is the authority. [SPEC.md](../../SPEC.md) describes it; [README.md](../../README.md) is the plain version.

## Where to go

| You need to | Read |
|---|---|
| Install it, run it, choose options, use it in a loop, read JSON | [references/running.md](references/running.md) |
| Understand a failing rule and fix the page | [references/fixing-results.md](references/fixing-results.md) |
| Change limits, test them against real users, keep or drop a check | [references/calibrating.md](references/calibrating.md) |
| Add or change a check in the code | [references/changing-checks.md](references/changing-checks.md) |
| Deal with errors, hangs, false passes, logins, sandbox, or dump the layout tree | [references/capture-troubleshooting.md](references/capture-troubleshooting.md) |

Load only the file your task needs.

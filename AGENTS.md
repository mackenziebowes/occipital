# Working on occipital

occipital is a prototype web page checker. Read [README.md](README.md) for what it does and what's unproven, and [SPEC.md](SPEC.md) for the method. To use or extend it, start at [skills/occipital/SKILL.md](skills/occipital/SKILL.md).

## Rules

- **`src/core` stays pure.** No files, network, processes or environment variables. Those belong in `src/capture` and `src/main.rs`.
- **A failed run never exits `0`.** `0` is a pass, `1` is over a limit, `2` is couldn't run. If a page didn't load, return an error rather than grading what the browser showed instead.
- **Say what's unproven.** The limits are choices, not findings. If you change one, write down the evidence, or say there isn't any.
- **Keep the docs matching the code.** A changed check or limit also changes `README.md`, `SPEC.md` and the skill.
- Keep source files under 5,000 characters.

## Before you commit

```sh
cargo test -- --include-ignored   # the ignored tests need Chromium
cargo clippy --all-targets -- -D warnings
cargo run --release -- check examples/job-lists/plain    # should exit 1
cargo run --release -- check examples/job-lists/marked   # should exit 1
cargo run --release -- check examples/job-lists/short    # should exit 0
```

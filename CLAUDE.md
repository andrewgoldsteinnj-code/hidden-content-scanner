# Hidden content scanner: rules for Claude Code

Read DECISIONS.md before starting work. Log finished work in PROGRESS.md.

## Rules
- Build fresh. No code, rules, data or client details from any company or college. Names in samples are fictional.
- No secrets ever. Never commit keys, tokens or .env files.
- The scanner reads bytes only. It must never run, import, render or open a network connection for anything it scans. A test checks the source for process and network use.
- Rust standard library only. No crates. Ask Andrew before adding any crate, tool or anything that costs money.
- Never commit a file with invisible or bidirectional characters. Samples are built in `src/demo.rs` with escapes. A test checks every committed text file.
- `site/scanner.wasm` is a build output and is not committed. `scripts/build_wasm.sh` makes it.
- The page makes no requests except for `scanner.wasm`. Findings go on the page with textContent only. Tests check both.
- Every rule needs a test that triggers it, a safe case that does not, and a row in the README table.
- Plain writing: no em dashes, no filler. A test checks the em dash rule.
- The README says it was built with Claude Code and reviewed by Andrew Goldstein, and lists known limits.
- Andrew reviews and merges every change. Small and done beats big. New ideas go in NEXT.md.

## Workflow
- Work on a feature branch and open a draft PR. Never push to main.
- Tests must pass before finishing: `cargo test --locked -q && node --test`.
- Before every push or PR, run `scripts/check.sh --skip deps` and paste its summary block into the PR description. GitHub Actions may be unavailable, so don't rely on it. (No dependencies means nothing for the deps stage to scan, DECISIONS D4.)

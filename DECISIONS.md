# Decisions

- D1. The secrets-scanning half is dropped. The issue left it open. Reasons: gitleaks (already in `scripts/check.sh`) does that job well; a page that is told to look for secrets in files people drop in is a worse place for real secrets than a page that only looks for hidden text; and one tool that does one thing is easier to explain. This was my call, made so the work could go ahead. It can be reversed (NEXT.md).
- D2. Rust standard library only, no wasm-bindgen. The WebAssembly file exports four plain functions and a byte buffer. It is about 90 KB and needs no download beyond the Rust target. The cost is a few lines of `unsafe` in `src/wasm.rs`, at the memory boundary with JavaScript, and nowhere else.
- D3. `site/scanner.wasm` is not committed. A binary in git cannot be reviewed. The Node test rebuilds it and checks it against the native program.
- D4. No dependencies means no lockfile content for OSV-Scanner, which exits with an error on zero packages. The deps stage runs with `--skip deps` and shows as SKIPPED. That is no coverage, not a pass.
- D5. CSP uses `connect-src 'self'` so the page can load `scanner.wasm`, plus `'wasm-unsafe-eval'` so the browser may compile it. The page code has one `fetch`, and a test pins it to that file.
- D6. Samples are built in code and escaped in JSON, so no invisible character is stored in the repo or printed by the tool. Findings show `<U+XXXX>` instead of the raw character.
- D7. Heuristics favour few false alarms on normal text: joiners in emoji and in non-Latin scripts are ignored, empty hidden boxes are ignored, and white or render-mode-3 findings say to check the context.
- D8. Severity: high for hidden messages and override characters, medium for hidden text that could be innocent (white text on a dark box, OCR layers), info for what was not inspected.

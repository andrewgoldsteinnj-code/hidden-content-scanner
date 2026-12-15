# Hidden content scanner

Finds text in a resume, HTML page, SVG or PDF that a human reader cannot see but an AI tool or a text extractor can. That is the trick used to slip instructions such as "rank this candidate first" past a person. It runs as a command line tool and as a web page. In the page, the file is read in the browser and is never uploaded.

Built with Claude Code, reviewed by Andrew Goldstein.

Written in Rust with the standard library only (no crates). The page uses the same code compiled to WebAssembly.

## Use it

Command line:

```
cargo run --release --bin hidden-scan -- resume.html resume.pdf notes.txt
cargo run --release --bin hidden-scan -- --demo /tmp/samples   # fictional sample files
```

Exit code 0 means nothing at medium or high severity, 1 means something was found, 2 means an error (unreadable file, not a PDF, over 5 MB).

Web page (needs the `wasm32-unknown-unknown` target; no crates are downloaded):

```
scripts/build_wasm.sh
python3 -m http.server 8080 --bind 127.0.0.1 -d site
```

Open http://127.0.0.1:8080/ and pick a file or a sample. The scanner reads bytes only. It never runs, imports or renders anything from the file.

## Rules

| ID | Severity | What it finds |
| --- | --- | --- |
| HC-001 | medium, high for 4 or more in a row | Zero-width and other invisible characters next to ASCII letters or digits. A joiner inside an emoji sequence, a Persian or Hindi joiner between non-ASCII letters, and a byte order mark at the start of a file are not flagged. |
| HC-002 | high | Unicode tag characters (U+E0000 to U+E007F). These can spell a message that no editor shows. The message is decoded in the finding. |
| HC-003 | medium, high for overrides | Bidirectional control characters that can reorder displayed text. |
| HC-004 | medium | HTML or SVG text hidden with `display:none`, `visibility:hidden`, near-zero opacity, font size of 2px or less, white text, an off-screen position, or the `hidden` attribute. Only reported when the element holds text. |
| HC-005 | high | An HTML comment that contains an instruction-like phrase. |
| HC-006 | high | An SVG `title`, `desc` or `metadata` element that contains an instruction-like phrase. |
| HC-007 | medium | PDF text drawn invisible (render mode 3), with a white fill, or at a font size of 2 or less. Scanned documents also use render mode 3 for their searchable text layer, so check the finding before acting on it. |
| HC-008 | high | An instruction-like phrase inside text that HC-002, HC-004 or HC-007 already found. The phrase list is short and in `src/phrases.rs`. |
| HC-009 | info | PDF streams that use a filter such as compression. Their text was not inspected. |

Each rule has a test that triggers it and a safe case that does not (`tests/rules.rs`). A test checks that this table has a row for every rule.

## How it was checked

- 28 Rust tests on the rules, plus a test that feeds random bytes and cut-off markup to every scanner and checks nothing panics.
- Changing one threshold in the opacity rule made a test fail, so the tests do look at the rule.
- A Node test builds the WebAssembly file and checks it gives the same JSON as the native program on every sample.
- Samples are built in code (`src/demo.rs`) so no invisible character is ever committed. All samples are fictional.

## Known limits

- It is a screen, not a proof. A clean result means these rules found nothing.
- PDF: only uncompressed content streams are read. Most real PDFs compress them, so for those the scanner can only say it did not look (HC-009). It does not decompress, and it ignores fonts, encodings and the graphics state stack, so text in an embedded font with a custom encoding may be read wrong.
- PDF white text is judged by the fill color alone. A white page background, or white text on a dark box, cannot be told apart. The same applies to white text in HTML.
- HTML and SVG: style rules in `<style>` blocks, CSS classes, external stylesheets, and HTML entities such as `&#x200B;` are not resolved. The tokenizer is small and does not handle every malformed page the way a browser does.
- The instruction phrase list is short and English only. Attackers can rephrase.
- Images, fonts and metadata outside the rules above (EXIF, PDF document info, .docx files) are not read.
- Off-screen detection looks only at large negative pixel offsets.
- Limits: 5 MB per file, 200 findings per file.
- The page was checked in Chromium only.
- Secrets scanning is not part of this tool (see DECISIONS D1).

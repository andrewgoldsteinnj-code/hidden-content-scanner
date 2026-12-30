import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, mkdtempSync, readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../site/loader.js";

const root = fileURLToPath(new URL("../", import.meta.url));
const read = (p) => readFileSync(join(root, p), "utf8");

execFileSync(join(root, "scripts/build_wasm.sh"), { stdio: "pipe" });
execFileSync("cargo", ["build", "--locked", "--bin", "hidden-scan"], { cwd: root, stdio: "pipe" });
const scanner = await load(readFileSync(join(root, "site/scanner.wasm")));

test("wasm and native give the same answer on every sample", () => {
  const dir = mkdtempSync(join(tmpdir(), "hs-"));
  execFileSync(join(root, "target/debug/hidden-scan"), ["--demo", dir], { stdio: "pipe" });
  const samples = scanner.samples();
  assert.ok(samples.length >= 9);
  for (const s of samples) {
    let out;
    try {
      out = execFileSync(join(root, "target/debug/hidden-scan"), ["--json", join(dir, s.name)], { encoding: "utf8" });
    } catch (e) {
      out = e.stdout; // exit code 1 means findings
    }
    assert.deepEqual(scanner.scan(s.text, s.kind), JSON.parse(out), s.name);
  }
});

test("wasm reports errors as JSON instead of crashing", () => {
  assert.ok(scanner.scan("hello", 3).error);
  assert.ok(scanner.scan("hello", 9).error);
  assert.equal(scanner.scan("", 0).findings.length, 0);
});

test("wasm output is ASCII even for emoji and invisible input", () => {
  const r = scanner.scan("a\u200bb \u{1F600}", 0);
  assert.equal(r.findings[0].rule, "HC-001");
  assert.match(JSON.stringify(r), /^[\x20-\x7e]*$/);
});

test("page code has no innerHTML, eval, storage or outside requests", () => {
  const banned = [/innerHTML/, /outerHTML/, /insertAdjacentHTML/, /document\.write/, /\beval\s*\(/, /new Function/, /XMLHttpRequest/, /WebSocket/, /sendBeacon/, /localStorage/, /sessionStorage/, /indexedDB/];
  for (const f of ["site/main.js", "site/loader.js"]) {
    const src = read(f).replace(/\/\/.*$/gm, "");
    for (const re of banned) assert.ok(!re.test(src), `${f} matches ${re}`);
  }
  const fetches = [...read("site/main.js").matchAll(/fetch\(([^)]*)\)/g)].map((m) => m[1]);
  assert.deepEqual(fetches, ['"scanner.wasm"']);
});

test("page CSP allows only itself and wasm, and the page has no inline script or external URL", () => {
  const html = read("site/index.html");
  assert.match(html, /default-src 'none'/);
  assert.match(html, /connect-src 'self'/);
  assert.match(html, /script-src 'self' 'wasm-unsafe-eval'/);
  assert.ok(!/unsafe-inline/.test(html));
  assert.ok(!/https?:\/\//.test(html));
  assert.ok(!/<script(?![^>]*\bsrc=)/.test(html));
  assert.ok(!/\sstyle=|\son[a-z]+=/.test(html));
});

test("README has a row for every rule, the credit line and known limits", () => {
  const r = read("README.md");
  const ids = [...read("src/model.rs").matchAll(/\("(HC-\d+)", /g)].map((m) => m[1]);
  assert.ok(ids.length >= 9);
  for (const id of ids) assert.ok(r.includes(`| ${id} |`), `README missing ${id}`);
  assert.match(r, /Built with Claude Code\./);
  assert.doesNotMatch(r, /reviewed by Andrew/);
  assert.doesNotMatch(read("site/index.html"), /reviewed by Andrew/);
  assert.match(r, /## Known limits/);
});

test("no em dashes and no invisible characters in committed text", () => {
  const files = ["README.md", "CLAUDE.md", "DECISIONS.md", "NEXT.md", "PROGRESS.md", "SECURITY.md", "site/index.html", "site/main.js", "site/loader.js", "site/style.css", "Cargo.toml"];
  for (const d of ["src", "tests", "scripts"]) for (const n of readdirSync(join(root, d))) files.push(`${d}/${n}`);
  for (const f of files) {
    const t = read(f);
    assert.ok(!t.includes("\u2014"), `${f} has an em dash`);
    assert.ok(!/[\u200b-\u200f\u202a-\u202e\u2060-\u2069\ufeff]|[\u{E0000}-\u{E007F}]/u.test(t), `${f} has an invisible character`);
  }
});

test("the scanner has no dependencies and never runs what it reads", () => {
  const toml = read("Cargo.toml");
  assert.match(toml, /\[dependencies\]\s*(\[|$)/);
  for (const n of readdirSync(join(root, "src"))) {
    const src = read("src/" + n);
    assert.ok(!/std::process::Command|libc::|dlopen|TcpStream|std::net/.test(src), `${n} runs or connects`);
  }
});

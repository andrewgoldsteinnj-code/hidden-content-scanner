//! Command line: hidden-scan FILE...   |   hidden-scan --demo DIR
//! Reads files only. Exit 0 clean, 1 found medium or high, 2 error.

use hidden_content_scanner::{Kind, demo, model::visible, scan};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        println!("usage: hidden-scan FILE...\n       hidden-scan --demo DIR   write fictional sample files into DIR\n       hidden-scan --json FILE  print JSON for one file");
        return ExitCode::from(if args.is_empty() { 2 } else { 0 });
    }
    if args[0] == "--demo" {
        let Some(dir) = args.get(1) else {
            eprintln!("--demo needs a directory");
            return ExitCode::from(2);
        };
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("cannot create {dir}: {e}");
            return ExitCode::from(2);
        }
        for s in demo::samples() {
            let path = std::path::Path::new(dir).join(s.name);
            if let Err(e) = std::fs::write(&path, s.text.as_bytes()) {
                eprintln!("cannot write {}: {e}", path.display());
                return ExitCode::from(2);
            }
            println!("wrote {}", path.display());
        }
        return ExitCode::SUCCESS;
    }
    let json = args[0] == "--json";
    let files = if json { &args[1..] } else { &args[..] };
    let mut flagged = false;
    let mut failed = false;
    for f in files {
        let bytes = match std::fs::read(f) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("{f}: cannot read: {e}");
                failed = true;
                continue;
            }
        };
        let kind = Kind::detect(f, &bytes[..bytes.len().min(8)]);
        match scan(&bytes, kind) {
            Err(e) => {
                eprintln!("{f}: {e}");
                failed = true;
            }
            Ok(r) => {
                flagged |= r.flagged();
                if json {
                    println!("{}", r.to_json());
                    continue;
                }
                println!("{} ({}, {} bytes): {} finding(s)", visible(f, 120), kind.name(), r.bytes, r.findings.len());
                for x in &r.findings {
                    println!("  [{}] {} line {} col {}: {}", x.severity.name().to_uppercase(), x.rule, x.line, x.col, x.message);
                    if !x.snippet.is_empty() {
                        println!("      {}", x.snippet);
                    }
                }
                if r.truncated {
                    println!("  (more findings were cut off at the limit)");
                }
            }
        }
    }
    if failed {
        ExitCode::from(2)
    } else if flagged {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

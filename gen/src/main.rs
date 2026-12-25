//! `s2l-model <program crate dir> [--parser 1.2|0.14] [-o model.json]`
//!
//! Reads an Anchor program with the parser of its Anchor version (`anchor-syn`) and writes a
//! version-independent JSON model: instructions, accounts structs with their constraints in the
//! order the version's codegen checks them, Borsh types, errors, constants.

mod known;
mod model;
mod v014;
mod v12;

use std::path::{Path, PathBuf};

/// The `anchor-lang` version the crate depends on (Cargo.toml).
fn anchor_version(dir: &Path) -> String {
    let toml = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    for line in toml.lines() {
        let l = line.trim();
        if l.starts_with("anchor-lang") {
            if let Some(v) = l.split('"').nth(1) {
                return v.trim_start_matches(['=', '^', '~']).to_string();
            }
        }
    }
    String::new()
}

/// The `anchor-lang` version in the `Cargo.lock` of the crate's workspace: the lock in the crate's
/// directory or the nearest one above it, up to the workspace root (the first `Cargo.toml` with a
/// `[workspace]` table). With several `anchor-lang` packages in the lock, the one with the
/// manifest's major and minor version.
fn anchor_lock(dir: &Path, manifest: &str) -> Option<String> {
    let mut d = std::fs::canonicalize(dir).ok()?;
    loop {
        if let Ok(lock) = std::fs::read_to_string(d.join("Cargo.lock")) {
            let found: Vec<String> = lock
                .split("[[package]]")
                .filter(|p| p.lines().any(|l| l.trim() == "name = \"anchor-lang\""))
                .filter_map(|p| p.lines().find_map(|l| l.trim().strip_prefix("version = \"").map(|v| v.trim_end_matches('"').to_string())))
                .collect();
            let mm = |v: &str| v.split('.').take(2).collect::<Vec<_>>().join(".");
            return found.iter().find(|v| mm(v) == mm(manifest)).or(found.first()).cloned();
        }
        let toml = std::fs::read_to_string(d.join("Cargo.toml")).unwrap_or_default();
        if toml.lines().any(|l| l.trim() == "[workspace]") || !d.pop() {
            return None;
        }
    }
}

/// Versions before 0.27 read with the vendored 0.14.0 parser. From 0.27 on, anchor-syn 1.2.2 reads
/// the constraints as that version does: 0.27–0.29's parser differs from 0.30.1's only by the
/// Token-2022 extension constraints (and 0.27 by `*::token_program`), and builds the same implied
/// constraints and the same `linearize` order.
fn before_027(anchor: &str) -> bool {
    let mut it = anchor.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
    matches!((it.next(), it.next()), (Some(0), Some(m)) if m < 27)
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(args.get(1).ok_or_else(|| anyhow::anyhow!("usage: s2l-model <crate dir> [--parser 1.2|0.14] [-o out.json]"))?);
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let anchor = anchor_version(&dir);
    let parser = opt("--parser").unwrap_or_else(|| if before_027(&anchor) { "0.14".into() } else { "1.2".into() });
    let lib = dir.join("src/lib.rs");
    let m = match parser.as_str() {
        "0.14" => v014::model(&lib, &anchor)?,
        _ => v12::model(&lib, &anchor)?,
    };
    let mut m = m;
    known::unique_names(&m)?;
    m.anchor_lock = anchor_lock(&dir, &anchor);
    m.logs = msg_formats(&dir.join("src"));
    let json = serde_json::to_string_pretty(&m)?;
    match opt("-o") {
        Some(o) => std::fs::write(o, json)?,
        None => println!("{json}"),
    }
    Ok(())
}

/// The format strings of `msg!("…", …)` in the crate's sources, in file then source order. A
/// call on a line commented out with `//` before it is skipped; raw strings are not read.
fn msg_formats(src: &std::path::Path) -> Vec<String> {
    let mut files = vec![];
    let mut stack = vec![src.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    let mut out = vec![];
    for f in files {
        let Ok(s) = std::fs::read_to_string(&f) else { continue };
        let b = s.as_bytes();
        let mut i = 0;
        while let Some(p) = s[i..].find("msg!") {
            let at = i + p;
            i = at + 4;
            let line_start = s[..at].rfind('\n').map(|x| x + 1).unwrap_or(0);
            if s[line_start..at].contains("//") {
                continue;
            }
            let mut j = i;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if j >= b.len() || b[j] != b'(' {
                continue;
            }
            j += 1;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if j >= b.len() || b[j] != b'"' {
                continue;
            }
            j += 1;
            let mut lit = String::new();
            let mut chars = s[j..].chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => lit.push('\n'),
                        Some('t') => lit.push('\t'),
                        Some('r') => lit.push('\r'),
                        Some('0') => lit.push('\0'),
                        Some('\n') => {
                            // line continuation: skip the newline and the next line's indentation
                            let rest: String = chars.clone().collect();
                            let skip = rest.len() - rest.trim_start().len();
                            for _ in 0..rest[..skip].chars().count() {
                                chars.next();
                            }
                        }
                        Some(x) => lit.push(x),
                        None => break,
                    },
                    c => lit.push(c),
                }
            }
            out.push(lit);
        }
    }
    out
}

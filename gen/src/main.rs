//! `s2l-model <program crate dir> [--features a,b] [--no-default-features] [--parser 1.2|0.14] [-o model.json]`
//!
//! Reads an Anchor program with the parser of its Anchor version (`anchor-syn`) and writes a
//! version-independent JSON model: instructions, accounts structs with their constraints in the
//! order the version's codegen checks them, Borsh types, errors, constants. `--features` and
//! `--no-default-features` are those of the build (`cargo build-sbf`) the model is to describe.

mod anchor_feature;
mod cfg;
mod known;
mod link;
mod model;
mod origins;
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

/// The `anchor-lang` version in the lock. With several `anchor-lang` packages, the one with the
/// manifest's major and minor version.
fn anchor_lock(lock: &str, manifest: &str) -> Option<String> {
    let found: Vec<String> = lock
        .split("[[package]]")
        .filter(|p| p.lines().any(|l| l.trim() == "name = \"anchor-lang\""))
        .filter_map(|p| p.lines().find_map(|l| l.trim().strip_prefix("version = \"").map(|v| v.trim_end_matches('"').to_string())))
        .collect();
    let mm = |v: &str| v.split('.').take(2).collect::<Vec<_>>().join(".");
    found.iter().find(|v| mm(v) == mm(manifest)).or(found.first()).cloned()
}

/// The packages of a lock: name, version and text of each.
fn packages(lock: &str) -> Vec<(String, String, &str)> {
    let field = |p: &str, k: &str| p.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(" = \"")?.strip_suffix('"')).unwrap_or("").to_string();
    lock.split("[[package]]").map(|p| (field(p, "name"), field(p, "version"), p)).collect()
}

/// The `anchor-syn` this `anchor-lang` uses, through its derive macros: it writes the program's code,
/// and `anchor-lang` 1.0.0 takes any 1.x.
fn anchor_syn(lock: &str, lang: &str) -> Option<String> {
    let packages = packages(lock);
    let mut version = lang.to_string();
    for (of, to) in [("anchor-lang", "anchor-derive-accounts"), ("anchor-derive-accounts", "anchor-syn")] {
        let p = packages.iter().find(|p| p.0 == of && p.1 == version)?.2;
        // `"anchor-syn"`, or `"anchor-syn 1.0.0"` when the lock has several
        let dep = p.lines().map(|l| l.trim().trim_matches(['"', ','])).find(|l| l.split(' ').next() == Some(to))?;
        version = dep.split(' ').nth(1).map(String::from).or_else(|| packages.iter().find(|p| p.0 == to).map(|p| p.1.clone()))?;
    }
    Some(version)
}

/// The crate of Token-2022 that `anchor-spl` uses, and its version: the extensions it knows size the
/// token accounts an `init` creates. Several names when the lock gives `anchor-spl` several.
fn token_2022(lock: &str, lang: &str) -> Option<String> {
    let packages = packages(lock);
    let spl: Vec<_> = packages.iter().filter(|p| p.0 == "anchor-spl").collect();
    let mm = |v: &str| v.split('.').take(2).collect::<Vec<_>>().join(".");
    let p = spl.iter().find(|p| p.1 == lang).or(spl.iter().find(|p| mm(&p.1) == mm(lang)))?.2;
    let of = |dep: &str| {
        let (name, version) = dep.split_once(' ').unwrap_or((dep, ""));
        let version = if version.is_empty() { packages.iter().find(|p| p.0 == name).map(|p| &p.1[..]).unwrap_or("") } else { version };
        matches!(name, "spl-token-2022" | "spl-token-2022-interface").then(|| format!("{name} {version}"))
    };
    let found: Vec<_> = p.lines().filter_map(|l| of(l.trim().trim_matches(['"', ',']))).collect();
    (!found.is_empty()).then(|| found.join(", "))
}

/// The `Cargo.lock` of the crate's workspace: the one in the crate's directory or the nearest one
/// above it, up to the workspace root (the first `Cargo.toml` with a `[workspace]` table).
fn lock_file(dir: &Path) -> Option<String> {
    let mut d = std::fs::canonicalize(dir).ok()?;
    loop {
        if let Ok(lock) = std::fs::read_to_string(d.join("Cargo.lock")) {
            return Some(lock);
        }
        let toml = std::fs::read_to_string(d.join("Cargo.toml")).unwrap_or_default();
        if toml.lines().any(|l| l.trim() == "[workspace]") || !d.pop() {
            return None;
        }
    }
}

fn read(p: PathBuf) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// The directory of the crate's workspace: the nearest one whose manifest has a `[workspace]`.
fn workspace_root(dir: &Path) -> &Path {
    let is_root = |d: &&Path| read(d.join("Cargo.toml")).lines().any(|l| l.trim().starts_with("[workspace"));
    dir.ancestors().find(is_root).unwrap_or(dir)
}

fn package_name(manifest: &str) -> &str {
    let name = manifest.lines().find_map(|l| l.trim().strip_prefix("name")?.trim_start().strip_prefix('='));
    name.unwrap_or("").trim().trim_matches(['"', '\''])
}

/// `overflow-checks` of the crate's release build (`cargo build-sbf`): the workspace root's
/// `[profile.release.package.<crate>]`, else its `[profile.release]`, else Cargo's default, off.
/// `None` when something else may set it: a Cargo configuration file, another TOML syntax.
fn overflow_checks(dir: &Path) -> Option<bool> {
    let dir = std::fs::canonicalize(dir).ok()?;
    let own = read(dir.join("Cargo.toml"));
    let root = workspace_root(&dir);
    let toml = read(root.join("Cargo.toml"));
    let in_config = |d: &Path| ["config.toml", "config"].iter().any(|f| read(d.join(".cargo").join(f)).contains("overflow-checks"));
    let excluded = toml.split_once("exclude").and_then(|(_, x)| x.split_once(']')).is_some_and(|(list, _)| {
        list.split(['"', '\'']).skip(1).step_by(2).any(|x| dir.starts_with(root.join(x)))
    });
    if excluded || dir.ancestors().any(in_config) {
        return None;
    }
    let name = package_name(&own);
    let (mut section, mut release, mut package) = (String::new(), false, None);
    for l in toml.lines().map(|l| l.split('#').next().unwrap_or("").trim()) {
        if l.starts_with('[') {
            section = l.trim_matches(['[', ']', ' ']).replace(['"', '\''], "");
        } else if l.contains("overflow-checks") {
            let v = match l.replace(' ', "").as_str() {
                "overflow-checks=true" => true,
                "overflow-checks=false" => false,
                _ => return None,
            };
            match section.strip_prefix("profile.")? {
                "release" => release = v,
                p if p == format!("release.package.{name}") => package = Some(v),
                p if p.starts_with("release.package.") && p.contains(['@', ':', '/']) => return None,
                _ => {} // another profile, another package
            }
        }
    }
    Some(package.unwrap_or(release))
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
    let dir = PathBuf::from(args.get(1).ok_or_else(|| anyhow::anyhow!("usage: s2l-model <crate dir> [--features a,b] [--no-default-features] [--parser 1.2|0.14] [-o out.json]"))?);
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let anchor = anchor_version(&dir);
    let parser = opt("--parser").unwrap_or_else(|| if before_027(&anchor) { "0.14".into() } else { "1.2".into() });
    let extra: Vec<_> = opt("--features").iter().flat_map(|x| x.split([',', ' '])).filter(|x| !x.is_empty()).map(String::from).collect();
    let manifest = read(dir.join("Cargo.toml"));
    let (features, passed) = cfg::features(&manifest, &extra, args.iter().any(|a| a == "--no-default-features"))?;
    let asked = features.union(&passed).cloned().collect();
    let sources = cfg::Sources::of(&dir.join("src"), &features, &Default::default())?;
    let lib = sources.0.join("lib.rs");
    let m = match parser.as_str() {
        "0.14" => v014::model(&lib, &anchor)?,
        _ => {
            let (source, links) = link::link(&dir, &lib, &asked, &|d| workspace_root(d).into())?;
            std::fs::write(&lib, source)?;
            let mut m = v12::model(&lib, &anchor, true)?;
            for t in &mut m.types {
                t.of = links.types.get(&t.name).map(|(krate, name, owner)| model::Elsewhere { krate: krate.clone(), name: name.clone(), owner: owner.clone() });
            }
            m.modules.remove(link::MODULE);
            m.programs = links.programs;
            m
        }
    };
    let mut m = m;
    known::unique_names(&m)?;
    known::own_codecs(&mut m, &lib)?;
    m.features = features;
    let lock = lock_file(&dir);
    m.anchor_lock = lock.as_deref().and_then(|l| anchor_lock(l, &anchor));
    m.anchor_syn = m.anchor_lock.as_ref().and_then(|v| anchor_syn(lock.as_deref()?, v).filter(|s| s != v));
    if m.accounts.values().flat_map(|a| &a.fields).flat_map(|f| &f.constraints).any(|c| matches!(c, model::Constraint::Init { init_kind, .. } if init_kind == "token")) {
        m.token_2022 = m.anchor_lock.as_ref().and_then(|v| token_2022(lock.as_deref()?, v));
    }
    let users = link::anchor_users(&dir, &asked, &|d| workspace_root(d).into())?;
    let is_on = |feature: &str| anchor_feature::is_on(feature, &users, lock.as_deref());
    if m.event_cpi.is_none() {
        m.event_cpi = is_on("event-cpi");
    }
    m.missing_optionals = if m.accounts.values().any(|a| a.fields.iter().any(|f| f.optional)) { is_on("allow-missing-optionals") } else { Some(false) };
    m.overflow_checks = overflow_checks(&dir);
    m.logs = msg_formats(&dir.join("src"));
    if parser != "0.14" {
        // 0.14 logs an error's message alone
        let origins = origins::of(&dir, workspace_root(&std::fs::canonicalize(&dir)?), &m.features)?;
        (m.files, m.program_origin) = (origins.files, origins.program);
        for (name, at) in origins.accounts {
            if let Some(a) = m.accounts.get_mut(&name) {
                a.origin = Some(at);
            }
        }
        for (name, throws) in origins.fns {
            if let Some(f) = m.fns.get_mut(&name) {
                f.throws = throws;
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_anchor_syn_of_the_lock() {
        let p = |n: &str, v: &str, deps: &[&str]| format!("[[package]]\nname = \"{n}\"\nversion = \"{v}\"\ndependencies = [\n{}]\n\n", deps.iter().map(|d| format!(" \"{d}\",\n")).collect::<String>());
        let one = [p("anchor-derive-accounts", "1.2.2", &["anchor-syn", "quote"]), p("anchor-lang", "1.0.0", &["anchor-derive-accounts"]), p("anchor-syn", "1.2.2", &[])].concat();
        assert_eq!(anchor_syn(&one, "1.0.0").as_deref(), Some("1.2.2"));
        let two = [p("anchor-derive-accounts", "0.29.0", &["anchor-syn 0.29.0"]), p("anchor-derive-accounts", "0.30.1", &["anchor-syn 0.30.3"]), p("anchor-lang", "0.29.0", &["anchor-derive-accounts 0.29.0"]),
            p("anchor-lang", "0.30.1", &["anchor-derive-accounts 0.30.1"]), p("anchor-syn", "0.29.0", &[]), p("anchor-syn", "0.30.3", &[])].concat();
        assert_eq!((anchor_syn(&two, "0.29.0").as_deref(), anchor_syn(&two, "0.30.1").as_deref()), (Some("0.29.0"), Some("0.30.3")));
        assert_eq!(anchor_syn("", "1.0.0"), None);
    }

    #[test]
    fn the_token_2022_of_the_lock() {
        let p = |n: &str, v: &str, deps: &[&str]| format!("[[package]]\nname = \"{n}\"\nversion = \"{v}\"\ndependencies = [\n{}]\n\n", deps.iter().map(|d| format!(" \"{d}\",\n")).collect::<String>());
        let one = [p("anchor-spl", "0.31.1", &["spl-pod", "spl-token-2022"]), p("spl-token-2022", "6.0.0", &[])].concat();
        assert_eq!(token_2022(&one, "0.31.1").as_deref(), Some("spl-token-2022 6.0.0"));
        assert_eq!(token_2022(&one, "0.31.0").as_deref(), Some("spl-token-2022 6.0.0"));
        assert_eq!(token_2022(&one, "0.30.1"), None);
        let two = [p("anchor-spl", "0.29.0", &["spl-token-2022 0.9.0"]), p("anchor-spl", "1.2.2", &["spl-token-2022-interface 3.1.2"]), p("spl-token-2022", "0.9.0", &[]), p("spl-token-2022", "8.0.1", &[])].concat();
        assert_eq!((token_2022(&two, "0.29.0").as_deref(), token_2022(&two, "1.2.2").as_deref()), (Some("spl-token-2022 0.9.0"), Some("spl-token-2022-interface 3.1.2")));
        assert_eq!(token_2022(&p("anchor-spl", "1.2.2", &["spl-token"]), "1.2.2"), None);
    }

    #[test]
    fn overflow_checks_of_the_release_build() {
        let root = std::env::temp_dir().join(format!("s2l-checks-{}", std::process::id()));
        let krate = root.join("programs/p");
        std::fs::create_dir_all(&krate).unwrap();
        let of = |workspace: &str| {
            std::fs::write(krate.join("Cargo.toml"), "[package]\nname = \"my-program\"\n\n[dependencies]\nname = \"1\"\n").unwrap();
            std::fs::write(root.join("Cargo.toml"), workspace).unwrap();
            overflow_checks(&krate)
        };
        let ws = "[workspace]\nmembers = [\"programs/*\"]\n";
        for (toml, expected) in [
            ("", Some(false)),
            ("[profile.release]\noverflow-checks = true  # as Anchor asks\n", Some(true)),
            ("[profile.release]\nlto = \"fat\"\n[profile.dev]\noverflow-checks = true\n", Some(false)),
            ("[profile.release]\noverflow-checks=true\n[profile.release.package.\"*\"]\noverflow-checks = false\n", Some(true)),
            ("[profile.release]\noverflow-checks=true\n[profile.release.package.my-program]\noverflow-checks = false\n", Some(false)),
            ("[profile]\nrelease = { overflow-checks = true }\n", None),
            ("[profile.release]\noverflow-checks = true\n[profile.release.package.\"my-program@0.1.0\"]\noverflow-checks = false\n", None),
        ] {
            assert_eq!(of(&format!("{ws}{toml}")), expected, "{toml}");
        }
        assert_eq!(of("[workspace]\nexclude = [\"programs/p\"]\n[profile.release]\noverflow-checks = true\n"), None);
        std::fs::create_dir_all(root.join(".cargo")).unwrap();
        std::fs::write(root.join(".cargo/config.toml"), "[profile.release]\noverflow-checks = false\n").unwrap();
        assert_eq!(of(ws), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}

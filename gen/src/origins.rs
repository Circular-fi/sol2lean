//! Where the program's code is, as `file!()` and `line!()` tell it in the errors Anchor logs: a path
//! from the workspace's directory (the one Cargo runs `rustc` in), a line.

use {
    crate::{cfg, model::Origin},
    proc_macro2::{Span, TokenStream, TokenTree},
    quote::ToTokens,
    std::{
        collections::{BTreeMap, BTreeSet},
        path::Path,
    },
    syn2::{self as syn, punctuated::Punctuated, spanned::Spanned, Item, Token},
};

#[derive(Default)]
pub struct Origins {
    /// the source files where an error may be made
    pub files: BTreeSet<String>,
    /// `#[program]`
    pub program: Option<Origin>,
    /// the derive of each `#[derive(Accounts)]` struct
    pub accounts: BTreeMap<String, Origin>,
    /// the `require!`, `err!` and `error!` of each function (`Type::name` for a method), in source order;
    /// none for a name that several functions have
    pub fns: BTreeMap<String, Vec<Origin>>,
}

/// Of the crate in `dir`, built with the features `on`; `root`: its workspace's directory.
pub fn of(dir: &Path, root: &Path, on: &BTreeSet<String>) -> anyhow::Result<Origins> {
    let (dir, root) = (std::fs::canonicalize(dir)?, std::fs::canonicalize(root)?);
    let (mut out, mut todo) = (Origins::default(), vec![dir.join("src")]);
    while let Some(p) = todo.pop() {
        if p.is_dir() {
            todo.extend(std::fs::read_dir(&p)?.flatten().map(|e| e.path()));
        } else if p.extension().is_some_and(|x| x == "rs") {
            let source = std::fs::read_to_string(&p)?;
            let name = p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().into_owned();
            // a file the parsers cannot read is theirs to report, if the crate uses it
            if let Ok(file) = cfg::parsed(&source, on, &Default::default()) {
                items(&file.items, &name, &mut out);
            }
            if ["require!", "require_", "err!", "error!"].iter().any(|m| source.contains(m)) {
                out.files.insert(name);
            }
        }
    }
    let used = out.program.iter().chain(out.accounts.values()).map(|o| o.file.clone()).collect::<Vec<_>>();
    out.files.extend(used);
    Ok(out)
}

/// The macros that make an error, in the order of the code.
fn throws(code: TokenStream, at: &impl Fn(Span) -> Origin, out: &mut Vec<Origin>) {
    let tokens = code.into_iter().collect::<Vec<_>>();
    for (i, t) in tokens.iter().enumerate() {
        match t {
            TokenTree::Ident(x) if matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!') && matches!(tokens.get(i + 2), Some(TokenTree::Group(_))) => {
                let x = x.to_string();
                if x.starts_with("require") || x == "err" || x == "error" {
                    out.push(at(t.span()));
                }
            }
            TokenTree::Group(g) => throws(g.stream(), at, out),
            _ => {}
        }
    }
}

fn items(list: &[Item], file: &str, out: &mut Origins) {
    let at = |span: Span| Origin { file: file.into(), line: span.start().line };
    let function = |name: String, body: &syn::Block, out: &mut Origins| {
        let mut found = vec![];
        throws(body.to_token_stream(), &at, &mut found);
        out.fns.entry(name).and_modify(Vec::clear).or_insert(found);
    };
    for item in list {
        match item {
            Item::Struct(s) => {
                for a in s.attrs.iter().filter(|a| a.path().is_ident("derive")) {
                    let derives = a.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated).unwrap_or_default();
                    if let Some(p) = derives.iter().find(|p| p.segments.last().is_some_and(|x| x.ident == "Accounts")) {
                        out.accounts.insert(s.ident.to_string(), at(p.span()));
                    }
                }
            }
            Item::Fn(f) => function(f.sig.ident.to_string(), &f.block, out),
            Item::Impl(i) => {
                if let syn::Type::Path(ty) = &*i.self_ty {
                    for f in i.items.iter().filter_map(|x| if let syn::ImplItem::Fn(f) = x { Some(f) } else { None }) {
                        function(format!("{}::{}", ty.path.segments.last().unwrap().ident, f.sig.ident), &f.block, out);
                    }
                }
            }
            Item::Mod(m) => {
                if let Some(a) = m.attrs.iter().find(|a| a.path().segments.last().is_some_and(|x| x.ident == "program")) {
                    out.program = Some(at(a.span()));
                }
                if let Some((_, list)) = &m.content {
                    items(list, file, out);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_and_lines() {
        let root = std::env::temp_dir().join(format!("s2l-origins-{}", std::process::id()));
        let krate = root.join("programs/p");
        std::fs::create_dir_all(krate.join("src/ix")).unwrap();
        std::fs::write(krate.join("src/lib.rs"), "use anchor_lang::prelude::*;\nmod ix;\n\n/// docs\n#[program]\npub mod p {}\n\n#[cfg(feature = \"b\")]\n#[derive(Accounts)]\npub struct A {}\n#[cfg(not(feature = \"b\"))]\n#[derive(\n    Clone,\n    Accounts,\n)]\npub struct A {}\n").unwrap();
        std::fs::write(krate.join("src/ix/b.rs"), "mod inner {\n    #[derive(anchor_lang::Accounts)]\n    pub struct B {}\n}\nfn twice() { error!(X) }\n").unwrap();
        std::fs::write(krate.join("src/ix/mod.rs"), "fn f() -> Result<()> { require!(true, E::X); Ok(()) }\nimpl a::S<'_> {\n    fn g(&self) -> Result<u8> {\n        require_eq!(1, 1, E::X);\n        if self.off() {\n            return err!(E::X);\n        }\n        x.ok_or(error!(E::Y))\n    }\n}\nfn twice() { error!(X) }\n").unwrap();
        std::fs::write(krate.join("src/state.rs"), "pub struct S;\n").unwrap();
        let o = of(&krate, &root, &BTreeSet::new()).unwrap();
        let at = |file: &str, line| Origin { file: file.into(), line };
        assert_eq!(o.program, Some(at("programs/p/src/lib.rs", 5)));
        assert_eq!(o.accounts, [("A".to_string(), at("programs/p/src/lib.rs", 14)), ("B".to_string(), at("programs/p/src/ix/b.rs", 2))].into());
        assert_eq!(o.files.into_iter().collect::<Vec<_>>(), ["programs/p/src/ix/b.rs", "programs/p/src/ix/mod.rs", "programs/p/src/lib.rs"]);
        let ix = |line| at("programs/p/src/ix/mod.rs", line);
        assert_eq!(o.fns, [("S::g".to_string(), vec![ix(4), ix(6), ix(8)]), ("f".to_string(), vec![ix(1)]), ("twice".to_string(), vec![])].into());
        std::fs::remove_dir_all(&root).unwrap();
    }
}

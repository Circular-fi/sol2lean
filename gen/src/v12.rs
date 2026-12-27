//! Adapter for programs parsed with anchor-syn 1.2.2 (Anchor 1.x; 0.27–0.32 attribute syntax reads
//! the same). Constraint order follows `codegen::accounts::constraints::linearize` of 1.2.2.

use {
    crate::{known, model::*},
    anchor_syn_12 as a,
    quote::ToTokens,
    std::{collections::{BTreeMap, BTreeSet}, path::Path},
    syn2 as syn,
};

fn s<T: ToTokens>(t: &T) -> String {
    t.to_token_stream().to_string()
}
fn so<T: ToTokens>(t: &Option<T>) -> Option<String> {
    t.as_ref().map(s)
}
fn last(p: &syn::TypePath) -> String {
    p.path.segments.last().map(|x| x.ident.to_string()).unwrap_or_default()
}
fn has_attr(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().segments.last().is_some_and(|x| x.ident == name))
}
fn derives(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().filter(|a| a.path().is_ident("derive")).any(|a| s(&a.meta).contains(name))
}

/// An enum, as the model says it.
fn enum_of(en: &syn::ItemEnum) -> TypeDef {
    let numbers: Vec<_> = en.variants.iter().map(|v| v.discriminant.as_ref().map(|(_, e)| s(e))).collect();
    TypeDef {
        of: None,
        namespace: None,
        discriminator: None,
        repr: repr(&en.attrs),
        zero_copy: false,
        name: en.ident.to_string(),
        init_space: derives(&en.attrs, "InitSpace"),
        attr: None,
        fields: vec![],
        variants: Some(en.variants.iter().map(|v| (v.ident.to_string(), fields_of(&v.fields))).collect()),
        discriminants: numbers.iter().any(|x| x.is_some()).then_some(numbers),
        own_eq: !derives(&en.attrs, "PartialEq"),
        ordered: derives(&en.attrs, "PartialOrd"),
    }
}

/// Without `#[borsh(crate = "..")]`, which only says where the derived code finds Borsh.
fn without_crate(attrs: &[syn::Attribute]) -> Vec<syn::Attribute> {
    let only = |a: &syn::Attribute| a.path().is_ident("borsh") && matches!(a.parse_args::<syn::Meta>(), Ok(syn::Meta::NameValue(x)) if x.path.is_ident("crate"));
    attrs.iter().filter(|a| !only(a)).cloned().collect()
}

/// Anchor's `AnchorSerialize` is Borsh's `BorshSerialize`.
fn borsh(attrs: &[syn::Attribute]) -> bool {
    ["AnchorSerialize", "AnchorDeserialize", "BorshSerialize", "BorshDeserialize"].iter().any(|x| derives(attrs, x))
}

/// The item's `cfg` attribute, if any.
fn cfg_of(attrs: &[syn::Attribute]) -> Option<String> {
    attrs.iter().find(|a| a.path().is_ident("cfg")).map(|a| s(&a.meta))
}
/// Refuse the attributes of `what` that are neither inert nor in `known`.
fn known_attrs(what: &str, attrs: &[syn::Attribute], known: &[&str]) -> anyhow::Result<()> {
    for a in attrs {
        let name = a.path().segments.last().map(|x| x.ident.to_string()).unwrap_or_default();
        if name == "cfg_attr" && inert_cfg_attr(a) {
            continue;
        }
        known::attr(what, &name, &s(&a.meta), known)?;
    }
    Ok(())
}
/// `#[cfg_attr(.., derive(Debug))]` and the like: nothing Anchor reads.
fn inert_cfg_attr(a: &syn::Attribute) -> bool {
    a.parse_args_with(syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated).is_ok_and(|ms| {
        ms.iter().skip(1).all(|m| {
            let text = s(m);
            (m.path().is_ident("derive") && !["AnchorSerialize", "AnchorDeserialize", "BorshSerialize", "BorshDeserialize", "InitSpace", "Accounts"].iter().any(|d| text.contains(d)))
                || ["doc", "allow", "serde"].iter().any(|n| m.path().is_ident(n))
        })
    })
}
/// The attributes of a type's fields.
fn known_fields(what: &str, fields: &syn::Fields, known: &[&str]) -> anyhow::Result<()> {
    fields.iter().enumerate().try_for_each(|(i, f)| {
        let name = f.ident.as_ref().map(|x| x.to_string()).unwrap_or(i.to_string());
        known_attrs(&format!("field `{what}.{name}`"), &f.attrs, known)
    })
}
/// The name of an account type; its generic arguments would not be in the model.
fn named(p: &syn::TypePath) -> anyhow::Result<String> {
    if let Some(syn::PathArguments::AngleBracketed(g)) = p.path.segments.last().map(|x| &x.arguments) {
        if !g.args.iter().all(|x| matches!(x, syn::GenericArgument::Lifetime(_))) {
            anyhow::bail!("account type `{}`: generic arguments are not supported", s(p));
        }
    }
    Ok(last(p))
}

fn seeds(g: &a::ConstraintSeedsGroup) -> Seeds {
    let (list, expr) = match &g.seeds {
        a::SeedsExpr::List(l) => (Some(l.iter().map(s).collect()), None),
        a::SeedsExpr::Expr(e) => (None, Some(s(e))),
    };
    Seeds { list, expr, bump: so(&g.bump), has_bump: true, program: so(&g.program_seed) }
}

/// Every field of the parsed groups is named, without `..`: a constraint that a newer anchor-syn
/// adds stops the build of this crate instead of being dropped.
fn constraints(c: &a::ConstraintGroup) -> anyhow::Result<Vec<Constraint>> {
    let a::ConstraintGroup {
        init: _, zeroed: _, mutable: _, dup: _, signer: _, owner: _, rent_exempt: _, seeds: _, executable: _, has_one: _, raw: _, close: _,
        address: _, associated_token: _, token_account: _, mint: _, realloc: _,
    } = c;
    let mut out = vec![];
    if c.zeroed.is_some() {
        out.push(Constraint::Zeroed);
    }
    if let Some(i) = &c.init {
        let mut args = BTreeMap::new();
        let init_kind = match &i.kind {
            a::InitKind::Program { owner } | a::InitKind::Interface { owner } => {
                if let Some(o) = owner {
                    args.insert("owner".into(), s(o));
                }
                if matches!(i.kind, a::InitKind::Program { .. }) { "program" } else { "interface" }
            }
            a::InitKind::Token { owner, mint, token_program } => {
                args.insert("authority".into(), s(owner));
                args.insert("mint".into(), s(mint));
                if let Some(t) = token_program {
                    args.insert("token_program".into(), s(t));
                }
                "token"
            }
            a::InitKind::AssociatedToken { owner, mint, token_program } => {
                args.insert("authority".into(), s(owner));
                args.insert("mint".into(), s(mint));
                if let Some(t) = token_program {
                    args.insert("token_program".into(), s(t));
                }
                "associated_token"
            }
            a::InitKind::Mint {
                owner, freeze_authority, decimals, token_program,
                group_pointer_authority, group_pointer_group_address, group_member_pointer_authority, group_member_pointer_member_address,
                metadata_pointer_authority, metadata_pointer_metadata_address, close_authority, permanent_delegate,
                transfer_hook_authority, transfer_hook_program_id, pausable_authority,
            } => {
                no_extension(&[
                    group_pointer_authority, group_pointer_group_address, group_member_pointer_authority, group_member_pointer_member_address,
                    metadata_pointer_authority, metadata_pointer_metadata_address, close_authority, permanent_delegate,
                    transfer_hook_authority, transfer_hook_program_id, pausable_authority,
                ])?;
                args.insert("authority".into(), s(owner));
                args.insert("decimals".into(), s(decimals));
                if let Some(f) = freeze_authority {
                    args.insert("freeze_authority".into(), s(f));
                }
                if let Some(t) = token_program {
                    args.insert("token_program".into(), s(t));
                }
                "mint"
            }
        };
        out.push(Constraint::Init {
            if_needed: i.if_needed,
            payer: Some(s(&i.payer)),
            space: so(&i.space),
            seeds: i.seeds.as_ref().map(seeds),
            init_kind: init_kind.into(),
            args,
        });
    }
    if let Some(r) = &c.realloc {
        out.push(Constraint::Realloc { space: s(&r.space), payer: s(&r.payer), zero: s(&r.zero) });
    }
    if let Some(sd) = &c.seeds {
        out.push(Constraint::Seeds(seeds(sd)));
    }
    if let Some(t) = &c.associated_token {
        out.push(Constraint::AssociatedToken { wallet: s(&t.wallet), mint: s(&t.mint), token_program: so(&t.token_program) });
    }
    if let Some(m) = &c.mutable {
        out.push(Constraint::Mut { error: so(&m.error) });
    }
    if c.dup.is_some() {
        out.push(Constraint::Dup);
    }
    if let Some(x) = &c.signer {
        out.push(Constraint::Signer { error: so(&x.error) });
    }
    for h in &c.has_one {
        out.push(Constraint::HasOne { target: s(&h.join_target), error: so(&h.error) });
    }
    for r in &c.raw {
        out.push(Constraint::Raw { expr: s(&r.raw), error: so(&r.error) });
    }
    if let Some(o) = &c.owner {
        out.push(Constraint::Owner { owner: s(&o.owner_address), error: so(&o.error) });
    }
    if let Some(r) = &c.rent_exempt {
        out.push(Constraint::RentExempt { enforce: matches!(r, a::ConstraintRentExempt::Enforce) });
    }
    if c.executable.is_some() {
        out.push(Constraint::Executable);
    }
    if let Some(x) = &c.close {
        out.push(Constraint::Close { sol_dest: x.sol_dest.to_string() });
    }
    if let Some(x) = &c.address {
        out.push(Constraint::Address { address: s(&x.address), error: so(&x.error) });
    }
    if let Some(t) = &c.token_account {
        out.push(Constraint::TokenAccount { mint: so(&t.mint), authority: so(&t.authority), token_program: so(&t.token_program) });
    }
    if let Some(m) = &c.mint {
        let a::ConstraintTokenMintGroup {
            decimals: _, mint_authority: _, freeze_authority: _, token_program: _,
            group_pointer_authority, group_pointer_group_address, group_member_pointer_authority, group_member_pointer_member_address,
            metadata_pointer_authority, metadata_pointer_metadata_address, close_authority, permanent_delegate,
            transfer_hook_authority, transfer_hook_program_id, pausable_authority,
        } = m;
        no_extension(&[
            group_pointer_authority, group_pointer_group_address, group_member_pointer_authority, group_member_pointer_member_address,
            metadata_pointer_authority, metadata_pointer_metadata_address, close_authority, permanent_delegate,
            transfer_hook_authority, transfer_hook_program_id, pausable_authority,
        ])?;
        let mut args = BTreeMap::new();
        for (k, v) in [
            ("decimals", &m.decimals),
            ("authority", &m.mint_authority),
            ("freeze_authority", &m.freeze_authority),
            ("token_program", &m.token_program),
        ] {
            if let Some(v) = v {
                args.insert(k.to_string(), s(v));
            }
        }
        out.push(Constraint::Mint { args });
    }
    Ok(out)
}

fn no_extension(exts: &[&Option<syn::Expr>]) -> anyhow::Result<()> {
    if let Some(e) = exts.iter().find_map(|e| e.as_ref()) {
        anyhow::bail!("`extensions::` constraint of a mint (`{}`) is not supported", s(e));
    }
    Ok(())
}

/// `use … as Alias` renames in the crate: alias → the name it renames. An alias given two
/// different names in different files is left out (ambiguous).
fn use_renames(tree: &syn::UseTree, out: &mut std::collections::BTreeMap<String, Option<String>>) {
    match tree {
        syn::UseTree::Path(p) => use_renames(&p.tree, out),
        syn::UseTree::Group(g) => g.items.iter().for_each(|t| use_renames(t, out)),
        syn::UseTree::Rename(r) => {
            let (alias, name) = (r.rename.to_string(), r.ident.to_string());
            let e = out.entry(alias).or_insert_with(|| Some(name.clone()));
            if e.as_deref() != Some(name.as_str()) {
                *e = None;
            }
        }
        _ => {}
    }
}

/// The names the crate imports from other crates (globs left out), with their paths.
fn external_imports(tree: &syn::UseTree, prefix: &str, modules: &BTreeSet<String>, out: &mut BTreeMap<String, String>) {
    let mut put = |bound: &syn::Ident, name: &syn::Ident| {
        let root = prefix.split("::").next().unwrap_or("");
        if prefix.starts_with("::") || !["", "crate", "self", "super"].contains(&root) && !modules.contains(root) {
            out.insert(bound.to_string(), format!("{prefix}{name}"));
        }
    };
    match tree {
        syn::UseTree::Path(p) => external_imports(&p.tree, &format!("{prefix}{}::", p.ident), modules, out),
        syn::UseTree::Group(g) => g.items.iter().for_each(|t| external_imports(t, prefix, modules, out)),
        syn::UseTree::Rename(x) => put(&x.rename, &x.ident),
        syn::UseTree::Name(x) => put(&x.ident, &x.ident),
        syn::UseTree::Glob(_) => {}
    }
}

/// Refuse a type of another crate when this one declares a type of the same name: the model names
/// types by their last segment. `all`, that the model has or not: a type of the program that has the name of SPL's.
fn not_ours(tp: &syn::TypePath, own: &BTreeSet<String>, all: &BTreeSet<String>, external: &BTreeMap<String, String>, modules: &BTreeSet<String>) -> anyhow::Result<()> {
    let segs: Vec<String> = tp.path.segments.iter().map(|x| x.ident.to_string()).collect();
    let path = match segs.as_slice() {
        [name] => external.get(name).cloned(),
        [root, ..] => (tp.path.leading_colon.is_some() || !["crate", "self", "super"].contains(&root.as_str()) && !modules.contains(root)).then(|| segs.join("::")),
        [] => None,
    };
    if let (None, Some(name)) = (&path, segs.last().filter(|n| ["Mint", "TokenAccount", "ProgramData"].contains(&n.as_str()) && all.contains(*n))) {
        anyhow::bail!("account type `{name}` of the program has the name of one that the generator knows");
    }
    if let Some(path) = path.filter(|p| p.rsplit("::").next().is_some_and(|n| own.contains(n))) {
        anyhow::bail!("type `{path}` of another crate has the name of one of this crate's");
    }
    Ok(())
}

fn field(af: &a::AccountField, aliases: &std::collections::BTreeMap<String, Option<String>>) -> anyhow::Result<Field> {
    let field = field_raw(af)?;
    // `InterfaceAccount<'info, Token2022Mint>` with `use token_interface::Mint as Token2022Mint`
    let inner = field.inner.map(|i| aliases.get(&i).cloned().flatten().unwrap_or(i));
    Ok(Field { inner, ..field })
}

/// The account type of `Account<'info, T>` and the like.
fn account_type(af: &a::AccountField) -> Option<&syn::TypePath> {
    let a::AccountField::Field(f) = af else { return None };
    match &f.ty {
        a::Ty::Account(t) => Some(&t.account_type_path),
        a::Ty::InterfaceAccount(t) => Some(&t.account_type_path),
        a::Ty::AccountLoader(t) => Some(&t.account_type_path),
        a::Ty::LazyAccount(t) => Some(&t.account_type_path),
        _ => None,
    }
}

fn field_raw(af: &a::AccountField) -> anyhow::Result<Field> {
    Ok(match af {
        a::AccountField::CompositeField(c) => Field {
            name: c.ident.to_string(),
            kind: "Composite".into(),
            inner: Some(c.symbol.clone()),
            boxed: false,
            optional: false,
            constraints: constraints(&c.constraints)?,
        },
        a::AccountField::Field(f) => {
            let (kind, inner, boxed) = match &f.ty {
                a::Ty::AccountInfo => ("AccountInfo", None, false),
                a::Ty::UncheckedAccount => ("UncheckedAccount", None, false),
                a::Ty::AccountLoader(t) => ("AccountLoader", Some(named(&t.account_type_path)?), false),
                a::Ty::Sysvar(t) => ("Sysvar", Some(format!("{t:?}")), false),
                a::Ty::Account(t) => ("Account", Some(named(&t.account_type_path)?), t.boxed),
                a::Ty::LazyAccount(t) => ("LazyAccount", Some(named(&t.account_type_path)?), false),
                a::Ty::Migration(t) => ("Migration", Some(last(&t.to_type_path)), false),
                a::Ty::Program(t) => ("Program", Some(last(&t.account_type_path)), false),
                a::Ty::Interface(t) => ("Interface", Some(named(&t.account_type_path)?), false),
                a::Ty::InterfaceAccount(t) => ("InterfaceAccount", Some(named(&t.account_type_path)?), t.boxed),
                a::Ty::Signer => ("Signer", None, false),
                a::Ty::SystemAccount => ("SystemAccount", None, false),
                a::Ty::ProgramData => ("ProgramData", None, false),
            };
            Field {
                name: f.ident.to_string(),
                kind: kind.into(),
                inner,
                boxed,
                optional: f.is_optional,
                constraints: constraints(&f.constraints)?,
            }
        }
    })
}

fn args_of(inputs: impl Iterator<Item = syn::FnArg>) -> Vec<Arg> {
    inputs
        .filter_map(|a| match a {
            syn::FnArg::Typed(p) => Some(Arg { name: s(&p.pat), ty: s(&p.ty), max_len: None, max_len_src: None }),
            _ => None,
        })
        .collect()
}

/// `#[max_len(..)]`: the entries as written (an integer literal or a constant's path).
fn max_len(attrs: &[syn::Attribute]) -> Option<Vec<String>> {
    let a = attrs.iter().find(|a| a.path().is_ident("max_len"))?;
    let es = a.parse_args_with(syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated).ok()?;
    if es.iter().all(|e| matches!(e, syn::Expr::Path(_) | syn::Expr::Lit(_))) {
        return Some(es.iter().map(|e| s(e).replace(' ', "")).collect());
    }
    // before 1.1, Anchor takes the names and the numbers one by one and skips the rest: `32 * 4` is `32, 4`
    let tokens = a.meta.require_list().ok()?.tokens.clone();
    Some(tokens.into_iter().filter(|t| matches!(t, proc_macro2::TokenTree::Ident(_) | proc_macro2::TokenTree::Literal(_))).map(|t| t.to_string()).collect())
}

/// The value of a `#[max_len]` entry: an integer literal, or a constant of the crate whose
/// expression is one (or another such constant), with an optional `as usize`.
fn max_len_value(e: &str, consts: &std::collections::BTreeMap<String, Const>, depth: u32) -> Option<u64> {
    let e = e.trim().trim_end_matches("asusize").trim_end_matches("as usize").trim();
    let lit = e.trim_end_matches("usize").trim_end_matches("u64").trim_end_matches("u32").replace('_', "");
    if let Ok(v) = lit.parse::<u64>() {
        return Some(v);
    }
    if depth == 0 {
        return None;
    }
    let name = e.rsplit("::").next()?;
    let c = consts.get(e).or_else(|| consts.get(name))?;
    max_len_value(&c.expr.replace(' ', ""), consts, depth - 1)
}

fn fields_of(fs: &syn::Fields) -> Vec<Arg> {
    fs.iter()
        .enumerate()
        .map(|(i, f)| Arg { name: f.ident.as_ref().map(|x| x.to_string()).unwrap_or(i.to_string()), ty: s(&f.ty), max_len: None, max_len_src: max_len(&f.attrs) })
        .collect()
}

/// A function whose body can be followed: its parameters and that expression, or that block.
fn function(m: &mut Model, key: String, sig: &syn::Signature, block: &syn::Block, cfg: Option<String>) {
    let typed = || sig.inputs.iter().filter_map(|a| match a { syn::FnArg::Typed(p) => Some(p), _ => None });
    let (params, types) = (typed().map(|p| s(&p.pat)).collect(), typed().map(|p| s(&p.ty)).collect());
    let ret = match &sig.output { syn::ReturnType::Type(_, t) => s(t), _ => String::new() };
    if known::followed(block) {
        let body = if let [syn::Stmt::Expr(e, None)] = block.stmts.as_slice() { s(e) } else { s(block) };
        known::put(&mut m.fns, &mut m.ambiguous, key, Fn { params, types, ret, body, throws: vec![] }, cfg);
    } else {
        // another of this name, in another module, is not it
        m.fns.remove(&key);
        m.ambiguous.entry(key).or_insert_with(|| "a function whose body is not one expression".into());
    }
}

/// `#[borsh(use_discriminant = ..)]` that leaves each variant its position as its tag.
fn tags_in_order(a: &syn::Attribute, en: &syn::ItemEnum) -> bool {
    let number = |v: &syn::Variant| v.discriminant.as_ref().map(|(_, e)| s(e).trim_end_matches("u8").parse::<usize>().ok());
    match s(&a.meta).replace(' ', "").as_str() {
        "borsh(use_discriminant=false)" => true,
        "borsh(use_discriminant=true)" => en.variants.iter().enumerate().all(|(i, v)| number(v).is_none_or(|n| n == Some(i))),
        _ => false,
    }
}

/// What the arguments of `#[account(..)]` and `#[event(..)]` change of the discriminator: the namespace
/// (`#[account("ns")]`; Anchor's own `IdlAccount`: "internal"), or the whole of it (`discriminator = ..`).
fn discriminator(what: &str, attrs: &[syn::Attribute]) -> anyhow::Result<(Option<String>, Option<String>)> {
    let (mut namespace, mut disc) = (None, None);
    for x in attrs.iter().filter(|x| ["account", "event"].iter().any(|n| x.path().is_ident(n)) && !matches!(x.meta, syn::Meta::Path(_))) {
        let unsupported = || anyhow::anyhow!("{what}: #[{}] is not supported", s(&x.meta));
        if s(&x.meta).replace(' ', "") == "account(zero_copy(unsafe))" {
            continue;
        }
        let args = x.parse_args_with(syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated).map_err(|_| unsupported())?;
        for arg in args {
            match &arg {
                syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(ns), .. }) if x.path().is_ident("account") => namespace = Some(ns.value()),
                syn::Expr::Path(p) if p.path.is_ident("zero_copy") => {}
                syn::Expr::Assign(_) => disc = syn::parse2::<a::Overrides>(arg.to_token_stream()).map_err(|_| unsupported())?.discriminator.map(|e| s(&e)),
                _ => return Err(unsupported()),
            }
        }
    }
    Ok((namespace, disc))
}

/// The attributes named `name`, as text without spaces.
fn texts(attrs: &[syn::Attribute], name: &str) -> Vec<String> {
    attrs.iter().filter(|a| a.path().is_ident(name)).map(|a| s(&a.meta).replace(' ', "")).collect()
}

/// `zero_copy` or `zero_copy(unsafe)`, also as an argument of `#[account(..)]`.
fn zero_copy(attrs: &[syn::Attribute]) -> Option<String> {
    let of = [texts(attrs, "zero_copy"), texts(attrs, "account")].concat();
    of.iter().find(|x| x.contains("zero_copy")).map(|x| if x.contains("zero_copy(unsafe)") { "zero_copy(unsafe)" } else { "zero_copy" }.into())
}

/// `C`, `C,packed`, `u32` for `#[repr(..)]`, else `zero_copy` or `zero_copy(unsafe)`, whose macros write one.
fn repr(attrs: &[syn::Attribute]) -> Option<String> {
    let said: Vec<_> = texts(attrs, "repr").iter().map(|x| x["repr(".len()..x.len() - 1].to_string()).collect();
    if said.is_empty() { zero_copy(attrs) } else { Some(said.join(",")) }
}

/// Every module of the crate: its path (`a::b`; `crate` for the root) and items.
/// The files are the ones anchor-syn's `CrateContext` reads, which keeps the paths to itself.
pub fn modules(file: &Path, path: &str, items: Vec<syn::Item>, out: &mut Vec<(String, Vec<syn::Item>)>) -> anyhow::Result<()> {
    for item in &items {
        let syn::Item::Mod(md) = item else { continue };
        let name = md.ident.to_string();
        let sub = if path == "crate" { name.clone() } else { format!("{path}::{name}") };
        if let Some((_, items)) = &md.content {
            modules(file, &sub, items.clone(), out)?;
        } else {
            let dir = file.parent().unwrap_or(Path::new(""));
            let own = dir.join(file.file_stem().unwrap_or_default());
            let found = [dir, own.as_path()].iter().flat_map(|d| [d.join(format!("{name}.rs")), d.join(&name).join("mod.rs")]).find(|f| f.exists());
            let f = found.ok_or_else(|| anyhow::anyhow!("module `{sub}`: no file"))?;
            let items = syn::parse_file(&std::fs::read_to_string(&f)?)?.items;
            modules(&f, &sub, items, out)?;
        }
    }
    out.push((path.into(), items));
    Ok(())
}

/// `linked`: by `link::link`, which leaves no name that an import and an item could both be.
pub fn model(lib_rs: &Path, anchor: &str, linked: bool) -> anyhow::Result<Model> {
    let ctx = a::parser::context::CrateContext::parse(lib_rs)?;
    let mut m = Model { anchor: anchor.into(), parser: "anchor-syn 1.2.2".into(), ..Default::default() };
    let mut aliases = std::collections::BTreeMap::new();
    for module in ctx.modules() {
        for item in module.items() {
            match item {
                syn::Item::Use(u) => use_renames(&u.tree, &mut aliases),
                syn::Item::Mod(md) => {
                    if let Some(c) = cfg_of(&md.attrs) {
                        anyhow::bail!("module `{}` is declared under #[{c}]: the features and the target do not decide it", md.ident);
                    }
                    m.modules.insert(md.ident.to_string());
                }
                _ => {}
            }
        }
    }
    for module in ctx.modules() {
        for item in module.items() {
            match item {
                syn::Item::Mod(md) if has_attr(&md.attrs, "program") => {
                    let p = a::parser::program::parse(md.clone()).map_err(|e| anyhow::anyhow!("{e}"))?;
                    m.name = p.name.to_string();
                    known_attrs(&format!("program `{}`", p.name), &md.attrs, &["program"])?;
                    if let Some(x) = md.attrs.iter().find(|x| x.path().is_ident("program") && !matches!(x.meta, syn::Meta::Path(_))) {
                        anyhow::bail!("program `{}`: #[{}] is not supported", p.name, s(&x.meta));
                    }
                    let a::Program { ixs: _, name: _, docs: _, program_mod: _, fallback_fn, program_args: _ } = &p;
                    if fallback_fn.is_some() {
                        // its fields are private: the module's only function that is no instruction
                        let fns = md.content.iter().flat_map(|c| &c.1).filter_map(|i| if let syn::Item::Fn(f) = i { Some(f) } else { None });
                        let others = fns.filter(|f| p.ixs.iter().all(|ix| ix.ident != f.sig.ident)).collect::<Vec<_>>();
                        let [f] = others[..] else { anyhow::bail!("`{}`: which function is the fallback?", p.name) };
                        known_attrs(&format!("fallback `{}`", f.sig.ident), &f.attrs, &[])?;
                        m.fallback = Some(f.sig.ident.to_string());
                    }
                    for ix in &p.ixs {
                        let a::Ix { raw_method, ident, docs: _, cfgs: _, args: _, returns, anchor_ident: _, overrides } = ix;
                        known_attrs(&format!("instruction `{ident}`"), &raw_method.attrs, known::HANDLER)?;
                        m.instructions.push(Instruction {
                            name: ident.to_string(),
                            discriminator: overrides.as_ref().and_then(|o| o.discriminator.as_ref()).map(s),
                            args: ix.args.iter().map(|x| Arg { name: x.name.to_string(), ty: s(&x.raw_arg.ty), max_len: None, max_len_src: None }).collect(),
                            accounts: ix.anchor_ident.to_string(),
                            returns: Some(s(&returns.ty)).filter(|t| t != "()"),
                        });
                    }
                }
                syn::Item::Impl(im) if im.trait_.is_none() => {
                    if let syn::Type::Path(tp) = &*im.self_ty {
                        let ty = last(tp);
                        for it in &im.items {
                            if let syn::ImplItem::Fn(f) = it {
                                function(&mut m, format!("{ty}::{}", f.sig.ident), &f.sig, &f.block, cfg_of(&f.attrs).or(cfg_of(&im.attrs)));
                            }
                        }
                    }
                }
                syn::Item::Fn(f) => function(&mut m, f.sig.ident.to_string(), &f.sig, &f.block, cfg_of(&f.attrs)),
                _ => {}
            }
        }
    }
    // `crate::ID` is the root module's `declare_id!`. None that is certain (several, one under a
    // `cfg`, one that is no literal: `program_id_from_env!(..)`): left empty, and the generator asks
    // for `--program-id`.
    let ids = |items: &mut dyn Iterator<Item = &syn::Item>| -> Vec<Option<String>> {
        let mut out = vec![];
        for item in items {
            if let syn::Item::Macro(mc) = item {
                if mc.mac.path.segments.last().is_some_and(|x| x.ident == "declare_id") {
                    out.push(cfg_of(&mc.attrs).is_none().then(|| mc.mac.parse_body::<syn::LitStr>().ok().map(|l| l.value())).flatten());
                }
            }
        }
        out
    };
    let mut found = ids(&mut ctx.root_module().items());
    if found.is_empty() {
        for module in ctx.modules() {
            found.extend(ids(&mut module.items()));
        }
    }
    if let [Some(id)] = found.as_slice() {
        m.program_id = id.clone();
    }
    let mut external = BTreeMap::new();
    for module in ctx.modules().filter(|_| !linked) {
        for item in module.items() {
            if let syn::Item::Use(u) = item {
                external_imports(&u.tree, if u.leading_colon.is_some() { "::" } else { "" }, &m.modules, &mut external);
            }
        }
    }
    // the types that the model names
    let modelled = |attrs: &[syn::Attribute]| borsh(attrs) || ["account", "event", "zero_copy"].iter().any(|n| has_attr(attrs, n));
    let enums = || ctx.enums().map(|x| x.ident.to_string());
    let own = ctx.structs().filter(|x| modelled(&x.attrs)).map(|x| x.ident.to_string()).chain(enums()).collect::<BTreeSet<_>>();
    let all = ctx.structs().map(|x| x.ident.to_string()).chain(enums()).collect::<BTreeSet<_>>();
    for st in ctx.structs() {
        if derives(&st.attrs, "Accounts") {
            known_attrs(&format!("accounts struct `{}`", st.ident), &st.attrs, known::ACCOUNTS)?;
            if has_attr(&st.attrs, "event_cpi") {
                m.event_cpi = Some(true);
            }
            known_fields(&st.ident.to_string(), &st.fields, known::ACCOUNTS_FIELD)?;
            let acc = a::parser::accounts::parse(st).map_err(|e| anyhow::anyhow!("{}: {e}", st.ident))?;
            for tp in acc.fields.iter().filter_map(account_type) {
                not_ours(tp, &own, &all, &external, &m.modules)?;
            }
            let ix_args = st
                .attrs
                .iter()
                .find(|x| x.path().is_ident("instruction"))
                .map(|x| x.parse_args_with(syn::punctuated::Punctuated::<syn::FnArg, syn::Token![,]>::parse_terminated))
                .transpose()?
                .map(|p| args_of(p.into_iter()));
            let fields = acc.fields.iter().map(|f| field(f, &aliases)).collect::<anyhow::Result<_>>()?;
            if m.accounts.insert(st.ident.to_string(), AccountsStruct { ix_args, origin: None, fields }).is_some() {
                anyhow::bail!("accounts struct `{}` is declared several times", st.ident);
            }
        } else {
            let attr = ["account", "event", "zero_copy"].iter().find(|n| has_attr(&st.attrs, n)).map(|x| x.to_string());
            if attr.is_some() || borsh(&st.attrs) {
                let what = format!("type `{}`", st.ident);
                known_attrs(&what, &without_crate(&st.attrs), known::TYPE)?;
                known_fields(&st.ident.to_string(), &st.fields, known::FIELD)?;
                let (namespace, discriminator) = discriminator(&what, &st.attrs)?;
                m.types.push(TypeDef { of: None, namespace, discriminator, repr: repr(&st.attrs), zero_copy: zero_copy(&st.attrs).is_some(), name: st.ident.to_string(), init_space: derives(&st.attrs, "InitSpace"), attr, fields: fields_of(&st.fields), variants: None, discriminants: None, own_eq: !derives(&st.attrs, "PartialEq"), ordered: false });
            }
        }
    }
    for en in ctx.enums() {
        if has_attr(&en.attrs, "error_code") {
            known_attrs(&format!("error enum `{}`", en.ident), &en.attrs, known::ERROR_ENUM)?;
            for x in &en.variants {
                known_attrs(&format!("variant `{}::{}`", en.ident, x.ident), &x.attrs, &["msg"])?;
            }
            if m.errors.iter().chain(&m.more_errors).any(|e| en.ident == e.name) {
                anyhow::bail!("error enum `{}` is declared several times", en.ident);
            }
            let mut e = en.clone();
            // `#[error_code(offset = N)]`, or Anchor's ERROR_CODE_OFFSET
            let args = en.attrs.iter().find(|x| x.path().is_ident("error_code") && !matches!(x.meta, syn::Meta::Path(_)));
            let offset = args.map(|x| x.parse_args::<a::ErrorArgs>()?.offset.base10_parse()).transpose()?.unwrap_or(6000u32);
            let err = a::parser::error::parse(&mut e, None)?;
            if err.codes.iter().any(|c| offset.checked_add(c.id).is_none()) {
                anyhow::bail!("error enum `{}`: a code above u32::MAX", en.ident);
            }
            let errors = Errors {
                name: en.ident.to_string(),
                offset,
                codes: err.codes.iter().map(|c| ErrorCode { name: c.ident.to_string(), code: offset + c.id, msg: c.msg.clone() }).collect(),
            };
            if m.errors.is_none() {
                m.errors = Some(errors);
            } else {
                m.more_errors.push(errors);
            }
        } else if borsh(&en.attrs) {
            let attrs: Vec<_> = without_crate(&en.attrs).into_iter().filter(|a| !(a.path().is_ident("borsh") && tags_in_order(a, en))).collect();
            known_attrs(&format!("type `{}`", en.ident), &attrs, known::TYPE)?;
            for v in &en.variants {
                known_attrs(&format!("variant `{}::{}`", en.ident, v.ident), &v.attrs, known::VARIANT)?;
                known_fields(&format!("{}::{}", en.ident, v.ident), &v.fields, known::FIELD)?;
            }
            m.types.push(enum_of(en));
        } else if en.variants.iter().all(|v| matches!(v.fields, syn::Fields::Unit)) {
            let (name, known) = (en.ident.to_string(), known_attrs("", &en.attrs, &["derive", "repr"]).is_ok());
            if known && en.variants.iter().all(|v| !has_attr(&v.attrs, "cfg")) {
                known::put(&mut m.enums, &mut m.ambiguous, name, enum_of(en), None);
            } else {
                m.enums.remove(&name);
                m.ambiguous.insert(name, "an attribute may change its variants".into());
            }
        }
    }
    let mut mods = vec![];
    modules(lib_rs, "crate", syn::parse_file(&std::fs::read_to_string(lib_rs)?)?.items, &mut mods)?;
    let consts = || mods.iter().flat_map(|(path, items)| items.iter().filter_map(move |i| if let syn::Item::Const(c) = i { Some((path, c)) } else { None }));
    for (_, c) in consts() {
        known::put(&mut m.consts, &mut m.ambiguous, c.ident.to_string(), Const { ty: s(&c.ty), expr: s(&c.expr) }, cfg_of(&c.attrs));
    }
    // a name that needs its module: `a::FEE` and `b::FEE`, `crate::FEE` for the root's
    for (path, c) in consts() {
        if m.ambiguous.contains_key(&c.ident.to_string()) {
            known::put(&mut m.consts, &mut m.ambiguous, format!("{path}::{}", c.ident), Const { ty: s(&c.ty), expr: s(&c.expr) }, cfg_of(&c.attrs));
        }
    }
    for (path, f) in mods.iter().flat_map(|(path, items)| items.iter().filter_map(move |i| if let syn::Item::Fn(f) = i { Some((path, f)) } else { None })) {
        if m.ambiguous.contains_key(&f.sig.ident.to_string()) {
            function(&mut m, format!("{path}::{}", f.sig.ident), &f.sig, &f.block, cfg_of(&f.attrs));
        }
    }
    // a name imported from another crate, that this one also declares
    for (name, path) in &external {
        if m.consts.remove(name).is_some() | m.fns.remove(name).is_some() || name == "ID" {
            m.ambiguous.insert(name.clone(), format!("also imported from another crate (`{path}`)"));
        }
    }
    // `use x as a` next to a module `a`: `a::…` could be either
    m.modules.retain(|x| !aliases.contains_key(x));
    for (ty, c) in ctx.impl_consts() {
        known::put(&mut m.consts, &mut m.ambiguous, format!("{ty}::{}", c.ident), Const { ty: s(&c.ty), expr: s(&c.expr) }, cfg_of(&c.attrs));
    }
    // `#[max_len(MAX_X)]`: resolved now that the constants are known (left out when one is not)
    let consts = m.consts.clone();
    for t in m.types.iter_mut() {
        let vs = t.variants.iter_mut().flat_map(|v| v.iter_mut().flat_map(|(_, fs)| fs.iter_mut()));
        for f in t.fields.iter_mut().chain(vs) {
            if let Some(src) = f.max_len_src.take() {
                f.max_len = src.iter().map(|e| max_len_value(e, &consts, 4)).collect();
            }
        }
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The model of a one-file crate: a program whose accounts struct has the field `field`, and `extra`.
    fn of(name: &str, field: &str, extra: &str) -> Result<Model, String> {
        let dir = std::env::temp_dir().join(format!("s2l-model-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let lib = dir.join("lib.rs");
        let src = format!(
            "#[program] pub mod p {{ pub fn go(ctx: Context<Go>) -> Result<()> {{ Ok(()) }} }}
             #[derive(Accounts)] pub struct Go<'info> {{ {field} }}
             pub mod state {{ #[account] pub struct Pool {{ pub n: u64 }} }}
             {extra}"
        );
        std::fs::write(&lib, src).unwrap();
        let m = model(&lib, "1.2.2", false).map_err(|e| e.to_string());
        std::fs::remove_dir_all(&dir).unwrap();
        m
    }

    #[test]
    fn memory_layouts() {
        let types = "#[account(zero_copy)] pub struct A { n: u64 } #[account(zero_copy(unsafe))] pub struct B { n: u64 } #[zero_copy(unsafe)] #[repr(C, packed)] pub struct C { n: u64 }
            #[account(zero_copy(unsafe))] #[repr(C)] pub struct D { n: u64 } #[account] pub struct F { n: u64 } #[derive(AnchorSerialize)] #[repr(u8)] pub enum G { X = 5, Y } #[derive(AnchorSerialize)] pub enum H { X, Y }";
        let m = of("layouts", "pub a: Signer<'info>", types).unwrap();
        let of = |n: &str| m.types.iter().find(|t| t.name == n).map(|t| (t.repr.as_deref(), t.discriminants.clone())).unwrap();
        for (name, repr) in [("A", Some("zero_copy")), ("B", Some("zero_copy(unsafe)")), ("C", Some("C,packed")), ("D", Some("C")), ("F", None), ("H", None)] {
            assert_eq!(of(name), (repr, None), "{name}");
        }
        assert_eq!(of("G"), (Some("u8"), Some(vec![Some("5".into()), None])));
        assert_eq!(m.types.iter().filter(|t| t.zero_copy).map(|t| &*t.name).collect::<Vec<_>>(), ["A", "B", "C", "D"]);
    }

    #[test]
    fn types_of_other_crates() {
        let refused = |name, field, extra| of(name, field, extra).err().unwrap_or_default().contains("of another crate has the name of one of this crate's");
        assert!(refused("path", "pub a: Account<'info, amm::state::Pool>", ""));
        assert!(refused("import", "pub a: Account<'info, Pool>", "use amm::state::Pool;"));
        assert!(refused("rename", "pub a: Box<Account<'info, AmmPool>>", "use amm::state::Pool as AmmPool;"));
        assert!(refused("root", "pub a: Account<'info, Pool>", "use ::state::Pool;"));
        assert!(refused("root_path", "pub a: Account<'info, ::state::Pool>", ""));
        for (name, ty, extra) in [
            ("ours", "Pool", "use state::Pool;"),
            ("crate", "crate::state::Pool", ""),
            ("ours_renamed", "OurPool", "use crate::state::Pool as OurPool;"),
            ("other", "amm::state::Vault", "use amm::state::Config;"),
        ] {
            assert!(of(name, &format!("pub a: Account<'info, {ty}>"), extra).is_ok(), "{name}");
        }
        // SPL's next to one that no account can be, and the program's where SPL's is meant
        assert!(of("spl", "pub a: Account<'info, anchor_spl::token::Mint>", "pub struct Mint { n: u64 }").is_ok());
        for (name, extra) in [("own_reader", "pub struct Mint { n: u64 } impl AccountDeserialize for Mint {}"), ("own_account", "#[account] pub struct Mint { n: u64 }")] {
            assert!(of(name, "pub a: Account<'info, Mint>", extra).err().unwrap().contains("`Mint` of the program has the name of one that the generator knows"));
        }
    }

    #[test]
    fn plain_enums_and_borsh() {
        let extra = "pub enum Mode { A, B = 5 } pub mod one { pub enum Kind { A, B } } pub mod two { pub enum Kind { B, A } } #[bitflags] pub enum Flags { A } pub enum Full { A(u8) }
            #[derive(BorshSerialize)] #[borsh(crate = \"b\")] pub struct T { n: u8 } #[derive(AnchorSerialize, PartialEq, PartialOrd)] pub enum E { A }";
        let m = of("plain", "", extra).unwrap();
        assert_eq!(m.enums.keys().collect::<Vec<_>>(), ["Mode"]);
        assert_eq!(m.enums["Mode"].discriminants, Some(vec![None, Some("5".into())]));
        assert!(m.ambiguous["Kind"].contains("several times") && m.ambiguous["Flags"].contains("an attribute") && !m.ambiguous.contains_key("Full"));
        assert_eq!(m.types.iter().map(|t| (&*t.name, t.own_eq, t.ordered)).collect::<Vec<_>>(), [("Pool", true, false), ("T", true, false), ("E", false, true)]);
        assert!(of("borsh", "", "#[derive(BorshSerialize)] #[borsh(init = f)] pub struct T { n: u8 }").is_err());
    }

    /// `32 * 4`: what Anchor 1.0 made of it, and the ones before.
    #[test]
    fn max_len_of_an_expression() {
        let m = of("max_len", "", "pub const N: usize = 5; #[account] pub struct T { #[max_len(32 * 4)] a: String, #[max_len(N, self::N)] b: Vec<String>, #[max_len(N + 1, 3)] c: Vec<String> }").unwrap();
        let t = m.types.iter().find(|t| t.name == "T").unwrap();
        assert_eq!(t.fields.iter().map(|f| f.max_len.clone().unwrap()).collect::<Vec<_>>(), [vec![32, 4], vec![5, 5], vec![5, 1, 3]]);
    }

    #[test]
    fn arrays_that_are_filled_and_then_only_read() {
        let followed = |body: &str| of("filled", "", &format!("pub fn f(x: &[u8], y: &[u8]) -> [u8; 32] {{ {body} }}")).unwrap().fns.contains_key("f");
        for body in ["let mut b = [0u8; 32]; b.copy_from_slice(x); b", "let mut b: [u8; 32] = [0; 32]; b[..4].copy_from_slice(x); b[4..].copy_from_slice(y); let c = b; c",
            "let n = 4; let mut a = [0; 4]; a.copy_from_slice(x); let mut b = [0; 32]; b[n..].copy_from_slice(&a); b"] {
            assert!(followed(body), "{body}");
        }
        for body in ["let mut b = [0u8; 32]; let c = b; b.copy_from_slice(x); c", "let mut b = [0u8; 32]; b[3] = 1; b", "let mut b = [0u8; 32]; g(&mut b); b", "let mut b = [0u8; 32]; let c = g(&mut b); b",
            "let mut b = [0u8; 32]; let mut c = [0u8; 32]; b.copy_from_slice(x); c", "let mut b = *y; b.copy_from_slice(x); b", "let mut b = [0u8; 32]; b.clone_from_slice(x); b"] {
            assert!(!followed(body), "{body}");
        }
    }

    #[test]
    fn functions_of_one_name() {
        let m = of("fns", "", "pub mod a { pub fn f() -> u8 { 1 } } pub mod b { pub fn f() -> u8 { 2 } } pub mod c { pub fn f() -> u8 { loop {}; } }").unwrap();
        assert_eq!((&*m.fns["a::f"].body, &*m.fns["b::f"].body), ("1", "2"));
        assert!(m.ambiguous.contains_key("f") && m.ambiguous.contains_key("c::f"));
    }

    /// What `cfg.rs` leaves in the sources.
    #[test]
    fn undecided_cfg() {
        let refused = |name, field, extra| of(name, field, extra).err().unwrap_or_default().contains("the features and the target do not decide it");
        assert!(refused("cfg_field", "#[cfg(debug_assertions)] pub a: Signer<'info>", ""));
        assert!(refused("cfg_type", "", "#[cfg(debug_assertions)] #[account] pub struct S { pub n: u64 }"));
        assert!(refused("cfg_module", "", "#[cfg(debug_assertions)] pub mod b {}"));
        assert!(refused("cfg_error", "", "#[error_code] pub enum E { #[cfg(feature = \"x\")] A, B }"));
        let m = of("cfg_const", "", "#[cfg(debug_assertions)] pub const FEE: u64 = 1;").unwrap();
        assert!(m.consts.is_empty() && m.ambiguous["FEE"].contains("debug_assertions"));
    }
}

//! Adapter for programs parsed with anchor-syn 1.2.2 (Anchor 1.x; 0.27–0.32 attribute syntax reads
//! the same). Constraint order follows `codegen::accounts::constraints::linearize` of 1.2.2.

use {
    crate::model::*,
    anchor_syn_12 as a,
    quote::ToTokens,
    std::{collections::BTreeMap, path::Path},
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

fn seeds(g: &a::ConstraintSeedsGroup) -> Seeds {
    let (list, expr) = match &g.seeds {
        a::SeedsExpr::List(l) => (Some(l.iter().map(s).collect()), None),
        a::SeedsExpr::Expr(e) => (None, Some(s(e))),
    };
    Seeds { list, expr, bump: so(&g.bump), has_bump: true, program: so(&g.program_seed) }
}

fn constraints(c: &a::ConstraintGroup) -> Vec<Constraint> {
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
            a::InitKind::Mint { owner, freeze_authority, decimals, token_program, .. } => {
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
    out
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

fn field(af: &a::AccountField, aliases: &std::collections::BTreeMap<String, Option<String>>) -> Field {
    let field = field_raw(af);
    // `InterfaceAccount<'info, Token2022Mint>` with `use token_interface::Mint as Token2022Mint`
    let inner = field.inner.map(|i| aliases.get(&i).cloned().flatten().unwrap_or(i));
    Field { inner, ..field }
}

fn field_raw(af: &a::AccountField) -> Field {
    match af {
        a::AccountField::CompositeField(c) => Field {
            name: c.ident.to_string(),
            kind: "Composite".into(),
            inner: Some(c.symbol.clone()),
            boxed: false,
            optional: false,
            constraints: constraints(&c.constraints),
        },
        a::AccountField::Field(f) => {
            let (kind, inner, boxed) = match &f.ty {
                a::Ty::AccountInfo => ("AccountInfo", None, false),
                a::Ty::UncheckedAccount => ("UncheckedAccount", None, false),
                a::Ty::AccountLoader(t) => ("AccountLoader", Some(last(&t.account_type_path)), false),
                a::Ty::Sysvar(t) => ("Sysvar", Some(format!("{t:?}")), false),
                a::Ty::Account(t) => ("Account", Some(last(&t.account_type_path)), t.boxed),
                a::Ty::LazyAccount(t) => ("LazyAccount", Some(last(&t.account_type_path)), false),
                a::Ty::Migration(t) => ("Migration", Some(last(&t.to_type_path)), false),
                a::Ty::Program(t) => ("Program", Some(last(&t.account_type_path)), false),
                a::Ty::Interface(t) => ("Interface", Some(last(&t.account_type_path)), false),
                a::Ty::InterfaceAccount(t) => ("InterfaceAccount", Some(last(&t.account_type_path)), t.boxed),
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
                constraints: constraints(&f.constraints),
            }
        }
    }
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
    Some(es.iter().map(|e| s(e).replace(' ', "")).collect())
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

/// A function whose body is one expression: its parameters and that expression.
fn single_expr_fn(sig: &syn::Signature, block: &syn::Block) -> Option<Fn> {
    match block.stmts.as_slice() {
        [syn::Stmt::Expr(e, None)] => Some(Fn {
            params: sig.inputs.iter().filter_map(|a| match a { syn::FnArg::Typed(p) => Some(s(&p.pat)), _ => None }).collect(),
            body: s(e),
        }),
        _ => None,
    }
}

pub fn model(lib_rs: &Path, anchor: &str) -> anyhow::Result<Model> {
    let ctx = a::parser::context::CrateContext::parse(lib_rs)?;
    let mut m = Model { anchor: anchor.into(), parser: "anchor-syn 1.2.2".into(), ..Default::default() };
    let mut aliases = std::collections::BTreeMap::new();
    for module in ctx.modules() {
        for item in module.items() {
            if let syn::Item::Use(u) = item {
                use_renames(&u.tree, &mut aliases);
            }
        }
    }
    for module in ctx.modules() {
        for item in module.items() {
            match item {
                syn::Item::Mod(md) if has_attr(&md.attrs, "program") => {
                    let p = a::parser::program::parse(md.clone()).map_err(|e| anyhow::anyhow!("{e}"))?;
                    m.name = p.name.to_string();
                    for ix in &p.ixs {
                        m.instructions.push(Instruction {
                            name: ix.ident.to_string(),
                            args: ix.args.iter().map(|x| Arg { name: x.name.to_string(), ty: s(&x.raw_arg.ty), max_len: None, max_len_src: None }).collect(),
                            accounts: ix.anchor_ident.to_string(),
                        });
                    }
                }
                syn::Item::Impl(im) if im.trait_.is_none() => {
                    if let syn::Type::Path(tp) = &*im.self_ty {
                        let ty = last(tp);
                        for it in &im.items {
                            if let syn::ImplItem::Fn(f) = it {
                                if let Some(x) = single_expr_fn(&f.sig, &f.block) {
                                    m.fns.insert(format!("{ty}::{}", f.sig.ident), x);
                                }
                            }
                        }
                    }
                }
                syn::Item::Fn(f) => {
                    if let Some(x) = single_expr_fn(&f.sig, &f.block) {
                        m.fns.insert(f.sig.ident.to_string(), x);
                    }
                }
                syn::Item::Macro(mc) if mc.mac.path.segments.last().is_some_and(|x| x.ident == "declare_id") => {
                    let lit: syn::LitStr = mc.mac.parse_body()?;
                    m.program_id = lit.value();
                }
                _ => {}
            }
        }
    }
    for st in ctx.structs() {
        if derives(&st.attrs, "Accounts") {
            let acc = a::parser::accounts::parse(st).map_err(|e| anyhow::anyhow!("{}: {e}", st.ident))?;
            let ix_args = st
                .attrs
                .iter()
                .find(|x| x.path().is_ident("instruction"))
                .map(|x| x.parse_args_with(syn::punctuated::Punctuated::<syn::FnArg, syn::Token![,]>::parse_terminated))
                .transpose()?
                .map(|p| args_of(p.into_iter()));
            m.accounts.insert(st.ident.to_string(), AccountsStruct { ix_args, fields: acc.fields.iter().map(|f| field(f, &aliases)).collect() });
        } else {
            let attr = ["account", "event", "zero_copy"].iter().find(|n| has_attr(&st.attrs, n)).map(|x| x.to_string());
            if attr.is_some() || derives(&st.attrs, "AnchorSerialize") || derives(&st.attrs, "AnchorDeserialize") {
                // `#[account("internal")]` (Anchor's own IdlAccount)
                let namespace = st
                    .attrs
                    .iter()
                    .find(|a| a.path().is_ident("account"))
                    .and_then(|a| a.parse_args::<syn::LitStr>().ok())
                    .map(|l| l.value());
                m.types.push(TypeDef { namespace, name: st.ident.to_string(), init_space: derives(&st.attrs, "InitSpace"), attr, fields: fields_of(&st.fields), variants: None });
            }
        }
    }
    for en in ctx.enums() {
        if has_attr(&en.attrs, "error_code") {
            let mut e = en.clone();
            let offset = 6000; // `#[error_code(offset = …)]` is not used by the programs here
            let err = a::parser::error::parse(&mut e, None)?;
            m.errors = Some(Errors {
                name: en.ident.to_string(),
                offset,
                codes: err.codes.iter().map(|c| ErrorCode { name: c.ident.to_string(), code: offset + c.id, msg: c.msg.clone() }).collect(),
            });
        } else if derives(&en.attrs, "AnchorSerialize") || derives(&en.attrs, "AnchorDeserialize") {
            m.types.push(TypeDef {
                namespace: None,
                name: en.ident.to_string(),
                init_space: derives(&en.attrs, "InitSpace"),
                attr: None,
                fields: vec![],
                variants: Some(en.variants.iter().map(|v| (v.ident.to_string(), fields_of(&v.fields))).collect()),
            });
        }
    }
    for c in ctx.consts() {
        m.consts.insert(c.ident.to_string(), Const { ty: s(&c.ty), expr: s(&c.expr) });
    }
    for (ty, c) in ctx.impl_consts() {
        m.consts.insert(format!("{ty}::{}", c.ident), Const { ty: s(&c.ty), expr: s(&c.expr) });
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

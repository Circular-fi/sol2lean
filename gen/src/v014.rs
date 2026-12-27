//! Adapter for programs parsed with anchor-syn 0.14.0 (vendored, `ConstraintGroup` fields public).
//! Constraint order follows `codegen::accounts::constraints::linearize` of 0.14.0.

use {
    crate::{known, model::*},
    anchor_syn_014 as a,
    quote::ToTokens,
    std::{collections::BTreeMap, path::Path},
    syn1 as syn,
};

fn s<T: ToTokens>(t: &T) -> String {
    t.to_token_stream().to_string()
}
fn last(p: &syn::TypePath) -> String {
    p.path.segments.last().map(|x| x.ident.to_string()).unwrap_or_default()
}
fn has_attr(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path.segments.last().is_some_and(|x| x.ident == name))
}
fn derives(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().filter(|a| a.path.is_ident("derive")).any(|a| s(&a.tokens).contains(name))
}

/// Anchor's `AnchorSerialize` is Borsh's `BorshSerialize`.
fn borsh(attrs: &[syn::Attribute]) -> bool {
    ["AnchorSerialize", "AnchorDeserialize", "BorshSerialize", "BorshDeserialize"].iter().any(|x| derives(attrs, x))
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
        init_space: false,
        attr: None,
        fields: vec![],
        variants: Some(en.variants.iter().map(|v| (v.ident.to_string(), fields_of(&v.fields))).collect()),
        discriminants: numbers.iter().any(|x| x.is_some()).then_some(numbers),
        own_eq: !derives(&en.attrs, "PartialEq"),
        ordered: derives(&en.attrs, "PartialOrd"),
    }
}

/// `C`, `packed`, `u32` for `#[repr(..)]`, else `zero_copy`, whose macro writes one.
fn repr(attrs: &[syn::Attribute]) -> Option<String> {
    let find = |n: &str| attrs.iter().filter(|a| a.path.is_ident(n)).map(|a| s(&a.tokens).replace(' ', "")).collect::<Vec<_>>();
    let said: Vec<_> = find("repr").iter().map(|x| x[1..x.len() - 1].to_string()).collect();
    let zero_copy = has_attr(attrs, "zero_copy") || find("account").iter().any(|x| x.contains("zero_copy"));
    if said.is_empty() { zero_copy.then(|| "zero_copy".into()) } else { Some(said.join(",")) }
}

/// Refuse the attributes of `what` that are neither inert nor in `known` (`cfg` included).
fn known_attrs(what: &str, attrs: &[syn::Attribute], known: &[&str]) -> anyhow::Result<()> {
    attrs.iter().try_for_each(|a| {
        let name = a.path.segments.last().map(|x| x.ident.to_string()).unwrap_or_default();
        known::attr(what, &name, &format!("{name}{}", a.tokens), known)
    })
}
fn known_fields(what: &str, fields: &syn::Fields, known: &[&str]) -> anyhow::Result<()> {
    fields.iter().try_for_each(|f| known_attrs(&format!("field `{what}.{}`", f.ident.as_ref().map(|x| x.to_string()).unwrap_or_default()), &f.attrs, known))
}

fn seeds(g: &a::ConstraintSeedsGroup) -> Seeds {
    // 0.14: the seeds are passed to `create_program_address` as written (the bump is one of them)
    Seeds { list: Some(g.seeds.iter().map(s).collect()), expr: None, bump: g.bump.as_ref().map(s), has_bump: g.bump.is_some(), program: None }
}

fn constraints(c: &a::ConstraintGroup) -> Vec<Constraint> {
    let mut out = vec![];
    if c.zeroed.is_some() {
        out.push(Constraint::Zeroed);
    }
    if let Some(i) = &c.init {
        let mut args = BTreeMap::new();
        let kind = match &i.kind {
            a::InitKind::Program { owner } => {
                if let Some(o) = owner {
                    args.insert("owner".into(), s(o));
                }
                "program"
            }
            a::InitKind::Token { owner, mint } => {
                args.insert("authority".into(), s(owner));
                args.insert("mint".into(), s(mint));
                "token"
            }
            a::InitKind::Mint { owner, decimals } => {
                args.insert("authority".into(), s(owner));
                args.insert("decimals".into(), s(decimals));
                "mint"
            }
        };
        out.push(Constraint::Init {
            if_needed: false,
            payer: i.payer.as_ref().map(|p| p.to_string()),
            space: i.space.as_ref().map(s),
            seeds: i.seeds.as_ref().map(seeds),
            init_kind: kind.into(),
            args,
        });
    }
    if let Some(sd) = &c.seeds {
        out.push(Constraint::Seeds(seeds(sd)));
    }
    if c.mutable.is_some() {
        out.push(Constraint::Mut { error: None });
    }
    if c.signer.is_some() {
        out.push(Constraint::Signer { error: None });
    }
    for h in &c.has_one {
        out.push(Constraint::HasOne { target: s(&h.join_target), error: None });
    }
    for l in &c.literal {
        out.push(Constraint::Literal { lit: l.lit.value() });
    }
    for r in &c.raw {
        out.push(Constraint::Raw { expr: s(&r.raw), error: None });
    }
    if let Some(o) = &c.owner {
        out.push(Constraint::Owner { owner: s(&o.owner_target), error: None });
    }
    if let Some(r) = &c.rent_exempt {
        out.push(Constraint::RentExempt { enforce: matches!(r, a::ConstraintRentExempt::Enforce) });
    }
    if c.executable.is_some() {
        out.push(Constraint::Executable);
    }
    if let Some(st) = &c.state {
        out.push(Constraint::State { program: st.program_target.to_string() });
    }
    if let Some(x) = &c.close {
        out.push(Constraint::Close { sol_dest: x.sol_dest.to_string() });
    }
    if let Some(x) = &c.address {
        out.push(Constraint::Address { address: s(&x.address), error: None });
    }
    out
}

fn field(af: &a::AccountField) -> Field {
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
            let (kind, inner) = match &f.ty {
                a::Ty::AccountInfo => ("AccountInfo", None),
                a::Ty::ProgramState(_) => ("ProgramState", None),
                a::Ty::CpiState(_) => ("CpiState", None),
                a::Ty::ProgramAccount(t) => ("ProgramAccount", Some(last(&t.account_type_path))),
                a::Ty::Loader(t) => ("Loader", Some(last(&t.account_type_path))),
                a::Ty::CpiAccount(t) => ("CpiAccount", Some(last(&t.account_type_path))),
                a::Ty::Sysvar(t) => ("Sysvar", Some(format!("{t:?}"))),
            };
            Field { name: f.ident.to_string(), kind: kind.into(), inner, boxed: false, optional: false, constraints: constraints(&f.constraints) }
        }
    }
}

fn fields_of(fs: &syn::Fields) -> Vec<Arg> {
    fs.iter()
        .enumerate()
        .map(|(i, f)| Arg { name: f.ident.as_ref().map(|x| x.to_string()).unwrap_or(i.to_string()), ty: s(&f.ty), max_len: None, max_len_src: None })
        .collect()
}

pub fn model(lib_rs: &Path, anchor: &str) -> anyhow::Result<Model> {
    let ctx = a::parser::context::CrateContext::parse(lib_rs)?;
    let mut m = Model { anchor: anchor.into(), parser: "anchor-syn 0.14.0".into(), ..Default::default() };
    for module in ctx.modules() {
        for item in module.items() {
            match item {
                syn::Item::Mod(md) if has_attr(&md.attrs, "program") => {
                    let p = a::parser::program::parse(md.clone()).map_err(|e| anyhow::anyhow!("{e}"))?;
                    m.name = p.name.to_string();
                    let a::Program { state, ixs: _, name: _, program_mod: _, fallback_fn } = &p;
                    if state.is_some() {
                        anyhow::bail!("`{}`: a `#[state]` is not supported", p.name);
                    }
                    if fallback_fn.is_some() {
                        // its fields are private: the module's only function that is no instruction
                        let fns = md.content.iter().flat_map(|c| &c.1).filter_map(|i| if let syn::Item::Fn(f) = i { Some(f) } else { None });
                        let others = fns.filter(|f| p.ixs.iter().all(|ix| ix.ident != f.sig.ident)).collect::<Vec<_>>();
                        let [f] = others[..] else { anyhow::bail!("`{}`: which function is the fallback?", p.name) };
                        known_attrs(&format!("fallback `{}`", f.sig.ident), &f.attrs, &[])?;
                        m.fallback = Some(f.sig.ident.to_string());
                    }
                    for ix in &p.ixs {
                        known_attrs(&format!("instruction `{}`", ix.ident), &ix.raw_method.attrs, known::HANDLER)?;
                        m.instructions.push(Instruction {
                            discriminator: None,
                            name: ix.ident.to_string(),
                            args: ix.args.iter().map(|x| Arg { name: x.name.to_string(), ty: s(&x.raw_arg.ty), max_len: None, max_len_src: None }).collect(),
                            accounts: ix.anchor_ident.to_string(),
                            returns: None,
                        });
                    }
                }
                syn::Item::Mod(md) => {
                    known_attrs(&format!("module `{}`", md.ident), &md.attrs, &["macro_use", "path"])?;
                    m.modules.insert(md.ident.to_string());
                }
                syn::Item::Macro(mc) if mc.mac.path.segments.last().is_some_and(|x| x.ident == "declare_id") => {
                    known_attrs("`declare_id!`", &mc.attrs, &[])?;
                    let lit: syn::LitStr = mc.mac.parse_body()?;
                    if !m.program_id.is_empty() && m.program_id != lit.value() {
                        anyhow::bail!("several `declare_id!`");
                    }
                    m.program_id = lit.value();
                }
                _ => {}
            }
        }
    }
    for st in ctx.structs() {
        if derives(&st.attrs, "Accounts") {
            known_attrs(&format!("accounts struct `{}`", st.ident), &st.attrs, known::ACCOUNTS)?;
            known_fields(&st.ident.to_string(), &st.fields, known::ACCOUNTS_FIELD)?;
            let acc = a::parser::accounts::parse(st).map_err(|e| anyhow::anyhow!("{}: {e}", st.ident))?;
            let ix_args = st.attrs.iter().find(|x| x.path.is_ident("instruction")).map(|x| {
                x.parse_args_with(syn::punctuated::Punctuated::<syn::FnArg, syn::Token![,]>::parse_terminated)
                    .map(|p| p.into_iter().filter_map(|a| match a { syn::FnArg::Typed(t) => Some(Arg { name: s(&t.pat), ty: s(&t.ty), max_len: None, max_len_src: None }), _ => None }).collect())
            }).transpose()?;
            m.accounts.insert(st.ident.to_string(), AccountsStruct { ix_args, origin: None, fields: acc.fields.iter().map(field).collect() });
        } else {
            let attr = ["account", "event", "associated", "state"].iter().find(|n| has_attr(&st.attrs, n)).map(|x| x.to_string());
            if attr.is_some() || borsh(&st.attrs) {
                known_attrs(&format!("type `{}`", st.ident), &st.attrs, known::TYPE)?;
                known_fields(&st.ident.to_string(), &st.fields, known::FIELD)?;
                m.types.push(TypeDef { of: None, namespace: None, discriminator: None, repr: repr(&st.attrs), zero_copy: false, name: st.ident.to_string(), init_space: false, attr, fields: fields_of(&st.fields), variants: None, discriminants: None, own_eq: !derives(&st.attrs, "PartialEq"), ordered: false });
            }
        }
    }
    for en in ctx.enums() {
        if has_attr(&en.attrs, "error") {
            known_attrs(&format!("error enum `{}`", en.ident), &en.attrs, known::ERROR_ENUM)?;
            if m.errors.is_some() || en.attrs.iter().any(|x| x.path.is_ident("error") && !x.tokens.is_empty()) {
                anyhow::bail!("error enum `{}`: a second #[error] enum, or one with arguments, is not supported", en.ident);
            }
            let mut e = en.clone();
            let offset = 300; // 0.14: `#[error]` codes start at ERROR_CODE_OFFSET = 300
            let err = a::parser::error::parse(&mut e, None);
            m.errors = Some(Errors {
                name: en.ident.to_string(),
                offset,
                codes: err.codes.iter().map(|c| ErrorCode { name: c.ident.to_string(), code: offset + c.id, msg: c.msg.clone() }).collect(),
            });
        } else if borsh(&en.attrs) {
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
    Ok(m)
}

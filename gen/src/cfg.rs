//! `#[cfg(..)]` and `#[cfg_attr(..)]`: the parsers read a copy of the sources without what the
//! build leaves out. What the features and the target do not decide stays, and is refused later.

use {
    std::{
        collections::BTreeSet,
        path::{Path, PathBuf},
        sync::atomic::{AtomicUsize, Ordering},
    },
    syn2::{
        self as syn,
        punctuated::Punctuated,
        visit_mut::{self, VisitMut},
        Attribute, Meta, Token,
    },
};

/// The features of the build: those of `extra` and, unless `no_default`, the manifest's `default`,
/// with what they enable; and apart, the features of dependencies (`crate/feature`), no `cfg` here.
pub fn features(manifest: &str, extra: &[String], no_default: bool) -> anyhow::Result<(BTreeSet<String>, BTreeSet<String>)> {
    // as keys of the root table, before any other
    if manifest.lines().take_while(|l| !l.trim_start().starts_with('[')).any(|l| l.starts_with("features.") || l.replace(' ', "").starts_with("features=")) {
        anyhow::bail!("Cargo.toml: the features are not in a [features] table");
    }
    let lines = manifest.lines().map(|l| l.split('#').next().unwrap_or("").trim());
    let (mut table, mut inside) = (String::new(), false);
    for l in lines {
        if l.starts_with('[') && !l.contains(',') && l.ends_with(']') {
            inside = l.replace(' ', "") == "[features]";
        } else if inside {
            table += l;
        }
    }
    // `name = ["a", "b"]`, the array on one line or several
    let quoted = |x: &str| x.split(['"', '\'']).skip(1).step_by(2).map(String::from).collect::<Vec<_>>();
    let enables = |name: &str| {
        let entry = table.split(']').find(|e| e.split_once('=').is_some_and(|(n, _)| n.trim().trim_matches(['"', '\'']) == name));
        entry.and_then(|e| e.split_once('[')).map(|(_, list)| quoted(list)).unwrap_or_default()
    };
    let mut todo = extra.to_vec();
    if !no_default {
        todo.extend(enables("default"));
    }
    let (mut on, mut passed) = (BTreeSet::new(), BTreeSet::new());
    while let Some(f) = todo.pop() {
        if f.contains([':', '/']) {
            passed.insert(f);
        } else if on.insert(f.clone()) {
            todo.extend(enables(&f));
        }
    }
    Ok((on, passed))
}

/// Whether the build satisfies a predicate; `None` when it also depends on something else.
fn holds(p: &Meta, on: &BTreeSet<String>, maybe: &BTreeSet<String>) -> Option<bool> {
    let name = p.path().get_ident()?.to_string();
    match p {
        Meta::List(l) => {
            let args = l.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated).ok()?;
            let args: Vec<_> = args.iter().map(|x| holds(x, on, maybe)).collect();
            // `any` is true, and `all` false, as soon as one argument is
            let settles = name == "any";
            match (name.as_str(), args.as_slice()) {
                ("not", [x]) => x.map(|x| !x),
                ("any" | "all", a) if a.contains(&Some(settles)) => Some(settles),
                ("any" | "all", a) if a.contains(&None) => None,
                ("any" | "all", _) => Some(!settles),
                _ => None,
            }
        }
        Meta::NameValue(nv) => {
            let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(v), .. }) = &nv.value else { return None };
            match name.as_str() {
                "feature" => Some(on.contains(&v.value())).filter(|on| *on || !maybe.contains(&v.value())),
                "target_os" => Some(v.value() == "solana"),
                _ => None,
            }
        }
        Meta::Path(_) => ["test", "doc", "doctest", "unix", "windows"].contains(&name.as_str()).then_some(false),
    }
}

struct Strip<'a>(&'a BTreeSet<String>, &'a BTreeSet<String>);

impl Strip<'_> {
    /// The attribute as the build sees it: none or several; `None` when its element is left out.
    fn attribute(&self, a: Attribute) -> Option<Vec<Attribute>> {
        if a.path().is_ident("cfg") {
            return match a.parse_args::<Meta>().ok().and_then(|p| holds(&p, self.0, self.1)) {
                Some(true) => Some(vec![]),
                Some(false) => None,
                None => Some(vec![a]),
            };
        }
        if a.path().is_ident("cfg_attr") {
            let args = a.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated).map(|x| x.into_iter().collect::<Vec<_>>()).unwrap_or_default();
            return match args.first().and_then(|p| holds(p, self.0, self.1)) {
                Some(true) => {
                    let each: Option<Vec<_>> = args.into_iter().skip(1).map(|meta| self.attribute(Attribute { meta, ..a.clone() })).collect();
                    each.map(|x| x.concat())
                }
                Some(false) => Some(vec![]),
                None => Some(vec![a]),
            };
        }
        Some(vec![a])
    }

    /// Whether the element of these attributes is in the build; they are rewritten if so.
    fn keep(&self, attrs: &mut Vec<Attribute>) -> bool {
        let seen: Option<Vec<_>> = attrs.iter().map(|a| self.attribute(a.clone())).collect();
        seen.map(|x| *attrs = x.concat()).is_some()
    }

    fn items(&self, items: &mut Vec<syn::Item>) {
        use syn::Item::*;
        items.retain_mut(|i| match i {
            Const(syn::ItemConst { attrs, .. })
            | Enum(syn::ItemEnum { attrs, .. })
            | ExternCrate(syn::ItemExternCrate { attrs, .. })
            | Fn(syn::ItemFn { attrs, .. })
            | ForeignMod(syn::ItemForeignMod { attrs, .. })
            | Impl(syn::ItemImpl { attrs, .. })
            | Macro(syn::ItemMacro { attrs, .. })
            | Mod(syn::ItemMod { attrs, .. })
            | Static(syn::ItemStatic { attrs, .. })
            | Struct(syn::ItemStruct { attrs, .. })
            | Trait(syn::ItemTrait { attrs, .. })
            | TraitAlias(syn::ItemTraitAlias { attrs, .. })
            | Type(syn::ItemType { attrs, .. })
            | Union(syn::ItemUnion { attrs, .. })
            | Use(syn::ItemUse { attrs, .. }) => self.keep(attrs),
            _ => true,
        });
    }

    fn list<T, P: Default>(&self, list: &mut Punctuated<T, P>, attrs: impl Fn(&mut T) -> &mut Vec<Attribute>) {
        *list = std::mem::take(list).into_iter().filter_map(|mut x| self.keep(attrs(&mut x)).then_some(x)).collect();
    }
}

impl VisitMut for Strip<'_> {
    fn visit_file_mut(&mut self, f: &mut syn::File) {
        if !self.keep(&mut f.attrs) {
            (f.attrs, f.items) = (vec![], vec![]);
        }
        self.items(&mut f.items);
        visit_mut::visit_file_mut(self, f);
    }
    fn visit_item_mod_mut(&mut self, m: &mut syn::ItemMod) {
        if let Some((_, items)) = &mut m.content {
            self.items(items);
        }
        visit_mut::visit_item_mod_mut(self, m);
    }
    fn visit_item_impl_mut(&mut self, i: &mut syn::ItemImpl) {
        i.items.retain_mut(|x| match x {
            syn::ImplItem::Const(syn::ImplItemConst { attrs, .. })
            | syn::ImplItem::Fn(syn::ImplItemFn { attrs, .. })
            | syn::ImplItem::Type(syn::ImplItemType { attrs, .. })
            | syn::ImplItem::Macro(syn::ImplItemMacro { attrs, .. }) => self.keep(attrs),
            _ => true,
        });
        visit_mut::visit_item_impl_mut(self, i);
    }
    fn visit_item_enum_mut(&mut self, e: &mut syn::ItemEnum) {
        // `#[error_code]` numbers the variants before the compiler drops any: the model refuses a `cfg` there
        if !e.attrs.iter().any(|a| a.path().segments.last().is_some_and(|x| x.ident == "error_code")) {
            self.list(&mut e.variants, |v| &mut v.attrs);
            visit_mut::visit_item_enum_mut(self, e);
        }
    }
    fn visit_fields_named_mut(&mut self, f: &mut syn::FieldsNamed) {
        self.list(&mut f.named, |x| &mut x.attrs);
    }
    fn visit_fields_unnamed_mut(&mut self, f: &mut syn::FieldsUnnamed) {
        self.list(&mut f.unnamed, |x| &mut x.attrs);
    }
    fn visit_signature_mut(&mut self, f: &mut syn::Signature) {
        self.list(&mut f.inputs, |x| match x {
            syn::FnArg::Typed(t) => &mut t.attrs,
            syn::FnArg::Receiver(r) => &mut r.attrs,
        });
    }
    fn visit_block_mut(&mut self, _: &mut syn::Block) {}
}

/// A file as the build compiles it, its tokens where they were.
pub fn parsed(source: &str, on: &BTreeSet<String>, maybe: &BTreeSet<String>) -> syn::Result<syn::File> {
    let mut file = syn::parse_file(source)?;
    Strip(on, maybe).visit_file_mut(&mut file);
    Ok(file)
}

fn stripped(source: &str, on: &BTreeSet<String>, maybe: &BTreeSet<String>) -> syn::Result<String> {
    Ok(quote::ToTokens::to_token_stream(&parsed(source, on, maybe)?).to_string())
}

/// A copy of the crate's `src`, in a directory of its own until it is dropped.
pub struct Sources(pub PathBuf);

impl Sources {
    /// `maybe`: features another crate may turn on; what they decide keeps its `cfg`.
    pub fn of(src: &Path, on: &BTreeSet<String>, maybe: &BTreeSet<String>) -> anyhow::Result<Self> {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let out = Self(std::env::temp_dir().join(format!("s2l-model-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed))));
        copy(src, &out.0, on, maybe)?;
        Ok(out)
    }
}

impl Drop for Sources {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path, on: &BTreeSet<String>, maybe: &BTreeSet<String>) -> anyhow::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from).map_err(|e| anyhow::anyhow!("{}: {e}", from.display()))? {
        let (p, to) = (e.as_ref().unwrap().path(), to.join(e?.file_name()));
        if p.is_dir() {
            copy(&p, &to, on, maybe)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            let source = std::fs::read_to_string(&p)?;
            // a file the parsers cannot read either is theirs to report, if the crate uses it
            std::fs::write(&to, stripped(&source, on, maybe).unwrap_or(source))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn features_of_the_build() {
        let toml = "[package]\nname = \"p\"\n[features]\ndefault = [\n  \"mainnet\", # the usual\n  \"dep:x\",\n]\nmainnet = [\"limits\", \"anchor-lang/init-if-needed\"]\nlimits = []\n\"dev-net\" = ['limits']\n\n[dependencies]\nlimits = [\"no\"]\n";
        assert_eq!(features(toml, &[], false).unwrap(), (on(&["mainnet", "limits"]), on(&["dep:x", "anchor-lang/init-if-needed"])));
        assert_eq!(features(toml, &["dev-net".into()], true).unwrap(), (on(&["dev-net", "limits"]), on(&[])));
        assert_eq!(features("[package]\nname = \"p\"\n", &[], false).unwrap(), (on(&[]), on(&[])));
        assert!(features("features = { default = [\"a\"] }\n", &[], false).is_err());
        // those of a dependency are not the crate's
        assert_eq!(features("[features]\ndefault = [\"a\"]\n[dependencies.x]\nfeatures = [\"b\"]\n", &[], false).unwrap(), (on(&["a"]), on(&[])));
    }

    #[test]
    fn predicates() {
        let on = on(&["a"]);
        for (p, v) in [
            ("feature = \"a\"", Some(true)),
            ("feature = \"b\"", Some(false)),
            ("not(feature = \"b\")", Some(true)),
            ("all(feature = \"a\", not(test))", Some(true)),
            ("all(feature = \"b\", target_arch = \"bpf\")", Some(false)),
            ("all(feature = \"a\", target_arch = \"bpf\")", None),
            ("any(feature = \"a\", debug_assertions)", Some(true)),
            ("any(feature = \"b\", debug_assertions)", None),
            ("any()", Some(false)),
            ("all()", Some(true)),
            ("target_os = \"solana\"", Some(true)),
            ("not(target_os = \"linux\")", Some(true)),
        ] {
            assert_eq!(holds(&syn::parse_str(p).unwrap(), &on, &BTreeSet::new()), v, "{p}");
        }
        // another crate may turn it on
        assert_eq!(holds(&syn::parse_str("feature = \"b\"").unwrap(), &on, &["b".to_string()].into()), None);
    }

    #[test]
    fn what_the_build_leaves_out() {
        let same = |a: &str, b: &str| assert_eq!(stripped(a, &on(&["a"]), &on(&[])).unwrap(), stripped(b, &on(&[]), &on(&[])).unwrap(), "{a}");
        same("#[cfg(feature = \"a\")] const X: u8 = 1; #[cfg(not(feature = \"a\"))] const X: u8 = 2;", "const X: u8 = 1;");
        same("#[cfg(test)] mod tests { use super::*; } mod a { #[cfg(feature = \"b\")] fn f() {} }", "mod a {}");
        same("struct S { #[cfg(feature = \"b\")] a: u8, #[cfg(feature = \"a\")] #[x] b: u8 }", "struct S { #[x] b: u8 }");
        same("struct S(#[cfg(feature = \"b\")] u8, u16);", "struct S(u16);");
        same("enum E { A, #[cfg(feature = \"b\")] B, C }", "enum E { A, C }");
        same("impl S { #[cfg(feature = \"b\")] const N: u8 = 1; fn f(#[cfg(feature = \"b\")] x: u8) {} }", "impl S { fn f() {} }");
        same("#[cfg_attr(feature = \"a\", x, cfg_attr(feature = \"b\", y), z(1))] #[cfg_attr(feature = \"b\", w)] struct S;", "#[x] #[z(1)] struct S;");
        same("#[cfg_attr(feature = \"a\", cfg(feature = \"b\"))] struct S;", "");
        same("#![cfg(feature = \"b\")] struct S;", "");
        // not decided, or not the compiler's to number: left as it is
        for x in ["#[cfg(debug_assertions)] struct S;", "#[error_code] enum E { #[cfg(feature = \"b\")] A, B }"] {
            assert_eq!(stripped(x, &on(&["a"]), &on(&[])).unwrap(), quote::ToTokens::to_token_stream(&syn::parse_file(x).unwrap()).to_string());
        }
    }
}

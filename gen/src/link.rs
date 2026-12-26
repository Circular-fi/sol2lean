//! What a program takes from the crates it depends on by a path: types, constants, short
//! functions, error enums, program types. Each name is resolved as the compiler does (items, `use`,
//! re-exports, globs, visibility); what a modelled item names is copied next to the program's items,
//! under a name of its own. A name of any other crate is left as it is, for the generator to refuse.

use {
    crate::{anchor_feature::{dependencies, User}, cfg, known::{followed, OWN}, v12},
    proc_macro2::{Group, Ident, Span, TokenStream, TokenTree},
    quote::ToTokens,
    std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, rc::Rc},
    syn2 as syn,
    syn::visit_mut::{self, VisitMut},
};

type Names = Vec<String>;

/// The names the generator gives a meaning to: never those of a copied item.
const RESERVED: &[&str] = &["Pubkey", "Address", "String", "Vec", "Option", "Box", "Some", "None", "ID", "id", "INIT_SPACE", "DISCRIMINATOR", UNREAD];
/// And those of its account and program types.
const BUILTIN: &[&str] = &["Mint", "TokenAccount", "TokenInterface", "ProgramData", "Clock", "Rent", "System", "Token", "Token2022", "AssociatedToken", "Metadata", "Memo"];

/// And its functions.
const FUNCTIONS: &[&str] = &["get_associated_token_address", "get_associated_token_address_with_program_id"];

/// And the constants of Solana's crates.
const VALUES: &[&str] = &["HASH_BYTES", "LAMPORTS_PER_SOL", "MAX_SEEDS", "MAX_SEED_LEN", "PUBKEY_BYTES", "SECP256K1_PUBLIC_KEY_LENGTH", "SECP256K1_SIGNATURE_LENGTH"];

/// And their hashes: `solana_program::hash::hash`, `keccak::hashv`, `solana_sha256_hasher::hash`.
fn is_hash(path: &[String]) -> bool {
    matches!(path, [krate, .., last] if (krate == "anchor_lang" || krate.starts_with("solana_")) && (last == "hash" || last == "hashv"))
}

/// Before a name the generator must not take for one it knows: it comes from a crate that is not read,
/// or its item is not carried by the model.
const UNREAD: &str = "another_crate";

/// Anchor's macros know these by their name, whatever else has it.
const WRAPPERS: &[&str] = &["Account", "AccountInfo", "AccountLoader", "Interface", "InterfaceAccount", "LazyAccount", "Program", "Signer", "SystemAccount", "Sysvar", "UncheckedAccount"];

/// And these give what they hold for the methods they do not have.
const POINTERS: &[&str] = &["Arc", "Box", "Rc", "Ref", "RefMut"];

/// The methods a `Pubkey` has: a trait of the program with one of these names is not asked.
const PUBKEY_METHODS: &[&str] = &["as_array", "as_ref", "borrow", "clone", "cmp", "eq", "fmt", "from", "hash", "into", "is_on_curve", "key", "log", "ne", "partial_cmp", "to_bytes", "to_owned", "to_string", "try_from", "try_into"];

fn reserved(name: &str) -> bool {
    RESERVED.contains(&name) || BUILTIN.contains(&name) || FUNCTIONS.contains(&name)
}

/// Whether the generator can take a type of this crate for the one it knows under the same name.
fn trusted(krate: &str) -> bool {
    // `solana_hash_512::HASH_BYTES` is not the 32 of the others
    ["anchor_", "solana_", "spl_"].iter().any(|x| krate.starts_with(x)) && krate != "solana_hash_512" || ["std", "core", "alloc", "mpl_token_metadata"].contains(&krate)
}

fn is_id(path: &[String]) -> bool {
    path.last().is_some_and(|x| x == "ID" || x == "id")
}

/// A value the generator knows by its name: an id, a sysvar's `get`, or a function of `anchor-spl`.
fn is_known(path: &[String]) -> bool {
    let sysvar = matches!(path, [.., of, get] if get == "get" && ["Clock", "Rent"].contains(&of.as_str()));
    is_id(path) || sysvar || path.last().is_some_and(|x| FUNCTIONS.contains(&x.as_str()))
}

/// What the generator knows by its whole path: a hash, a discriminator or a size of SPL's interfaces.
fn is_told(path: &[String]) -> bool {
    is_hash(path) || path[0].starts_with("spl_") && matches!(path, [.., of, last] if last == "SPL_DISCRIMINATOR_SLICE" || of == "ExtraAccountMetaList" && last == "size_of")
}

/// The integer that a name of Solana's clock stands for: `anchor_lang::solana_program::clock::Slot`.
fn clock_number(path: &[String]) -> Option<syn::Type> {
    let [krate, .., of, name] = path else { return None };
    match name.as_str() {
        _ if !trusted(krate) || of != "clock" && of != "solana_clock" => None,
        "Slot" | "Epoch" => Some(syn::parse_quote!(u64)),
        "UnixTimestamp" => Some(syn::parse_quote!(i64)),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Space {
    Type,
    Value,
}

/// One name a `use` binds (`None`: a glob) and the path it stands for.
struct Use {
    name: Option<String>,
    path: Names,
    root: bool,
    public: bool,
    decided: bool,
}

struct Module {
    items: Vec<syn::Item>,
    /// how many of them the source has: the others are what its macros declare
    written: usize,
    uses: Vec<Use>,
    /// what its `use path::*` name, by their index in `uses`
    globs: BTreeMap<usize, Def>,
}

struct Crate {
    name: String,
    modules: BTreeMap<Names, Module>,
    /// the dependencies read here, by the name the source gives them
    linked: BTreeMap<String, usize>,
    others: BTreeSet<String>,
}

/// What a path names.
#[derive(Clone)]
enum Def {
    Module(usize, Names),
    /// an item, by its index in its module
    Item(usize, Names, usize),
    Variant(usize, Names, usize, String),
    /// an item of a crate that is not read, by its path from that crate
    Elsewhere(Names),
}

/// The type of the model that has the methods the program gives to `[u8]` and `&[u8]`.
const BYTES: &str = "s2l_bytes";

/// The type an `impl` is for.
#[derive(Clone, PartialEq)]
enum Of {
    Item(usize, Names, usize),
    Pubkey,
    /// `[u8]`, `&[u8]`
    Bytes,
    /// what the methods of any type are looked for in first: `Account<T>`, `&T`, a `T: Trait`, an alias
    Around,
    Other,
}

/// The `impl` of a trait: where it is, and the trait when it is read.
struct Block<'a> {
    of: Of,
    at: (usize, &'a Names),
    item: &'a syn::ItemImpl,
    of_trait: Option<(usize, Names, &'a syn::ItemTrait)>,
}

#[derive(Default)]
pub struct Links {
    /// the copied types: their crate, their name there, and for a `#[account]` the constant of its owner
    pub types: BTreeMap<String, (String, String, Option<String>)>,
    /// the types `Program<'info, T>` takes: the expression of their id
    pub programs: BTreeMap<String, String>,
}

fn has(attrs: &[syn::Attribute], names: &[&str]) -> bool {
    attrs.iter().any(|a| a.path().segments.last().is_some_and(|x| names.iter().any(|n| x.ident == n)))
}
fn derives(attrs: &[syn::Attribute], names: &[&str]) -> bool {
    attrs.iter().filter(|a| a.path().is_ident("derive")).any(|a| names.iter().any(|n| a.meta.to_token_stream().to_string().contains(n)))
}
/// A type the model describes.
fn modelled(attrs: &[syn::Attribute]) -> bool {
    has(attrs, &["account", "event", "zero_copy", "error_code"]) || derives(attrs, &["AnchorSerialize", "AnchorDeserialize", "BorshSerialize", "BorshDeserialize"])
}
fn uses_of(items: &[syn::Item]) -> Vec<Use> {
    fn walk(t: &syn::UseTree, at: &Names, u: &syn::ItemUse, out: &mut Vec<Use>) {
        let mut leaf = |name: Option<String>, path: Names| {
            out.push(Use { name, path, root: u.leading_colon.is_some(), public: matches!(u.vis, syn::Visibility::Public(_)), decided: !has(&u.attrs, &["cfg"]) });
        };
        let to = |x: &syn::Ident| if x == "self" { at.clone() } else { [at.clone(), vec![x.to_string()]].concat() };
        match t {
            syn::UseTree::Path(p) => walk(&p.tree, &to(&p.ident), u, out),
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| walk(t, at, u, out)),
            syn::UseTree::Glob(_) => leaf(None, at.clone()),
            syn::UseTree::Name(x) => leaf(to(&x.ident).last().cloned(), to(&x.ident)),
            syn::UseTree::Rename(x) => leaf(Some(x.rename.to_string()), to(&x.ident)),
        }
    }
    let mut out = vec![];
    for i in items {
        if let syn::Item::Use(u) = i {
            // `use self::a::B`: `self` is the module only at the head of the path
            let (head, tree) = match &u.tree {
                syn::UseTree::Path(p) if p.ident == "self" => (vec!["self".to_string()], &*p.tree),
                t => (vec![], t),
            };
            walk(tree, &head, u, &mut out);
        }
    }
    out
}

impl Crate {
    fn read(name: String, lib: &Path, program: bool) -> anyhow::Result<Self> {
        let mut found = vec![];
        let source = std::fs::read_to_string(lib).map_err(|e| anyhow::anyhow!("{}: {e}", lib.display()))?;
        v12::modules(lib, "crate", syn::parse_file(&source)?.items, &mut found)?;
        let mut modules = BTreeMap::new();
        for (path, mut items) in found {
            let path: Names = if path == "crate" { vec![] } else { path.split("::").map(String::from).collect() };
            let mut more = vec![];
            for i in &items {
                match i {
                    // what `declare_id!` declares
                    syn::Item::Macro(m) if m.mac.path.segments.last().is_some_and(|x| x.ident == "declare_id") => {
                        let (id, attrs) = (&m.mac.tokens, &m.attrs);
                        let id = if syn::parse2::<syn::LitStr>(id.clone()).is_ok() { quote::quote!(pubkey!(#id)) } else { id.clone() };
                        more.extend([syn::parse2(quote::quote!(#(#attrs)* pub const ID: Pubkey = #id;))?, syn::parse2(quote::quote!(#(#attrs)* pub fn id() -> Pubkey { ID }))?]);
                    }
                    // and `#[program]`: `program::Name`, whose id is the crate's
                    syn::Item::Mod(m) if !program && has(&m.attrs, &["program"]) => {
                        let name = Ident::new(&camel(&m.ident.to_string()), Span::call_site());
                        let items = vec![syn::parse2(quote::quote!(pub struct #name;))?, syn::parse2(quote::quote!(impl anchor_lang::Id for #name { fn id() -> Pubkey { crate::ID } }))?];
                        modules.insert([path.clone(), vec!["program".into()]].concat(), Module { uses: vec![], globs: BTreeMap::new(), written: items.len(), items });
                        more.push(syn::parse2(quote::quote!(pub mod program {}))?);
                    }
                    _ => {}
                }
            }
            let written = items.len();
            items.extend(more);
            modules.insert(path, Module { uses: uses_of(&items), globs: BTreeMap::new(), written, items });
        }
        Ok(Self { name, modules, linked: BTreeMap::new(), others: BTreeSet::new() })
    }
}

/// `my_program` → `MyProgram`, as `#[program]` names its type (heck's upper camel case of a snake case name).
fn camel(x: &str) -> String {
    x.split('_').map(|w| w.chars().next().map(|c| c.to_uppercase().to_string() + &w[c.len_utf8()..]).unwrap_or_default()).collect()
}

struct World(Vec<Crate>);

type Seen = BTreeSet<(usize, Names, String, Space, bool)>;

impl World {
    /// Where the globs lead: a path may start with a name that another glob brings, so until none is new.
    fn globs(mut self) -> Self {
        loop {
            let mut found = vec![];
            for (c, m, x) in self.0.iter().enumerate().flat_map(|(c, x)| x.modules.iter().map(move |(m, x)| (c, m, x))) {
                for (i, u) in x.uses.iter().enumerate().filter(|(i, u)| u.name.is_none() && !x.globs.contains_key(i)) {
                    found.extend(self.find(c, m, &u.path, u.root, Space::Type).map(|d| (c, m.clone(), i, d)));
                }
            }
            if found.is_empty() {
                return self;
            }
            for (c, m, i, d) in found {
                self.0[c].modules.get_mut(&m).unwrap().globs.insert(i, d);
            }
        }
    }

    /// An item the model does not have already: of another crate, or of a macro.
    fn is_new(&self, c: usize, m: &Names, i: usize) -> bool {
        c > 0 || i >= self.0[c].modules[m].written
    }

    /// `ID` or `id` of the program, which the generator knows.
    fn is_own_id(&self, c: usize, m: &Names, i: usize) -> bool {
        c == 0 && m.is_empty() && i >= self.0[0].modules[m].written
    }

    /// Whether a name that is nowhere to be found in this module can be of any crate: a glob of one that
    /// is not read, and not trusted.
    fn open(&self, c: usize, m: &Names, seen: &mut BTreeSet<(usize, Names)>) -> bool {
        let module = &self.0[c].modules[m];
        seen.insert((c, m.clone()))
            && module.uses.iter().enumerate().filter(|(_, u)| u.name.is_none()).any(|(i, _)| match module.globs.get(&i) {
                Some(Def::Elsewhere(p)) => !trusted(&p[0]),
                Some(Def::Module(c2, m2)) => self.open(*c2, m2, seen),
                Some(_) => false,
                None => true,
            })
    }

    fn item(&self, c: usize, m: &Names, i: usize) -> &syn::Item {
        &self.0[c].modules[m].items[i]
    }

    /// The name `name` of a module. `outside`: seen from another crate, which only sees what is `pub`.
    fn lookup(&self, c: usize, m: &Names, name: &str, space: Space, outside: bool, seen: &mut Seen) -> Option<Def> {
        if !seen.insert((c, m.clone(), name.into(), space, outside)) {
            return None;
        }
        let module = self.0[c].modules.get(m)?;
        let elsewhere = || Def::Elsewhere([vec![self.0[c].name.clone()], m.clone(), vec![name.into()]].concat());
        for (i, item) in module.items.iter().enumerate() {
            let (ident, vis, of) = match item {
                syn::Item::Struct(x) => (&x.ident, &x.vis, Space::Type),
                syn::Item::Enum(x) => (&x.ident, &x.vis, Space::Type),
                syn::Item::Type(x) => (&x.ident, &x.vis, Space::Type),
                syn::Item::Union(x) => (&x.ident, &x.vis, Space::Type),
                syn::Item::Trait(x) => (&x.ident, &x.vis, Space::Type),
                syn::Item::Mod(x) => (&x.ident, &x.vis, Space::Type),
                syn::Item::Const(x) => (&x.ident, &x.vis, Space::Value),
                syn::Item::Static(x) => (&x.ident, &x.vis, Space::Value),
                syn::Item::Fn(x) => (&x.sig.ident, &x.vis, Space::Value),
                _ => continue,
            };
            if ident == name && of == space && (!outside || matches!(vis, syn::Visibility::Public(_))) {
                return Some(match item {
                    syn::Item::Mod(x) if has(&x.attrs, &["cfg"]) => elsewhere(), // not known to be there
                    syn::Item::Mod(_) => Def::Module(c, [m.clone(), vec![name.into()]].concat()),
                    _ => Def::Item(c, m.clone(), i),
                });
            }
        }
        let visible = |u: &&Use| !outside || u.public;
        for u in module.uses.iter().filter(visible).filter(|u| u.name.as_deref() == Some(name)) {
            match self.resolve(c, m, &u.path, u.root, space, seen) {
                Some(_) if !u.decided => return Some(elsewhere()),
                None => {}
                found => return found,
            }
        }
        for (u, to) in module.globs.iter().map(|(i, to)| (&module.uses[*i], to)).filter(|(u, _)| visible(u)) {
            let found = match to {
                Def::Module(c2, m2) => self.lookup(*c2, m2, name, space, outside || *c2 != c, seen),
                Def::Item(c2, m2, i) => match self.item(*c2, m2, *i) {
                    syn::Item::Enum(e) if space == Space::Value && e.variants.iter().any(|v| v.ident == name) => Some(Def::Variant(*c2, m2.clone(), *i, name.into())),
                    _ => None,
                },
                _ => None, // a crate that is not read: what it exports is not known
            };
            if found.is_some() {
                return if u.decided { found } else { Some(elsewhere()) };
            }
        }
        None
    }

    /// The path `path` written in module `m` of crate `c`; `root`: with `::` before it.
    fn resolve(&self, c: usize, m: &Names, path: &[String], root: bool, space: Space, seen: &mut Seen) -> Option<Def> {
        let krate = |name: &str| match self.0[c].linked.get(name) {
            Some(i) => Some(Def::Module(*i, vec![])),
            None if root || self.0[c].others.contains(name) || ["std", "core", "alloc"].contains(&name) => Some(Def::Elsewhere(vec![name.into()])),
            None => None,
        };
        let (mut def, mut i) = match path.first()?.as_str() {
            name if root => (krate(name)?, 1),
            "crate" => (Def::Module(c, vec![]), 1),
            "self" | "super" => {
                let (mut at, mut i) = (m.clone(), 0);
                while path.get(i).is_some_and(|x| x == "super" || x == "self" && i == 0) {
                    if path[i] == "super" {
                        at.pop()?;
                    }
                    i += 1;
                }
                (Def::Module(c, at), i)
            }
            name => {
                let of = if path.len() == 1 { space } else { Space::Type };
                (self.lookup(c, m, name, of, false, seen).or_else(|| if of == Space::Type { krate(name) } else { None })?, 1)
            }
        };
        while i < path.len() {
            let of = if i + 1 == path.len() { space } else { Space::Type };
            def = match def {
                Def::Module(c2, m2) => self.lookup(c2, &m2, &path[i], of, c2 != c, seen)?,
                Def::Elsewhere(p) => Def::Elsewhere([p, vec![path[i].clone()]].concat()),
                Def::Item(c2, m2, k) => match self.item(c2, &m2, k) {
                    syn::Item::Enum(e) if i + 1 == path.len() && e.variants.iter().any(|v| v.ident == path[i]) => Def::Variant(c2, m2, k, path[i].clone()),
                    _ => return None,
                },
                Def::Variant(..) => return None,
            };
            i += 1;
        }
        Some(def)
    }

    fn find(&self, c: usize, m: &Names, path: &[String], root: bool, space: Space) -> Option<Def> {
        self.resolve(c, m, path, root, space, &mut Seen::new())
    }

    /// The `impl` blocks of the item (of the trait `of`): their module, and the block.
    fn impls<'a>(&'a self, c: usize, m: &'a Names, i: usize, of: Option<&'a str>) -> impl Iterator<Item = (&'a Names, &'a syn::ItemImpl)> + 'a {
        self.0[c].modules.iter().flat_map(|(at, x)| x.items.iter().map(move |i| (at, i))).filter_map(move |(at, item)| {
            let syn::Item::Impl(x) = item else { return None };
            if x.trait_.as_ref().and_then(|t| t.1.segments.last()).map(|s| s.ident.to_string()).as_deref() != of {
                return None;
            }
            let syn::Type::Path(tp) = &*x.self_ty else { return None };
            let same = matches!(self.find(c, at, &names(&tp.path), tp.path.leading_colon.is_some(), Space::Type), Some(Def::Item(c2, m2, k)) if (c2, &m2, k) == (c, m, i));
            same.then_some((at, x))
        })
    }

    /// The `impl` blocks of traits, of every crate.
    fn blocks(&self) -> Vec<Block<'_>> {
        let all = self.0.iter().enumerate().flat_map(|(c, x)| x.modules.iter().flat_map(move |(m, x)| x.items.iter().map(move |i| (c, m, i))));
        all.filter_map(|(c, m, i)| {
            let syn::Item::Impl(item) = i else { return None };
            let path = &item.trait_.as_ref()?.1;
            let of_trait = match self.find(c, m, &names(path), path.leading_colon.is_some(), Space::Type) {
                Some(Def::Item(c2, m2, k)) => if let syn::Item::Trait(t) = self.item(c2, &m2, k) { Some((c2, m2, t)) } else { None },
                _ => None,
            };
            Some(Block { of: self.type_of(c, m, item), at: (c, m), item, of_trait })
        }).collect()
    }

    fn type_of(&self, c: usize, m: &Names, x: &syn::ItemImpl) -> Of {
        let slice = if let syn::Type::Reference(syn::TypeReference { mutability: None, elem, .. }) = &*x.self_ty { elem } else { &x.self_ty };
        if matches!(&**slice, syn::Type::Slice(s) if s.elem.to_token_stream().to_string() == "u8") {
            return Of::Bytes;
        }
        let tp = match &*x.self_ty {
            syn::Type::Path(tp) if tp.qself.is_none() => tp,
            syn::Type::Path(_) | syn::Type::Reference(_) | syn::Type::Macro(_) => return Of::Around,
            _ => return Of::Other,
        };
        let path = names(&tp.path);
        if path.len() == 1 && x.generics.type_params().any(|t| t.ident == path[0]) {
            return Of::Around;
        }
        let last = path[path.len() - 1].as_str();
        match self.find(c, m, &path, tp.path.leading_colon.is_some(), Space::Type) {
            Some(Def::Item(c2, m2, k)) => match self.item(c2, &m2, k) {
                syn::Item::Struct(_) | syn::Item::Enum(_) => Of::Item(c2, m2, k),
                _ => Of::Around,
            },
            _ if WRAPPERS.contains(&last) || POINTERS.contains(&last) => Of::Around,
            Some(Def::Elsewhere(p)) if !trusted(&p[0]) => Of::Other,
            _ if last == "Pubkey" => Of::Pubkey,
            _ => Of::Other,
        }
    }

    /// The id of a type for `Program<'info, T>`: the body of its `Id::id`, and the module it is in.
    fn program_id(&self, c: usize, m: &Names, i: usize) -> Option<(Names, syn::Expr)> {
        self.impls(c, m, i, Some("Id")).find_map(|(at, x)| {
            x.items.iter().find_map(|f| match f {
                syn::ImplItem::Fn(f) if f.sig.ident == "id" => match f.block.stmts.as_slice() {
                    [syn::Stmt::Expr(e, None)] => Some((at.clone(), e.clone())),
                    _ => None,
                },
                _ => None,
            })
        })
    }
}

impl Block<'_> {
    /// Its functions and constants, those of the trait that it does not write too: with their crate and module.
    fn members(&self) -> Vec<(String, (usize, Names), syn::ImplItem)> {
        let name = |i: &syn::ImplItem| match i {
            syn::ImplItem::Fn(f) => Some(f.sig.ident.to_string()),
            syn::ImplItem::Const(k) => Some(k.ident.to_string()),
            _ => None,
        };
        let own: Vec<_> = self.item.items.iter().filter_map(|i| Some((name(i)?, (self.at.0, self.at.1.clone()), i.clone()))).collect();
        let Some((c, m, of)) = &self.of_trait else { return own };
        let given = of.items.iter().filter_map(|i| Some(match i {
            syn::TraitItem::Fn(f) => {
                let (attrs, sig, block) = (&f.attrs, &f.sig, f.default.as_ref()?);
                syn::parse_quote!(#(#attrs)* #sig #block)
            }
            syn::TraitItem::Const(k) => {
                let (attrs, ident, ty, e) = (&k.attrs, &k.ident, &k.ty, &k.default.as_ref()?.1);
                syn::parse_quote!(#(#attrs)* const #ident: #ty = #e;)
            }
            _ => return None,
        }));
        let given: Vec<_> = given.filter_map(|i| Some((name(&i)?, (*c, m.clone()), i))).filter(|x| own.iter().all(|y| x.0 != y.0)).collect();
        own.into_iter().chain(given).collect()
    }
}

fn identifiers(t: TokenStream, out: &mut BTreeSet<String>) {
    for t in t {
        match t {
            TokenTree::Group(g) => identifiers(g.stream(), out),
            TokenTree::Ident(i) => { out.insert(i.to_string()); }
            _ => {}
        }
    }
}

/// The names in the constraints of these items, and in the functions and the constants of these names.
fn reached<'a>(items: impl Iterator<Item = &'a syn::Item>) -> BTreeSet<String> {
    // what is called without a word of it
    let (mut out, mut bodies) = (["deref", "as_ref", "index"].map(String::from).into(), vec![]);
    let mut body = |name: &Ident, t: TokenStream| {
        let mut of = BTreeSet::new();
        identifiers(t, &mut of);
        bodies.push((name.to_string(), of));
    };
    for i in items {
        match i {
            syn::Item::Struct(x) if derives(&x.attrs, &["Accounts"]) => x.attrs.iter().chain(x.fields.iter().flat_map(|f| &f.attrs)).for_each(|a| identifiers(a.meta.to_token_stream(), &mut out)),
            syn::Item::Fn(f) if followed(&f.block) => body(&f.sig.ident, f.block.to_token_stream()),
            syn::Item::Const(k) => body(&k.ident, k.expr.to_token_stream()),
            syn::Item::Impl(x) => for i in &x.items {
                match i {
                    syn::ImplItem::Fn(f) if x.trait_.is_none() && followed(&f.block) => body(&f.sig.ident, f.block.to_token_stream()),
                    syn::ImplItem::Const(k) => body(&k.ident, k.expr.to_token_stream()),
                    _ => {}
                }
            },
            _ => {}
        }
    }
    loop {
        let before = out.len();
        bodies.retain(|(name, of)| !out.contains(name) || { out.extend(of.iter().cloned()); false });
        if out.len() == before {
            return out;
        }
    }
}

/// `f`, or a function of this name that the model says it cannot carry.
fn carried(f: &syn::ImplItemFn, sure: bool) -> syn::ImplItemFn {
    let name = &f.sig.ident;
    if sure && followed(&f.block) { f.clone() } else { syn::parse_quote!(fn #name() { loop {}; }) }
}

fn names(p: &syn::Path) -> Names {
    p.segments.iter().map(|x| x.ident.to_string()).collect()
}

struct Linker {
    world: Rc<World>,
    /// the name of each item copied, and of the types only named in a path (`T::LEN`)
    copied: BTreeMap<(usize, Names, usize), Option<String>>,
    members: BTreeSet<(String, String)>,
    /// the names a copy cannot have; those of them that are the program's items or copies
    taken: BTreeSet<String>,
    items: BTreeSet<String>,
    /// the names left as they are that are neither: no copy may have one
    unread: BTreeSet<String>,
    /// why the program is refused
    refused: Option<String>,
    out: Vec<syn::Item>,
    links: Links,
}

impl Linker {
    fn unique(&mut self, c: usize, m: &Names, name: &str) -> String {
        let of = m.last().filter(|_| c == 0 || reserved(name)).unwrap_or(&self.world.0[c].name);
        let upper = name.chars().next().is_some_and(char::is_uppercase) && name.chars().any(char::is_lowercase);
        let longer = if upper { camel(of) + name } else { format!("{of}_{name}") };
        let found = std::iter::once(name.to_string()).chain(std::iter::once(longer.clone())).chain((2..).map(|i| format!("{longer}{i}"))).find(|x| !self.taken.contains(x)).unwrap();
        self.taken.insert(found.clone());
        self.items.insert(found.clone());
        found
    }

    /// The name of the item's copy; `None`: one that the model does not carry.
    fn copy(&mut self, c: usize, m: &Names, i: usize) -> Option<String> {
        let key = (c, m.clone(), i);
        if let Some(name) = self.copied.get(&key) {
            return name.clone();
        }
        let world = self.world.clone();
        let mut item = world.item(c, m, i).clone();
        let program = if let syn::Item::Struct(_) = &item { world.program_id(c, m, i) } else { None };
        let ident = match &mut item {
            syn::Item::Struct(x) if modelled(&x.attrs) || program.is_some() => &mut x.ident,
            syn::Item::Enum(x) if modelled(&x.attrs) || x.variants.iter().all(|v| matches!(v.fields, syn::Fields::Unit)) => &mut x.ident,
            syn::Item::Const(x) => &mut x.ident,
            syn::Item::Fn(x) if followed(&x.block) => &mut x.sig.ident,
            _ => {
                self.copied.insert(key, None);
                return None;
            }
        };
        let old = ident.to_string();
        let name = self.unique(c, m, &old);
        *ident = Ident::new(&name, Span::call_site());
        self.copied.insert(key, Some(name.clone()));
        if let Some((at, mut id)) = program {
            self.within(c, &at).visit_expr_mut(&mut id);
            self.links.programs.insert(name.clone(), id.to_token_stream().to_string());
        }
        self.within(c, m).item(&mut item);
        if let syn::Item::Struct(syn::ItemStruct { attrs, .. }) | syn::Item::Enum(syn::ItemEnum { attrs, .. }) = &item {
            if !modelled(attrs) {
                if let syn::Item::Enum(_) = &item {
                    self.out.push(item);
                }
                return Some(name);
            }
            // what the type says of itself, when it derives neither
            let codec = OWN.iter().find_map(|x| world.impls(c, m, i, Some(x)).next().map(|_| Ident::new(x, Span::call_site())));
            let ty = Ident::new(&name, Span::call_site());
            self.out.extend(codec.map(|x| syn::parse_quote!(impl #x for #ty {})));
            for (at, x) in world.impls(c, m, i, Some("Space")) {
                for mut k in x.items.iter().filter(|k| matches!(k, syn::ImplItem::Const(k) if k.ident == "INIT_SPACE")).cloned() {
                    self.within(c, at).member(&mut k);
                    self.out.push(syn::parse_quote!(impl #ty { #k }));
                }
            }
            // `#[account]` implements `Owner` with the `crate::ID` of the crate it is in
            let owner = if has(attrs, &["account"]) { world.find(c, &vec![], &["ID".to_string()], false, Space::Value) } else { None };
            let owner = if let Some(Def::Item(c2, m2, k)) = owner { self.copy(c2, &m2, k) } else { None };
            self.links.types.insert(name.clone(), (world.0[c].name.clone(), old, owner));
        }
        self.out.push(item);
        Some(name)
    }

    /// The copy's name of a type, for one of its associated items, which is copied too.
    fn member(&mut self, c: usize, m: &Names, i: usize, member: &str) -> String {
        let name = self.copy(c, m, i).unwrap_or_else(|| {
            let world = self.world.clone();
            let old = match world.item(c, m, i) {
                syn::Item::Struct(x) => x.ident.to_string(),
                syn::Item::Enum(x) => x.ident.to_string(),
                _ => "T".into(),
            };
            let name = self.unique(c, m, &old);
            self.copied.insert((c, m.clone(), i), Some(name.clone()));
            name
        });
        if self.members.insert((name.clone(), member.into())) {
            let world = self.world.clone();
            for (at, x) in world.impls(c, m, i, None) {
                for it in &x.items {
                    let wanted = match it {
                        syn::ImplItem::Const(k) => k.ident == member,
                        syn::ImplItem::Fn(f) => f.sig.ident == member,
                        _ => false,
                    };
                    if wanted {
                        let it = if let syn::ImplItem::Fn(f) = it { syn::ImplItem::Fn(carried(f, true)) } else { it.clone() };
                        let (mut it, ty, attrs) = (it, Ident::new(&name, Span::call_site()), &x.attrs);
                        self.within(c, at).member(&mut it);
                        self.out.push(syn::parse_quote!(#(#attrs)* impl #ty { #it }));
                    }
                }
            }
        }
        name
    }

    /// The methods that the constraints call, of the types of `own` and of the copies: those of the traits, as
    /// if the types had them, and of a copy its own. A type's own come before a trait's.
    fn methods(&mut self, own: &BTreeMap<Names, Vec<syn::Item>>) {
        let world = self.world.clone();
        let blocks: Vec<_> = world.blocks().into_iter().map(|b| (b.of.clone(), b.item, b.members())).collect();
        let members = |of: Of| blocks.iter().filter(|b| b.0 == of).flat_map(|b| &b.2).map(|x| x.0.clone()).collect::<BTreeSet<_>>();
        // the model does not say if bytes are a text, an array or a vector
        let (around, other) = (members(Of::Around), members(Of::Other));
        let is_type = |c: usize, m: &Names, i: usize| matches!(world.item(c, m, i), syn::Item::Struct(_) | syn::Item::Enum(_));
        let mut done = BTreeSet::new();
        loop {
            let (called, before) = (reached(own.values().flatten().chain(&self.out)), self.out.len());
            let mut types = vec![("Pubkey".to_string(), Of::Pubkey), (BYTES.to_string(), Of::Bytes)];
            for (m, x) in &world.0[0].modules {
                types.extend(x.items[..x.written].iter().enumerate().filter_map(|(i, item)| match item {
                    syn::Item::Struct(x) => Some((x.ident.to_string(), Of::Item(0, m.clone(), i))),
                    syn::Item::Enum(x) => Some((x.ident.to_string(), Of::Item(0, m.clone(), i))),
                    _ => None,
                }));
            }
            types.extend(self.copied.iter().filter(|((c, m, i), _)| world.is_new(*c, m, *i) && is_type(*c, m, *i)).filter_map(|((c, m, i), x)| Some((x.clone()?, Of::Item(*c, m.clone(), *i)))));
            for (name, of) in types {
                let ty = Ident::new(&name, Span::call_site());
                let mut mine = BTreeMap::new();
                if let Of::Item(c, m, i) = &of {
                    for f in world.impls(*c, m, *i, None).flat_map(|(_, x)| &x.items) {
                        let (ident, by) = match f {
                            syn::ImplItem::Fn(f) => (&f.sig.ident, f.sig.receiver().map(|r| r.reference.is_some())),
                            syn::ImplItem::Const(k) => (&k.ident, None),
                            _ => continue,
                        };
                        mine.insert(ident.to_string(), by);
                        if world.is_new(*c, m, *i) && called.contains(&ident.to_string()) {
                            self.member(*c, m, *i, &ident.to_string());
                        }
                    }
                }
                for (k, (_, x, members)) in blocks.iter().enumerate().filter(|(_, b)| b.0 == of) {
                    for (member, (c, m), item) in members.iter().filter(|x| called.contains(&x.0)) {
                        let written = x.items.iter().any(|i| i == item);
                        let skipped = match item {
                            // the adapters read those of the program's `impl`s
                            syn::ImplItem::Const(_) => matches!(of, Of::Item(0, ..)) && written || mine.contains_key(member),
                            syn::ImplItem::Fn(f) => mine.get(member).is_some_and(|by| *by == f.sig.receiver().map(|r| r.reference.is_some())),
                            _ => true,
                        } || of == Of::Pubkey && PUBKEY_METHODS.contains(&member.as_str());
                        if skipped || !done.insert((name.clone(), member.clone(), k)) {
                            continue;
                        }
                        let mut item = item.clone();
                        if let syn::ImplItem::Fn(f) = &mut item {
                            *f = carried(f, !mine.contains_key(member));
                        }
                        self.within(*c, m).member(&mut item);
                        let attrs = &x.attrs;
                        self.out.push(syn::parse_quote!(#(#attrs)* impl #ty { #item }));
                    }
                }
                // of a type that could be found first: whose it is depends on what it is called on
                for member in mine.keys().cloned().chain(blocks.iter().filter(|b| b.0 == of).flat_map(|b| b.2.iter().map(|x| x.0.clone()))).collect::<BTreeSet<_>>() {
                    if (around.contains(&member) || of == Of::Bytes && other.contains(&member)) && called.contains(&member) && done.insert((name.clone(), member.clone(), usize::MAX)) {
                        let member = Ident::new(&member, Span::call_site());
                        self.out.push(syn::parse_quote!(impl #ty { fn #member() { loop {}; } }));
                    }
                }
            }
            if self.out.len() == before {
                return;
            }
        }
    }

    fn within(&mut self, c: usize, m: &Names) -> Within<'_> {
        Within { linker: self, c, m: m.clone(), locals: BTreeSet::new() }
    }
}

/// The names of one module, rewritten.
struct Within<'a> {
    linker: &'a mut Linker,
    c: usize,
    m: Names,
    /// parameters and accounts: they hide the module's names
    locals: BTreeSet<String>,
}

impl Within<'_> {
    /// Where the name would be taken for another's: a path from the crate that has it.
    fn apart(&mut self, path: &[String], def: Option<Def>) -> Option<Names> {
        let full = if let Some(Def::Elsewhere(p)) = &def { p.clone() } else { path.to_vec() };
        self.linker.unread.extend(full.iter().rev().take(2).cloned());
        let taken = |x: &[String]| x.iter().rev().take(2).any(|n| self.linker.items.contains(n));
        let unread = |x: &[String]| [&[UNREAD.to_string()], x].concat();
        // under its name here, or its own: `use a::ID as B`
        let (id, known) = (is_id(path), is_known(path) || is_known(&full) || VALUES.contains(&full[full.len() - 1].as_str()));
        match def {
            Some(Def::Elsewhere(p)) if known && !trusted(&p[0]) => Some(unread(&p)),
            // and `use a::B as C`, `a::ID`: the generator knows some of these by their path
            Some(Def::Elsewhere(p)) => (taken(&p) || id || is_told(&p) || p.last() != path.last()).then_some(p),
            // read, but not carried by the model
            Some(Def::Item(c, m, _)) if c > 0 || known => {
                let p = [vec![self.linker.world.0[c].name.clone()], m, vec![path.last()?.clone()]].concat();
                if known { Some(unread(&p)) } else { taken(&p).then_some(p) }
            }
            None if !["Self", "crate", "self", "super"].contains(&path[0].as_str()) && !WRAPPERS.contains(&path[path.len() - 1].as_str()) => {
                // of `System::id()`, `System`
                let of = if id && path.len() > 1 { &path[..path.len() - 1] } else { path };
                let open = (known || BUILTIN.contains(&path[path.len() - 1].as_str())) && self.linker.world.open(self.c, &self.m, &mut BTreeSet::new());
                (taken(of) || open || id && path.len() == 1).then(|| unread(path))
            }
            _ => None,
        }
    }

    /// The new path of a type, when it changes.
    fn type_path(&mut self, path: &[String], root: bool) -> Option<Names> {
        let world = self.linker.world.clone();
        match world.find(self.c, &self.m, path, root, Space::Type) {
            Some(Def::Item(c, m, i)) if c > 0 => self.linker.copy(c, &m, i).map(|x| vec![x]).or_else(|| self.apart(path, Some(Def::Item(c, m, i)))),
            Some(Def::Item(c, m, i)) => self.renamed(path, &m, world.item(c, &m, i)),
            Some(Def::Module(..)) => None,
            Some(Def::Elsewhere(p)) if BUILTIN.contains(&p[p.len() - 1].as_str()) && !trusted(&p[0]) => {
                self.linker.refused.get_or_insert(format!("type `{}` has the name of another that the generator knows", p.join("::")));
                None
            }
            def => self.apart(path, def),
        }
    }

    /// The new path of a value, when it changes.
    fn value_path(&mut self, path: &[String], root: bool) -> Option<Names> {
        if path.len() == 1 && self.locals.contains(&path[0]) || path[0] == "Self" {
            return None;
        }
        let world = self.linker.world.clone();
        match world.find(self.c, &self.m, path, root, Space::Value) {
            Some(Def::Item(c, m, i)) if world.is_own_id(c, &m, i) => {
                let name = if let syn::Item::Fn(_) = world.item(c, &m, i) { "id" } else { "ID" };
                return (path[path.len() - 1] != name).then(|| vec!["crate".into(), name.into()]);
            }
            // `memo::ID` of a module of the program is not the generator's
            Some(Def::Item(c, m, i)) if world.is_new(c, &m, i) || is_known(path) => return self.linker.copy(c, &m, i).map(|x| vec![x]).or_else(|| self.apart(path, Some(Def::Item(c, m, i)))),
            Some(Def::Variant(c, m, i, v)) if c > 0 => return self.linker.copy(c, &m, i).map(|x| vec![x, v]),
            Some(Def::Elsewhere(p)) => return self.apart(path, Some(Def::Elsewhere(p))),
            Some(Def::Item(c, m, i)) => return self.renamed(path, &m, world.item(c, &m, i)),
            Some(Def::Variant(c, m, i, v)) => return self.renamed(&path[..path.len() - 1], &m, world.item(c, &m, i)).map(|p| [p, vec![v]].concat()),
            Some(_) => return None,
            None => {}
        }
        // `Type::NAME`
        if let [of @ .., last] = path {
            match world.find(self.c, &self.m, of, root, Space::Type) {
                Some(Def::Item(c, m, i)) if c > 0 => return Some(vec![self.linker.member(c, &m, i, last), last.clone()]),
                Some(Def::Elsewhere(p)) => return self.apart(path, Some(Def::Elsewhere([p, vec![last.clone()]].concat()))),
                Some(Def::Item(..)) if is_known(path) => return Some(vec!["crate".into(), of[of.len() - 1].clone(), last.clone()]),
                Some(Def::Item(c, m, i)) => return self.renamed(of, &m, world.item(c, &m, i)).map(|p| [p, vec![last.clone()]].concat()),
                Some(_) => return None,
                None => {}
            }
        }
        self.apart(path, None)
    }

    fn either_path(&mut self, path: &[String]) -> Option<Names> {
        if path.len() == 1 && self.locals.contains(&path[0]) || path[0] == "_" {
            return None;
        }
        let is = |space| self.linker.world.find(self.c, &self.m, path, false, space).is_some();
        if !is(Space::Value) && is(Space::Type) { self.type_path(path, false) } else { self.value_path(path, false) }
    }

    /// The arguments of an attribute. `keyed`: each starts with a key (`seeds = ..`, `mut`).
    fn tokens(&mut self, stream: TokenStream, keyed: bool) -> TokenStream {
        let all: Vec<_> = stream.into_iter().collect();
        let punct = |i: usize, c: char| matches!(all.get(i), Some(TokenTree::Punct(p)) if p.as_char() == c);
        let (mut out, mut i, mut start) = (vec![], 0, true);
        while i < all.len() {
            match &all[i] {
                TokenTree::Group(g) => {
                    let mut new = Group::new(g.delimiter(), self.tokens(g.stream(), false));
                    new.set_span(g.span());
                    out.push(new.into());
                }
                TokenTree::Ident(_) => {
                    let (from, mut path) = (i, vec![all[i].to_string()]);
                    while punct(i + 1, ':') && punct(i + 2, ':') && matches!(all.get(i + 3), Some(TokenTree::Ident(_))) {
                        i += 3;
                        path.push(all[i].to_string());
                    }
                    let member = from > 0 && (punct(from - 1, '.') && !(from > 1 && punct(from - 2, '.')) || punct(from - 1, '\''));
                    let root = from > 1 && punct(from - 1, ':') && punct(from - 2, ':');
                    let named = punct(i + 1, ':') && !punct(i + 2, ':');
                    let called = punct(i + 1, '!') && !punct(i + 2, '=');
                    let new = if member || named || called || root || keyed && start { None } else { self.either_path(&path) };
                    match new {
                        Some(p) => out.extend(to_path(&p).to_token_stream()),
                        None => out.extend(all[from..=i].iter().cloned()),
                    }
                }
                t => out.push(t.clone()),
            }
            start = punct(i, ',');
            i += 1;
        }
        out.into_iter().collect()
    }

    fn attributes(&mut self, attrs: &mut [syn::Attribute]) {
        for a in attrs {
            // typed arguments: an alias there is the type it stands for
            if let (true, Ok(mut args)) = (a.path().is_ident("instruction"), ix_args(a)) {
                args.iter_mut().for_each(|x| if let syn::FnArg::Typed(t) = x { self.visit_type_mut(&mut t.ty) });
                a.meta = syn::parse_quote!(instruction(#args));
                continue;
            }
            let keyed = has(std::slice::from_ref(a), &["account", "event", "error_code", "instruction"]);
            if let (true, syn::Meta::List(l)) = (keyed || has(std::slice::from_ref(a), &["max_len"]), &mut a.meta) {
                l.tokens = self.tokens(std::mem::take(&mut l.tokens), keyed);
            }
        }
    }

    fn fields(&mut self, fields: &mut syn::Fields) {
        for f in fields {
            self.attributes(&mut f.attrs);
            self.visit_type_mut(&mut f.ty);
        }
    }

    fn function(&mut self, sig: &mut syn::Signature, body: &mut syn::Block) {
        Aliases(self).visit_signature_mut(sig);
        struct Bound<'a>(&'a mut BTreeSet<String>);
        impl VisitMut for Bound<'_> {
            fn visit_pat_ident_mut(&mut self, p: &mut syn::PatIdent) {
                self.0.insert(p.ident.to_string());
            }
        }
        let before = self.locals.clone();
        Bound(&mut self.locals).visit_signature_mut(sig);
        Bound(&mut self.locals).visit_block_mut(&mut body.clone());
        self.visit_block_mut(body);
        self.locals = before;
    }

    fn member(&mut self, i: &mut syn::ImplItem) {
        match i {
            syn::ImplItem::Const(k) => {
                self.visit_type_mut(&mut k.ty);
                self.visit_expr_mut(&mut k.expr);
            }
            syn::ImplItem::Fn(f) if followed(&f.block) => self.function(&mut f.sig, &mut f.block),
            _ => {}
        }
    }

    /// What the model reads of an item.
    fn item(&mut self, i: &mut syn::Item) {
        match i {
            syn::Item::Struct(x) if modelled(&x.attrs) || derives(&x.attrs, &["Accounts"]) => {
                if derives(&x.attrs, &["Accounts"]) {
                    self.locals = x.fields.iter().filter_map(|f| f.ident.as_ref()).map(|f| f.to_string()).collect();
                    for a in x.attrs.iter().filter(|a| a.path().is_ident("instruction")) {
                        if let Ok(args) = ix_args(a) {
                            self.locals.extend(args.iter().filter_map(|a| if let syn::FnArg::Typed(t) = a { Some(t.pat.to_token_stream().to_string()) } else { None }));
                        }
                    }
                }
                self.attributes(&mut x.attrs);
                self.fields(&mut x.fields);
                self.locals.clear();
            }
            syn::Item::Enum(x) if modelled(&x.attrs) => {
                self.attributes(&mut x.attrs);
                x.variants.iter_mut().for_each(|v| self.fields(&mut v.fields));
            }
            syn::Item::Const(x) => {
                self.visit_type_mut(&mut x.ty);
                self.visit_expr_mut(&mut x.expr);
            }
            syn::Item::Fn(x) if followed(&x.block) => self.function(&mut x.sig, &mut x.block),
            syn::Item::Impl(x) => x.items.iter_mut().filter(|i| x.trait_.is_none() || matches!(i, syn::ImplItem::Const(_))).for_each(|i| self.member(i)),
            _ => {}
        }
    }
}

/// In a signature, the types that have another name: the others stay as they are.
struct Aliases<'a, 'b>(&'a mut Within<'b>);

impl VisitMut for Aliases<'_, '_> {
    fn visit_type_mut(&mut self, t: &mut syn::Type) {
        if !self.0.alias(t) {
            visit_mut::visit_type_mut(self, t);
        }
    }
}

/// `#[instruction(..)]`.
fn ix_args(a: &syn::Attribute) -> syn::Result<syn::punctuated::Punctuated<syn::FnArg, syn::Token![,]>> {
    a.parse_args_with(syn::punctuated::Punctuated::parse_terminated)
}

fn to_path(p: &[String]) -> syn::Path {
    syn::parse_str(&p.join("::")).unwrap()
}

impl Within<'_> {
    /// Puts the type that an alias stands for in its place, when `t` is one.
    fn alias(&mut self, t: &mut syn::Type) -> bool {
        let syn::Type::Path(syn::TypePath { qself: None, path }) = &t else { return false };
        let world = self.linker.world.clone();
        let (c, m, i) = match world.find(self.c, &self.m, &names(path), path.leading_colon.is_some(), Space::Type) {
            Some(Def::Item(c, m, i)) => (c, m, i),
            Some(Def::Elsewhere(p)) => return clock_number(&p).map(|to| *t = to).is_some(),
            _ => return false,
        };
        let syn::Item::Type(alias) = world.item(c, &m, i) else { return false };
        if !alias.generics.params.is_empty() || has(&alias.attrs, &["cfg"]) {
            return false;
        }
        let mut to = (*alias.ty).clone();
        self.linker.within(c, &m).visit_type_mut(&mut to);
        *t = to;
        true
    }

    /// The path of an item of the program that `use` gives another name (`a::X` for `use a::X as Y`), to it or
    /// to its module, or of a constant or a function whose name is not the only one of the program.
    fn renamed(&self, path: &[String], m: &Names, item: &syn::Item) -> Option<Names> {
        let name = match item {
            syn::Item::Struct(x) => &x.ident,
            syn::Item::Enum(x) => &x.ident,
            syn::Item::Const(x) => &x.ident,
            syn::Item::Fn(x) => &x.sig.ident,
            _ => return None,
        };
        let same = |i: &&syn::Item| matches!(i, syn::Item::Const(syn::ItemConst { ident, .. }) | syn::Item::Fn(syn::ItemFn { sig: syn::Signature { ident, .. }, .. }) if ident == name);
        let several = matches!(item, syn::Item::Const(_) | syn::Item::Fn(_)) && self.linker.world.0[0].modules.values().flat_map(|x| x.items.iter().filter(same)).nth(1).is_some();
        let module = |x: &String| ["crate", "self", "super"].contains(&x.as_str()) || self.linker.world.0[0].modules.keys().any(|m| m.contains(x));
        let through = path.len() > 1 && !module(&path[0]);
        (several || through || path[path.len() - 1] != name.to_string()).then(|| [&["crate".to_string()], &m[..], &[name.to_string()]].concat())
    }
}

impl VisitMut for Within<'_> {
    fn visit_type_mut(&mut self, t: &mut syn::Type) {
        if self.alias(t) {
            return;
        }
        if let syn::Type::Path(syn::TypePath { qself: None, path }) = t {
            let (segs, root) = (names(path), path.leading_colon.is_some());
            if let Some(new) = self.type_path(&segs, root) {
                let arguments = path.segments.last().map(|x| x.arguments.clone()).unwrap_or_default();
                *path = to_path(&new);
                path.segments.last_mut().unwrap().arguments = arguments;
            }
        }
        visit_mut::visit_type_mut(self, t);
    }

    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        m.tokens = self.tokens(std::mem::take(&mut m.tokens), false);
    }

    fn visit_pat_mut(&mut self, p: &mut syn::Pat) {
        let path = match p {
            syn::Pat::TupleStruct(x) => Some(&mut x.path),
            syn::Pat::Struct(x) => Some(&mut x.path),
            _ => None,
        };
        if let Some(path) = path {
            if let Some(new) = self.value_path(&names(path), path.leading_colon.is_some()) {
                *path = to_path(&new);
            }
        }
        visit_mut::visit_pat_mut(self, p);
    }

    fn visit_expr_path_mut(&mut self, e: &mut syn::ExprPath) {
        if e.qself.is_none() {
            if let Some(new) = self.value_path(&names(&e.path), e.path.leading_colon.is_some()) {
                let arguments = e.path.segments.last().map(|x| x.arguments.clone()).unwrap_or_default();
                e.path = to_path(&new);
                e.path.segments.last_mut().unwrap().arguments = arguments;
            }
        }
        visit_mut::visit_expr_path_mut(self, e);
    }
}

/// `use` without the names that were rewritten where they are used.
fn unlinked(world: &World, m: &Names, u: &syn::ItemUse) -> Vec<syn::Item> {
    let kept = |x: &&Use| {
        let copied = |space| matches!(world.find(0, m, &x.path, x.root, space), Some(Def::Item(c, ..) | Def::Module(c, _) | Def::Variant(c, ..)) if c > 0);
        !copied(Space::Type) && !copied(Space::Value)
    };
    let uses = uses_of(&[syn::Item::Use(u.clone())]);
    if uses.iter().all(|x| kept(&x)) {
        return vec![syn::Item::Use(u.clone())];
    }
    uses.iter().filter(kept).filter_map(|x| {
        let (path, vis, attrs, root) = (to_path(&x.path), &u.vis, &u.attrs, &u.leading_colon);
        let last = x.path.last()?;
        Some(match &x.name {
            None => syn::parse_quote!(#(#attrs)* #vis use #root #path::*;),
            Some(n) if n == last => syn::parse_quote!(#(#attrs)* #vis use #root #path;),
            Some(n) => {
                let n = Ident::new(n, Span::call_site());
                syn::parse_quote!(#(#attrs)* #vis use #root #path as #n;)
            }
        })
    }).collect()
}

/// The value of `key = "…"` in the text of a dependency or the lines of a table.
fn value(text: &str, key: &str) -> Option<String> {
    let mut rest = text;
    while let Some(i) = rest.find(key) {
        let before = rest[..i].chars().next_back();
        let after = rest[i + key.len()..].trim_start();
        if before.is_none_or(|c| !c.is_alphanumeric() && c != '-' && c != '_') {
            if let Some(v) = after.strip_prefix('=').map(str::trim_start) {
                let quote = v.chars().next().filter(|c| ['"', '\''].contains(c));
                return Some(match quote {
                    Some(q) => v[1..].split(q).next().unwrap_or("").into(),
                    None => v.split([',', '}', ' ', '\n']).next().unwrap_or("").into(),
                });
            }
        }
        rest = &rest[i + key.len()..];
    }
    None
}

fn features_asked(text: &str) -> Vec<String> {
    let list = text.split_once("features").and_then(|(before, x)| if before.ends_with('-') { x.split_once("features").map(|x| x.1) } else { Some(x) });
    let list = list.and_then(|x| x.split_once('[')).and_then(|(_, x)| x.split_once(']')).map_or("", |x| x.0);
    list.split(['"', '\'']).skip(1).step_by(2).map(String::from).collect()
}

/// A crate of the build: its directory, manifest and features.
struct Package {
    dir: PathBuf,
    manifest: String,
    asked: BTreeSet<String>,
    default: bool,
    /// asked for by what is no part of the build, or not always
    maybe: BTreeSet<String>,
    links: Vec<(String, usize)>,
    /// those of `links` that are not optional
    always: BTreeSet<usize>,
    others: BTreeSet<String>,
}

impl Package {
    fn name(&self) -> String {
        self.manifest.lines().find_map(|l| value(l, "name")).unwrap_or_default()
    }

    fn read(&self, name: String) -> anyhow::Result<Crate> {
        let list = |x: &BTreeSet<String>| x.iter().cloned().collect::<Vec<_>>();
        let on = cfg::features(&self.manifest, &list(&self.asked), !self.default)?.0;
        let maybe = cfg::features(&self.manifest, &list(&self.maybe), true)?.0.difference(&on).cloned().collect();
        let sources = cfg::Sources::of(&self.dir.join("src"), &on, &maybe)?;
        Crate::read(name, &sources.0.join("lib.rs"), false)
    }
}

/// The program and the crates it is built with that are given by a path; `features`: the program's,
/// and those they turn on in its dependencies (`crate/feature`).
fn packages(dir: &Path, features: &BTreeSet<String>, root_of: &dyn Fn(&Path) -> PathBuf) -> anyhow::Result<Vec<Package>> {
    let read = |d: &Path| std::fs::read_to_string(d.join("Cargo.toml"));
    let package = |dir: PathBuf, manifest| Package { dir, manifest, asked: BTreeSet::new(), default: false, maybe: BTreeSet::new(), links: vec![], always: BTreeSet::new(), others: BTreeSet::new() };
    let dir = std::fs::canonicalize(dir)?;
    let mut all = vec![package(dir.clone(), read(&dir).unwrap_or_default())];
    all[0].asked = features.clone();
    // until nothing changes: a crate's features decide those of its dependencies
    loop {
        let (before, mut i) = (all.iter().map(|p| (p.asked.len(), p.maybe.len(), p.default)).collect::<Vec<_>>(), 0);
        while i < all.len() {
            let (dir, manifest) = (all[i].dir.clone(), all[i].manifest.clone());
            let shared = root_of(&dir);
            let workspace = dependencies(&read(&shared).unwrap_or_default(), "workspace.dependencies");
            let asked: Vec<_> = all[i].asked.iter().cloned().collect();
            let Ok((_, passed)) = cfg::features(&manifest, &asked, i == 0 || !all[i].default) else {
                i += 1; // `link` does not read it
                continue;
            };
            let targets = manifest.lines().filter_map(|l| l.trim().strip_prefix("[target.")?.rsplit_once(']').map(|x| format!("target.{}", x.0)));
            let targets: BTreeSet<_> = targets.filter_map(|t| t.find("dependencies").map(|n| t[..n + 12].to_string())).collect();
            let tables = [("dependencies".to_string(), true), ("dev-dependencies".into(), false), ("build-dependencies".into(), false)].into_iter().chain(targets.into_iter().map(|t| (t, false)));
            let (mut links, mut always, mut others) = (vec![], BTreeSet::new(), BTreeSet::new());
            for (table, sure) in tables {
                for (key, text) in dependencies(&manifest, &table) {
                    let inherited = if value(&text, "workspace").as_deref() == Some("true") { workspace.iter().find(|w| w.0 == key) } else { None };
                    let of = inherited.map_or(&text, |w| &w.1);
                    let at = value(of, "path").map(|p| if inherited.is_some() { shared.join(p) } else { dir.join(p) }).and_then(|p| std::fs::canonicalize(p).ok());
                    let ident = key.replace('-', "_");
                    let Some((at, toml)) = at.and_then(|p| read(&p).ok().map(|t| (p, t))) else {
                        others.insert(ident);
                        continue;
                    };
                    let lib = toml.split_once("[lib]").map_or("", |x| x.1).lines().take_while(|l| !l.trim_start().starts_with('[')).collect::<Vec<_>>().join("\n");
                    if value(&lib, "path").is_some_and(|p| p != "src/lib.rs") || !at.join("src/lib.rs").exists() {
                        others.insert(ident);
                        continue;
                    }
                    let k = all.iter().position(|p| p.dir == at).unwrap_or_else(|| {
                        all.push(package(at, toml));
                        all.len() - 1
                    });
                    let mut wanted: BTreeSet<_> = features_asked(&text).into_iter().chain(inherited.iter().flat_map(|w| features_asked(&w.1))).collect();
                    wanted.extend(passed.iter().filter_map(|f| f.replace('?', "").strip_prefix(&format!("{key}/")).map(String::from)));
                    let off = value(of, "default-features").as_deref() == Some("false") && value(&text, "default-features").as_deref() != Some("true");
                    if sure {
                        all[k].asked.extend(wanted);
                        all[k].default |= !off;
                        if value(&text, "optional").as_deref() != Some("true") {
                            always.insert(k);
                        }
                        let renamed = value(of, "package").is_some();
                        links.push((if renamed { ident } else { value(&lib, "name").map_or(ident, |x| x.replace('-', "_")) }, k));
                    } else {
                        all[k].maybe.extend(wanted.into_iter().chain((!off).then(|| "default".into())));
                    }
                }
            }
            (all[i].links, all[i].always, all[i].others) = (links, always, others);
            i += 1;
        }
        if before == all.iter().map(|p| (p.asked.len(), p.maybe.len(), p.default)).collect::<Vec<_>>() {
            return Ok(all);
        }
    }
}

/// The program and those crates, for what they ask of anchor-lang.
pub fn anchor_users(dir: &Path, features: &BTreeSet<String>, root_of: &dyn Fn(&Path) -> PathBuf) -> anyhow::Result<Vec<User>> {
    let all = packages(dir, features, root_of)?;
    let (mut todo, mut always) = (vec![0], BTreeSet::new());
    while let Some(i) = todo.pop() {
        if always.insert(i) {
            todo.extend(&all[i].always);
        }
    }
    let passed = |p: &Package, asked: &BTreeSet<String>, default: bool| Some(cfg::features(&p.manifest, &asked.iter().cloned().collect::<Vec<_>>(), !default).ok()?.1);
    Ok(all.iter().enumerate().map(|(i, p)| User {
        name: p.name(),
        manifest: p.manifest.clone(),
        root: std::fs::read_to_string(root_of(&p.dir).join("Cargo.toml")).unwrap_or_default(),
        passed: passed(p, &p.asked, i > 0 && p.default).unwrap_or_default(), // the program's are in `asked`
        maybe: passed(p, &p.maybe, false),
        others: p.others.clone(),
        always: always.contains(&i),
    }).collect())
}

/// The program's sources as one file, with what it takes from the crates given by a path; `lib` is
/// its `lib.rs` as `cfg::Sources` left it, `features` those of the build, and of its dependencies.
pub fn link(dir: &Path, lib: &Path, features: &BTreeSet<String>, root_of: &dyn Fn(&Path) -> PathBuf) -> anyhow::Result<(String, Links)> {
    let packages = packages(dir, features, root_of)?;
    let mut crates = vec![];
    // a crate that cannot be read is like any other: its names stay the generator's to refuse
    let mut unread = BTreeSet::new();
    for (i, p) in packages.iter().enumerate() {
        let name = p.name().replace('-', "_");
        crates.push(if i == 0 { Crate::read(name, lib, true)? } else {
            p.read(name.clone()).unwrap_or_else(|_| {
                unread.insert(i);
                Crate { name, modules: BTreeMap::new(), linked: BTreeMap::new(), others: BTreeSet::new() }
            })
        });
    }
    for (i, p) in packages.iter().enumerate() {
        crates[i].others = p.others.clone();
        for (name, k) in &p.links {
            if unread.contains(k) {
                crates[i].others.insert(name.clone());
            } else {
                crates[i].linked.insert(name.clone(), *k);
            }
        }
    }
    let world = Rc::new(World(crates).globs());
    let mut own_items = BTreeSet::new();
    for module in world.0[0].modules.values() {
        own_items.extend(module.items.iter().filter_map(|i| match i {
            syn::Item::Struct(x) => Some(&x.ident),
            syn::Item::Enum(x) => Some(&x.ident),
            syn::Item::Type(x) => Some(&x.ident),
            syn::Item::Const(x) => Some(&x.ident),
            syn::Item::Fn(x) => Some(&x.sig.ident),
            _ => None,
        }).map(|x| x.to_string()));
    }
    let mut taken: BTreeSet<String> = RESERVED.iter().chain(BUILTIN).chain(FUNCTIONS).map(|x| x.to_string()).chain(own_items.iter().cloned()).collect();
    for (c, m, module) in world.0.iter().enumerate().flat_map(|(c, x)| x.modules.iter().map(move |(m, x)| (c, m, x))) {
        let elsewhere = |u: &&Use| matches!(world.find(c, m, &u.path, u.root, Space::Type), Some(Def::Elsewhere(_)));
        taken.extend(module.uses.iter().filter(elsewhere).filter_map(|u| u.name.clone()));
    }
    // a second time without the names the first left as they are
    let (_, first) = copies(&world, &taken, &own_items);
    taken.extend(first.unread);
    let (mut items, linker) = copies(&world, &taken, &own_items);
    if let Some(why) = linker.refused {
        anyhow::bail!("{why}");
    }
    if !linker.out.is_empty() {
        let copied = &linker.out;
        let name = Ident::new(MODULE, Span::call_site());
        items.push(syn::parse_quote!(pub mod #name { #(#copied)* }));
    }
    Ok((quote::quote!(#(#items)*).to_string(), linker.links))
}

/// The program's items with their names rewritten, and the copies they need.
fn copies(world: &Rc<World>, taken: &BTreeSet<String>, items: &BTreeSet<String>) -> (Vec<syn::Item>, Linker) {
    let mut linker = Linker {
        world: world.clone(),
        copied: BTreeMap::new(),
        members: BTreeSet::new(),
        taken: taken.clone(),
        items: items.clone(),
        unread: BTreeSet::new(),
        refused: None,
        out: vec![],
        links: Links::default(),
    };
    let mut own = BTreeMap::new();
    for (m, module) in &world.0[0].modules {
        let program = !m.is_empty() && world.0[0].modules[&m[..m.len() - 1].to_vec()].items.iter().any(|i| matches!(i, syn::Item::Mod(x) if x.ident == m[m.len() - 1] && has(&x.attrs, &["program"])));
        let mut items = vec![];
        for (i, item) in module.items[..module.written].iter().enumerate() {
            match item {
                syn::Item::Use(u) => {
                    items.extend(unlinked(world, m, u));
                    continue;
                }
                syn::Item::Struct(_) => {
                    if let Some((at, mut id)) = world.program_id(0, m, i) {
                        linker.within(0, &at).visit_expr_mut(&mut id);
                        if let syn::Item::Struct(x) = item {
                            linker.links.programs.insert(x.ident.to_string(), id.to_token_stream().to_string());
                        }
                    }
                }
                _ => {}
            }
            let mut item = item.clone();
            let mut within = linker.within(0, m);
            match &mut item {
                // an instruction: its arguments, its result
                syn::Item::Fn(f) if program => {
                    within.attributes(&mut f.attrs);
                    for a in f.sig.inputs.iter_mut().skip(1) {
                        if let syn::FnArg::Typed(t) = a {
                            within.visit_type_mut(&mut t.ty);
                        }
                    }
                    within.visit_return_type_mut(&mut f.sig.output);
                }
                item => within.item(item),
            }
            items.push(item);
        }
        own.insert(m.clone(), items);
    }
    linker.methods(&own);
    (nested(&vec![], &mut own), linker)
}

/// The module of the copied items.
pub const MODULE: &str = "s2l_other_crates";

/// The items of a module, those of the modules in it at their place.
fn nested(m: &Names, all: &mut BTreeMap<Names, Vec<syn::Item>>) -> Vec<syn::Item> {
    let mut items = all.remove(m).unwrap_or_default();
    for i in &mut items {
        if let syn::Item::Mod(x) = i {
            let inner = nested(&[m.clone(), vec![x.ident.to_string()]].concat(), all);
            (x.content, x.semi) = (Some((Default::default(), inner)), None);
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A directory with these crates (name, manifest after `[package]`, `lib.rs`): the first is the program.
    fn on_disk<T>(crates: &[(&str, &str, &str)], f: impl FnOnce(&Path) -> T) -> T {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("s2l-link-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        for (name, manifest, lib) in crates {
            std::fs::create_dir_all(root.join(name).join("src")).unwrap();
            std::fs::write(root.join(name).join("Cargo.toml"), format!("[package]\nname = \"{name}\"\n{manifest}")).unwrap();
            std::fs::write(root.join(name).join("src/lib.rs"), lib).unwrap();
        }
        let out = f(&root.join(crates[0].0));
        std::fs::remove_dir_all(&root).unwrap();
        out
    }

    fn build(dir: &Path) -> BTreeSet<String> {
        let (on, passed) = cfg::features(&std::fs::read_to_string(dir.join("Cargo.toml")).unwrap(), &[], false).unwrap();
        on.union(&passed).cloned().collect()
    }

    fn linked(crates: &[(&str, &str, &str)]) -> (String, Links) {
        on_disk(crates, |dir| link(dir, &dir.join("src/lib.rs"), &build(dir), &|d| d.into()).unwrap())
    }

    const COMMON: &str = "[dependencies]\nanchor-lang = \"1\"\nanchor-spl = \"1\"\napart = \"1\"\ncommon = { path = \"../common\" }\n";

    /// The program `lib`, built with the crate `common`, becomes `expected`.
    fn becomes(lib: &str, common: &str, expected: &str) -> Links {
        let (out, links) = linked(&[("p", COMMON, lib), ("common", "[dependencies]\napart = \"1\"\n", common)]);
        assert_eq!(out, syn::parse_file(expected).unwrap().to_token_stream().to_string());
        links
    }

    #[test]
    fn a_name_is_found_as_the_compiler_finds_it() {
        // re-exports, globs, a rename, a module of the same name as an item
        becomes(
            "use common::{prelude::*, b::N as M}; const A: u64 = N + M + self::own::N + common::b::N; mod own { pub const N: u64 = 9; }",
            "pub mod prelude { pub use crate::a::*; } mod a { pub const N: u64 = 1; const P: u64 = 2; } pub mod b { pub const N: u64 = super::three(); } fn three() -> u64 { 3 }",
            "const A: u64 = common_N + common_N2 + self::own::N + common_N2; mod own { pub const N: u64 = 9; }
             pub mod s2l_other_crates { pub const common_N: u64 = 1; fn three() -> u64 { 3 } pub const common_N2: u64 = three(); }",
        );
        // an item before a glob, a glob only for the names the module has not
        becomes(
            "use common::*; const N: u64 = 1; const A: u64 = N + K;",
            "pub const N: u64 = 2; pub const K: u64 = N;",
            "const N: u64 = 1; const A: u64 = N + K; pub mod s2l_other_crates { pub const common_N: u64 = 2; pub const K: u64 = common_N; }",
        );
        // what another crate does not show is not found; within the crate it is
        becomes(
            "use common::*; const A: u64 = HIDDEN + SEEN + inner::X;",
            "const HIDDEN: u64 = 1; pub const SEEN: u64 = HIDDEN; mod inner { pub const X: u64 = 1; } use inner::X as Y;",
            "const A: u64 = HIDDEN + SEEN + inner::X; pub mod s2l_other_crates { const common_HIDDEN: u64 = 1; pub const SEEN: u64 = common_HIDDEN; }",
        );
        // a parameter hides a function's, or a constant's, name
        becomes(
            "use common::*; const A: u64 = two(1);",
            "pub const N: u64 = 2; pub fn two(N: u64) -> u64 { N } pub fn many() -> u64 { let x = N; x }",
            "const A: u64 = two(1); pub mod s2l_other_crates { pub fn two(N: u64) -> u64 { N } }",
        );
        // modules that import each other
        let crossed: String = (0..12).map(|i| format!("pub mod m{i} {{ use super::*; {} pub const N{i}: u64 = {i}; }}", (0..12).map(|k| format!("pub use super::m{k}::*;")).collect::<String>())).collect();
        becomes("use common::m0::*; const A: u64 = N11;", &crossed, "const A: u64 = N11; pub mod s2l_other_crates { pub const N11: u64 = 11; }");
    }

    #[test]
    fn a_type_keeps_its_crate_and_owner() {
        let links = becomes(
            "use common::{S, E, Hash, state as st}; #[derive(Accounts)] #[instruction(h: Hash, e: E)] pub struct A<'info> { #[account(seeds = [h.as_ref(), &st::N.to_le_bytes()], bump, space = size_of::<S>(), constraint = s.n > S::LEAST && e == E::B)] pub s: Account<'info, S>, pub t: Account<'info, st::Pool>, }
             #[account] pub struct Pool { n: u64 }",
            "declare_id!(\"11111111111111111111111111111111\"); pub type Hash = [u8; state::N]; pub use other::S; mod other { #[account] pub struct S { pub n: u64 } impl S { pub const LEAST: u64 = 5; pub const LEN: usize = 8; } }
             pub mod state { pub const N: usize = 4; #[account] pub struct Pool { pub h: super::Hash } } #[derive(AnchorSerialize)] pub enum E { A, B }",
            "#[derive(Accounts)] #[instruction(h: [u8; N], e: E)] pub struct A<'info> { #[account(seeds = [h.as_ref(), &N.to_le_bytes()], bump, space = size_of::<S>(), constraint = s.n > S::LEAST && e == E::B)] pub s: Account<'info, S>, pub t: Account<'info, CommonPool>, }
             #[account] pub struct Pool { n: u64 }
             pub mod s2l_other_crates {
                pub const N: usize = 4; #[derive(AnchorSerialize)] pub enum E { A, B } pub const common_ID: Pubkey = pubkey!(\"11111111111111111111111111111111\");
                #[account] pub struct S { pub n: u64 } impl S { pub const LEAST: u64 = 5; } #[account] pub struct CommonPool { pub h: [u8; N] } }",
        );
        let of = |krate: &str, name: &str, owner: Option<&str>| (krate.to_string(), name.to_string(), owner.map(String::from));
        let types = [("CommonPool", of("common", "Pool", Some("common_ID"))), ("E", of("common", "E", None)), ("S", of("common", "S", Some("common_ID")))];
        assert_eq!(links.types, types.into_iter().map(|(n, x)| (n.to_string(), x)).collect());
    }

    #[test]
    fn programs_and_their_ids() {
        let links = becomes(
            "use common::program::OurAmm; mod token { declare_id!(\"11111111111111111111111111111111\"); pub struct Tok; impl anchor_lang::Id for Tok { fn id() -> Pubkey { ID } } }
             const A: Pubkey = common::ID; fn b() -> Pubkey { token::id() } #[derive(Accounts)] pub struct P<'info> { pub amm: Program<'info, OurAmm> } declare_id!(\"SysvarRent111111111111111111111111111111111\"); fn c() -> Pubkey { ID }",
            "declare_id!(\"SysvarC1ock11111111111111111111111111111111\"); #[program] pub mod our_amm {}",
            "mod token { declare_id!(\"11111111111111111111111111111111\"); pub struct Tok; impl anchor_lang::Id for Tok { fn id() -> Pubkey { ID } } }
             const A: Pubkey = common_ID; fn b() -> Pubkey { token_id() } #[derive(Accounts)] pub struct P<'info> { pub amm: Program<'info, OurAmm> } declare_id!(\"SysvarRent111111111111111111111111111111111\"); fn c() -> Pubkey { ID }
             pub mod s2l_other_crates {
                pub const common_ID: Pubkey = pubkey!(\"SysvarC1ock11111111111111111111111111111111\"); pub const token_ID: Pubkey = pubkey!(\"11111111111111111111111111111111\");
                pub fn token_id() -> Pubkey { token_ID } }",
        );
        assert_eq!(links.programs, [("OurAmm", "common_ID"), ("Tok", "token_ID")].into_iter().map(|(n, x)| (n.to_string(), x.to_string())).collect());
    }

    #[test]
    fn what_a_function_body_names() {
        // in patterns too; a sysvar is Solana's, whatever has its name
        becomes(
            "use common::{E, f}; #[derive(AnchorSerialize)] pub enum M { A(u8) } fn g(e: &E) -> u8 { let x = f(e); if x == 3 { return 0; } match e { E::A(n) => *n, E::B { k } => *k, _ => x } } fn h(m: &M) -> u8 { match m { M::A(n) => *n } }",
            "#[derive(AnchorSerialize)] pub enum E { A(u8), B { k: u8 }, C } pub fn f(e: &E) -> u8 { let n = 1; require!(matches!(e, E::A(_)), Oops::X); if let E::C = e { 5 } else { n } } pub fn long() { loop {} }",
            "#[derive(AnchorSerialize)] pub enum M { A(u8) } fn g(e: &E) -> u8 { let x = f(e); if x == 3 { return 0; } match e { E::A(n) => *n, E::B { k } => *k, _ => x } } fn h(m: &M) -> u8 { match m { M::A(n) => *n } }
             pub mod s2l_other_crates {
                #[derive(AnchorSerialize)] pub enum E { A(u8), B { k: u8 }, C } pub fn f(e: &E) -> u8 { let n = 1; require!(matches!(e, E::A(_)), Oops::X); if let E::C = e { 5 } else { n } } }",
        );
        becomes(
            "#[derive(AnchorSerialize)] pub enum E { A(u8) } fn g(e: &common::E) -> u8 { match e { common::E::A(n) => *n } }",
            "#[derive(AnchorSerialize)] pub enum E { A(u8) }",
            "#[derive(AnchorSerialize)] pub enum E { A(u8) } fn g(e: &common::E) -> u8 { match e { common_E::A(n) => *n } } pub mod s2l_other_crates { #[derive(AnchorSerialize)] pub enum common_E { A(u8) } }",
        );
        becomes("use apart::Clock; fn now() -> u64 { Clock::get().slot }", "", "use apart::Clock; fn now() -> u64 { another_crate::apart::Clock::get().slot }");
        becomes("use anchor_lang::prelude::Clock; fn now() -> u64 { Clock::get().slot }", "", "use anchor_lang::prelude::Clock; fn now() -> u64 { Clock::get().slot }");
    }

    #[test]
    fn the_methods_of_traits() {
        // what the program calls in a constraint, and what these call; the trait's own body when the type has none
        let accounts = |e: &str| format!("#[derive(Accounts)] pub struct A<'info> {{ #[account(constraint = {e})] pub s: Account<'info, S> }}");
        let of = |lib: &str, common: &str| linked(&[("p", COMMON, lib), ("common", "[dependencies]\napart = \"1\"\n", common)]).0.split_once("pub mod s2l_other_crates { ").map_or(String::new(), |x| x.1.strip_suffix(" }").unwrap().to_string());
        let text = |x: &str| syn::parse_file(x).unwrap().to_token_stream().to_string();
        let common = "pub trait V { const MAX: u8; const LOW: u8 = 1; fn v(&self) -> u8; fn last(&self) -> bool { self.v() == Self::MAX } fn not_called(&self) -> bool { false } }";
        let s = "use common::*; #[account] pub struct S { v: u8 }";
        assert_eq!(of(&format!("{s} impl V for S {{ const MAX: u8 = N; fn v(&self) -> u8 {{ self.v }} }} {}", accounts("s.last() && s.v > S::LOW")), &format!("{common} pub const N: u8 = 4;")),
            text("pub const N: u8 = 4; impl S { fn v(&self) -> u8 { self.v } } impl S { const LOW: u8 = 1; } impl S { fn last(&self) -> bool { self.v() == Self::MAX } }"));
        // its own come first; whose it is when one takes `self` and the other `&self` depends on the call
        let more = "pub trait T { fn a(&self) -> u8 { 1 } fn b(self) -> u8; } impl T for S { fn b(self) -> u8 { 2 } }";
        assert_eq!(of(&format!("{s} impl S {{ fn a(&self) -> u8 {{ 3 }} }} {}", accounts("s.a() == 3")), &more.replace("T for S", "T for u8")), "");
        assert_eq!(of(&format!("{s} {more} impl S {{ fn a(&self) -> u8 {{ 3 }} fn b(&self) -> u8 {{ 4 }} }} {}", accounts("s.a() == s.b()")), ""), text("impl S { fn b() { loop {}; } }"));
        // two traits; a trait for `&T`, any `T`, `Account<T>`: refused by the model, or by this
        let two = of(&format!("{s} trait X {{ fn a(&self) -> u8; }} trait Y {{ fn a(&self) -> u8; }} impl X for S {{ fn a(&self) -> u8 {{ 1 }} }} impl Y for S {{ fn a(&self) -> u8 {{ 2 }} }} {}", accounts("s.a() == 3")), "");
        assert_eq!(two, text("impl S { fn a(&self) -> u8 { 1 } } impl S { fn a(&self) -> u8 { 2 } }"));
        for around in ["<'a> X for &'a S", "<T: Copy> X for T", "<'info> X for Account<'info, S>", " X for Box<S>", " X for Same"] {
            let found = of(&format!("{s} type Same = S; trait X {{ fn a(&self) -> u8; }} impl{around} {{ fn a(&self) -> u8 {{ 1 }} }} impl S {{ fn a(&self) -> u8 {{ 3 }} }} {}", accounts("s.a() == 3")), "");
            assert_eq!(found, text("impl S { fn a() { loop {}; } }"), "{around}");
        }
        // a key's, but not those it has; a copied type's own, one that is too long said so
        let key = "pub trait K { fn norm(&self) -> Pubkey; fn to_bytes(&self) -> u8; } impl K for Pubkey { fn norm(&self) -> Pubkey { *self } fn to_bytes(&self) -> u8 { 1 } }";
        assert_eq!(of(&format!("{s} {}", accounts("s.k.norm().to_bytes() == s.k.to_bytes()")), key), text("impl Pubkey { fn norm(&self) -> Pubkey { *self } }"));
        let own = "#[derive(AnchorSerialize)] pub struct H([u8; 2]); impl H { pub fn a(&self) -> u8 { self.b() } fn b(&self) -> u8 { let mut x = 1; x } fn c(&self) -> u8 { 1 } } impl std::ops::Deref for H { type Target = [u8; 2]; fn deref(&self) -> &[u8; 2] { &self.0 } }";
        assert_eq!(of(&format!("use common::*; #[account] pub struct S {{ h: H }} {}", accounts("s.h.a() == 3")), own),
            text("#[derive(AnchorSerialize)] pub struct H([u8; 2]); impl H { pub fn a(&self) -> u8 { self.b() } } impl H { fn deref(&self) -> &[u8; 2] { &self.0 } } impl H { fn b() { loop {}; } }"));
    }

    #[test]
    fn a_name_that_use_changes() {
        // of the program: an item under its own name, by its module when it has the name of another
        becomes(
            "use a::{Pool as P, Mode as M, N as OLD, f as g, S as T}; const A: u64 = OLD + g(M::Fast) + T::Z + b::N; #[account] pub struct H { p: P } mod a { pub const N: u64 = 1; pub fn f(m: Mode) -> u64 { 1 } #[account] pub struct Pool { n: u64 } pub enum Mode { Fast } pub struct S; impl S { pub const Z: u64 = 3; } } mod b { pub const N: u64 = 2; }",
            "",
            "use a::{Pool as P, Mode as M, N as OLD, f as g, S as T}; const A: u64 = crate::a::N + crate::a::f(crate::a::Mode::Fast) + crate::a::S::Z + crate::b::N; #[account] pub struct H { p: crate::a::Pool } mod a { pub const N: u64 = 1; pub fn f(m: Mode) -> u64 { 1 } #[account] pub struct Pool { n: u64 } pub enum Mode { Fast } pub struct S; impl S { pub const Z: u64 = 3; } } mod b { pub const N: u64 = 2; }",
        );
        // of another crate: an enum that only has numbers, a type's own space and codec, an alias in a signature
        becomes(
            "use common::{Mode as M, Text, f}; const A: u8 = M::Fast as u8 + f(&[]); #[account] pub struct H { t: Text }",
            "pub enum Mode { Fast = 2 } #[derive(AnchorSerialize)] pub struct Text(String); impl BorshDeserialize for Text {} impl Space for Text { const INIT_SPACE: usize = N; } const N: usize = 4; type Tag = [u8; 2]; pub fn f(x: &[Tag]) -> u8 { 1 }",
            "const A: u8 = Mode::Fast as u8 + f(&[]); #[account] pub struct H { t: Text }
             pub mod s2l_other_crates { pub enum Mode { Fast = 2 } pub fn f(x: &[[u8; 2]]) -> u8 { 1 } impl BorshDeserialize for Text {} const N: usize = 4; impl Text { const INIT_SPACE: usize = N; } #[derive(AnchorSerialize)] pub struct Text(String); }",
        );
        // the constants the generator knows are Solana's: not those of a crate that is not read
        becomes(
            "use anchor_lang::HASH_BYTES; use apart::MAX_SEEDS; use apart::{MAX_SEED_LEN as LONG, get_associated_token_address as ata, ID as APART}; const A: usize = HASH_BYTES + MAX_SEEDS + LONG; fn f() { g(APART, ata()) }",
            "",
            "use anchor_lang::HASH_BYTES; use apart::MAX_SEEDS; use apart::{MAX_SEED_LEN as LONG, get_associated_token_address as ata, ID as APART}; const A: usize = HASH_BYTES + another_crate::apart::MAX_SEEDS + another_crate::apart::MAX_SEED_LEN;
             fn f() { g(another_crate::apart::ID, another_crate::apart::get_associated_token_address()) }",
        );
        assert!(!trusted("solana_hash_512"));
    }

    #[test]
    fn an_unread_name_is_not_taken_for_another() {
        // of a crate that is not read: by its path when it has the name of an item, or another one
        becomes(
            "use apart::{Pool as Mine, Config}; use common::*; use apart::*; #[account] pub struct S { a: Mine, b: Config, c: Holder, d: apart::Kind, e: Few, f: apart::Few } mod inner { #[account] pub struct Config { n: u64 } } const A: u64 = N + M;",
            "use apart::Mine; #[account] pub struct Holder { pub a: Mine, pub b: Unknown, pub c: Kind } #[account] pub struct Kind { n: u64 } #[account] pub struct Few { n: u64 } const N: u64 = 1; pub const M: u64 = N;",
            "use apart::{Pool as Mine, Config}; use apart::*; #[account] pub struct S { a: apart::Pool, b: apart::Config, c: Holder, d: apart::Kind, e: CommonFew, f: apart::Few } mod inner { #[account] pub struct Config { n: u64 } } const A: u64 = N + M;
             pub mod s2l_other_crates {
                #[account] pub struct CommonKind { n: u64 } #[account] pub struct Holder { pub a: Mine, pub b: Unknown, pub c: CommonKind } #[account] pub struct CommonFew { n: u64 }
                const common_N: u64 = 1; pub const M: u64 = common_N; }",
        );
    }

    #[test]
    fn an_id_says_whose_it_is() {
        let own = "declare_id!(\"SysvarRent111111111111111111111111111111111\");";
        // imported, renamed, in a macro; the program's own under another name; a method's owner
        becomes(
            &format!("{own} use anchor_lang::system_program::{{self as sys, ID as S}}; use apart::pool; mod a {{ use crate::ID as Own; use apart::memo::ID; const A: [Pubkey; 2] = [ID, Own]; }}
                      const A: [Pubkey; 4] = [S, sys::ID, pool::ID, ID]; fn f() {{ go!(S, x.S, crate::id()) }}"),
            "",
            &format!("{own} use anchor_lang::system_program::{{self as sys, ID as S}}; use apart::pool; mod a {{ use crate::ID as Own; use apart::memo::ID; const A: [Pubkey; 2] = [another_crate::apart::memo::ID, crate::ID]; }}
                      const A: [Pubkey; 4] = [anchor_lang::system_program::ID, anchor_lang::system_program::ID, another_crate::apart::pool::ID, ID]; fn f() {{ go!(anchor_lang::system_program::ID, x.S, crate::id()) }}"),
        );
        // a module, or a type, with the name of a known program; a function the model has not
        becomes(
            &format!("{own} mod memo {{ pub const ID: Pubkey = K; }} mod clock {{ pub fn id() -> Pubkey {{ let mut x = K; x }} }} struct Token; const A: [Pubkey; 3] = [memo::ID, clock::id(), Token::id()];"),
            "",
            &format!("{own} mod memo {{ pub const ID: Pubkey = K; }} mod clock {{ pub fn id() -> Pubkey {{ let mut x = K; x }} }} struct Token; const A: [Pubkey; 3] = [memo_ID, another_crate::p::clock::id(), crate::Token::id()];
                      pub mod s2l_other_crates {{ pub const memo_ID: Pubkey = K; }}"),
        );
        // a name that is nowhere: of the crates whose globs are there
        for (glob, a) in [("anchor_spl", ""), ("apart", "another_crate::"), ("common", "another_crate::")] {
            becomes(
                &format!("use {glob}::*; const A: Pubkey = memo::ID; #[derive(Accounts)] pub struct P {{ a: Program<Memo> }}"),
                "pub use apart::*;",
                &format!("{} const A: Pubkey = {a}memo::ID; #[derive(Accounts)] pub struct P {{ a: Program<{a}Memo> }}", if glob == "common" { String::new() } else { format!("use {glob}::*;") }),
            );
        }
    }

    #[test]
    fn a_function_the_generator_knows_is_of_anchor_spl() {
        let call = |f: &str| format!("fn b(a: Pubkey) -> Pubkey {{ {f}(a, a) }}");
        let ata = "get_associated_token_address";
        // of anchor-spl; of a crate that is not read; of the program, with a body the model carries or not
        for (uses, found, more) in [
            (format!("use anchor_spl::associated_token::{ata};"), ata.into(), ""),
            (format!("use apart::{ata};"), format!("another_crate::apart::{ata}"), ""),
            ("use apart::*;".into(), format!("another_crate::{ata}"), ""),
            (format!("mod own {{ pub fn {ata}(a: Pubkey, b: Pubkey) -> Pubkey {{ b }} }}"), format!("own_{ata}"), "pub mod s2l_other_crates { pub fn own_get_associated_token_address(a: Pubkey, b: Pubkey) -> Pubkey { b } }"),
            (format!("mod own {{ pub fn {ata}(a: Pubkey, b: Pubkey) -> Pubkey {{ let mut c = b; c }} }}"), format!("another_crate::p::own::{ata}"), ""),
        ] {
            let called = if uses.starts_with("mod") { format!("own::{ata}") } else { ata.to_string() };
            becomes(&format!("{uses} {}", call(&called)), "", &format!("{uses} {} {more}", call(&found)));
        }
    }

    #[test]
    fn a_hash_says_its_algorithm() {
        let of = |uses: &str, f: &str, found: &str| {
            becomes(&format!("{uses} fn b(a: &[u8]) -> [u8; 32] {{ {f}(a).to_bytes() }}"), "", &format!("{uses} fn b(a: &[u8]) -> [u8; 32] {{ {found}(a).to_bytes() }}"));
        };
        of("use anchor_lang::solana_program::hash::hash;", "hash", "anchor_lang::solana_program::hash::hash");
        of("use anchor_lang::solana_program::{self, keccak};", "keccak::hashv", "anchor_lang::solana_program::keccak::hashv");
        of("use anchor_lang::solana_program::{self, keccak};", "solana_program::hash::hash", "anchor_lang::solana_program::hash::hash");
        of("use anchor_lang::solana_program::keccak as sha; mod hash {}", "sha::hash", "anchor_lang::solana_program::keccak::hash");
        of("mod solana { pub fn hash(a: &[u8]) -> Hash { H } } use solana::hash;", "hash", "hash");
    }

    #[test]
    fn methods_of_bytes() {
        let common = "pub trait Read { fn at(&self, i: usize) -> u8; }";
        let of = |impls: &str| {
            let common = format!("{common} {impls}").leak();
            linked(&[("p", COMMON, "use common::Read; fn f(x: &[u8]) -> u8 { x.at(1) } #[derive(Accounts)] struct A { #[account(constraint = f(&s.v) == 1)] s: Account<S> }"), ("common", "", common)]).0
        };
        let (one, none) = ("impl s2l_bytes { fn at (& self , i : usize) -> u8 { self [i] } }", "impl s2l_bytes { fn at () { loop { } ; } }");
        for of_type in ["&[u8]", "[u8]", "&'_ [u8]"] {
            assert!(of(&format!("impl Read for {of_type} {{ fn at(&self, i: usize) -> u8 {{ self[i] }} }}")).contains(one), "{of_type}");
        }
        // whose it is depends on what it is called on
        for other in ["Vec<u8>", "[u8; 4]", "str"] {
            assert!(of(&format!("impl Read for &[u8] {{ fn at(&self, i: usize) -> u8 {{ self[i] }} }} impl Read for {other} {{ fn at(&self, i: usize) -> u8 {{ 0 }} }}")).contains(none), "{other}");
        }
    }

    #[test]
    fn names_of_solana_and_spl_say_what_they_are() {
        // an integer of the clock, unless the name is the program's or an unread crate's
        for (lib, found) in [
            ("use anchor_lang::solana_program::clock::{Slot, UnixTimestamp as At}; #[account] struct S { a: Slot, b: Option<At> }", "u64, b: Option<i64>"),
            ("use anchor_lang::solana_program::clock; #[account] struct S { a: clock::Epoch, b: clock::Clock }", "u64, b: clock::Clock"),
            ("mod own { pub struct Slot; } use own::Slot; #[account] struct S { a: Slot, b: u8 }", "Slot, b: u8"),
            ("use apart::clock::Slot; #[account] struct S { a: Slot, b: u8 }", "Slot, b: u8"),
        ] {
            let at = lib.find("{ a: ").unwrap() + 5;
            becomes(lib, "", &format!("{}{found} }}", &lib[..at]));
        }
        // the discriminator of an instruction: its whole path
        let of = |uses: &str, found: &str| {
            let program = |disc: &str| format!("{uses} #[program] mod x {{ use super::*; #[instruction(discriminator = {disc})] pub fn go(ctx: Context<A>) -> Result<()> {{ Ok(()) }} }}");
            becomes(&program("Go::SPL_DISCRIMINATOR_SLICE"), "pub struct Went; impl Went { pub const SPL_DISCRIMINATOR_SLICE: u8 = 1; }", &program(found))
        };
        of("use anchor_spl::token::Go;", "Go::SPL_DISCRIMINATOR_SLICE");
        of("struct Go; impl Go { const SPL_DISCRIMINATOR_SLICE: u8 = 1; }", "Go::SPL_DISCRIMINATOR_SLICE");
        // a module that has another name here
        becomes("use crate::a as b; mod a { #[account] pub struct S { n: u64 } pub const N: u64 = 1; } const M: u64 = b::N + a::N; struct P { s: u8 }", "", "use crate::a as b; mod a { #[account] pub struct S { n: u64 } pub const N: u64 = 1; } const M: u64 = crate::a::N + a::N; struct P { s: u8 }");
    }

    #[test]
    fn a_type_of_another_crate_is_not_a_known_one() {
        let of = |lib: &str| on_disk(&[("p", COMMON, lib), ("common", "", "")], |dir| link(dir, &dir.join("src/lib.rs"), &build(dir), &|d| d.into()).map(|x| x.0).map_err(|e| e.to_string()));
        assert!(of("use apart::Token; #[derive(Accounts)] pub struct P { a: Program<Token> }").unwrap_err().contains("`apart::Token` has the name of another"));
        assert!(of("use anchor_spl::token::Token; #[derive(Accounts)] pub struct P { a: Program<Token> }").is_ok());
        // Anchor's own wrappers, whatever else has their name
        assert!(of("use anchor_lang::prelude::*; mod x { #[account] pub struct Signer { n: u64 } } #[derive(Accounts)] pub struct P { a: Signer }").unwrap().ends_with("pub struct P { a : Signer }"));
    }

    #[test]
    fn features_decide_what_a_crate_has() {
        let common = "#[cfg(feature = \"wide\")] pub const N: u64 = 3; #[cfg(not(feature = \"wide\"))] pub const N: u64 = 1;";
        let n = |manifest: &str, shared: &str| {
            let (out, _) = linked(&[("p", manifest, "const A: u64 = common::N;"), ("shared", shared, common)]);
            out.rsplit_once("pub const N : u64 = ").map_or(out.clone(), |x| if out.contains("cfg") { out.clone() } else { x.1.split(' ').next().unwrap().into() })
        };
        let depends = |more: &str| format!("[dependencies]\ncommon = {{ path = \"../shared\", package = \"shared\"{more} }}\n");
        let wide = "[features]\nwide = []\n";
        assert_eq!(n(&depends(""), wide), "1");
        assert_eq!(n(&depends(", features = [\"wide\"]"), wide), "3");
        assert_eq!(n(&depends(""), "[features]\ndefault = [\"wide\"]\nwide = []\n"), "3");
        assert_eq!(n(&depends(", default-features = false"), "[features]\ndefault = [\"wide\"]\nwide = []\n"), "1");
        assert_eq!(n(&format!("{}[features]\ndefault = [\"common/wide\"]\n", depends("")), wide), "3");
        assert_eq!(n(&format!("{}[features]\nbig = [\"common/wide\"]\n", depends("")), wide), "1");
        // a test build may turn it on, for this build too: the condition stays, which the model refuses
        assert_eq!(n(&format!("{}[dev-dependencies]\ncommon = {{ path = \"../shared\", features = [\"wide\"] }}\n", depends("")), wide), "const A : u64 = N ; pub mod s2l_other_crates { # [cfg (feature = \"wide\")] pub const N : u64 = 3 ; }");
        // the name of the library, and a crate that is not there
        assert_eq!(n("[dependencies]\nshared = { path = \"../shared\" }\n", "[lib]\nname = \"common\"\n[features]\nwide = []\n"), "1");
        assert_eq!(n("[dependencies]\ncommon = { path = \"../gone\" }\n", wide), "const A : u64 = common :: N ;");
    }

    #[test]
    fn what_the_crates_ask_of_anchor() {
        let users = |manifest: &str, given: &str| {
            let of = |dir: &Path| anchor_users(dir, &build(dir), &|d| d.into()).unwrap();
            on_disk(&[("p", manifest, ""), ("given", given, "")], of).into_iter().map(|u| (u.name.clone(), u.passed.into_iter().collect::<Vec<_>>().join(" "), u.others.into_iter().collect::<Vec<_>>().join(" "), u.always)).collect::<Vec<_>>()
        };
        let user = |name: &str, passed: &str, others: &str, always| (name.to_string(), passed.to_string(), others.to_string(), always);
        let given = "[features]\nlogs = [\"anchor-lang/event-cpi\"]\n[dependencies]\nanchor-lang = \"1\"\n";
        for (more, passed, always) in [("", "", true), (", features = [\"logs\"]", "anchor-lang/event-cpi", true), (", optional = true", "", false)] {
            assert_eq!(users(&format!("[dependencies]\nx-y = \"1\"\ngiven = {{ path = \"../given\"{more} }}\n"), given), [user("p", "", "x_y", true), user("given", passed, "anchor_lang", always)]);
        }
        assert_eq!(users("[dev-dependencies]\ngiven = { path = \"../given\", features = [\"logs\"] }\n", given), [user("p", "", "", true), user("given", "", "anchor_lang", false)]);
    }
}

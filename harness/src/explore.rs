//! Calls the history never made (`s2l-replay --explore <model.json>`).
//!
//! A program's mainnet history exercises only part of it: orrery's 214 transactions run 8 of its
//! 16 instructions, and ncn-snapshot's never run 4 of its 13. After the replay, both sides hold the
//! program's real state. The explorer then builds calls to every instruction from the program's
//! model (`s2l-model`: accounts structs, constraints, argument types) and from the values that the
//! state and the history hold. Each call is compared A vs B like a variant: run, compare, undo.
//!
//! The original program is the oracle that steers the search:
//!
//! - Anchor names the account a constraint failed on. For key constraints (`seeds`, `has_one`,
//!   `address`, `token::…`) and `require_keys_eq!`, it logs both keys (`Left:` / `Right:`). The
//!   explorer puts one in place of the other and tries again.
//! - A handler's own error (`AnchorError thrown in <file>:<line>`, or a program error code) means
//!   the call got through validation. The search then changes one thing at a time: an account, a
//!   signer, an argument, or the clock, moved just past a time or a slot the state holds. It keeps
//!   a change when the call gets deeper (validation fails at a later account, the handler is
//!   reached, the call succeeds) or ends somewhere new.
//!
//! Each instruction's successful call is then run:
//!
//! - with every variant family (`variants.rs`);
//! - with the program's accounts perturbed (`state:`), one scalar field at a time (0, 1, its
//!   maximum, ±1).
//!
//! It is then committed on both sides, so that the next round starts from the state it made.
//!
//! Against a generated skeleton (`--skeleton`), a call that its validation accepts stops at the
//! sentinel, and must be one that the original's validation accepts; after a commit it takes the
//! original's state. When no call of an instruction succeeds, the deepest one its validation
//! accepts is varied and perturbed all the same (nothing is committed); when its validation accepts
//! none, the accounts it lacks are made up (`explore/forge.rs`).
//!
//! There is no chain truth for these calls, only A = B. Signatures are not verified (the replay's
//! LiteSVM), so any account can sign, as the program's authorities do on chain.

mod forge;
mod targeted;

use {
    crate::{
        anchor::disc,
        diff_account,
        errors::{ErrorLines, Judge},
        replay::{sync_to_a, Skeleton, TxRec},
        variants::{self, Registry, Variant, VariantRun},
        AccountDiff,
    },
    litesvm::LiteSVM,
    serde::Serialize,
    serde_json::Value,
    sha2::{Digest, Sha256},
    solana_account::Account,
    solana_address::Address,
    solana_clock::Clock,
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_message::Message,
    solana_signature::Signature,
    solana_transaction::Transaction,
    std::{
        collections::{BTreeMap, BTreeSet},
        str::FromStr,
    },
};

/// The explorer's fee payer (funded on both sides).
pub const PAYER: [u8; 32] = [0xe1; 32];

const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const TOKEN_2022: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";

/// Program and sysvar ids by the name a model gives them (`Program<System>`,
/// `address = sysvar::instructions::ID`, `Sysvar<Clock>`), as in `tools/s2l_gen.py`.
fn known_id(name: &str) -> Option<Address> {
    let s = match name {
        "System" | "system_program" => "11111111111111111111111111111111",
        "Token" | "token" => TOKEN,
        "Token2022" | "token_2022" => TOKEN_2022,
        "AssociatedToken" | "associated_token" => "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
        "instructions" | "Instructions" => "Sysvar1nstructions1111111111111111111111111",
        "clock" | "Clock" => "SysvarC1ock11111111111111111111111111111111",
        "rent" | "Rent" => "SysvarRent111111111111111111111111111111111",
        "slot_hashes" | "SlotHashes" => "SysvarS1otHashes111111111111111111111111111",
        "stake_history" | "StakeHistory" => "SysvarStakeHistory1111111111111111111111111",
        "epoch_schedule" | "EpochSchedule" => "SysvarEpochSchedu1e111111111111111111111111",
        "recent_blockhashes" | "RecentBlockhashes" => "SysvarRecentB1ockHashes11111111111111111111",
        "ed25519_program" => "Ed25519SigVerify111111111111111111111111111",
        "secp256k1_program" => "KeccakSecp256k11111111111111111111111111111",
        "compute_budget" => "ComputeBudget111111111111111111111111111111",
        "bpf_loader_upgradeable" => "BPFLoaderUpgradeab1e11111111111111111111111",
        "memo" => "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr",
        _ => return None,
    };
    Address::from_str(s).ok()
}

// ---------------------------------------------------------------------------------------------
// Types and Borsh values

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ty {
    /// unsigned / signed integers and floats, by byte width
    U(usize),
    I(usize),
    F(usize),
    Bool,
    Key,
    Str,
    Arr(Box<Ty>, usize),
    Vec(Box<Ty>),
    Opt(Box<Ty>),
    Tuple(Vec<Ty>),
    /// a struct of the model
    Def(String),
}

/// A Borsh value: integers (and floats) as their bits, structs, tuples and arrays as lists.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Val {
    N(u128),
    B(bool),
    K([u8; 32]),
    S(Vec<u8>),
    L(Vec<Val>),
    O(Option<Box<Val>>),
}

fn tokens(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() || c == '_' {
            cur.push(c);
        } else {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            if !c.is_whitespace() {
                out.push(c.to_string());
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

struct TyParser<'a> {
    t: Vec<String>,
    i: usize,
    consts: &'a BTreeMap<String, u64>,
}

impl TyParser<'_> {
    fn peek(&self) -> &str {
        self.t.get(self.i).map(|s| s.as_str()).unwrap_or("")
    }
    fn next(&mut self) -> String {
        let s = self.peek().to_string();
        self.i += 1;
        s
    }
    fn ty(&mut self) -> Option<Ty> {
        match self.peek() {
            "[" => {
                self.i += 1;
                let e = self.ty()?;
                if self.next() != ";" {
                    return None;
                }
                let n = self.next();
                let n = n.trim_end_matches("usize").parse().ok().or_else(|| self.consts.get(&n).map(|&v| v as usize))?;
                (self.next() == "]").then(|| Ty::Arr(Box::new(e), n))
            }
            "(" => {
                self.i += 1;
                let mut v = vec![];
                while self.peek() != ")" {
                    v.push(self.ty()?);
                    if self.peek() == "," {
                        self.i += 1;
                    }
                }
                self.i += 1;
                Some(Ty::Tuple(v))
            }
            "" => None,
            _ => {
                let mut name = self.next();
                while self.peek() == ":" {
                    self.i += 2;
                    name = self.next();
                }
                let mut ps = vec![];
                if self.peek() == "<" {
                    self.i += 1;
                    loop {
                        ps.push(self.ty()?);
                        match self.next().as_str() {
                            "," => continue,
                            ">" => break,
                            _ => return None,
                        }
                    }
                }
                let one = |ps: &mut Vec<Ty>| Box::new(ps.remove(0));
                Some(match (name.as_str(), ps.len()) {
                    ("u8", 0) => Ty::U(1),
                    ("u16", 0) => Ty::U(2),
                    ("u32", 0) => Ty::U(4),
                    ("u64", 0) => Ty::U(8),
                    ("u128", 0) => Ty::U(16),
                    ("i8", 0) => Ty::I(1),
                    ("i16", 0) => Ty::I(2),
                    ("i32", 0) => Ty::I(4),
                    ("i64", 0) => Ty::I(8),
                    ("i128", 0) => Ty::I(16),
                    ("f32", 0) => Ty::F(4),
                    ("f64", 0) => Ty::F(8),
                    ("bool", 0) => Ty::Bool,
                    ("Pubkey" | "Address", 0) => Ty::Key,
                    ("String", 0) => Ty::Str,
                    ("Vec", 1) => Ty::Vec(one(&mut ps)),
                    ("Option", 1) => Ty::Opt(one(&mut ps)),
                    ("Box", 1) => *one(&mut ps),
                    (_, 0) => Ty::Def(name),
                    _ => return None,
                })
            }
        }
    }
}

fn take<'a>(d: &'a [u8], p: &mut usize, n: usize) -> Option<&'a [u8]> {
    let s = d.get(*p..p.checked_add(n)?)?;
    *p += n;
    Some(s)
}

fn max_of(n: usize) -> u128 {
    if n >= 16 { u128::MAX } else { (1u128 << (8 * n)) - 1 }
}

fn snake(s: &str) -> String {
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                o.push('_');
            }
            o.extend(c.to_lowercase());
        } else {
            o.push(c);
        }
    }
    o
}

// ---------------------------------------------------------------------------------------------
// The model

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub kind: String,
    pub inner: Option<String>,
    pub cons: Vec<Value>,
}

impl Field {
    fn has(&self, k: &str) -> bool {
        self.cons.iter().any(|c| c["kind"] == k)
    }
    fn writable(&self) -> bool {
        ["mut", "init", "close", "realloc", "zeroed"].iter().any(|k| self.has(k))
    }
    fn init(&self) -> Option<&Value> {
        self.cons.iter().find(|c| c["kind"] == "init")
    }
    fn seeded(&self) -> bool {
        self.has("seeds") || self.init().is_some_and(|c| !c["seeds"].is_null())
    }
    fn signer(&self) -> bool {
        self.kind == "Signer" || self.has("signer") || (self.init().is_some() && !self.seeded() && !self.has("associated_token"))
    }
}

#[derive(Clone, Debug)]
pub struct IxDef {
    pub name: String,
    /// `None`: an argument type the explorer cannot encode
    pub args: Vec<(String, Option<Ty>)>,
    pub fields: Vec<Field>,
    pub disc: [u8; 8],
}

pub struct Model {
    pub name: String,
    pub ixs: Vec<IxDef>,
    pub structs: BTreeMap<String, Vec<(String, Ty)>>,
    /// Borsh enums: each variant's field types (a value: `[variant index, fields…]`)
    pub enums: BTreeMap<String, Vec<Vec<Ty>>>,
    /// account discriminator → type name
    pub account_types: BTreeMap<[u8; 8], String>,
    /// the account types of another program → that program
    pub foreign: BTreeMap<String, Address>,
    pub consts: BTreeMap<String, u64>,
    /// `pubkey!("…")` constants
    pub key_consts: BTreeMap<String, Address>,
    /// the program's first error code (Anchor 0.14: 300; later: 6000)
    pub user_errors: u32,
}

impl Model {
    pub fn load(path: &str) -> Model {
        let m: Value = serde_json::from_slice(&std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap();
        let mut consts = BTreeMap::new();
        let mut key_consts = BTreeMap::new();
        if let Some(cs) = m["consts"].as_object() {
            for (k, v) in cs {
                let e = v["expr"].as_str().unwrap_or("").replace([' ', '_'], "");
                let digits: String = e.chars().take_while(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty() && digits.len() == e.trim_end_matches(|c: char| c.is_alphanumeric() && !c.is_ascii_digit()).len() {
                    if let Ok(n) = digits.parse() {
                        consts.insert(k.clone(), n);
                    }
                }
                if let Some(i) = e.find("pubkey!(\"") {
                    let rest = &e[i + 9..];
                    if let Some(j) = rest.find('"') {
                        if let Ok(a) = Address::from_str(&rest[..j]) {
                            key_consts.insert(k.clone(), a);
                        }
                    }
                }
            }
        }
        let parse = |s: &str| {
            let mut p = TyParser { t: tokens(s), i: 0, consts: &consts };
            let t = p.ty()?;
            (p.i == p.t.len()).then_some(t)
        };
        let mut structs = BTreeMap::new();
        let mut enums = BTreeMap::new();
        let mut account_types = BTreeMap::new();
        let mut foreign = BTreeMap::new();
        for t in m["types"].as_array().into_iter().flatten() {
            let name = t["name"].as_str().unwrap_or("").to_string();
            if let Some(vs) = t["variants"].as_array() {
                let variants: Option<Vec<Vec<Ty>>> = vs.iter().map(|v| v[1].as_array().into_iter().flatten().map(|f| parse(f["ty"].as_str()?)).collect()).collect();
                if let Some(vs) = variants.filter(|vs| !vs.is_empty() && vs.len() <= 256) {
                    enums.insert(name, vs);
                }
                continue;
            }
            let fields: Option<Vec<(String, Ty)>> = t["fields"]
                .as_array()
                .map(|fs| fs.iter().enumerate().map(|(i, f)| Some((f["name"].as_str().map(String::from).unwrap_or(i.to_string()), parse(f["ty"].as_str()?)?))).collect())
                .unwrap_or(Some(vec![]));
            if let Some(fs) = fields {
                structs.insert(name.clone(), fs);
                if t["attr"] == "account" {
                    // (a type of another crate may have been renamed)
                    let theirs = t["of"]["name"].as_str().unwrap_or(&name);
                    if let Some(k) = t["of"]["owner"].as_str().and_then(|o| key_consts.get(o)) {
                        foreign.insert(name.clone(), *k);
                    }
                    account_types.insert(disc("account", theirs), name);
                }
            }
        }
        let accounts = &m["accounts"];
        let ixs = m["instructions"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| {
                let name = i["name"].as_str().unwrap().to_string();
                let s = &accounts[i["accounts"].as_str().unwrap_or("")];
                IxDef {
                    disc: disc("global", &name),
                    args: i["args"].as_array().into_iter().flatten().map(|a| (a["name"].as_str().unwrap_or("").to_string(), a["ty"].as_str().and_then(parse))).collect(),
                    fields: s["fields"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|f| Field {
                            name: f["name"].as_str().unwrap_or("").to_string(),
                            kind: f["kind"].as_str().unwrap_or("").to_string(),
                            inner: f["inner"].as_str().map(String::from),
                            cons: f["constraints"].as_array().cloned().unwrap_or_default(),
                        })
                        .collect(),
                    name,
                }
            })
            .collect();
        let user_errors = m["errors"]["offset"].as_u64().unwrap_or(6000) as u32;
        Model { name: m["name"].as_str().unwrap_or("").to_string(), ixs, structs, enums, account_types, foreign, consts, key_consts, user_errors }
    }

    pub fn enc(&self, ty: &Ty, v: &Val, out: &mut Vec<u8>) -> Option<()> {
        match (ty, v) {
            (Ty::U(n) | Ty::I(n) | Ty::F(n), Val::N(x)) => out.extend_from_slice(&x.to_le_bytes()[..*n]),
            (Ty::Bool, Val::B(b)) => out.push(*b as u8),
            (Ty::Key, Val::K(k)) => out.extend_from_slice(k),
            (Ty::Str, Val::S(s)) => {
                out.extend((s.len() as u32).to_le_bytes());
                out.extend_from_slice(s)
            }
            (Ty::Arr(e, n), Val::L(xs)) if xs.len() == *n => {
                for x in xs {
                    self.enc(e, x, out)?
                }
            }
            (Ty::Vec(e), Val::L(xs)) => {
                out.extend((xs.len() as u32).to_le_bytes());
                for x in xs {
                    self.enc(e, x, out)?
                }
            }
            (Ty::Opt(_), Val::O(None)) => out.push(0),
            (Ty::Opt(e), Val::O(Some(x))) => {
                out.push(1);
                self.enc(e, x, out)?
            }
            (Ty::Tuple(ts), Val::L(xs)) if ts.len() == xs.len() => {
                for (t, x) in ts.iter().zip(xs) {
                    self.enc(t, x, out)?
                }
            }
            (Ty::Def(n), Val::L(xs)) => {
                let ts = self.def_types(n, xs.first())?;
                if ts.len() != xs.len() {
                    return None;
                }
                for (t, x) in ts.iter().zip(xs) {
                    self.enc(t, x, out)?
                }
            }
            _ => return None,
        }
        Some(())
    }

    pub fn dec(&self, ty: &Ty, d: &[u8], p: &mut usize, depth: usize) -> Option<Val> {
        if depth > 12 {
            return None;
        }
        let len = |p: &mut usize| take(d, p, 4).map(|s| u32::from_le_bytes(s.try_into().unwrap()) as usize);
        Some(match ty {
            Ty::U(n) | Ty::I(n) | Ty::F(n) => {
                let mut b = [0u8; 16];
                b[..*n].copy_from_slice(take(d, p, *n)?);
                Val::N(u128::from_le_bytes(b))
            }
            Ty::Bool => match take(d, p, 1)?[0] {
                0 => Val::B(false),
                1 => Val::B(true),
                _ => return None,
            },
            Ty::Key => Val::K(take(d, p, 32)?.try_into().unwrap()),
            Ty::Str => {
                let n = len(p)?;
                Val::S(take(d, p, n)?.to_vec())
            }
            Ty::Arr(e, n) => Val::L((0..*n).map(|_| self.dec(e, d, p, depth + 1)).collect::<Option<_>>()?),
            Ty::Vec(e) => {
                let n = len(p)?;
                if n > d.len() {
                    return None;
                }
                Val::L((0..n).map(|_| self.dec(e, d, p, depth + 1)).collect::<Option<_>>()?)
            }
            Ty::Opt(e) => match take(d, p, 1)?[0] {
                0 => Val::O(None),
                1 => Val::O(Some(Box::new(self.dec(e, d, p, depth + 1)?))),
                _ => return None,
            },
            Ty::Tuple(ts) => Val::L(ts.iter().map(|t| self.dec(t, d, p, depth + 1)).collect::<Option<_>>()?),
            Ty::Def(n) => match self.enums.get(n) {
                Some(vs) => {
                    let i = take(d, p, 1)?[0];
                    let fs = vs.get(i as usize)?;
                    Val::L(std::iter::once(Some(Val::N(i as u128))).chain(fs.iter().map(|t| self.dec(t, d, p, depth + 1))).collect::<Option<_>>()?)
                }
                None => Val::L(self.structs.get(n)?.iter().map(|(_, t)| self.dec(t, d, p, depth + 1)).collect::<Option<_>>()?),
            },
        })
    }

    /// The types of a defined type's value, in order: a struct's fields; an enum's variant index
    /// (`u8`), then the fields of the variant `first` names.
    fn def_types(&self, n: &str, first: Option<&Val>) -> Option<Vec<Ty>> {
        if let Some(vs) = self.enums.get(n) {
            let Some(Val::N(i)) = first else { return None };
            return Some(std::iter::once(Ty::U(1)).chain(vs.get(*i as usize)?.iter().cloned()).collect());
        }
        Some(self.structs.get(n)?.iter().map(|(_, t)| t.clone()).collect())
    }

    /// A few values of `ty` that need nothing from the state.
    fn defaults(&self, ty: &Ty, keys: &[Address], depth: usize) -> Vec<Val> {
        if depth > 6 {
            return vec![];
        }
        let first = |t: &Ty, i: usize| {
            let d = self.defaults(t, keys, depth + 1);
            d.get(i).or(d.first()).cloned()
        };
        match ty {
            Ty::U(n) => [1, 0, 1_000_000, 1_000_000_000, max_of(*n)].into_iter().map(|x| Val::N(x & max_of(*n))).collect(),
            Ty::I(n) => [1u128, 0, max_of(*n), 1_000_000_000, max_of(*n) >> 1].into_iter().map(|x| Val::N(x & max_of(*n))).collect(),
            Ty::F(8) => [1.0f64, 0.0, 1e9].into_iter().map(|x| Val::N(x.to_bits() as u128)).collect(),
            Ty::F(_) => [1.0f32, 0.0, 1e9].into_iter().map(|x| Val::N(x.to_bits() as u128)).collect(),
            Ty::Bool => vec![Val::B(true), Val::B(false)],
            Ty::Key => keys.iter().map(|k| Val::K(k.to_bytes())).collect(),
            Ty::Str => vec![Val::S(b"s2l".to_vec()), Val::S(vec![])],
            Ty::Arr(e, n) => {
                if **e == Ty::U(1) {
                    vec![Val::L(vec![Val::N(0); *n]), Val::L(vec![Val::N(1); *n])]
                } else {
                    (0..2).filter_map(|i| Some(Val::L(vec![first(e, i)?; *n]))).collect()
                }
            }
            Ty::Vec(e) => {
                let mut v = vec![Val::L(vec![])];
                if let Some(x) = first(e, 0) {
                    v.push(Val::L(vec![x.clone()]));
                    if let Some(y) = first(e, 1) {
                        v.push(Val::L(vec![x, y]));
                    }
                }
                v
            }
            Ty::Opt(e) => first(e, 0).map(|x| Val::O(Some(Box::new(x)))).into_iter().chain([Val::O(None)]).collect(),
            Ty::Tuple(ts) => (0..2).filter_map(|i| Some(Val::L(ts.iter().map(|t| first(t, i)).collect::<Option<_>>()?))).collect(),
            Ty::Def(n) => match (self.structs.get(n), self.enums.get(n)) {
                (Some(fs), _) => (0..2).filter_map(|i| Some(Val::L(fs.iter().map(|(_, t)| first(t, i)).collect::<Option<_>>()?))).collect(),
                // the first two variants
                (_, Some(vs)) => vs.iter().take(2).enumerate().filter_map(|(i, fs)| Some(Val::L(std::iter::once(Some(Val::N(i as u128))).chain(fs.iter().map(|t| first(t, 0))).collect::<Option<_>>()?))).collect(),
                _ => vec![],
            },
        }
    }

    /// An account of the program as its type's value, and the bytes the value took (the rest of
    /// the account follows it).
    fn decode_account(&self, data: &[u8]) -> Option<(String, Val, usize)> {
        let name = self.account_types.get(data.get(..8)?)?;
        let mut p = 8;
        let v = self.dec(&Ty::Def(name.clone()), data, &mut p, 0)?;
        Some((name.clone(), v, p))
    }
}

// ---------------------------------------------------------------------------------------------
// Values the state and the history hold

fn bump<K: Ord>(m: &mut BTreeMap<K, usize>, k: K) {
    *m.entry(k).or_default() += 1;
}

/// The most frequent first.
fn ranked<K: Ord + Clone>(m: Option<&BTreeMap<K, usize>>, cap: usize) -> Vec<K> {
    let mut v: Vec<(&K, &usize)> = m.into_iter().flatten().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    v.into_iter().take(cap).map(|(k, _)| k.clone()).collect()
}

#[derive(Default)]
struct Pool {
    by_ty: BTreeMap<Ty, BTreeMap<Val, usize>>,
    by_name: BTreeMap<(String, Ty), BTreeMap<Val, usize>>,
    /// accounts passed as a field of that name (history), keys stored in fields of that name
    /// (state), accounts of the program by their type's snake-case name
    keys: BTreeMap<String, BTreeMap<Address, usize>>,
    /// every key a value holds, whatever its name
    all_keys: BTreeMap<Address, usize>,
    times: BTreeSet<i64>,
    slots: BTreeSet<u64>,
}

impl Pool {
    fn walk(&mut self, m: &Model, name: &str, ty: &Ty, v: &Val) {
        bump(self.by_ty.entry(ty.clone()).or_default(), v.clone());
        bump(self.by_name.entry((name.to_string(), ty.clone())).or_default(), v.clone());
        match (ty, v) {
            (Ty::Key, Val::K(k)) => {
                bump(self.keys.entry(name.to_string()).or_default(), Address::from(*k));
                bump(&mut self.all_keys, Address::from(*k));
            }
            (Ty::I(8), Val::N(x)) => {
                let t = *x as u64 as i64;
                if (1_000_000_000..4_000_000_000).contains(&t) {
                    self.times.insert(t);
                }
            }
            (Ty::U(8), Val::N(x)) if name.contains("slot") && *x < 1 << 40 => {
                self.slots.insert(*x as u64);
            }
            (Ty::Vec(e) | Ty::Arr(e, _), Val::L(xs)) if **e != Ty::U(1) => {
                let one = name.strip_suffix('s').unwrap_or(name).to_string();
                for x in xs.iter().take(64) {
                    self.walk(m, &one, e, x)
                }
            }
            (Ty::Opt(e), Val::O(Some(x))) => self.walk(m, name, e, x),
            (Ty::Def(n), Val::L(xs)) => {
                if let Some(fs) = m.structs.get(n) {
                    for ((f, t), x) in fs.iter().zip(xs) {
                        self.walk(m, f, t, x)
                    }
                }
            }
            (Ty::Tuple(ts), Val::L(xs)) => {
                for (t, x) in ts.iter().zip(xs) {
                    self.walk(m, name, t, x)
                }
            }
            _ => {}
        }
    }

}

/// Candidate values of argument `name: ty`: the same name first (the history's, then the
/// state's), then the same type, then the defaults.
fn values(pools: [&Pool; 2], m: &Model, name: &str, ty: &Ty, keys: &[Address]) -> Vec<Val> {
    let mut out: Vec<Val> = vec![];
    let mut add = |v: Val| {
        if !out.contains(&v) && out.len() < 24 {
            out.push(v)
        }
    };
    for p in pools {
        for v in ranked(p.by_name.get(&(name.to_string(), ty.clone())), 6) {
            add(v)
        }
    }
    for p in pools {
        for v in ranked(p.by_ty.get(ty), 6) {
            add(v)
        }
    }
    // an Option or a Vec of a type the pools know
    for p in pools {
        match ty {
            Ty::Opt(e) => {
                for v in ranked(p.by_ty.get(e), 3) {
                    add(Val::O(Some(Box::new(v))))
                }
            }
            Ty::Vec(e) => {
                for v in ranked(p.by_ty.get(e), 3) {
                    add(Val::L(vec![v]))
                }
            }
            _ => {}
        }
    }
    for v in m.defaults(ty, keys, 0) {
        add(v)
    }
    out
}

/// The keys of both pools under `name`, the history's first.
fn named_keys(pools: [&Pool; 2], name: &str, cap: usize) -> Vec<Address> {
    let mut out = vec![];
    for p in pools {
        for k in ranked(p.keys.get(name), cap) {
            if !out.contains(&k) {
                out.push(k)
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Outcomes

#[derive(Clone, Debug, PartialEq, Eq)]
enum Out {
    Ok,
    /// validation failed at this account
    Acct { name: String, code: String },
    /// the handler's own error
    Body { code: String },
    /// the arguments did not decode
    Decode,
    Other(String),
}

impl Out {
    fn key(&self) -> String {
        match self {
            Out::Ok => "ok".into(),
            Out::Acct { name, code } => format!("account {name}: {code}"),
            Out::Body { code } => format!("handler: {code}"),
            Out::Decode => "arguments: InstructionDidNotDeserialize".into(),
            Out::Other(r) => r.clone(),
        }
    }
}

/// What the original's result and logs say: the outcome, and the two values a failed equality
/// check logged (`Left:` / `Right:`). Without Anchor's log (Anchor 0.14 writes none), a code from
/// `user_errors` on is the program's own: its handler's.
fn classify(result: &str, logs: &[String], user_errors: u32) -> (Out, Option<(String, String)>) {
    if result == "ok" {
        return (Out::Ok, None);
    }
    let i = logs.iter().rposition(|l| l.starts_with("Program log: AnchorError"));
    let lr = i.and_then(|i| {
        let rest = &logs[i + 1..];
        // two keys: each on its own line; two other values: `Left: 41`
        let at = |tag: &str| {
            let (j, v) = rest.iter().enumerate().find_map(|(j, l)| Some((j, l.strip_prefix(&format!("Program log: {tag}:"))?)))?;
            if v.is_empty() { rest.get(j + 1).map(|l| l.trim_start_matches("Program log: ").to_string()) } else { Some(v.trim().to_string()) }
        };
        Some((at("Left")?, at("Right")?))
    });
    let Some(i) = i else {
        return match result.split_once(", Custom(").and_then(|(_, c)| c.trim_end_matches("))").parse::<u32>().ok()) {
            Some(c) if c >= user_errors => (Out::Body { code: format!("Custom({c})") }, None),
            _ => (Out::Other(result.to_string()), None),
        };
    };
    let l = &logs[i];
    let code = l.split("Error Code: ").nth(1).and_then(|s| s.split('.').next()).unwrap_or("?").to_string();
    let out = if let Some(rest) = l.strip_prefix("Program log: AnchorError caused by account: ") {
        Out::Acct { name: rest.split('.').next().unwrap_or("").to_string(), code }
    } else if code == "InstructionDidNotDeserialize" {
        Out::Decode
    } else if let Some(rest) = l.strip_prefix("Program log: AnchorError thrown in ") {
        Out::Body { code: format!("{code} at {}", rest.split(". Error Code").next().unwrap_or("")) }
    } else {
        Out::Body { code }
    };
    (out, lr)
}

/// How far the call got: validation runs the accounts in order; an error after a CPI the program
/// made (an `init`, a transfer) comes from the handler or the account it creates. In the handler,
/// a later line of the source (`thrown in <file>:<line>`) counts as deeper.
fn depth(def: &IxDef, o: &Out, logs: &[String]) -> i32 {
    match o {
        Out::Ok => 1000,
        Out::Body { code } => 500 + code.rsplit(':').next().and_then(|l| l.parse::<i32>().ok()).unwrap_or(0).min(400),
        // Anchor deserializes every account first (`Account…`, `InvalidProgram…` errors), then
        // checks the constraints: a constraint error is deeper than any of the first pass
        Out::Acct { name, code } => {
            let pass = if code.starts_with("Account") || code.starts_with("InvalidProgram") { 0 } else { def.fields.len() as i32 };
            100 + pass + def.fields.iter().position(|f| &f.name == name).unwrap_or(0) as i32
        }
        Out::Other(_) if logs.iter().any(|l| l.ends_with(" invoke [2]")) => 450,
        Out::Other(_) => 60,
        Out::Decode => 10,
    }
}

// ---------------------------------------------------------------------------------------------
// The search

/// A history call's accounts and decoded arguments.
type HistCall = (Vec<Address>, Vec<Val>);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Assign {
    acc: Vec<Address>,
    args: Vec<Val>,
    /// indices into the clock options (0: the clock as it is)
    ts: usize,
    slot: usize,
}

#[derive(Debug, Default, Serialize)]
pub struct IxReport {
    pub name: String,
    /// calls in the replayed history (top level and through CPI)
    pub history: usize,
    pub probes: usize,
    pub ab_match: usize,
    /// rounds in which a call succeeded
    pub ok_rounds: Vec<usize>,
    /// against a skeleton: rounds in which no call succeeded and one got past the validation
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reached_rounds: Vec<usize>,
    /// against a skeleton: only with accounts made up (`forge.rs`) did a call get past it
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub forged: bool,
    /// how the original ended, over every probe
    pub outcomes: BTreeMap<String, usize>,
    /// the deepest outcome reached, over every round
    pub deepest: String,
    #[serde(skip)]
    deepest_depth: i32,
    /// variants of the successful calls (or of `reached_rounds`'): run, A = B, known gaps
    pub variants: (usize, usize, usize),
    /// state perturbations of the same calls: run, A = B, known gaps
    pub state: (usize, usize, usize),
    /// why the instruction was not explored
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped: Option<String>,
    /// a successful call, as run (accounts, data in hex)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Divergence {
    pub round: usize,
    pub instruction: String,
    pub label: String,
    pub a: String,
    pub b: String,
    pub account_diffs: Vec<AccountDiff>,
}

#[derive(Debug, Default, Serialize)]
pub struct ExploreReport {
    pub model: String,
    pub rounds: usize,
    pub budget: usize,
    pub instructions: Vec<IxReport>,
    pub divergences: Vec<Divergence>,
    pub known_gaps: BTreeMap<String, usize>,
    /// wallets given lamports to pay for an `init`
    pub funded: usize,
    /// token accounts made for a `token::` / `associated_token::` account (mint and owner as the
    /// constraint asks, a large balance): no account of the state fits it
    pub token_accounts_made: usize,
    /// accounts made for a `zero` account (Anchor 0.14's `init`): owned by the program, all
    /// zeroes, as large as the largest of its type in the state
    pub zeroed_accounts_made: usize,
    /// Token-2022 mints made (decimals 0 to 9, the explorer's key as authority): a call wants a
    /// Token-2022 mint and the state has none
    pub mints_made: usize,
    /// against a skeleton: calls that are no instruction of the model, and A = B among them
    pub entry: (usize, usize),
}

impl ExploreReport {
    pub fn hard_divergences(&self) -> usize {
        self.divergences.len()
    }
}

pub struct Explorer<'a> {
    pub model: Model,
    pub program: Address,
    pub budget: usize,
    pub rounds: usize,
    history: &'a [TxRec],
    /// values of the history's calls, and of the program's accounts now (rebuilt after each
    /// committed call)
    hpool: Pool,
    spool: Pool,
    /// the history's calls of each instruction, as assignments (most recent first)
    hist_calls: BTreeMap<String, Vec<HistCall>>,
    /// accounts of the program the explorer's committed calls created (most recent last)
    created: Vec<Address>,
    /// every account the history names (token accounts, mints, wallets, …)
    known: BTreeSet<Address>,
    payer: Address,
    seq: u64,
    funded: BTreeSet<Address>,
    /// this round: the program's accounts by discriminator, token accounts and mints
    by_disc: BTreeMap<[u8; 8], Vec<Address>>,
    token_accounts: Vec<Address>,
    mints: Vec<Address>,
    /// token accounts to make before a call that names them: address → (mint, owner)
    synth: BTreeMap<Address, (Address, Address)>,
    /// mint → its token program
    token_accounts_owner: BTreeMap<Address, Address>,
    /// `zero` accounts to make before a call that names them: address → size
    zeroed: BTreeMap<Address, usize>,
    /// the largest account of each type the state has held
    type_len: BTreeMap<String, usize>,
    /// this round: the keys and integers each program account holds
    own: BTreeMap<Address, (Vec<Address>, Vec<u128>)>,
    /// Token-2022 mints to make before a call that names them: address → decimals
    mint_make: BTreeMap<Address, u8>,
    /// this round: the keys and integers each program account holds, in field order, repeats
    /// kept (two accounts of a type line up field by field)
    leaves: BTreeMap<Address, Vec<Val>>,
    /// this round: each token account's mint and owner
    token_info: BTreeMap<Address, (Address, Address)>,
    /// the clock's time when the round's state was read
    now: i64,
    /// B is a skeleton: judged by its rule
    pub skeleton: Option<&'a Skeleton>,
    /// `--errors`
    pub errors: ErrorLines,
    pub report: ExploreReport,
}

fn rec_keys(r: &TxRec) -> Vec<Address> {
    let mut v: Vec<String> = r.account_keys.clone();
    if let Some(l) = &r.loaded_addresses {
        v.extend(l.writable.iter().cloned());
        v.extend(l.readonly.iter().cloned());
    }
    v.iter().filter_map(|s| Address::from_str(s).ok()).collect()
}

impl<'a> Explorer<'a> {
    pub fn new(model: Model, program: Address, history: &'a [TxRec], budget: usize, rounds: usize, path: &str) -> Self {
        let report = ExploreReport { model: path.to_string(), rounds, budget, ..Default::default() };
        Explorer {
            model,
            program,
            budget,
            rounds,
            history,
            hpool: Pool::default(),
            spool: Pool::default(),
            hist_calls: BTreeMap::new(),
            created: vec![],
            known: BTreeSet::new(),
            payer: Address::from(PAYER),
            seq: 0,
            funded: BTreeSet::new(),
            by_disc: BTreeMap::new(),
            token_accounts: vec![],
            mints: vec![],
            synth: BTreeMap::new(),
            token_accounts_owner: BTreeMap::new(),
            zeroed: BTreeMap::new(),
            type_len: BTreeMap::new(),
            own: BTreeMap::new(),
            mint_make: BTreeMap::new(),
            leaves: BTreeMap::new(),
            token_info: BTreeMap::new(),
            now: 0,
            skeleton: None,
            errors: ErrorLines::Ignore,
            report,
        }
    }

    /// The history's calls to the program: arguments and accounts by name, and each call whole.
    fn harvest_history(&mut self) -> BTreeMap<String, usize> {
        let mut calls = BTreeMap::new();
        for r in self.history.iter().filter(|r| !r.missing) {
            let keys = rec_keys(r);
            self.known.extend(keys.iter().copied());
            let inner = r.inner_instructions.iter().flatten().flat_map(|s| s.instructions.iter());
            for ix in r.instructions.iter().chain(inner) {
                if keys.get(ix.program_id_index) != Some(&self.program) {
                    continue;
                }
                let data = bs58::decode(&ix.data).into_vec().unwrap_or_default();
                let Some(def) = self.model.ixs.iter().find(|d| data.len() >= 8 && data[..8] == d.disc) else { continue };
                bump(&mut calls, def.name.clone());
                let mut p = 8;
                let mut args = vec![];
                for (name, ty) in &def.args {
                    let Some(ty) = ty else { break };
                    let Some(v) = self.model.dec(ty, &data, &mut p, 0) else { break };
                    self.hpool.walk(&self.model, name, ty, &v);
                    args.push(v);
                }
                let accs: Vec<Address> = ix.accounts.iter().filter_map(|&i| keys.get(i).copied()).collect();
                for (f, k) in def.fields.iter().zip(&accs) {
                    bump(self.hpool.keys.entry(f.name.clone()).or_default(), *k);
                }
                if args.len() == def.args.len() && accs.len() >= def.fields.len() {
                    let v = self.hist_calls.entry(def.name.clone()).or_default();
                    let call = (accs, args);
                    v.retain(|c| *c != call);
                    v.insert(0, call);
                    v.truncate(16);
                }
            }
        }
        calls
    }

    /// The program's accounts now: their values by field name, and their keys by type.
    fn harvest_state(&mut self, a: &LiteSVM, owned: &BTreeSet<Address>) {
        self.by_disc.clear();
        self.own.clear();
        self.leaves.clear();
        self.token_info.clear();
        self.now = a.get_sysvar::<Clock>().unix_timestamp;
        self.spool = Pool::default();
        for k in owned {
            let Some(acc) = a.get_account(k) else { continue };
            if acc.owner != self.program {
                continue;
            }
            if acc.data.len() >= 8 {
                self.by_disc.entry(acc.data[..8].try_into().unwrap()).or_default().push(*k);
            }
            if let Some((name, v, _)) = self.model.decode_account(&acc.data) {
                let n = self.type_len.entry(name.clone()).or_default();
                *n = (*n).max(acc.data.len());
                let (mut keys, mut nums) = (vec![], vec![]);
                own_values(&v, &mut keys, &mut nums);
                self.own.insert(*k, (keys, nums));
                let mut l = vec![];
                leaves(&v, &mut l);
                self.leaves.insert(*k, l);
                bump(self.spool.keys.entry(snake(&name)).or_default(), *k);
                let ty = Ty::Def(name.clone());
                self.spool.walk(&self.model, &snake(&name), &ty, &v);
            }
        }
        let token_programs = [Address::from_str(TOKEN).unwrap(), Address::from_str(TOKEN_2022).unwrap()];
        self.token_accounts.clear();
        self.mints.clear();
        for k in &self.known {
            let Some(acc) = a.get_account(k) else { continue };
            if !token_programs.contains(&acc.owner) {
                continue;
            }
            let n = acc.data.len();
            if n == 165 || (n > 165 && acc.data[165] == 2) {
                self.token_accounts.push(*k);
                let key = |o: usize| Address::from(<[u8; 32]>::try_from(&acc.data[o..o + 32]).unwrap());
                self.token_info.insert(*k, (key(0), key(32)));
            } else if n == 82 || (n > 165 && acc.data[165] == 1) {
                self.mints.push(*k);
                self.token_accounts_owner.insert(*k, acc.owner);
            }
        }
    }

    /// The program's ProgramData account (its bytes differ between the sides: each its ELF).
    fn programdata(&self) -> Address {
        Address::find_program_address(&[self.program.as_ref()], &known_id("bpf_loader_upgradeable").unwrap()).0
    }

    /// The token program that owns `mint`, if it is a mint.
    fn token_program_of(&self, mint: &Address) -> Option<Address> {
        self.mints.contains(mint).then_some(())?;
        let tp = [crate::spl::TOKEN_ID, crate::spl::TOKEN_2022_ID];
        self.token_accounts_owner.get(mint).copied().filter(|p| tp.contains(p))
    }

    /// The token account a `token::` / `associated_token::` constraint asks for, given the call's
    /// other accounts: its address, mint and owner. For an `init_if_needed` associated token
    /// account, the address only matters (the init makes it): the third value says whether the
    /// explorer must make the account itself.
    fn token_target(&self, def: &IxDef, f: &Field, s: &Assign) -> Option<(Address, (Address, Address), bool)> {
        let (c, make) = match f.cons.iter().find(|c| c["kind"] == "token_account" || c["kind"] == "associated_token") {
            Some(c) if f.init().is_none() => (c, true),
            _ => match f.init() {
                Some(i) if i["init_kind"] == "associated_token" => (&i["args"], false),
                _ => return None,
            },
        };
        let associated = !make || c["kind"] == "associated_token";
        let at = |name: &Value| name.as_str().and_then(|n| def.fields.iter().position(|g| g.name == n));
        let (mi, oi) = (at(&c["mint"])?, at(if c["authority"].is_null() { &c["wallet"] } else { &c["authority"] })?);
        let (mint, owner) = (s.acc[mi], s.acc[oi]);
        let tp = self.token_program_of(&mint)?;
        let k = if associated { crate::spl::ata(&owner, &mint, &tp) } else { synth_address(&mint, &owner) };
        Some((k, (mint, owner), make))
    }

    /// Note the token accounts the assignments name that `neighbors` derived (made at the probe).
    fn plan_tokens(&mut self, def: &IxDef, v: &[Assign]) {
        for s in v {
            for (j, f) in def.fields.iter().enumerate() {
                if let Some((k, mo, true)) = self.token_target(def, f, s) {
                    if s.acc[j] == k {
                        self.synth.entry(k).or_insert(mo);
                    }
                }
            }
        }
    }

    fn fresh(&mut self, tag: &str) -> Address {
        self.seq += 1;
        let h = Sha256::digest(format!("s2l-explore:{}:{tag}:{}", self.program, self.seq).as_bytes());
        Address::from(<[u8; 32]>::try_from(&h[..]).unwrap())
    }

    /// Candidate accounts for each field of `def`, the likeliest first.
    fn candidates(&mut self, def: &IxDef) -> Vec<Vec<Address>> {
        let token_programs = [Address::from_str(TOKEN).unwrap(), Address::from_str(TOKEN_2022).unwrap()];
        let add = |c: &mut Vec<Address>, k: Address| {
            if !c.contains(&k) && c.len() < 32 {
                c.push(k)
            }
        };
        let mut out = vec![];
        for f in &def.fields {
            let mut c: Vec<Address> = vec![];
            let named: Vec<Address> = named_keys([&self.hpool, &self.spool], &f.name, 32);
            let inner = f.inner.clone().unwrap_or_default();
            // `address = …`: a known id or constant
            if let Some(e) = f.cons.iter().find(|c| c["kind"] == "address").and_then(|c| c["address"].as_str()) {
                let e = e.replace(' ', "");
                let parts: Vec<&str> = e.split("::").collect();
                let id = match parts.as_slice() {
                    ["crate", "ID"] | ["ID"] | ["crate", "id()"] | ["id()"] => Some(self.program),
                    [.., m, "ID"] => known_id(m),
                    [c] => self.model.key_consts.get(*c).copied(),
                    _ => None,
                };
                if let Some(id) = id {
                    out.push(vec![id]);
                    continue;
                }
            }
            // `zero` (Anchor 0.14's `init`): an account of zeroes the program owns, which the call
            // initializes; made at the probe
            if f.has("zeroed") {
                if let Some(&n) = self.type_len.get(&inner) {
                    let k = self.fresh(&f.name);
                    self.zeroed.insert(k, n);
                    c.push(k);
                }
            }
            if let Some(init) = f.init() {
                // a new account: a PDA (the original names it if this one is wrong), or a key
                let k = self.fresh(&f.name);
                c.push(k);
                if init["if_needed"] == true {
                    for k in named {
                        add(&mut c, k)
                    }
                }
                out.push(c);
                continue;
            }
            match f.kind.as_str() {
                "Program" | "Interface" => {
                    if inner == "TokenInterface" {
                        // the token program the history passed here first (Token-2022 for a
                        // Token-2022 mint), then both
                        for k in named.iter().filter(|k| token_programs.contains(k)) {
                            add(&mut c, *k)
                        }
                        for k in token_programs {
                            add(&mut c, k)
                        }
                    } else if let Some(id) = known_id(&inner) {
                        c.push(id);
                    }
                    for k in named {
                        add(&mut c, k)
                    }
                    add(&mut c, self.program);
                }
                "Sysvar" => {
                    if let Some(id) = known_id(&inner) {
                        c.push(id)
                    }
                }
                "Account" | "AccountLoader" | "ProgramAccount" | "InterfaceAccount" | "Box" => {
                    if inner == "TokenAccount" || inner == "Mint" {
                        let pool = if inner == "Mint" { &self.mints } else { &self.token_accounts };
                        for k in named.iter().filter(|k| pool.contains(k)).chain(pool.iter()) {
                            add(&mut c, *k)
                        }
                        // the call passes Token-2022 and the state has no Token-2022 mint: mints
                        // the explorer makes, one per decimals (a handler may require one)
                        let wants_2022 = def.fields.iter().any(|g| g.kind == "Program" && g.inner.as_deref() == Some("Token2022"));
                        let has_2022 = self.mints.iter().any(|m| self.token_accounts_owner.get(m) == Some(&crate::spl::TOKEN_2022_ID) && !self.mint_make.contains_key(m));
                        if inner == "Mint" && wants_2022 && !has_2022 {
                            for d in 0..=9u8 {
                                let h = Sha256::digest([b"s2l-explore-mint".as_slice(), self.program.as_ref(), &[d]].concat());
                                let k = Address::from(<[u8; 32]>::try_from(&h[..]).unwrap());
                                self.mint_make.insert(k, d);
                                c.push(k);
                            }
                        }
                    } else if inner == "ProgramData" {
                        add(&mut c, self.programdata());
                    } else {
                        let all = self.by_disc.get(&disc("account", &inner)).cloned().unwrap_or_default();
                        let ranked_type = named_keys([&self.hpool, &self.spool], &snake(&inner), 32);
                        let created: Vec<Address> = self.created.iter().rev().copied().collect();
                        for k in created.iter().chain(named.iter()).chain(ranked_type.iter()).filter(|k| all.contains(k)).chain(all.iter().rev()) {
                            add(&mut c, *k)
                        }
                    }
                }
                _ => {
                    // Signer, UncheckedAccount, AccountInfo, SystemAccount
                    let payer_role = def.fields.iter().any(|g| g.init().is_some_and(|i| i["payer"].as_str() == Some(&f.name)));
                    if payer_role {
                        add(&mut c, self.payer);
                    }
                    for k in named {
                        add(&mut c, k)
                    }
                    add(&mut c, self.payer);
                    // a key the program's accounts hold (an authority, a whitelisted operator)
                    for k in ranked(Some(&self.spool.all_keys), 24) {
                        if k != self.program && !self.by_disc.values().any(|v| v.contains(&k)) {
                            add(&mut c, k)
                        }
                    }
                }
            }
            if c.is_empty() {
                c.push(self.fresh(&f.name));
            }
            out.push(c);
        }
        out
    }

    fn build(&self, def: &IxDef, s: &Assign) -> Option<Instruction> {
        let mut data = def.disc.to_vec();
        for ((_, ty), v) in def.args.iter().zip(&s.args) {
            self.model.enc(ty.as_ref()?, v, &mut data)?;
        }
        let accounts = def
            .fields
            .iter()
            .zip(&s.acc)
            .map(|(f, k)| AccountMeta { pubkey: *k, is_signer: f.signer(), is_writable: f.writable() })
            // past the struct's (`remaining_accounts`, which a CPI uses): writable, the most a
            // CPI may need
            .chain(s.acc.iter().skip(def.fields.len()).map(|k| AccountMeta { pubkey: *k, is_signer: false, is_writable: true }))
            .collect();
        Some(Instruction { program_id: self.program, accounts, data })
    }

    /// Lamports for the wallets that pay for an `init`, and the token accounts and `zero`
    /// accounts the call needs made (both sides alike).
    fn fund(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, s: &Assign) {
        for k in &s.acc {
            let Some(&d) = self.mint_make.get(k) else { continue };
            if a.get_account(k).is_some() || b.get_account(k).is_some() {
                continue;
            }
            let acc = crate::spl::account(a, crate::spl::TOKEN_2022_ID, crate::spl::mint_data(&self.payer, 1_000_000_000_000_000_000, d));
            a.set_account(*k, acc.clone()).unwrap();
            b.set_account(*k, acc).unwrap();
            self.known.insert(*k);
            self.mints.push(*k);
            self.token_accounts_owner.insert(*k, crate::spl::TOKEN_2022_ID);
            self.report.mints_made += 1;
        }
        for k in &s.acc {
            let Some(&n) = self.zeroed.get(k) else { continue };
            if a.get_account(k).is_some() || b.get_account(k).is_some() {
                continue;
            }
            let acc = Account { lamports: a.minimum_balance_for_rent_exemption(n), data: vec![0; n], owner: self.program, executable: false, rent_epoch: 0 };
            a.set_account(*k, acc.clone()).unwrap();
            b.set_account(*k, acc).unwrap();
            self.report.zeroed_accounts_made += 1;
        }
        for k in &s.acc {
            let Some(&(mint, owner)) = self.synth.get(k) else { continue };
            if a.get_account(k).is_some() || b.get_account(k).is_some() {
                continue;
            }
            let Some(m) = a.get_account(&mint) else { continue };
            let data = crate::spl::TokenAccountState::new(mint, owner, 1_000_000_000_000_000).pack(m.owner == crate::spl::TOKEN_2022_ID);
            let acc = crate::spl::account(a, m.owner, data);
            a.set_account(*k, acc.clone()).unwrap();
            b.set_account(*k, acc).unwrap();
            self.report.token_accounts_made += 1;
        }
        for (f, k) in def.fields.iter().zip(&s.acc) {
            let pays = def.fields.iter().any(|g| g.init().is_some_and(|i| i["payer"].as_str() == Some(&f.name)));
            if !pays || *k == self.payer {
                continue;
            }
            let acc = a.get_account(k);
            if acc.as_ref().is_some_and(|x| x.owner != Address::default() || x.lamports >= 10_000_000_000) || acc != b.get_account(k) {
                continue;
            }
            let mut x = acc.unwrap_or(Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 });
            x.lamports += 100_000_000_000;
            a.set_account(*k, x.clone()).unwrap();
            b.set_account(*k, x).unwrap();
            self.funded.insert(*k);
        }
    }

    fn clock_options(&self) -> (Vec<Option<i64>>, Vec<Option<u64>>) {
        let times: BTreeSet<i64> = self.hpool.times.union(&self.spool.times).copied().collect();
        let slots: BTreeSet<u64> = self.hpool.slots.union(&self.spool.slots).copied().collect();
        // each time the state holds, and the second after it (a deadline's both sides); then
        // later days than the clock's, for what only time unlocks (a day's accounting, an epoch
        // that must have come)
        let mut ts: Vec<Option<i64>> = std::iter::once(None).chain(times.iter().rev().take(12).flat_map(|t| [Some(t + 1), Some(*t)])).collect();
        for d in [1, 7, 30, 365] {
            let t = Some(self.now + d * 86_400);
            if !ts.contains(&t) {
                ts.push(t);
            }
        }
        let sl = std::iter::once(None).chain(slots.iter().rev().take(12).map(|s| Some(s + 1))).collect();
        (ts, sl)
    }

    fn set_clock(a: &mut LiteSVM, b: &mut LiteSVM, ts: Option<i64>, slot: Option<u64>) -> Option<Clock> {
        if ts.is_none() && slot.is_none() {
            return None;
        }
        let old = a.get_sysvar::<Clock>();
        let mut c = old.clone();
        if let Some(t) = ts {
            c.unix_timestamp = t;
        }
        if let Some(s) = slot {
            c.slot = s;
            c.epoch = s / 432_000;
        }
        a.set_sysvar(&c);
        b.set_sysvar(&c);
        Some(old)
    }

    fn probe(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, ix: Instruction, label: String, clock: (Option<i64>, Option<u64>)) -> Option<VariantRun> {
        self.probe_var(a, b, &Variant { label, setup: vec![], ixs: vec![ix], payer: None }, clock)
    }

    fn probe_var(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, var: &Variant, clock: (Option<i64>, Option<u64>)) -> Option<VariantRun> {
        self.seq += 1;
        let mut seed = [0x5eu8; 64];
        seed[..8].copy_from_slice(&self.seq.to_le_bytes());
        let old = Self::set_clock(a, b, clock.0, clock.1);
        let (program, programdata) = (self.program, self.programdata());
        let ignored = |k: &Address| *k == program || *k == programdata;
        let judge = Judge { skeleton: self.skeleton, errors: self.errors };
        let r = variants::run_with(a, b, var, self.payer, seed, &ignored, judge, &ignored, None);
        if let Some(c) = old {
            a.set_sysvar(&c);
            b.set_sysvar(&c);
        }
        r
    }

    fn note(&mut self, round: usize, ix: &str, r: &VariantRun) -> bool {
        if r.ab_match {
            return true;
        }
        if let Some(g) = &r.known_gap {
            bump(&mut self.report.known_gaps, g.clone());
            return false;
        }
        self.report.divergences.push(Divergence { round, instruction: ix.to_string(), label: r.label.clone(), a: r.a.clone(), b: r.b.clone(), account_diffs: r.account_diffs.clone() });
        false
    }

    /// The program's state, the history, then `rounds` rounds over every instruction.
    pub fn run(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, owned: &mut BTreeSet<Address>, registry: &Registry) {
        let hist = self.harvest_history();
        self.report.instructions = self
            .model
            .ixs
            .iter()
            .map(|d| IxReport {
                name: d.name.clone(),
                history: hist.get(&d.name).copied().unwrap_or(0),
                skipped: d.args.iter().find(|(_, t)| t.is_none()).map(|(n, _)| format!("argument {n}: a type the explorer cannot encode")),
                ..Default::default()
            })
            .collect();
        if self.skeleton.is_some() {
            let fund = Account { lamports: 1_000_000_000_000, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 };
            forge::set(a, self.payer, Some(fund.clone()));
            forge::set(b, self.payer, Some(fund));
            self.entry(a, b);
        }
        for round in 1..=self.rounds {
            let fund = Account { lamports: 1_000_000_000_000, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 };
            a.set_account(self.payer, fund.clone()).unwrap();
            b.set_account(self.payer, fund).unwrap();
            self.harvest_state(a, owned);
            for i in 0..self.model.ixs.len() {
                if self.report.instructions[i].skipped.is_some() {
                    continue;
                }
                let def = self.model.ixs[i].clone();
                self.search(a, b, &def, i, round, owned, registry);
            }
        }
        self.report.funded = self.funded.len();
    }

    /// Search calls of `def` from the current state; commit up to `MAX_OK` successful ones.
    #[allow(clippy::too_many_arguments)]
    fn search(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, i: usize, round: usize, owned: &mut BTreeSet<Address>, registry: &Registry) {
        const MAX_OK: usize = 3;
        let cands = self.candidates(def);
        let keys: Vec<Address> = cands.iter().filter_map(|c| c.first().copied()).chain([self.payer, self.program]).collect();
        let argc: Vec<Vec<Val>> = def.args.iter().map(|(n, t)| values([&self.hpool, &self.spool], &self.model, n, t.as_ref().unwrap(), &keys)).collect();
        if argc.iter().any(|c| c.is_empty()) {
            self.report.instructions[i].skipped = Some("an argument with no value to try".into());
            return;
        }
        let hist: Vec<Assign> = self.hist_calls.get(&def.name).into_iter().flatten().map(|(acc, args)| Assign { acc: acc.clone(), args: args.clone(), ts: 0, slot: 0 }).collect();
        let (tso, slo) = self.clock_options();
        // of those, the instants to try first after a handler's error: the second after each time
        // the state holds (it passes `>=` and `>` alike) and the later days
        let after: BTreeSet<usize> = (0..tso.len()).filter(|&k| tso[k].is_some_and(|x| !self.hpool.times.contains(&x) && !self.spool.times.contains(&x))).collect();
        let debug = std::env::var("S2L_EXPLORE_DEBUG").is_ok_and(|v| v == def.name || v == "*");
        let field_index = |name: &str| def.fields.iter().position(|f| f.name == name);
        // the most recent call of the history, else the likeliest candidates
        let first = hist.first().cloned().unwrap_or(Assign { acc: cands.iter().map(|c| c[0]).collect(), args: argc.iter().map(|c| c[0].clone()).collect(), ts: 0, slot: 0 });
        let (mut best_depth, mut best) = (-1, first.clone());
        let mut visited: BTreeSet<Assign> = BTreeSet::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        // the handler errors whose later instants went first
        let mut timed: BTreeSet<String> = BTreeSet::new();
        let mut neighbors: Vec<Assign> = vec![];
        // tried before the neighbors: the first call, then each correction the original asks for
        let mut pending: Vec<Assign> = vec![first.clone()];
        let (mut probes, mut oks) = (0, 0);
        // against a skeleton: the deepest call the validation accepts and the handler refuses
        let mut reached: Option<(i32, Assign, Instruction)> = None;
        while probes < self.budget {
            let repairing = !pending.is_empty();
            let Some(s) = pending.pop().or_else(|| neighbors.pop()) else { break };
            if !visited.insert(s.clone()) {
                continue;
            }
            let Some(ix) = self.build(def, &s) else { continue };
            self.fund(a, b, def, &s);
            probes += 1;
            let label = format!("explore:{}", def.name);
            let Some(r) = self.probe(a, b, ix.clone(), label, (tso[s.ts], slo[s.slot])) else { continue };
            let (out, lr) = classify(&r.a, &r.logs_a, self.model.user_errors);
            let rep = &mut self.report.instructions[i];
            rep.probes += 1;
            bump(&mut rep.outcomes, out.key());
            if self.note(round, &def.name, &r) {
                self.report.instructions[i].ab_match += 1;
            }
            let d = depth(def, &out, &r.logs_a);
            let novel = seen.insert(out.key());
            if debug {
                let acc: Vec<String> = s.acc.iter().map(|k| k.to_string()[..6].to_string()).collect();
                eprintln!("[explore {} r{round} #{probes}] depth {d} {} | lr {:?} | acc {:?} | args {:.160} | clock {:?}/{:?}", def.name, out.key(), lr, acc, format!("{:?}", s.args), tso[s.ts], slo[s.slot]);
                if std::env::var("S2L_EXPLORE_DEBUG_LOGS").is_ok() {
                    for l in r.logs_a.iter().rev().take(8).rev() {
                        eprintln!("      {l}");
                    }
                }
            }
            if out != Out::Ok && r.ab_match && self.skeleton.is_some_and(|k| k.reached(&r.b)) && reached.as_ref().is_none_or(|x| d > x.0) {
                reached = Some((d, s.clone(), ix.clone()));
            }
            if out == Out::Ok {
                oks += 1;
                if oks == 1 {
                    self.perturb(a, b, def, i, round, &s, &ix, registry);
                }
                self.commit(a, b, def, i, round, (tso[s.ts], slo[s.slot]), ix, owned);
                self.harvest_state(a, owned);
                if oks >= MAX_OK {
                    break;
                }
            }
            // a new best: deeper, as deep with another outcome, or a correction as deep (it moves
            // the search to another account: another user, another position)
            if d > best_depth || (d == best_depth && (novel || repairing)) {
                (best_depth, best) = (d, s.clone());
                let rep = &mut self.report.instructions[i];
                if rep.deepest.is_empty() || d >= rep.deepest_depth {
                    rep.deepest = out.key();
                    rep.deepest_depth = d;
                }
                // one change at a time from the new best; popped from the end
                neighbors = self.neighbors(def, &s, &out, &cands, &argc, &hist, tso.len(), slo.len());
                // after a handler's own error: the first time it is the best, a later instant first
                // (a phase not over yet: a deadline, a maturity the state names, or a later day;
                // nearest first); then another account of the same type, whole (an account in the
                // wrong state: a closed position, a settled bond); then the rest. After any other
                // error, the swaps last
                let sw = self.swaps(def, &s, &cands);
                if matches!(out, Out::Body { .. }) {
                    let first = timed.insert(out.key());
                    let later = |t: &Assign| first && after.contains(&t.ts) && t.acc == s.acc && t.args == s.args && t.slot == s.slot && tso[t.ts].is_some_and(|x| x > tso[s.ts].unwrap_or(self.now));
                    let (mut clock, rest): (Vec<Assign>, Vec<Assign>) = neighbors.drain(..).partition(later);
                    clock.sort_by_key(|t| std::cmp::Reverse(tso[t.ts]));
                    if debug {
                        eprintln!("[order] later instants {}, swaps {}, the rest {}", clock.len(), sw.len(), rest.len());
                    }
                    neighbors = rest;
                    neighbors.extend(sw);
                    neighbors.extend(clock);
                } else {
                    neighbors.splice(0..0, sw);
                }
                self.plan_tokens(def, &neighbors);
            }
            // the original's correction of this call, whether or not it was the best: the other
            // side of a failed equality; an account a CPI needed and the call did not pass (the
            // associated token account `init_if_needed` creates), in place of an account to
            // create or one that does not exist
            pending.extend(lr.as_ref().and_then(|lr| Self::repair(def, &s, &out, lr)));
            pending.extend(self.unknown(a, def, &s, &r.logs_a));
            // a token constraint failed on a token account: the account the model says it must be
            // (the owner's associated account, or one the explorer makes), tried first
            if let Out::Acct { name, .. } = &out {
                if let Some(j) = field_index(name) {
                    if let Some((k, mo, make)) = self.token_target(def, &def.fields[j], &s).filter(|(k, _, _)| *k != s.acc[j]) {
                        if make {
                            self.synth.entry(k).or_insert(mo);
                        }
                        let mut t = s.clone();
                        t.acc[j] = k;
                        pending.push(t);
                    }
                }
            }
            pending.retain(|t| !visited.contains(t));
        }
        // a skeleton is judged on its validation: a call that gets past it is enough
        if let Some((_, s, ix)) = reached.filter(|_| oks == 0) {
            self.report.instructions[i].reached_rounds.push(round);
            self.perturb(a, b, def, i, round, &s, &ix, registry);
        }
        let rep = &self.report.instructions[i];
        if self.skeleton.is_some() && round == self.rounds && rep.ok_rounds.is_empty() && rep.reached_rounds.is_empty() {
            self.forge(a, b, def, i, round, vec![first, best], &cands, &argc, registry);
        }
    }

    /// Another account of the program's own type in a field, with what that implies, in one
    /// move (no single change gets from one position, bond or vote to another):
    /// - the keys and integers the call took from the old account (its owner as signer, its
    ///   index as argument), taken from the new one, field by field;
    /// - a program account holding a key that changes, the one of its type holding the new key
    ///   (the new owner's user state);
    /// - the token accounts of a key that changes, the new key's (the state's, else one the
    ///   explorer makes).
    ///
    /// An account another one of the call holds the key of (the question a vote record names)
    /// is not swapped alone: the holder's swap moves it.
    fn swaps(&mut self, def: &IxDef, s: &Assign, cands: &[Vec<Address>]) -> Vec<Assign> {
        let mut v = vec![];
        for (j, f) in def.fields.iter().enumerate() {
            if !matches!(f.kind.as_str(), "Account" | "AccountLoader" | "ProgramAccount" | "Box") || f.init().is_some() {
                continue;
            }
            let Some(old) = self.leaves.get(&s.acc[j]).cloned() else { continue };
            let held = Val::K(s.acc[j].to_bytes());
            if (0..def.fields.len()).any(|i| i != j && self.leaves.get(&s.acc[i]).is_some_and(|l| l.contains(&held))) {
                continue;
            }
            for k in cands[j].iter().rev().filter(|k| **k != s.acc[j]) {
                let Some(new) = self.leaves.get(k) else { continue };
                if new.len() != old.len() {
                    continue;
                }
                let mut t = s.clone();
                t.acc[j] = *k;
                let mut moved: Vec<(Address, Address)> = vec![];
                for (o, n) in old.iter().zip(new).filter(|(o, n)| o != n) {
                    match (o, n) {
                        (Val::K(ok), Val::K(nk)) => {
                            let (ok, nk) = (Address::from(*ok), Address::from(*nk));
                            for (i, x) in t.acc.iter_mut().enumerate().take(def.fields.len()) {
                                if i != j && *x == ok {
                                    *x = nk;
                                }
                            }
                            t.args.iter_mut().for_each(|x| {
                                subst(x, &Val::K(ok.to_bytes()), &Val::K(nk.to_bytes()));
                            });
                            moved.push((ok, nk));
                        }
                        (Val::N(_), Val::N(_)) => {
                            for (x, (_, ty)) in t.args.iter_mut().zip(&def.args) {
                                if matches!(ty, Some(Ty::U(_)) | Some(Ty::I(_))) && x == o {
                                    *x = n.clone();
                                }
                            }
                        }
                        _ => {}
                    }
                }
                // the new key in the same place
                for i in (0..def.fields.len()).filter(|&i| i != j && def.fields[i].init().is_none()) {
                    let Some(li) = self.leaves.get(&t.acc[i]) else { continue };
                    let at: Vec<(usize, Val)> = li
                        .iter()
                        .enumerate()
                        .filter_map(|(p, x)| moved.iter().find(|(ok, _)| *x == Val::K(ok.to_bytes())).map(|(_, nk)| (p, Val::K(nk.to_bytes()))))
                        .collect();
                    if at.is_empty() {
                        continue;
                    }
                    let fits = |l: &Vec<Val>| l.len() == li.len() && at.iter().all(|(p, v)| l[*p] == *v);
                    if let Some(k) = cands[i].iter().find(|k| self.leaves.get(k).is_some_and(fits)) {
                        t.acc[i] = *k;
                    }
                }
                for i in 0..def.fields.len() {
                    let Some(&(mint, owner)) = self.token_info.get(&t.acc[i]) else { continue };
                    let Some(&(_, nk)) = moved.iter().find(|(ok, _)| *ok == owner) else { continue };
                    let theirs = self.token_info.iter().find(|(_, (m, o))| *m == mint && *o == nk).map(|(x, _)| *x);
                    t.acc[i] = theirs.unwrap_or_else(|| {
                        let x = synth_address(&mint, &nk);
                        self.synth.entry(x).or_insert((mint, nk));
                        x
                    });
                }
                if t != *s {
                    v.push(t);
                }
            }
        }
        v
    }

    /// The account a CPI needed and the call did not pass, in each place it may go.
    fn unknown(&self, a: &LiteSVM, def: &IxDef, s: &Assign, logs: &[String]) -> Vec<Assign> {
        let Some(k) = logs.iter().find_map(|l| l.strip_prefix("Instruction references an unknown account ")).and_then(|k| Address::from_str(k.trim()).ok()) else { return vec![] };
        let mut v = vec![];
        for j in (0..def.fields.len()).rev() {
            // an account to create, one that does not exist, or an unchecked one (the accounts a
            // program passes on to its CPIs: an ATA it creates in its handler)
            let unchecked = matches!(def.fields[j].kind.as_str(), "UncheckedAccount" | "AccountInfo");
            if def.fields[j].init().is_some() || a.get_account(&s.acc[j]).is_none() || (unchecked && s.acc[j] != k) {
                let mut t = s.clone();
                t.acc[j] = k;
                v.push(t);
            }
        }
        // no field fits: passed after the struct's accounts (`remaining_accounts`)
        if v.is_empty() && !s.acc.contains(&k) {
            let mut t = s.clone();
            t.acc.push(k);
            v.push(t);
        }
        v
    }

    /// Make the two sides of a failed equality equal: the account the check names takes the
    /// expected key, or an account (an argument) holding one key takes the other.
    fn repair(def: &IxDef, s: &Assign, out: &Out, (l, r): &(String, String)) -> Option<Assign> {
        let mut t = s.clone();
        if let (Ok(lk), Ok(rk)) = (Address::from_str(l), Address::from_str(r)) {
            let named = match out {
                Out::Acct { name, .. } => def.fields.iter().position(|f| &f.name == name),
                _ => None,
            };
            if let Some(j) = named.filter(|&j| t.acc[j] == lk) {
                t.acc[j] = rk;
            } else if let Some(j) = t.acc.iter().position(|k| *k == rk) {
                t.acc[j] = lk;
            } else if let Some(j) = t.acc.iter().position(|k| *k == lk) {
                t.acc[j] = rk;
            } else if !t.args.iter_mut().any(|v| subst(v, &Val::K(rk.to_bytes()), &Val::K(lk.to_bytes()))) {
                return None;
            }
        } else if let (Ok(ln), Ok(rn)) = (l.parse::<i128>(), r.parse::<i128>()) {
            // `require_eq!` on numbers: an argument holding one takes the other
            let (ln, rn) = (Val::N(ln as u128), Val::N(rn as u128));
            if !t.args.iter_mut().any(|v| subst_num(v, &ln, &rn) || subst_num(v, &rn, &ln)) {
                return None;
            }
        } else {
            return None;
        }
        (t != *s).then_some(t)
    }

    /// The assignments one change away from `s`, the most promising last (they are popped).
    #[allow(clippy::too_many_arguments)]
    fn neighbors(&self, def: &IxDef, s: &Assign, out: &Out, cands: &[Vec<Address>], argc: &[Vec<Val>], hist: &[Assign], nts: usize, nsl: usize) -> Vec<Assign> {
        let mut v: Vec<Assign> = vec![];
        let accounts = |v: &mut Vec<Assign>, j: usize| {
            for k in cands[j].iter().rev().filter(|k| **k != s.acc[j]) {
                let mut t = s.clone();
                t.acc[j] = *k;
                v.push(t);
            }
        };
        let args = |v: &mut Vec<Assign>| {
            for (j, c) in argc.iter().enumerate().rev() {
                for x in c.iter().rev().filter(|x| **x != s.args[j]) {
                    let mut t = s.clone();
                    t.args[j] = x.clone();
                    v.push(t);
                }
            }
            // another call of the history, whole, then its arguments with these accounts
            for h in hist.iter().rev() {
                v.push(Assign { ts: s.ts, slot: s.slot, ..h.clone() });
                v.push(Assign { args: h.args.clone(), ..s.clone() });
            }
        };
        let clock = |v: &mut Vec<Assign>| {
            for k in (0..nsl).rev().filter(|&k| k != s.slot) {
                v.push(Assign { slot: k, ..s.clone() });
            }
            for k in (0..nts).rev().filter(|&k| k != s.ts) {
                v.push(Assign { ts: k, ..s.clone() });
            }
        };
        let signer = |j: usize| def.fields[j].kind == "Signer";
        // a token account with the mint and owner a `token::` / `associated_token::` constraint
        // asks for (made before the call)
        let tokens = |v: &mut Vec<Assign>| {
            for (j, f) in def.fields.iter().enumerate() {
                let Some((k, _, _)) = self.token_target(def, f, s) else { continue };
                if k != s.acc[j] {
                    let mut t = s.clone();
                    t.acc[j] = k;
                    v.push(t);
                }
            }
        };
        // an account the explorer just created in place of the history's (a new ballot, a new
        // vault): tried first
        let created = |v: &mut Vec<Assign>| {
            for (j, c) in cands.iter().enumerate().take(def.fields.len()) {
                if let Some(k) = c.first().filter(|k| self.created.contains(k) && **k != s.acc[j]) {
                    let mut t = s.clone();
                    t.acc[j] = *k;
                    v.push(t);
                }
            }
        };
        // the keys and integers the call's own program accounts hold (an authority, a position's
        // index): for the plain accounts and signers, and the integer arguments
        let own = |v: &mut Vec<Assign>| {
            for k in s.acc.iter().take(def.fields.len()) {
                let Some((keys, nums)) = self.own.get(k) else { continue };
                for (i, f) in def.fields.iter().enumerate() {
                    if matches!(f.kind.as_str(), "Signer" | "AccountInfo" | "UncheckedAccount" | "SystemAccount") {
                        for x in keys.iter().rev().filter(|x| **x != s.acc[i]) {
                            let mut t = s.clone();
                            t.acc[i] = *x;
                            v.push(t);
                        }
                    }
                }
                for (j, (_, ty)) in def.args.iter().enumerate() {
                    if matches!(ty, Some(Ty::U(_)) | Some(Ty::I(_))) {
                        for n in nums.iter().rev().filter(|n| Val::N(**n) != s.args[j]) {
                            let mut t = s.clone();
                            t.args[j] = Val::N(*n);
                            v.push(t);
                        }
                    }
                }
            }
        };
        // pushed least promising first
        match out {
            Out::Acct { name, .. } => {
                let named = def.fields.iter().position(|f| &f.name == name);
                clock(&mut v);
                args(&mut v);
                for j in (0..def.fields.len()).rev().filter(|&j| Some(j) != named && !signer(j)) {
                    accounts(&mut v, j);
                }
                for j in (0..def.fields.len()).rev().filter(|&j| Some(j) != named && signer(j)) {
                    accounts(&mut v, j);
                }
                if let Some(j) = named {
                    accounts(&mut v, j);
                }
            }
            Out::Decode => {
                args(&mut v);
            }
            _ => {
                for j in (0..def.fields.len()).rev().filter(|&j| !signer(j)) {
                    accounts(&mut v, j);
                }
                args(&mut v);
                clock(&mut v);
                for j in (0..def.fields.len()).rev().filter(|&j| signer(j)) {
                    accounts(&mut v, j);
                }
            }
        }
        own(&mut v);
        tokens(&mut v);
        created(&mut v);
        v
    }

    /// The successful call with every variant family, then with the program's accounts
    /// perturbed one scalar field at a time.
    #[allow(clippy::too_many_arguments)]
    fn perturb(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, i: usize, round: usize, s: &Assign, ix: &Instruction, registry: &Registry) {
        let (tso, slo) = self.clock_options();
        let clock = (tso[s.ts], slo[s.slot]);
        let rent = a.get_sysvar::<solana_rent::Rent>();
        let old = Self::set_clock(a, b, clock.0, clock.1);
        let vars = variants::generate(a, std::slice::from_ref(ix), self.payer, self.program, registry, &rent, true);
        if let Some(c) = old {
            a.set_sysvar(&c);
            b.set_sysvar(&c);
        }
        for var in vars {
            let Some(r) = self.probe_var(a, b, &var, clock) else { continue };
            let ok = self.note(round, &def.name, &r);
            let e = &mut self.report.instructions[i].variants;
            e.0 += 1;
            if ok {
                e.1 += 1;
            } else if r.known_gap.is_some() {
                e.2 += 1;
            }
        }
        // an account a constraint wants rent-exempt (`zero`, `rent_exempt = enforce`): one
        // lamport short
        for (f, m) in def.fields.iter().zip(ix.accounts.iter().map(|m| m.pubkey)) {
            if !(f.has("zeroed") || f.cons.iter().any(|c| c["kind"] == "rent_exempt" && c["enforce"] == true)) {
                continue;
            }
            let Some(acc) = a.get_account(&m) else { continue };
            let min = rent.minimum_balance(acc.data.len());
            if acc.lamports < min || b.get_account(&m).as_ref() != Some(&acc) {
                continue;
            }
            let mut short = acc.clone();
            short.lamports = min - 1;
            a.set_account(m, short.clone()).unwrap();
            b.set_account(m, short).unwrap();
            let r = self.probe(a, b, ix.clone(), format!("rent:{}", f.name), clock);
            a.set_account(m, acc.clone()).unwrap();
            b.set_account(m, acc).unwrap();
            let Some(r) = r else { continue };
            let ok = self.note(round, &def.name, &r);
            let e = &mut self.report.instructions[i].state;
            e.0 += 1;
            if ok {
                e.1 += 1;
            } else if r.known_gap.is_some() {
                e.2 += 1;
            }
        }
        for m in ix.accounts.iter().map(|m| m.pubkey).collect::<BTreeSet<_>>() {
            let Some(acc) = a.get_account(&m) else { continue };
            if acc.owner != self.program || b.get_account(&m).as_ref() != Some(&acc) {
                continue;
            }
            let Some((tname, v, used)) = self.model.decode_account(&acc.data) else { continue };
            let mut leaves = vec![];
            leaf_paths(&self.model, &Ty::Def(tname.clone()), &v, &mut vec![], &snake(&tname), &mut leaves);
            for (path, label, ty, cur) in leaves.into_iter().filter(|l| l.2 != Ty::Key).take(32) {
                for new in scalar_alternatives(&ty, &cur) {
                    let mut v2 = v.clone();
                    set_at(&mut v2, &path, new.clone());
                    let mut data = acc.data[..8].to_vec();
                    if self.model.enc(&Ty::Def(tname.clone()), &v2, &mut data).is_none() || data.len() != used {
                        continue;
                    }
                    data.extend_from_slice(&acc.data[used..]);
                    let mut acc2 = acc.clone();
                    acc2.data = data;
                    a.set_account(m, acc2.clone()).unwrap();
                    b.set_account(m, acc2).unwrap();
                    let shown = match &new {
                        Val::N(x) => x.to_string(),
                        Val::B(x) => x.to_string(),
                        _ => "?".into(),
                    };
                    let r = self.probe(a, b, ix.clone(), format!("state:{label}={shown}"), clock);
                    a.set_account(m, acc.clone()).unwrap();
                    b.set_account(m, acc.clone()).unwrap();
                    let Some(r) = r else { continue };
                    let ok = self.note(round, &def.name, &r);
                    let e = &mut self.report.instructions[i].state;
                    e.0 += 1;
                    if ok {
                        e.1 += 1;
                    } else if r.known_gap.is_some() {
                        e.2 += 1;
                    }
                }
            }
        }
        if self.skeleton.is_some() {
            self.targeted(a, b, def, i, round, s, ix);
        }
    }

    /// Run the successful call for good on both sides, at the time and slot it succeeded with (the options
    /// change with the state): the next round starts from its state.
    #[allow(clippy::too_many_arguments)]
    fn commit(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, i: usize, round: usize, (at, slot): (Option<i64>, Option<u64>), ix: Instruction, owned: &mut BTreeSet<Address>) {
        let old = Self::set_clock(a, b, at, slot);
        self.seq += 1;
        let msg = Message::new_with_blockhash(std::slice::from_ref(&ix), Some(&self.payer), &a.latest_blockhash());
        let keys = msg.account_keys.clone();
        let sigs = (0..msg.header.num_required_signatures as usize)
            .map(|j| {
                let mut x = [0xc0u8; 64];
                x[..8].copy_from_slice(&self.seq.to_le_bytes());
                x[8] = j as u8;
                Signature::from(x)
            })
            .collect();
        let tx = Transaction { signatures: sigs, message: msg };
        let ((ra, la), (rb, lb)) = (variants::exec(a, tx.clone().into()), variants::exec(b, tx.into()));
        let verdict = self.skeleton.and_then(|sk| sk.verdict(&ra, &rb, &la, &lb));
        if let Some(c) = old {
            a.set_sysvar(&c);
            b.set_sysvar(&c);
        }
        let mut diffs = vec![];
        let programdata = self.programdata();
        let keys: Vec<Address> = keys.into_iter().filter(|k| *k != self.program && *k != programdata).collect();
        if verdict.is_some() {
            sync_to_a(a, b, &keys, &self.program);
        }
        for k in &keys {
            diff_account(k, a.get_account(k), b.get_account(k), &mut diffs);
            if a.get_account(k).is_some_and(|x| x.owner == self.program) && owned.insert(*k) {
                self.created.push(*k);
            }
        }
        if !verdict.unwrap_or(ra == rb) || !diffs.is_empty() {
            self.report.divergences.push(Divergence { round, instruction: def.name.clone(), label: "commit".into(), a: ra, b: rb, account_diffs: diffs });
        }
        let rep = &mut self.report.instructions[i];
        rep.ok_rounds.push(round);
        if rep.calls.len() < 2 {
            let accs: Vec<String> = def.fields.iter().zip(&ix.accounts).map(|(f, m)| format!("{}={}", f.name, m.pubkey)).collect();
            let clock = match (at, slot) {
                (None, None) => String::new(),
                (t, sl) => format!(" clock(ts={t:?}, slot={sl:?})"),
            };
            rep.calls.push(format!("round {round}: {} data={}{clock}", accs.join(" "), crate::hex(&ix.data)));
        }
    }

    pub fn print(&self) {
        let r = &self.report;
        println!("explore: calls built from the model ({}), {} round(s), at most {} probes per instruction and round", r.model, r.rounds, r.budget);
        println!("{:<30} {:>7} {:>7} {:>7} {:>9} {:>11} {:>11}  deepest", "instruction", "history", "probes", "A = B", "ok rounds", "variants", "state");
        for x in &r.instructions {
            if let Some(why) = &x.skipped {
                println!("{:<30} {:>7}  skipped: {why}", x.name, x.history);
                continue;
            }
            let ok = if x.ok_rounds.is_empty() { "-".to_string() } else { x.ok_rounds.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(",") };
            println!(
                "{:<30} {:>7} {:>7} {:>7} {:>9} {:>11} {:>11}  {}",
                x.name,
                x.history,
                x.probes,
                x.ab_match,
                ok,
                format!("{}/{}", x.variants.1, x.variants.0),
                format!("{}/{}", x.state.1, x.state.0),
                x.deepest
            );
        }
        let probes = r.entry.0 + r.instructions.iter().map(|x| x.probes + x.variants.0 + x.state.0).sum::<usize>();
        let never: Vec<&str> = r.instructions.iter().filter(|x| x.history == 0).map(|x| x.name.as_str()).collect();
        let never_ok = r.instructions.iter().filter(|x| x.history == 0 && !x.ok_rounds.is_empty()).count();
        let ok = r.instructions.iter().filter(|x| !x.ok_rounds.is_empty()).count();
        println!(
            "explore: {probes} calls compared, {} divergence(s); {ok}/{} instructions succeeded at least once, {never_ok}/{} of those the history never runs ({}); wallets funded for an init: {}; token accounts made: {}; zero accounts made: {}; Token-2022 mints made: {}",
            r.divergences.len(),
            r.instructions.len(),
            never.len(),
            never.join(", "),
            r.funded,
            r.token_accounts_made,
            r.zeroed_accounts_made,
            r.mints_made
        );
        if self.skeleton.is_some() {
            let past = |f: fn(&IxReport) -> bool| r.instructions.iter().filter(|x| f(x)).map(|x| x.name.as_str()).collect::<Vec<_>>();
            let (reached, forged) = (past(|x| !x.reached_rounds.is_empty() && x.ok_rounds.is_empty()), past(|x| x.forged));
            let none = past(|x| x.skipped.is_none() && x.ok_rounds.is_empty() && x.reached_rounds.is_empty() && !x.forged);
            println!("explore: past the validation only: {}; with accounts made up: {}; never past it: {} ({})", reached.len(), forged.len(), none.len(), none.join(", "));
        }
        if !r.known_gaps.is_empty() {
            println!("explore: explained by a known gap: {:?}", r.known_gaps);
        }
        for d in r.divergences.iter().take(10) {
            println!("  DIVERGE explore round {} {} {}: A={} B={}", d.round, d.instruction, d.label, d.a, d.b);
            for ad in d.account_diffs.iter().take(3) {
                println!("      {} {}", ad.key, ad.field);
            }
        }
    }
}

/// The address of a token account the explorer makes for (mint, owner), outside any constraint
/// on the address itself.
/// The keys and integers a decoded value holds, each once.
fn own_values(v: &Val, keys: &mut Vec<Address>, nums: &mut Vec<u128>) {
    match v {
        Val::K(k) => {
            let k = Address::from(*k);
            if !keys.contains(&k) && k != Address::default() {
                keys.push(k)
            }
        }
        Val::N(n) => {
            if !nums.contains(n) {
                nums.push(*n)
            }
        }
        Val::L(xs) => xs.iter().for_each(|x| own_values(x, keys, nums)),
        Val::O(Some(x)) => own_values(x, keys, nums),
        _ => {}
    }
}

/// The keys and integers of a value in field order, repeats kept.
fn leaves(v: &Val, out: &mut Vec<Val>) {
    match v {
        Val::K(_) | Val::N(_) => out.push(v.clone()),
        Val::L(xs) => xs.iter().for_each(|x| leaves(x, out)),
        Val::O(Some(x)) => leaves(x, out),
        _ => {}
    }
}

fn synth_address(mint: &Address, owner: &Address) -> Address {
    let h = Sha256::digest([b"s2l-explore-token".as_slice(), mint.as_ref(), owner.as_ref()].concat());
    Address::from(<[u8; 32]>::try_from(&h[..]).unwrap())
}

fn subst(v: &mut Val, from: &Val, to: &Val) -> bool {
    if v == from {
        *v = to.clone();
        return true;
    }
    match v {
        Val::L(xs) => xs.iter_mut().any(|x| subst(x, from, to)),
        Val::O(Some(x)) => subst(x, from, to),
        _ => false,
    }
}

/// Integers compare by value whatever their width: `from` matches the low bits.
fn subst_num(v: &mut Val, from: &Val, to: &Val) -> bool {
    match (v, from, to) {
        (Val::N(x), Val::N(f), Val::N(t)) if *x == *f || (*f as i128) < 0 && *x == (*f as u64) as u128 => {
            *x = if (*t as i128) < 0 { (*t as u64) as u128 } else { *t };
            true
        }
        (Val::L(xs), _, _) => xs.iter_mut().any(|x| subst_num(x, from, to)),
        (Val::O(Some(x)), _, _) => subst_num(x, from, to),
        _ => false,
    }
}

/// The integer and bool fields of a value: path (list indices), label, type, value. Byte arrays
/// and the elements of a list after its first two are left out.
fn leaf_paths(m: &Model, ty: &Ty, v: &Val, path: &mut Vec<usize>, label: &str, out: &mut Vec<(Vec<usize>, String, Ty, Val)>) {
    match (ty, v) {
        (Ty::U(_) | Ty::I(_) | Ty::Bool | Ty::Key, _) => out.push((path.clone(), label.to_string(), ty.clone(), v.clone())),
        (Ty::Def(n), Val::L(xs)) => {
            if let Some(fs) = m.structs.get(n) {
                for (j, ((f, t), x)) in fs.iter().zip(xs).enumerate() {
                    path.push(j);
                    leaf_paths(m, t, x, path, &format!("{label}.{f}"), out);
                    path.pop();
                }
            } else if let Some(ts) = m.def_types(n, xs.first()) {
                // an enum: its variant, as a `u8` (another variant whose fields do not fit the
                // value fails to encode and is not tried), then the variant's fields
                for (j, (t, x)) in ts.iter().zip(xs).enumerate() {
                    path.push(j);
                    leaf_paths(m, t, x, path, &if j == 0 { label.to_string() } else { format!("{label}.{}", j - 1) }, out);
                    path.pop();
                }
            }
        }
        (Ty::Vec(e) | Ty::Arr(e, _), Val::L(xs)) if **e != Ty::U(1) => {
            for (j, x) in xs.iter().enumerate().take(2) {
                path.push(j);
                leaf_paths(m, e, x, path, &format!("{label}[{j}]"), out);
                path.pop();
            }
        }
        (Ty::Tuple(ts), Val::L(xs)) => {
            for (j, (t, x)) in ts.iter().zip(xs).enumerate() {
                path.push(j);
                leaf_paths(m, t, x, path, &format!("{label}.{j}"), out);
                path.pop();
            }
        }
        (Ty::Opt(e), Val::O(Some(x))) => {
            path.push(usize::MAX);
            leaf_paths(m, e, x, path, label, out);
            path.pop();
        }
        _ => {}
    }
}

fn set_at(v: &mut Val, path: &[usize], new: Val) {
    match (path.split_first(), v) {
        (None, v) => *v = new,
        (Some((&usize::MAX, rest)), Val::O(Some(x))) => set_at(x, rest, new),
        (Some((&j, rest)), Val::L(xs)) => {
            if let Some(x) = xs.get_mut(j) {
                set_at(x, rest, new)
            }
        }
        _ => {}
    }
}

/// 0, 1, the maximum, and ±1 around the value: at most three of them, not the value itself.
fn scalar_alternatives(ty: &Ty, cur: &Val) -> Vec<Val> {
    match (ty, cur) {
        (Ty::Bool, Val::B(x)) => vec![Val::B(!x)],
        (Ty::U(n) | Ty::I(n), Val::N(x)) => {
            let m = max_of(*n);
            let signed_max = if matches!(ty, Ty::I(_)) { m >> 1 } else { m };
            let mut out = vec![];
            for y in [0, signed_max, x.wrapping_add(1) & m, x.wrapping_sub(1) & m, 1] {
                if y != *x && !out.contains(&Val::N(y)) && out.len() < 3 {
                    out.push(Val::N(y));
                }
            }
            out
        }
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Model {
        Model {
            name: "t".into(),
            ixs: vec![],
            structs: BTreeMap::from([("P".to_string(), vec![("a".to_string(), Ty::U(8)), ("k".to_string(), Ty::Opt(Box::new(Ty::Key)))])]),
            // `enum S { A, B(u16, Pubkey) }`
            enums: BTreeMap::from([("S".to_string(), vec![vec![], vec![Ty::U(2), Ty::Key]])]),
            account_types: BTreeMap::new(),
            foreign: BTreeMap::new(),
            consts: BTreeMap::from([("N".to_string(), 4)]),
            key_consts: BTreeMap::new(),
            user_errors: 6000,
        }
    }

    #[test]
    fn types_parse() {
        let m = model();
        let p = |s: &str| TyParser { t: tokens(s), i: 0, consts: &m.consts }.ty();
        assert_eq!(p("Option < Vec < [u8 ; 32] > >"), Some(Ty::Opt(Box::new(Ty::Vec(Box::new(Ty::Arr(Box::new(Ty::U(1)), 32)))))));
        assert_eq!(p("Structs :: P"), Some(Ty::Def("P".into())));
        assert_eq!(p("[u64 ; N]"), Some(Ty::Arr(Box::new(Ty::U(8)), 4)));
        assert_eq!(p("Box < i64 >"), Some(Ty::I(8)));
    }

    #[test]
    fn borsh_round_trip() {
        let m = model();
        let ty = Ty::Vec(Box::new(Ty::Def("P".into())));
        let v = Val::L(vec![Val::L(vec![Val::N(7), Val::O(Some(Box::new(Val::K([3; 32]))))]), Val::L(vec![Val::N(u64::MAX as u128), Val::O(None)])]);
        let mut b = vec![];
        m.enc(&ty, &v, &mut b).unwrap();
        assert_eq!(b.len(), 4 + (8 + 1 + 32) + (8 + 1));
        let mut p = 0;
        assert_eq!(m.dec(&ty, &b, &mut p, 0), Some(v));
        assert_eq!(p, b.len());
    }

    #[test]
    fn borsh_enums() {
        let m = model();
        let ty = Ty::Vec(Box::new(Ty::Def("S".into())));
        let v = Val::L(vec![Val::L(vec![Val::N(1), Val::N(0x102), Val::K([9; 32])]), Val::L(vec![Val::N(0)])]);
        let mut b = vec![];
        m.enc(&ty, &v, &mut b).unwrap();
        let mut want = vec![2, 0, 0, 0, 1, 2, 1];
        want.extend([9; 32]);
        want.push(0);
        assert_eq!(b, want);
        let mut p = 0;
        assert_eq!(m.dec(&ty, &b, &mut p, 0), Some(v.clone()));
        assert_eq!(p, b.len());
        // a variant index out of range does not decode, a value with another variant's fields
        // does not encode
        assert_eq!(m.dec(&Ty::Def("S".into()), &[2], &mut 0, 0), None);
        assert!(m.enc(&Ty::Def("S".into()), &Val::L(vec![Val::N(0), Val::N(1)]), &mut vec![]).is_none());
        // the keys and integers in field order, the variant index first
        let mut l = vec![];
        leaves(&v, &mut l);
        assert_eq!(l, vec![Val::N(1), Val::N(0x102), Val::K([9; 32]), Val::N(0)]);
    }

    #[test]
    fn classify_anchor_logs() {
        let logs: Vec<String> = [
            "Program log: AnchorError caused by account: ballot_box. Error Code: ConstraintSeeds. Error Number: 2006. Error Message: A seeds constraint was violated.",
            "Program log: Left:",
            "Program log: 7fxAf5LJZNZwPSAPNVvPpHia3uVBJSMCfEXPKGJpW4Pm",
            "Program log: Right:",
            "Program log: 6cpytAFLNHDcYEFkxHFQTqXJjdGCs7qMLvX6C6T6kwoR",
        ]
        .map(String::from)
        .to_vec();
        let (o, lr) = classify("InstructionError(0, Custom(2006))", &logs, 6000);
        assert_eq!(o, Out::Acct { name: "ballot_box".into(), code: "ConstraintSeeds".into() });
        assert_eq!(lr.unwrap().1, "6cpytAFLNHDcYEFkxHFQTqXJjdGCs7qMLvX6C6T6kwoR");
        let body = ["Program log: AnchorError thrown in programs/x/src/lib.rs:84. Error Code: VotingNotExpired. Error Number: 6004. Error Message: Voting not expired.".to_string()];
        assert_eq!(classify("InstructionError(0, Custom(6004))", &body, 6000).0, Out::Body { code: "VotingNotExpired at programs/x/src/lib.rs:84".into() });
        assert_eq!(classify("InstructionError(0, Custom(6001))", &[], 6000).0, Out::Body { code: "Custom(6001)".into() });
        let space = ["Program log: AnchorError caused by account: board. Error Code: ConstraintSpace. Error Number: 2019. Error Message: A space constraint was violated.", "Program log: Left: 41", "Program log: Right: 49"].map(String::from);
        assert_eq!(classify("InstructionError(0, Custom(2019))", &space, 6000).1, Some(("41".into(), "49".into())));
        // Anchor 0.14: no log; its constraint codes are below the program's
        assert_eq!(classify("InstructionError(0, Custom(305))", &[], 300).0, Out::Body { code: "Custom(305)".into() });
        assert_eq!(classify("InstructionError(0, Custom(141))", &[], 300).0, Out::Other("InstructionError(0, Custom(141))".into()));
    }

    #[test]
    fn alternatives() {
        assert_eq!(scalar_alternatives(&Ty::U(1), &Val::N(5)), vec![Val::N(0), Val::N(255), Val::N(6)]);
        assert_eq!(scalar_alternatives(&Ty::I(8), &Val::N(0)), vec![Val::N(i64::MAX as u128), Val::N(1), Val::N(u64::MAX as u128)]);
    }
}

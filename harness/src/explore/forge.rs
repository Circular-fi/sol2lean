//! Calls that no state of the history allows, against a skeleton: the accounts they need, made up.
//!
//! What blocks such an instruction is the state: the account its `init` creates exists (an
//! `initialize` already run), or one it reads does not (a listing since closed). The first is taken
//! away; the second is written with the type its field declares and the keys the call passes, then
//! changed one value at a time, as the original's errors ask. Both sides hold the same accounts,
//! so A = B means what it does on any other call. Everything is put back.

use super::*;

const MAX_PROBES: usize = 400;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Made {
    /// taken away
    Gone,
    /// an account of a type of the model: that type and its value
    Typed(String, Val),
    /// its supply and decimals
    Mint(u64, u8),
    /// an account of another program: its owner, zeroes
    Foreign(Address),
    /// a token account: its mint and owner
    Token(Address, Address),
}

type State = BTreeMap<Address, Made>;

/// What the accounts were on each side, and what is written over them now.
#[derive(Default)]
struct Over {
    saved: BTreeMap<Address, (Option<Account>, Option<Account>)>,
    now: State,
}

pub(super) fn set(svm: &mut LiteSVM, k: Address, acc: Option<Account>) {
    let gone = Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 };
    svm.set_account(k, acc.unwrap_or(gone)).unwrap();
}

/// The compute units the program used.
fn units(logs: &[String]) -> u64 {
    logs.iter().rev().find_map(|l| l.split(" consumed ").nth(1)?.split(' ').next()?.parse().ok()).unwrap_or(0)
}

impl Over {
    fn put_back(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, k: &Address) {
        if let Some((x, y)) = self.saved.remove(k) {
            set(a, *k, x);
            set(b, *k, y);
        }
        self.now.remove(k);
    }
}

impl Explorer<'_> {
    /// Look for a call of `def` that its validation accepts, from `starts` (the last first: the best
    /// call of the search); then vary and perturb it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn forge(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, i: usize, round: usize, starts: Vec<Assign>, cands: &[Vec<Address>], argc: &[Vec<Val>], registry: &Registry) {
        let mut over = Over::default();
        let mints = self.mints.len();
        let found = [false, true].into_iter().find_map(|fine| self.forge_search(a, b, def, i, round, &starts, cands, argc, &mut over, fine));
        if let Some((s, ix)) = found {
            self.report.instructions[i].forged = true;
            self.perturb(a, b, def, i, round, &s, &ix, registry);
        }
        self.mints.truncate(mints);
        for k in over.saved.keys().copied().collect::<Vec<_>>() {
            over.put_back(a, b, &k);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn forge_search(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, i: usize, round: usize, starts: &[Assign], cands: &[Vec<Address>], argc: &[Vec<Val>], over: &mut Over, fine: bool) -> Option<(Assign, Instruction)> {
        let (tso, slo) = self.clock_options();
        let debug = std::env::var("S2L_EXPLORE_DEBUG").is_ok_and(|v| v == def.name || v == "*");
        let mut visited: BTreeSet<(Assign, State)> = BTreeSet::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut neighbors: Vec<(Assign, State)> = vec![];
        let mut pending: Vec<(Assign, State)> = starts.iter().map(|s| (s.clone(), State::new())).collect();
        let (mut best, mut probes) = ((-1, 0), 0);
        let mut best_acc: Vec<Address> = vec![];
        while probes < MAX_PROBES {
            let (s, mut st) = pending.pop().or_else(|| neighbors.pop())?;
            self.write(a, b, over, &st);
            // an account to create must not exist
            for (f, k) in def.fields.iter().zip(&s.acc) {
                if f.init().is_some_and(|c| c["if_needed"] != true) && a.get_account(k).is_some() {
                    st.insert(*k, Made::Gone);
                }
            }
            if !visited.insert((s.clone(), st.clone())) {
                continue;
            }
            self.write(a, b, over, &st);
            let Some(ix) = self.build(def, &s) else { continue };
            self.fund(a, b, def, &s);
            probes += 1;
            let Some(r) = self.probe(a, b, ix.clone(), format!("forge:{}", def.name), (tso[s.ts], slo[s.slot])) else { continue };
            let (out, lr) = classify(&r.a, &r.logs_a, self.model.user_errors);
            let rep = &mut self.report.instructions[i];
            rep.probes += 1;
            bump(&mut rep.outcomes, out.key());
            if self.note(round, &def.name, &r) {
                self.report.instructions[i].ab_match += 1;
                if r.a == "ok" || self.skeleton.is_some_and(|k| k.reached(&r.b)) {
                    return Some((s, ix));
                }
            }
            // `fine`: of two calls with the same accounts that stop at the same error, the one that
            // ran longer passed one more check before it
            let d = (if out == Out::Other("InstructionError(0, PrivilegeEscalation)".into()) { 0 } else { depth(def, &out, &r.logs_a) }, units(&r.logs_a));
            if debug {
                if std::env::var("S2L_EXPLORE_DEBUG_LOGS").is_ok() {
                    r.logs_a.iter().rev().take(8).rev().for_each(|l| eprintln!("      {l}"));
                }
                eprintln!("[forge {} #{probes}] depth {d:?} {} | lr {lr:?} | acc {:?} | made {st:?}", def.name, out.key(), s.acc);
            }
            let novel = seen.insert(out.key());
            if d.0 > best.0 || (d.0 == best.0 && (novel || (fine && d.1 > best.1 && s.acc == best_acc))) {
                (best, best_acc) = (d, s.acc.clone());
                neighbors = self.neighbors(def, &s, &out, cands, argc, &[], 1, 1).into_iter().map(|t| (t, st.clone())).collect();
                neighbors.extend(self.changes(a, def, &s, &st));
            }
            pending.extend(self.fixes(a, def, &s, &st, &out, &lr, &r.logs_a));
            // (the fee payer stays a wallet)
            pending.retain(|x| !visited.contains(x) && !x.1.contains_key(&self.payer));
            neighbors.retain(|x| !x.1.contains_key(&self.payer));
        }
        None
    }

    /// Bring both sides to `st`.
    fn write(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, over: &mut Over, st: &State) {
        for k in over.now.keys().filter(|k| !st.contains_key(k)).copied().collect::<Vec<_>>() {
            over.put_back(a, b, &k);
        }
        for (k, m) in st {
            if over.now.get(k) == Some(m) {
                continue;
            }
            let acc = match m {
                Made::Gone => None,
                Made::Mint(supply, decimals) => Some(crate::spl::account(a, Address::from_str(TOKEN).unwrap(), crate::spl::mint_data(&self.payer, *supply, *decimals))),
                Made::Foreign(owner) => Some(crate::spl::account(a, *owner, vec![0; 256])),
                Made::Token(mint, owner) => {
                    let tp = a.get_account(mint).map_or(Address::from_str(TOKEN).unwrap(), |m| m.owner);
                    let data = crate::spl::TokenAccountState::new(*mint, *owner, 1_000_000_000_000).pack(tp == crate::spl::TOKEN_2022_ID);
                    Some(crate::spl::account(a, tp, data))
                }
                Made::Typed(t, v) => {
                    let Some(d) = self.model.account_types.iter().find(|(_, n)| *n == t).map(|(d, _)| d) else { continue };
                    let mut data = d.to_vec();
                    if self.model.enc(&Ty::Def(t.clone()), v, &mut data).is_none() {
                        continue;
                    }
                    let n = data.len().max(self.type_len.get(t).copied().unwrap_or(0));
                    data.resize(n, 0);
                    let owner = self.model.foreign.get(t).copied().unwrap_or(self.program);
                    Some(crate::spl::account(a, owner, data))
                }
            };
            over.saved.entry(*k).or_insert_with(|| (a.get_account(k), b.get_account(k)));
            set(a, *k, acc.clone());
            set(b, *k, acc);
            over.now.insert(*k, m.clone());
        }
    }

    /// The first value of an account: the call's argument or account of the same name; else a
    /// signer for a key, 1 for an integer, nothing optional.
    pub(super) fn first_value(&self, def: &IxDef, s: &Assign, name: &str, ty: &Ty, depth: usize) -> Option<Val> {
        if depth > 6 {
            return None;
        }
        let bare = |n: &str| n.trim_start_matches('_').to_string();
        if let Some(j) = def.args.iter().position(|(n, t)| bare(n) == bare(name) && t.as_ref() == Some(ty)) {
            return Some(s.args[j].clone());
        }
        Some(match ty {
            Ty::Key => {
                let j = def.fields.iter().position(|f| f.name == name).or_else(|| def.fields.iter().position(|f| f.signer() && f.init().is_none()));
                Val::K(j.map_or(self.payer, |j| s.acc[j]).to_bytes())
            }
            Ty::U(1) if name.contains("bump") => Val::N(255),
            Ty::U(_) | Ty::I(_) => Val::N(1),
            Ty::Bool => Val::B(false),
            Ty::Opt(_) => Val::O(None),
            Ty::Vec(_) => Val::L(vec![]),
            Ty::Arr(e, n) if **e == Ty::U(1) => Val::L(vec![Val::N(0); *n]),
            Ty::Arr(e, n) => Val::L(vec![self.first_value(def, s, name, e, depth + 1)?; *n]),
            Ty::Tuple(ts) => Val::L(ts.iter().map(|t| self.first_value(def, s, name, t, depth + 1)).collect::<Option<_>>()?),
            Ty::Def(n) => match (self.model.structs.get(n), self.model.enums.get(n)) {
                (Some(fs), _) => Val::L(fs.iter().map(|(f, t)| self.first_value(def, s, f, t, depth + 1)).collect::<Option<_>>()?),
                (_, Some(vs)) => Val::L(std::iter::once(Some(Val::N(0))).chain(vs.first()?.iter().map(|t| self.first_value(def, s, name, t, depth + 1))).collect::<Option<_>>()?),
                _ => return None,
            },
            _ => self.model.defaults(ty, &[self.payer], depth).into_iter().next()?,
        })
    }

    /// What the original's error asks of the accounts made up, or of the call; the most promising
    /// last.
    #[allow(clippy::too_many_arguments)]
    fn fixes(&mut self, a: &LiteSVM, def: &IxDef, s: &Assign, st: &State, out: &Out, lr: &Option<(String, String)>, logs: &[String]) -> Vec<(Assign, State)> {
        let mut v: Vec<(Assign, State)> = vec![];
        let keys = lr.as_ref().and_then(|(l, r)| Some((Address::from_str(l).ok()?, Address::from_str(r).ok()?)));
        if let Some(t) = lr.as_ref().and_then(|lr| Self::repair(def, s, out, lr)) {
            v.push((t, st.clone()));
        }
        if logs.iter().any(|l| l.contains("`from` must not carry data")) {
            let mut t = s.clone();
            for (j, f) in def.fields.iter().enumerate() {
                if def.fields.iter().any(|g| g.init().is_some_and(|c| c["payer"].as_str() == Some(&f.name))) {
                    t.acc[j] = self.payer;
                }
            }
            v.push((t, st.clone()));
        }
        if matches!(out, Out::Acct { code, .. } | Out::Body { code } if code.starts_with("ConstraintToken")) {
            // every token account as its constraint wants it, what it leaves open unchanged
            let mut st2 = st.clone();
            for (f, k) in def.fields.iter().zip(&s.acc) {
                let Some(c) = f.cons.iter().find(|c| c["kind"] == "token_account") else { continue };
                let Some((mint, owner)) = self.token_at(a, k) else { continue };
                let at = |name: &Value| name.as_str().and_then(|n| def.fields.iter().position(|g| g.name == n)).map(|j| s.acc[j]);
                st2.insert(*k, Made::Token(at(&c["mint"]).unwrap_or(mint), at(&c["authority"]).unwrap_or(owner)));
            }
            v.push((s.clone(), st2));
        }
        // the account of an `init` first
        let mut unknown = self.unknown(a, def, s, logs);
        unknown.sort_by_key(|t| def.fields.iter().zip(t.acc.iter().zip(&s.acc)).any(|(f, (x, y))| x != y && f.init().is_some()));
        v.extend(unknown.into_iter().map(|t| (t, st.clone())));
        let Out::Acct { name, code } = out else { return v };
        let Some(j) = def.fields.iter().position(|f| &f.name == name) else { return v };
        let (f, k) = (&def.fields[j], s.acc[j]);
        let inner = f.inner.clone().unwrap_or_default();
        match code.as_str() {
            "AccountNotInitialized" | "AccountOwnedByWrongProgram" | "AccountDiscriminatorNotFound" | "AccountDiscriminatorMismatch" | "AccountDidNotDeserialize" => {
                let (mut t, mut st) = (s.clone(), st.clone());
                // an account of the state that is something else keeps its address to itself
                if a.get_account(&k).is_some() && !st.contains_key(&k) && !f.seeded() {
                    t.acc[j] = self.fresh(&f.name);
                }
                let made = if inner == "Mint" {
                    self.token_accounts_owner.insert(t.acc[j], Address::from_str(TOKEN).unwrap());
                    self.mints.push(t.acc[j]);
                    Made::Mint(1_000_000_000_000_000_000, 6)
                } else if inner == "TokenAccount" {
                    match self.token_target(def, f, &t) {
                        Some((k, (mint, owner), _)) => {
                            if !f.seeded() {
                                t.acc[j] = k;
                            }
                            Made::Token(mint, owner)
                        }
                        None => {
                            let mint = def.fields.iter().position(|g| g.inner.as_deref() == Some("Mint")).map(|m| t.acc[m]).or(self.mints.first().copied());
                            let Some(mint) = mint else { return v };
                            Made::Token(mint, self.payer)
                        }
                    }
                } else {
                    let Some(x) = self.first_value(def, &t, &f.name, &Ty::Def(inner.clone()), 0).filter(|_| self.model.account_types.values().any(|n| *n == inner)) else { return v };
                    Made::Typed(inner, x)
                };
                st.insert(t.acc[j], made);
                v.push((t, st));
            }
            "ConstraintDuplicateMutableAccount" => {
                // the state has one account of the kind: a copy
                for (j, f) in def.fields.iter().enumerate().rev().filter(|(j, f)| s.acc[..*j].contains(&s.acc[*j]) && !f.seeded() && f.init().is_none() && !f.has("associated_token")) {
                    let made = st.get(&s.acc[j]).cloned().or_else(|| self.token_at(a, &s.acc[j]).map(|(m, o)| Made::Token(m, o)));
                    let Some(made) = made.filter(|m| *m != Made::Gone) else { continue };
                    let (mut t, mut st2) = (s.clone(), st.clone());
                    t.acc[j] = self.fresh(&f.name);
                    st2.insert(t.acc[j], made);
                    v.push((t, st2));
                }
                // or two accounts are one because two wallets are: a wallet of its own
                for (j, f) in def.fields.iter().enumerate().rev() {
                    let wallet = matches!(f.kind.as_str(), "Signer" | "SystemAccount" | "UncheckedAccount" | "AccountInfo") && !f.seeded() && !f.has("address");
                    if wallet && s.acc[..j].contains(&s.acc[j]) {
                        let mut t = s.clone();
                        t.acc[j] = self.fresh(&f.name);
                        v.push((t, st.clone()));
                    }
                }
            }
            "ConstraintOwner" => {
                if let Some((_, owner)) = keys.filter(|_| a.get_account(&k).is_none_or(|x| x.data.is_empty())) {
                    let mut st2 = st.clone();
                    st2.insert(k, Made::Foreign(owner));
                    v.push((s.clone(), st2));
                }
            }
            "ConstraintSeeds" => {
                // the account moves to the address its seeds give
                if let (Some((_, to)), Some(m)) = (keys.filter(|(l, _)| *l == k), st.get(&k)) {
                    let (mut t, mut st2) = (s.clone(), st.clone());
                    t.acc[j] = to;
                    let m = m.clone();
                    st2.remove(&k);
                    if a.get_account(&to).is_none() || st.contains_key(&to) {
                        st2.insert(to, m);
                    }
                    v.push((t, st2));
                }
            }
            "ConstraintHasOne" => {
                let Some(Made::Typed(t, x)) = st.get(&k) else { return v };
                let Some(fs) = self.model.structs.get(t) else { return v };
                for c in f.cons.iter().filter(|c| c["kind"] == "has_one") {
                    let target = c["target"].as_str().unwrap_or("");
                    let (Some(p), Some(to)) = (fs.iter().position(|(n, _)| n == target), def.fields.iter().position(|g| g.name == target)) else { continue };
                    let mut x2 = x.clone();
                    set_at(&mut x2, &[p], Val::K(s.acc[to].to_bytes()));
                    let mut st2 = st.clone();
                    st2.insert(k, Made::Typed(t.clone(), x2));
                    v.push((s.clone(), st2));
                }
            }
            _ => {
                // a key an account made up holds must be the one passed
                if let Some((l, r)) = keys {
                    for (from, to) in [(l, r), (r, l)] {
                        for (k, m) in st {
                            let Made::Typed(t, x) = m else { continue };
                            let mut leaves = vec![];
                            leaf_paths(&self.model, &Ty::Def(t.clone()), x, &mut vec![], "", &mut leaves);
                            for (path, ..) in leaves.iter().rev().filter(|l| l.3 == Val::K(from.to_bytes())) {
                                let mut x2 = x.clone();
                                set_at(&mut x2, path, Val::K(to.to_bytes()));
                                let mut st2 = st.clone();
                                st2.insert(*k, Made::Typed(t.clone(), x2));
                                v.push((s.clone(), st2));
                            }
                        }
                    }
                }
                if let Some((k2, (mint, owner), _)) = self.token_target(def, f, s) {
                    let (mut t, mut st2) = (s.clone(), st.clone());
                    if !f.seeded() {
                        t.acc[j] = k2;
                    }
                    if st2.get(&t.acc[j]).is_some_and(|m| matches!(m, Made::Token(..))) || a.get_account(&t.acc[j]).is_none() {
                        st2.insert(t.acc[j], Made::Token(mint, owner));
                    }
                    v.push((t, st2));
                }
            }
        }
        v
    }

    fn token_at(&self, a: &LiteSVM, k: &Address) -> Option<(Address, Address)> {
        crate::spl::TokenAccountState::unpack(&a.get_account(k)?).map(|t| (t.mint, t.owner))
    }

    /// One value of an account changed, those of the state first (the least promising), then those
    /// made up: a key for another of the call's, an integer, a boolean; a token account's mint or
    /// owner; the bumps last (the original names the address a bump gives).
    fn changes(&self, a: &LiteSVM, def: &IxDef, s: &Assign, st: &State) -> Vec<(Assign, State)> {
        let (mut v, mut bumps) = (vec![], vec![]);
        let mut passed: Vec<Address> = vec![];
        for want in [false, true] {
            for (f, k) in def.fields.iter().zip(&s.acc) {
                if f.signer() == want && !passed.contains(k) {
                    passed.push(*k);
                }
            }
        }
        let mut typed: Vec<(Address, String, Val)> = vec![];
        for (f, k) in def.fields.iter().zip(&s.acc) {
            // an NFT's mint
            if f.inner.as_deref() == Some("Mint") && st.get(k) != Some(&Made::Mint(1, 0)) {
                let mut st2 = st.clone();
                st2.insert(*k, Made::Mint(1, 0));
                v.push((s.clone(), st2));
            }
        }
        for k in s.acc.iter().filter(|k| !matches!(st.get(*k), Some(Made::Typed(..)))) {
            if let Some((t, x, _)) = a.get_account(k).filter(|x| x.owner == self.program).and_then(|x| self.model.decode_account(&x.data)) {
                typed.push((*k, t, x));
            }
            let Some((mint, owner)) = self.token_at(a, k) else { continue };
            let mints = def.fields.iter().zip(&s.acc).filter(|(f, _)| f.inner.as_deref() == Some("Mint")).map(|(_, m)| Made::Token(*m, owner));
            for m in mints.chain(passed.iter().map(|o| Made::Token(mint, *o))).filter(|m| *m != Made::Token(mint, owner)) {
                let mut st2 = st.clone();
                st2.insert(*k, m);
                v.push((s.clone(), st2));
            }
        }
        typed.extend(st.iter().filter_map(|(k, m)| if let Made::Typed(t, x) = m { Some((*k, t.clone(), x.clone())) } else { None }));
        for (k, t, x) in &typed {
            let put = |out: &mut Vec<(Assign, State)>, path: &[usize], new: Val| {
                let mut x2 = x.clone();
                set_at(&mut x2, path, new);
                if x2 != *x {
                    let mut st2 = st.clone();
                    st2.insert(*k, Made::Typed(t.clone(), x2));
                    out.push((s.clone(), st2));
                }
            };
            for (p, (_, ty)) in self.model.structs.get(t).into_iter().flatten().enumerate() {
                // a list of roles, of flags: every variant
                if let Ty::Vec(e) = ty {
                    if let Some(vs) = match &**e { Ty::Def(n) => self.model.enums.get(n), _ => None } {
                        if vs.iter().all(|fs| fs.is_empty()) {
                            put(&mut v, &[p], Val::L((0..vs.len()).map(|i| Val::L(vec![Val::N(i as u128)])).collect()));
                        }
                    } else if let Some(y) = self.first_value(def, s, &self.model.structs[t][p].0, e, 1) {
                        put(&mut v, &[p], Val::L(vec![y]));
                    }
                }
                if let Ty::Opt(e) = ty {
                    if let Some(y) = self.first_value(def, s, &self.model.structs[t][p].0, e, 1) {
                        put(&mut v, &[p], Val::O(Some(Box::new(y))));
                    }
                }
            }
            let mut leaves = vec![];
            leaf_paths(&self.model, &Ty::Def(t.clone()), x, &mut vec![], "", &mut leaves);
            for (path, label, ty, cur) in leaves.into_iter().take(64) {
                match cur {
                    Val::K(_) => passed.iter().for_each(|to| put(&mut v, &path, Val::K(to.to_bytes()))),
                    Val::N(n) if ty == Ty::U(1) && label.contains("bump") => {
                        for d in (1..=6).rev().filter(|d| n > *d) {
                            put(&mut bumps, &path, Val::N(n - d));
                        }
                    }
                    _ => {
                        for new in scalar_alternatives(&ty, &cur) {
                            put(&mut v, &path, new);
                        }
                    }
                }
            }
        }
        v.extend(bumps);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No history: `refund_offer` and `take_offer` need an offer nobody made. Here B is the
    /// original too, so a call past the validation is one that succeeds.
    #[test]
    fn accounts_made_up() {
        let program = Address::from_str("3o3jk7aj2aGCGsbChkgeNdHcBmeEmGA7BtpnTXdVSgtr").unwrap();
        let elf = std::fs::read("../programs/elf/v0/escrow.so").unwrap();
        let svm = || {
            let mut x = LiteSVM::new().with_sigverify(false).with_blockhash_check(false).with_transaction_history(0);
            x.add_program(program, &elf).unwrap();
            x
        };
        let (mut a, mut b) = (svm(), svm());
        let skeleton = Skeleton::for_profile("1.0", 999999, &[]);
        let mut x = Explorer::new(Model::load("../gen/models/escrow.json"), program, &[], 60, 1, "");
        x.skeleton = Some(&skeleton);
        let mut owned = BTreeSet::new();
        x.run(&mut a, &mut b, &mut owned, &Registry::default());
        assert!(x.report.divergences.is_empty(), "{:?}", x.report.divergences);
        let got = |n: &str| x.report.instructions.iter().find(|i| i.name == n).unwrap();
        for n in ["refund_offer", "take_offer"] {
            assert!(got(n).forged, "{n}: {:?}", got(n).outcomes);
            assert!(got(n).state.0 > 30, "{n}: {:?}", got(n).state);
        }
        // put back: no offer is left on either side
        assert!(owned.iter().all(|k| a.get_account(k).is_none_or(|x| x.data.is_empty())));
        assert_eq!(x.report.entry.0, x.report.entry.1);
    }
}

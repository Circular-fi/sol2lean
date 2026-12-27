//! Against a skeleton, what each constraint of the model rules out, one case at a time, from a call
//! the validation accepts. The variants know nothing of the model, and the state they start from
//! has one account per type at best; these cases write the account a constraint exists to refuse.
//!
//! - `twin`: the same account at another address (seeds, `address`, `has_one`, a stored key);
//! - `value`: a key a program account holds, or a value of another program's account, replaced;
//! - `token`, `mint`: each value of a token account or a mint;
//! - `existing`: the account of an `init_if_needed`, there already: as it must be, read-only, with
//!   another owner, another size, or a lamport short of the rent;
//! - `close-to-itself`: the closed account as its own destination.
//!
//! And, once (`entry`), what is not an instruction of the model: short data, an unknown
//! discriminator, Anchor's IDL and event instructions.

use super::*;
use crate::spl::{account, MintState, TokenAccountState, TOKEN_2022_ID};

struct Case {
    label: String,
    ix: Instruction,
    /// accounts written on both sides before the call
    accounts: Vec<(Address, Account)>,
}

const IDL_TAG: [u8; 8] = 0x0a69_e9a7_78bc_f440u64.to_le_bytes();
const EVENT_TAG: [u8; 8] = 0x1d9a_cb51_2ea5_45e4u64.to_le_bytes();

impl Explorer<'_> {
    pub(super) fn entry(&mut self, a: &mut LiteSVM, b: &mut LiteSVM) {
        let pda = |seeds: &[&[u8]]| Address::find_program_address(seeds, &self.program).0;
        let (base, event) = (pda(&[]), pda(&[b"__event_authority"]));
        let idl = Address::from(<[u8; 32]>::from(Sha256::digest([base.as_ref(), b"anchor:idl", self.program.as_ref()].concat())));
        let meta = |pubkey: Address, is_signer: bool, is_writable: bool| AccountMeta { pubkey, is_signer, is_writable };
        let lists: [(&str, Vec<AccountMeta>); 6] = [
            ("none", vec![]),
            ("payer", vec![meta(self.payer, true, true)]),
            ("idl-create", vec![meta(self.payer, true, true), meta(idl, false, true), meta(base, false, false), meta(Address::default(), false, false), meta(self.program, false, false)]),
            ("idl", vec![meta(idl, false, true), meta(self.payer, true, true), meta(Address::default(), false, false)]),
            ("event-authority", vec![meta(event, true, false)]),
            ("event-authority-unsigned", vec![meta(event, false, false)]),
        ];
        let mut datas: Vec<(String, Vec<u8>)> = vec![("empty".into(), vec![]), ("short".into(), vec![1, 2, 3]), ("7-bytes".into(), EVENT_TAG[..7].to_vec()), ("unknown".into(), vec![0xff; 8]), ("event".into(), EVENT_TAG.to_vec())];
        datas.push(("event-data".into(), [EVENT_TAG.as_slice(), &[1; 40]].concat()));
        datas.push(("idl".into(), IDL_TAG.to_vec()));
        for i in 0..9u8 {
            // `Create { data_len }`, `Write { data }`, `Resize { data_len }`, `SetAuthority`, …
            datas.push((format!("idl:{i}"), [IDL_TAG.as_slice(), &[i, 100, 0, 0, 0], &[0; 108]].concat()));
        }
        for (d, data) in &datas {
            for (l, accounts) in &lists {
                let ix = Instruction { program_id: self.program, accounts: accounts.clone(), data: data.clone() };
                let Some(r) = self.probe(a, b, ix, format!("entry:{d}:{l}"), (None, None)) else { continue };
                self.report.entry.0 += 1;
                if self.note(0, "(entry)", &r) {
                    self.report.entry.1 += 1;
                }
            }
        }
    }

    pub(super) fn targeted(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, i: usize, round: usize, s: &Assign, ix: &Instruction) {
        let (tso, slo) = self.clock_options();
        let clock = (tso[s.ts], slo[s.slot]);
        let debug = std::env::var("S2L_EXPLORE_DEBUG").is_ok_and(|v| v == def.name || v == "*");
        for c in self.cases(a, b, def, s, ix, clock) {
            let Some(r) = self.run_case(a, b, c, clock) else { continue };
            if debug {
                eprintln!("[targeted {}] {} | A {} | B {}", def.name, r.label, classify(&r.a, &r.logs_a, self.model.user_errors).0.key(), r.b);
            }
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

    fn run_case(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, c: Case, clock: (Option<i64>, Option<u64>)) -> Option<VariantRun> {
        let before: Vec<_> = c.accounts.iter().map(|(k, _)| (*k, a.get_account(k), b.get_account(k))).collect();
        for (k, x) in &c.accounts {
            forge::set(a, *k, Some(x.clone()));
            forge::set(b, *k, Some(x.clone()));
        }
        let r = self.probe(a, b, c.ix, c.label, clock);
        for (k, x, y) in before {
            forge::set(a, k, x);
            forge::set(b, k, y);
        }
        r
    }

    fn cases(&mut self, a: &mut LiteSVM, b: &mut LiteSVM, def: &IxDef, s: &Assign, ix: &Instruction, clock: (Option<i64>, Option<u64>)) -> Vec<Case> {
        let mut v: Vec<Case> = vec![];
        let sysvar = Address::from_str("Sysvar1111111111111111111111111111111111111").unwrap();
        for (j, f) in def.fields.iter().enumerate() {
            let k = s.acc[j];
            if let Some(d) = f.cons.iter().find(|c| c["kind"] == "close").and_then(|c| c["sol_dest"].as_str()).and_then(|n| def.fields.iter().position(|g| g.name == n)) {
                let mut x = ix.clone();
                x.accounts[d].pubkey = k;
                v.push(Case { label: format!("close-to-itself:{}", f.name), ix: x, accounts: vec![] });
            }
            let acc = a.get_account(&k);
            if acc != b.get_account(&k) {
                continue;
            }
            if f.init().is_some_and(|c| c["if_needed"] == true) {
                // the size the original wants, when it says so (`ConstraintSpace` logs both)
                let mut as_is = self.existing(a, def, s, f, acc.clone(), None);
                if let Some((_, x)) = as_is.pop() {
                    let c = Case { label: format!("existing:{}:size", f.name), ix: ix.clone(), accounts: vec![(k, x)] };
                    let size = self.run_case(a, b, c, clock).and_then(|r| match classify(&r.a, &r.logs_a, self.model.user_errors) {
                        (Out::Acct { code, .. }, Some((want, _))) if code == "ConstraintSpace" => want.parse::<usize>().ok(),
                        _ => None,
                    });
                    for (what, x) in self.existing(a, def, s, f, acc.clone(), size.filter(|n| *n < 1 << 20)) {
                        if what == "as-is" {
                            let mut ro = ix.clone();
                            ro.accounts[j].is_writable = false;
                            v.push(Case { label: format!("existing:{}:readonly", f.name), ix: ro, accounts: vec![(k, x.clone())] });
                        }
                        v.push(Case { label: format!("existing:{}:{what}", f.name), ix: ix.clone(), accounts: vec![(k, x)] });
                    }
                }
            }
            let Some(acc) = acc.filter(|x| !x.executable && !x.data.is_empty() && x.owner != sysvar) else { continue };
            let (twin, other) = (self.fresh("twin"), self.fresh("other"));
            let mut x = ix.clone();
            x.accounts[j].pubkey = twin;
            v.push(Case { label: format!("twin:{}", f.name), ix: x, accounts: vec![(twin, acc.clone())] });
            let mut state = |label: String, data: Vec<u8>| {
                v.push(Case { label, ix: ix.clone(), accounts: vec![(k, Account { data, ..acc.clone() })] });
            };
            if let Some(t) = TokenAccountState::unpack(&acc) {
                for (what, t) in [
                    ("owner", TokenAccountState { owner: other, ..t.clone() }),
                    ("mint", TokenAccountState { mint: other, ..t.clone() }),
                    ("amount=0", TokenAccountState { amount: 0, ..t.clone() }),
                    ("amount=1", TokenAccountState { amount: 1, ..t.clone() }),
                    ("frozen", TokenAccountState { state: 2, ..t.clone() }),
                    ("delegate", TokenAccountState { delegate: Some(other), delegated_amount: 1, ..t.clone() }),
                    ("close-authority", TokenAccountState { close_authority: Some(other), ..t.clone() }),
                ] {
                    let mut d = acc.data.clone();
                    t.pack_into(&mut d);
                    state(format!("token:{}:{what}", f.name), d);
                }
            } else if let Some(m) = MintState::unpack(&acc) {
                for (what, m) in [
                    ("supply=0", MintState { supply: 0, ..m.clone() }),
                    ("supply=1", MintState { supply: 1, ..m.clone() }),
                    ("decimals=0", MintState { decimals: 0, ..m.clone() }),
                    ("decimals+1", MintState { decimals: m.decimals.wrapping_add(1), ..m.clone() }),
                    ("mint-authority", MintState { mint_authority: Some(other), ..m.clone() }),
                    ("no-mint-authority", MintState { mint_authority: None, ..m.clone() }),
                    ("freeze-authority", MintState { freeze_authority: Some(other), ..m.clone() }),
                    ("no-freeze-authority", MintState { freeze_authority: None, ..m.clone() }),
                ] {
                    let mut d = acc.data.clone();
                    m.pack_into(&mut d);
                    state(format!("mint:{}:{what}", f.name), d);
                }
            } else if let Some((t, x, used)) = self.model.decode_account(&acc.data).filter(|(t, ..)| acc.owner == self.program || self.model.foreign.get(t) == Some(&acc.owner)) {
                let mut leaves = vec![];
                leaf_paths(&self.model, &Ty::Def(t.clone()), &x, &mut vec![], &snake(&t), &mut leaves);
                // (`perturb` changes the scalars of the program's own accounts)
                for (path, label, ty, cur) in leaves.into_iter().filter(|l| l.2 == Ty::Key || acc.owner != self.program).take(32) {
                    let news = if ty == Ty::Key { vec![Val::K(other.to_bytes())] } else { scalar_alternatives(&ty, &cur) };
                    for new in news {
                        let mut x2 = x.clone();
                        set_at(&mut x2, &path, new);
                        let mut data = acc.data[..8].to_vec();
                        if self.model.enc(&Ty::Def(t.clone()), &x2, &mut data).is_some() && data.len() == used {
                            data.extend_from_slice(&acc.data[used..]);
                            state(format!("value:{label}"), data);
                        }
                    }
                }
            }
        }
        v
    }

    /// The account of an `init_if_needed`, there already: as it must not be, then as it must.
    fn existing(&self, a: &LiteSVM, def: &IxDef, s: &Assign, f: &Field, now: Option<Account>, size: Option<usize>) -> Vec<(&'static str, Account)> {
        let init = f.init().unwrap();
        let other = Address::from([7u8; 32]);
        let named = |n: &Value| n.as_str().and_then(|n| def.fields.iter().position(|g| g.name == n)).map(|j| s.acc[j]);
        let mut v = vec![];
        if init["init_kind"] == "program" {
            let inner = f.inner.clone().unwrap_or_default();
            let made = || {
                let d = self.model.account_types.iter().find(|(_, n)| **n == inner)?.0;
                let mut data = d.to_vec();
                self.model.enc(&Ty::Def(inner.clone()), &self.first_value(def, s, &f.name, &Ty::Def(inner.clone()), 0)?, &mut data)?;
                let n = size.or(self.type_len.get(&inner).copied()).unwrap_or(0).max(data.len());
                data.resize(n, 0);
                Some(account(a, self.program, data))
            };
            let Some(x) = now.filter(|x| x.owner == self.program).or_else(made) else { return v };
            let mut longer = x.clone();
            longer.data.push(0);
            longer.lamports = crate::spl::rent_exempt(a, longer.data.len());
            v.push(("another-owner", Account { owner: other, ..x.clone() }));
            v.push(("longer", longer));
            v.push(("rent", Account { lamports: crate::spl::rent_exempt(a, x.data.len()) - 1, ..x.clone() }));
            v.push(("as-is", x));
        } else if let (Some(mint), Some(owner)) = (named(&init["args"]["mint"]), named(&init["args"]["authority"])) {
            let Some(tp) = a.get_account(&mint).map(|m| m.owner) else { return v };
            let make = |m: Address, o: Address, tp: Address| account(a, tp, TokenAccountState::new(m, o, 1_000_000).pack(tp == TOKEN_2022_ID));
            v.push(("another-owner", make(mint, other, tp)));
            v.push(("another-mint", make(other, owner, tp)));
            let tp2 = if tp == TOKEN_2022_ID { Address::from_str(TOKEN).unwrap() } else { TOKEN_2022_ID };
            v.push(("another-token-program", make(mint, owner, tp2)));
            v.push(("as-is", make(mint, owner, tp)));
        }
        v
    }
}

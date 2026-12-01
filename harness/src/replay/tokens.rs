//! Token state for the replay: rules 19 to 22 of `docs/phase1/REPORT.md`, and the token-balance
//! check.
//!
//! The replay rebuilds state from the target's own history. SPL token accounts and mints are
//! mostly created and moved outside it: a wallet's associated token account, a mint launched
//! elsewhere, transfers between wallets. When the corpus carries the chain's token balances
//! (`meta.preTokenBalances` / `postTokenBalances`), the replay:
//!
//! * runs the real Token, Token-2022 and associated-token programs, LiteSVM's ELFs, instead of
//!   stubs (rule 19);
//! * synthesizes, at their first appearance, the token accounts and mints that exist on chain
//!   and not in the replay, from those balances (rule 20);
//! * infers what the balances do not carry and the chain's own instructions show: a synthesized
//!   mint's authority from a `MintTo`, a synthesized account's delegate or close authority from a
//!   transfer, burn or close signed by someone other than its owner, wrapped SOL's reserve
//!   (rule 21);
//! * sets, before each transaction and on both sides, every token account's amount and owner to
//!   the chain's `preTokenBalances`, and removes token accounts closed outside the history
//!   (rule 22);
//! * compares, after each transaction, side A's token accounts with `postTokenBalances`.
//!
//! Records captured before token balances were stored carry none: the replay then keeps the
//! stubs and none of this applies (`--token-programs auto`).

use {
    super::*,
    crate::spl::{ata, MintState, TokenAccountState, ATA_ID, NATIVE_MINT, NATIVE_MINT_2022, TOKEN_2022_ID, TOKEN_ID},
};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiTokenAmount {
    pub amount: String,
    pub decimals: u8,
}

/// One entry of `meta.preTokenBalances` / `postTokenBalances`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenBalance {
    pub account_index: usize,
    pub mint: String,
    /// absent in records of 2021 and before
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub program_id: Option<String>,
    pub ui_token_amount: UiTokenAmount,
}

impl TokenBalance {
    pub fn amount(&self) -> u64 {
        self.ui_token_amount.amount.parse().unwrap_or(0)
    }
    fn mint(&self) -> Option<Address> {
        Address::from_str(&self.mint).ok()
    }
    fn owner(&self) -> Option<Address> {
        self.owner.as_deref().and_then(|o| Address::from_str(o).ok())
    }
}

/// What the token rules did, for the report.
#[derive(Debug, Default)]
pub struct TokenState {
    /// real token programs and the token rules (the corpus carries token balances)
    pub on: bool,
    /// mint → (decimals, token program), from every token balance of the corpus
    pub mints: BTreeMap<Address, (u8, Address)>,
    /// token accounts the replay synthesized (rule 20): their delegate and close authority are
    /// unknown, and may be inferred (rule 21)
    pub synth_accounts: BTreeSet<Address>,
    /// mints the replay synthesized → the token accounts of that mint seen so far (their sum is
    /// a lower bound of the supply)
    pub synth_mints: BTreeMap<Address, BTreeSet<Address>>,
    /// The target's own token authorities: off-curve addresses that sign a token instruction the
    /// target itself invokes (a program signs only for its own PDAs). Only the target debits the
    /// token accounts they own.
    pub target_authorities: BTreeSet<Address>,
    /// token accounts whose amount or owner was set to the chain's before a transaction (rule 22)
    pub synced: BTreeSet<Address>,
    /// how many times an amount or owner was set (rule 22)
    pub syncs: usize,
    /// token accounts of the target's authorities credited from outside the history (rule 22)
    pub credited: BTreeSet<Address>,
    /// token accounts removed because the chain shows them closed (rule 22)
    pub closed: usize,
    /// rule 21: what was inferred, how many times
    pub inferred: BTreeMap<String, usize>,
}

/// A token-balance miss: (account, chain, replay, reason).
pub type TokenMiss = (String, String, String, String);

const TOKEN_PROGRAMS: [Address; 2] = [TOKEN_ID, TOKEN_2022_ID];

impl Replay {
    /// Rule 19: the real token programs. LiteSVM loads them when it starts (at today's slot);
    /// the clock was set back since (rule 5), so they are loaded again at the history's first
    /// slot. Also records every mint the corpus's token balances name.
    /// `elfs`: other ELFs for these programs (e.g. the ones deployed on mainnet today), on both
    /// sides (`--token-elf`); `elfs_b`: on side B only (`--token-elf-b`), so that A = B compares
    /// LiteSVM's token programs with those ELFs on the whole history.
    pub fn enable_tokens(&mut self, recs: &[TxRec], elfs: &[(Address, Vec<u8>)], elfs_b: &[(Address, Vec<u8>)]) {
        self.tokens.on = true;
        for (svm, only_b) in [(&mut self.a, false), (&mut self.b, true)] {
            let s = std::mem::take(svm);
            *svm = s.with_default_programs();
            for (id, elf) in elfs.iter().chain(elfs_b.iter().filter(|_| only_b)) {
                svm.add_program(*id, elf).expect("--token-elf");
            }
        }
        for r in recs {
            for b in r.pre_token_balances.iter().chain(r.post_token_balances.iter()).flatten() {
                let Some(mint) = b.mint() else { continue };
                let program = b.program_id.as_deref().and_then(|p| Address::from_str(p).ok()).unwrap_or(TOKEN_ID);
                self.tokens.mints.entry(mint).or_insert((b.ui_token_amount.decimals, program));
            }
            self.learn_target_authorities(r);
        }
    }

    /// The authorities of the token instructions the target invokes itself (inner instructions
    /// one level below the target's), when they are off-curve: the target's PDAs.
    fn learn_target_authorities(&mut self, r: &TxRec) {
        if r.missing {
            return;
        }
        let keys: Vec<Address> = r
            .account_keys
            .iter()
            .chain(r.loaded_addresses.iter().flat_map(|l| l.writable.iter().chain(l.readonly.iter())))
            .filter_map(|k| Address::from_str(k).ok())
            .collect();
        for set in r.inner_instructions.iter().flatten() {
            let Some(top) = r.instructions.get(set.index).and_then(|ix| keys.get(ix.program_id_index)) else { continue };
            // stack[h - 1]: the program running at stack height h
            let mut stack = vec![*top];
            for ix in &set.instructions {
                // records without stack heights cannot tell who invoked whom
                let (Some(h), Some(&p)) = (ix.stack_height, keys.get(ix.program_id_index)) else { break };
                let h = h as usize;
                if h < 2 || h > stack.len() + 1 {
                    break;
                }
                stack.truncate(h - 1);
                let caller = *stack.last().unwrap();
                stack.push(p);
                if caller != self.program || !TOKEN_PROGRAMS.contains(&p) {
                    continue;
                }
                let d = bs58::decode(&ix.data).into_vec().unwrap_or_default();
                // the authority's position: Transfer, Burn(Checked), CloseAccount, Approve, MintTo(Checked)
                // [_, _, authority]; TransferChecked, ApproveChecked [_, _, _, authority]; Revoke,
                // SetAuthority [_, authority]
                let at = match d.first() {
                    Some(3 | 4 | 7 | 8 | 9 | 14 | 15) => 2,
                    Some(12 | 13) => 3,
                    Some(5 | 6) => 1,
                    _ => continue,
                };
                if let Some(&a) = ix.accounts.get(at).and_then(|&i| keys.get(i)) {
                    if !a.is_on_curve() {
                        self.tokens.target_authorities.insert(a);
                    }
                }
            }
        }
    }

    /// Token, Token-2022 and the associated-token program run for real (rule 19).
    pub fn is_real(&self, p: &Address) -> bool {
        self.tokens.on && (TOKEN_PROGRAMS.contains(p) || *p == ATA_ID)
    }

    fn set_both(&mut self, k: &Address, acc: Account) {
        self.a.set_account(*k, acc.clone()).unwrap();
        self.b.set_account(*k, acc).unwrap();
    }

    /// Rewrite the base state of a token account on both sides (each side keeps its lamports and
    /// extensions).
    fn edit_token_account(&mut self, k: &Address, f: &dyn Fn(&mut TokenAccountState)) {
        for svm in [&mut self.a, &mut self.b] {
            let Some(mut acc) = svm.get_account(k) else { continue };
            let Some(mut st) = TokenAccountState::unpack(&acc) else { continue };
            f(&mut st);
            st.pack_into(&mut acc.data);
            svm.set_account(*k, acc).unwrap();
        }
    }

    fn edit_mint(&mut self, k: &Address, f: &dyn Fn(&mut MintState)) {
        for svm in [&mut self.a, &mut self.b] {
            let Some(mut acc) = svm.get_account(k) else { continue };
            let Some(mut st) = MintState::unpack(&acc) else { continue };
            f(&mut st);
            st.pack_into(&mut acc.data);
            svm.set_account(*k, acc).unwrap();
        }
    }

    /// The chain's calls to Token / Token-2022 in this transaction, top level and through CPI:
    /// (instruction tag, accounts, amount when the instruction carries one).
    fn token_calls(rec: &TxRec, keys: &[Address]) -> Vec<(u8, Vec<Address>, u64)> {
        rec.instructions
            .iter()
            .chain(rec.inner_instructions.iter().flatten().flat_map(|s| s.instructions.iter()))
            .filter(|ix| keys.get(ix.program_id_index).is_some_and(|p| TOKEN_PROGRAMS.contains(p)))
            .filter_map(|ix| {
                let d = bs58::decode(&ix.data).into_vec().ok()?;
                let amount = d.get(1..9).map(|x| u64::from_le_bytes(x.try_into().unwrap())).unwrap_or(0);
                Some((*d.first()?, ix.accounts.iter().filter_map(|&i| keys.get(i).copied()).collect(), amount))
            })
            .collect()
    }

    /// Rules 20 to 22, before the transaction runs (both sides).
    pub(super) fn token_context(&mut self, rec: &TxRec, keys: &[Address]) {
        if !self.tokens.on {
            return;
        }
        let Some(pre) = rec.pre_token_balances.clone() else { return };
        let lamports = |i: usize| rec.pre_balances.get(i).copied().unwrap_or(0);
        let calls = Self::token_calls(rec, keys);

        // Rule 20: token accounts that exist on chain (they have a pre balance) and not here.
        for b in &pre {
            let (Some(&k), Some(mint), Some(owner)) = (keys.get(b.account_index), b.mint(), b.owner()) else { continue };
            if self.a.get_account(&k).as_ref().and_then(TokenAccountState::unpack).is_some_and(|s| s.mint == mint) {
                continue;
            }
            let program = b.program_id.as_deref().and_then(|p| Address::from_str(p).ok()).unwrap_or(TOKEN_ID);
            let lam = lamports(b.account_index);
            let mut st = TokenAccountState::new(mint, owner, b.amount());
            // Rule 21: wrapped SOL keeps its rent-exempt reserve outside its amount.
            if mint == NATIVE_MINT || mint == NATIVE_MINT_2022 {
                st.is_native = Some(lam.saturating_sub(b.amount()));
                *self.tokens.inferred.entry("native".into()).or_default() += 1;
            }
            // The associated-token program creates Token-2022 accounts with `ImmutableOwner`.
            let immutable_owner = program == TOKEN_2022_ID && k == ata(&owner, &mint, &TOKEN_2022_ID);
            self.set_both(&k, Account { lamports: lam, data: st.pack(immutable_owner), owner: program, executable: false, rent_epoch: 0 });
            self.tokens.synth_accounts.insert(k);
        }
        // ... and mints: any key the corpus's balances name as a mint, that exists on chain
        // (lamports before the transaction) and not here.
        for (i, k) in keys.iter().enumerate() {
            let Some(&(decimals, program)) = self.tokens.mints.get(k) else { continue };
            if lamports(i) == 0 || self.a.get_account(k).as_ref().and_then(MintState::unpack).is_some() {
                continue;
            }
            let st = MintState { mint_authority: None, supply: 0, decimals, freeze_authority: None };
            self.set_both(k, Account { lamports: lamports(i), data: st.pack(), owner: program, executable: false, rent_epoch: 0 });
            self.tokens.synth_mints.insert(*k, BTreeSet::new());
        }

        // Rule 22: amounts and owners changed outside the history, from `preTokenBalances`. The
        // target's own token accounts (owned by its PDAs) only receive: only the target moves
        // tokens out of them, and every transaction it runs in is in the history (rule 18's logic).
        for b in &pre {
            let (Some(&k), Some(owner)) = (keys.get(b.account_index), b.owner()) else { continue };
            let Some(st) = self.a.get_account(&k).as_ref().and_then(TokenAccountState::unpack) else { continue };
            let amount = b.amount();
            if self.tokens.target_authorities.contains(&st.owner) {
                if amount > st.amount {
                    self.edit_token_account(&k, &|s| s.amount = amount);
                    self.tokens.credited.insert(k);
                }
            } else if st.amount != amount || st.owner != owner {
                self.edit_token_account(&k, &|s| {
                    s.amount = amount;
                    s.owner = owner;
                });
                self.tokens.synced.insert(k);
                self.tokens.syncs += 1;
            }
            if let Some(accounts) = b.mint().and_then(|m| self.tokens.synth_mints.get_mut(&m)) {
                accounts.insert(k);
            }
        }
        // ... token accounts closed outside the history: the chain has nothing there.
        for (i, k) in keys.iter().enumerate() {
            if rec.pre_balances.get(i) == Some(&0)
                && !pre.iter().any(|b| b.account_index == i)
                && self.a.get_account(k).as_ref().and_then(TokenAccountState::unpack).is_some_and(|s| !self.tokens.target_authorities.contains(&s.owner))
            {
                self.set_both(k, Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 });
                self.tokens.closed += 1;
            }
        }
        // A synthesized mint's supply is unknown: at least the sum of its accounts the replay
        // holds, so that no burn underflows.
        let mints: Vec<Address> = pre.iter().filter_map(|b| b.mint()).filter(|m| self.tokens.synth_mints.contains_key(m)).collect();
        for m in mints {
            let held: u64 = self.tokens.synth_mints[&m]
                .iter()
                .filter_map(|k| self.a.get_account(k).as_ref().and_then(TokenAccountState::unpack))
                .filter(|s| s.mint == m)
                .fold(0u64, |t, s| t.saturating_add(s.amount));
            if self.a.get_account(&m).as_ref().and_then(MintState::unpack).is_some_and(|s| s.supply < held) {
                self.edit_mint(&m, &|s| s.supply = held);
            }
        }

        // Rule 21: authorities the chain's own successful instructions show, on synthesized state.
        if rec.err.is_some() {
            return;
        }
        let mut delegated: BTreeMap<(Address, Address), u64> = BTreeMap::new();
        for (tag, acc, amount) in &calls {
            let at = |i: usize| acc.get(i).copied();
            match tag {
                // MintTo(Checked): [mint, account, authority]
                7 | 14 => {
                    let (Some(mint), Some(auth)) = (at(0), at(2)) else { continue };
                    if self.tokens.synth_mints.contains_key(&mint)
                        && self.a.get_account(&mint).as_ref().and_then(MintState::unpack).is_some_and(|s| s.mint_authority != Some(auth))
                    {
                        self.edit_mint(&mint, &|s| s.mint_authority = Some(auth));
                        *self.tokens.inferred.entry("mint-authority".into()).or_default() += 1;
                    }
                }
                // Transfer [source, destination, authority], TransferChecked [source, mint,
                // destination, authority], Burn(Checked) [account, mint, authority]
                3 | 8 | 12 | 15 => {
                    let (Some(src), Some(auth)) = (at(0), at(if *tag == 12 { 3 } else { 2 })) else { continue };
                    *delegated.entry((src, auth)).or_default() += amount;
                }
                // CloseAccount [account, destination, authority]
                9 => {
                    let (Some(k), Some(auth)) = (at(0), at(2)) else { continue };
                    let Some(st) = self.a.get_account(&k).as_ref().and_then(TokenAccountState::unpack) else { continue };
                    if self.tokens.synth_accounts.contains(&k) && st.owner != auth && st.close_authority != Some(auth) {
                        self.edit_token_account(&k, &|s| s.close_authority = Some(auth));
                        *self.tokens.inferred.entry("close-authority".into()).or_default() += 1;
                    }
                }
                _ => {}
            }
        }
        // A synthesized account moved by someone other than its owner: a delegate approved
        // outside the history, for at least what this transaction moves.
        for ((k, auth), need) in delegated {
            let Some(st) = self.a.get_account(&k).as_ref().and_then(TokenAccountState::unpack) else { continue };
            if !self.tokens.synth_accounts.contains(&k) || st.owner == auth || (st.delegate == Some(auth) && st.delegated_amount >= need) {
                continue;
            }
            self.edit_token_account(&k, &|s| {
                s.delegate = Some(auth);
                s.delegated_amount = need;
            });
            *self.tokens.inferred.entry("delegate".into()).or_default() += 1;
        }
    }

    /// The token-balance check, after the transaction: every account of `postTokenBalances` must
    /// hold, on side A, that mint, owner and amount; an account of `preTokenBalances` missing
    /// from `postTokenBalances` was closed. `None` when the record has no token balances.
    /// Reasons: `stub` (the account was given to a stubbed program), `fidelity` (the replay did
    /// not succeed or fail as the chain did), else `unexplained`.
    pub(super) fn token_check(&self, rec: &TxRec, keys: &[Address], stubbed: &BTreeSet<String>, fidelity: bool) -> Option<Vec<TokenMiss>> {
        if !self.tokens.on {
            return None;
        }
        let (pre, post) = (rec.pre_token_balances.as_ref()?, rec.post_token_balances.as_ref()?);
        let show = |s: &Option<TokenAccountState>| match s {
            Some(s) => format!("{} of {} (owner {})", s.amount, s.mint, s.owner),
            None => "no token account".to_string(),
        };
        let reason = |k: &Address| {
            if stubbed.contains(&k.to_string()) {
                "stub"
            } else if !fidelity {
                "fidelity"
            } else {
                "unexplained"
            }
            .to_string()
        };
        let mut misses = vec![];
        for b in post {
            let Some(k) = keys.get(b.account_index) else { continue };
            let here = self.a.get_account(k).as_ref().and_then(TokenAccountState::unpack);
            let same = here.as_ref().is_some_and(|s| {
                Some(s.mint) == b.mint() && s.amount == b.amount() && b.owner().is_none_or(|o| o == s.owner)
            });
            if !same {
                let chain = format!("{} of {} (owner {})", b.ui_token_amount.amount, b.mint, b.owner.as_deref().unwrap_or("?"));
                misses.push((k.to_string(), chain, show(&here), reason(k)));
            }
        }
        for b in pre.iter().filter(|b| !post.iter().any(|p| p.account_index == b.account_index)) {
            let Some(k) = keys.get(b.account_index) else { continue };
            let here = self.a.get_account(k).as_ref().and_then(TokenAccountState::unpack);
            if here.is_some() {
                misses.push((k.to_string(), "closed".into(), show(&here), reason(k)));
            }
        }
        Some(misses)
    }
}

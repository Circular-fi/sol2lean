//! Phase 1: replay a program's captured on-chain history on two ELFs.
//!
//! Every captured transaction is rebuilt (static keys, then loaded writable and loaded read-only
//! addresses; the signer and writable flags of the original message) and sent, in chain order, to
//! two SVMs that differ only in the target program's ELF (A: the original, B: the candidate).
//! Signatures are not verified; each transaction keeps its real first signature.
//!
//! The state is reconstructed by the replay itself, so the target program's accounts must be born
//! inside the captured history (true when the history starts at the deployment). Everything else
//! is provided as follows:
//! * accounts not owned by the target program get the chain's `preBalances` lamports before
//!   each transaction (deposits and top-ups happen outside the program's history);
//! * any other program the transaction calls, top level or through CPI (found in the inner
//!   instructions), and that is not a runtime builtin, is a no-op stub on both sides; when the
//!   corpus carries token balances, Token, Token-2022 and the associated-token program run for
//!   real instead, and the token accounts and mints the history does not create, or that change
//!   outside it, follow the chain's token balances (`tokens.rs`);
//! * when the program calls the upgradeable loader on accounts the history never created (it is
//!   an upgrade authority), those loader accounts are synthesized (`synthesize_loader_accounts`);
//! * accounts of the target program created outside its history (a bare System `CreateAccount`
//!   in a transaction that does not call the program, then filled by the program) are listed by
//!   `capture.py external` with their owner and size; they are created zeroed, with the chain's
//!   `preBalances` lamports, on both sides at their first appearance (`external`); so are the
//!   Token / Token-2022 mints such an instruction receives that no token balance of the history
//!   shows, with today's data (rule 25: only the target reads them, so no history changes them);
//! * the accounts of other programs that the target receives, and that no token balance and no
//!   instruction the replay runs could give, hold today's bytes; the programs it receives as
//!   accounts are stubs like those it calls (rule 30, `capture.py others`);
//! * a durable-nonce transaction finds its nonce account initialized with the instruction's
//!   authority and the transaction's blockhash as the stored nonce (rule 26, `durable_nonce`);
//! * the clock is warped to each transaction's slot, its `epoch` set from that slot (mainnet's
//!   schedule, rule 27), and its `unix_timestamp` set to the block time;
//! * a stubbed program that called the target is replaced by the calls that it, and the stubbed
//!   programs it called, made to the target and to builtins, at any depth (`instructions`,
//!   rule 28 beyond stack height 2);
//! * lamports credited to the target's accounts from outside its history, or by a stubbed
//!   program, are applied on both sides: right after a transaction the target did not run in,
//!   and before each transaction when the chain's `preBalances` exceed the replay's (credits
//!   only: only the target debits its accounts);
//! * the target's `ProgramData` (LiteSVM deploys it with no upgrade authority) starts with
//!   today's header (`--program-data`, `set_program_data`); each deployment or upgrade the
//!   history shows then sets the authority and slot it names (`apply_target_deployment`);
//! * sysvars and builtins come from the SVM (Agave 4.3, rent 3480 lamports/byte-year × 2.0,
//!   as on mainnet when the history starts).
//!
//! Two measures per transaction: **A vs B** (the differential: result, accounts, events) and
//! **fidelity** (does A succeed or fail as the chain did?). Fidelity below 100% means the replay
//! context differs from mainnet (e.g. a stubbed or builtin callee); it does not affect A vs B,
//! which always see identical inputs.

use {
    crate::{diff_account, errors::{ErrorLines, Judge}, hex, is_hard_log, norm_log, AccountDiff},
    litesvm::LiteSVM,
    serde::{Deserialize, Serialize},
    solana_account::Account,
    solana_address::Address,
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_message::v1,
    solana_signature::Signature,
    solana_transaction::versioned::VersionedTransaction,
    std::collections::{BTreeMap, BTreeSet},
    std::str::FromStr,
};

mod tokens;
pub use tokens::{TokenBalance, TokenMiss, TokenState};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Header {
    pub num_required_signatures: usize,
    pub num_readonly_signed_accounts: usize,
    pub num_readonly_unsigned_accounts: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledIx {
    pub program_id_index: usize,
    pub accounts: Vec<usize>,
    pub data: String,
    /// 1 for a top-level instruction, 2 for a CPI it made, … (absent in old records)
    #[serde(default)]
    pub stack_height: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Loaded {
    #[serde(default)]
    pub writable: Vec<String>,
    #[serde(default)]
    pub readonly: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InnerSet {
    /// the top-level instruction these were invoked from
    #[serde(default)]
    pub index: usize,
    pub instructions: Vec<CompiledIx>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TxRec {
    pub signature: String,
    pub slot: u64,
    /// the bank's `Clock::unix_timestamp` for this slot
    #[serde(default)]
    pub block_time: Option<i64>,
    #[serde(default)]
    pub missing: bool,
    pub header: Option<Header>,
    #[serde(default)]
    pub account_keys: Vec<String>,
    pub loaded_addresses: Option<Loaded>,
    #[serde(default)]
    pub instructions: Vec<CompiledIx>,
    pub err: Option<serde_json::Value>,
    pub inner_instructions: Option<Vec<InnerSet>>,
    #[serde(default)]
    pub pre_balances: Vec<u64>,
    #[serde(default)]
    pub post_balances: Vec<u64>,
    #[serde(default)]
    pub log_messages: Option<Vec<String>>,
    #[serde(default)]
    pub fee: u64,
    /// `meta.preTokenBalances` / `postTokenBalances`; `None` in records captured before they were
    /// stored (and when the RPC had none)
    #[serde(default)]
    pub pre_token_balances: Option<Vec<TokenBalance>>,
    #[serde(default)]
    pub post_token_balances: Option<Vec<TokenBalance>>,
    /// the message's blockhash: for a durable-nonce transaction, the nonce stored then (rule 26)
    #[serde(default)]
    pub recent_blockhash: Option<String>,
    /// the budget a version 1 message carries (SIMD-0385); `None` in the other versions
    #[serde(default)]
    pub transaction_config: Option<TxConfig>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TxConfig {
    pub priority_fee: Option<u64>,
    pub compute_unit_limit: Option<u32>,
    pub loaded_accounts_data_size_limit: Option<u32>,
    pub heap_size: Option<u32>,
}

impl From<TxConfig> for v1::TransactionConfig {
    fn from(c: TxConfig) -> Self {
        v1::TransactionConfig {
            priority_fee: c.priority_fee,
            compute_unit_limit: c.compute_unit_limit,
            loaded_accounts_data_size_limit: c.loaded_accounts_data_size_limit,
            heap_size: c.heap_size,
        }
    }
}

const BUILTINS: &[&str] = &[
    "11111111111111111111111111111111",
    "ComputeBudget111111111111111111111111111111",
    "BPFLoader1111111111111111111111111111111111",
    "BPFLoader2111111111111111111111111111111111",
    "BPFLoaderUpgradeab1e11111111111111111111111",
    "LoaderV411111111111111111111111111111111111",
    "Vote111111111111111111111111111111111111111",
    "Stake11111111111111111111111111111111111111",
    "Config1111111111111111111111111111111111111",
    "AddressLookupTab1e1111111111111111111111111",
    "Ed25519SigVerify111111111111111111111111111",
    "KeccakSecp256k11111111111111111111111111111",
];

#[derive(Debug, Serialize)]
pub struct TxReport {
    pub signature: String,
    pub slot: u64,
    pub kind: String,
    pub chain_ok: bool,
    pub a: String,
    pub b: String,
    pub cu_a: u64,
    pub cu_b: u64,
    pub ab_match: bool,
    pub fidelity: bool,
    /// why A did not reproduce the chain: `stub` when the chain's logs show a stubbed program
    /// failing (its failure is not replayed), else `unexplained`
    pub fidelity_reason: Option<String>,
    pub account_diffs: Vec<AccountDiff>,
    /// Lamports moved by this transaction on side A vs on chain (`postBalances - preBalances`, the
    /// fee payer corrected by each side's fee): `(account, chain delta, replay delta)`.
    /// The reason is `stub` (an account given to a stubbed program), `rent-collection` (an account
    /// under the rent minimum lost lamports on chain and none here: the runtime of the time
    /// collected rent each epoch, today's collects none) or `unexplained`.
    pub lamport_misses: Vec<(String, i128, i128, String)>,
    /// Every lamport miss has a reason other than `unexplained`.
    pub stub_explained: bool,
    /// Token accounts of `postTokenBalances` that side A does not hold as on chain (mint, owner,
    /// amount), or that the chain closed and A did not: `(account, chain, replay, reason)`, the
    /// reason `stub`, `fidelity` or `unexplained`. `None` when the record has no token balances
    /// or the token programs are stubbed.
    pub token_misses: Option<Vec<TokenMiss>>,
    /// adversarial variants of this transaction (`--variants`), run on A and B then undone
    pub variants: Vec<VariantRun>,
    /// skeleton mode: `handler` (B passed validation, reached the sentinel) or `validation`
    /// (B stopped before its handler: compared in full)
    pub skeleton_path: Option<String>,
    /// A ≠ B explained by a documented gap (`cu-budget`: `variants::cu_gap`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_gap: Option<String>,
    /// last log lines of each side (diagnostics)
    pub logs_a: Vec<String>,
    pub logs_b: Vec<String>,
}

pub use crate::variants::VariantRun;

/// A transaction, or one of its variants, whose A ≠ B a documented gap explains.
#[derive(Debug, Clone, Serialize)]
pub struct GapRun {
    pub signature: String,
    pub slot: u64,
    pub kind: String,
    /// the variant's label; `None` for the transaction itself
    pub variant: Option<String>,
    pub gap: String,
    pub a: String,
    pub b: String,
}

#[derive(Debug, Default, Serialize)]
pub struct ReplayReport {
    pub program: String,
    pub elf_a: String,
    pub elf_b: String,
    pub transactions: usize,
    pub skipped_missing: usize,
    pub skipped_deployment: usize,
    /// deployments of the target whose authority and slot set its `ProgramData` (rule 24)
    pub programdata_from_history: usize,
    pub ab_match: usize,
    /// transactions whose A ≠ B a known gap explains (counted in `known_gaps` too)
    pub ab_known_gap: usize,
    pub fidelity: usize,
    /// transactions whose lamport movements on A match the chain's, account by account
    pub lamports: usize,
    pub lamport_misses: Vec<TxReport>,
    /// `real` (token programs run, token rules and check) or `stub`
    pub token_programs: String,
    /// transactions with token balances checked, and those whose token accounts on A all match
    /// `postTokenBalances`
    pub token_checked: usize,
    pub token_balances: usize,
    /// token-balance misses: reasons of a transaction → transactions
    pub token_reasons: BTreeMap<String, usize>,
    /// transactions whose only misses are token balances
    pub token_misses: Vec<TxReport>,
    /// variant family → (run, A = B)
    pub variants: BTreeMap<String, (usize, usize)>,
    pub variant_divergences: Vec<(String, u64, String, VariantRun)>,
    /// skeleton mode: transactions by path (`validation` / `handler`)
    pub skeleton_paths: BTreeMap<String, usize>,
    /// variants whose A/B difference a documented gap explains
    pub known_gaps: BTreeMap<String, usize>,
    /// each transaction and variant a known gap explains, with both results
    pub known_gap_runs: Vec<GapRun>,
    pub stubs: Vec<String>,
    pub by_kind: BTreeMap<String, (usize, usize, usize)>,
    /// successful transactions (both sides): kind → (CU A, CU B)
    pub cu: BTreeMap<String, Vec<(u64, u64)>>,
    pub divergences: Vec<TxReport>,
    pub fidelity_misses: Vec<TxReport>,
    /// Rule 29: transactions run on an earlier version of the target, on both sides (not
    /// compared): how many, and how many reproduce the chain's result, lamports and token balances
    pub earlier: usize,
    pub earlier_fidelity: usize,
    pub earlier_lamports: usize,
    pub earlier_tokens: (usize, usize),
    pub earlier_misses: Vec<TxReport>,
}

pub struct Replay {
    pub a: LiteSVM,
    pub b: LiteSVM,
    pub program: Address,
    stub: Vec<u8>,
    stubs: BTreeSet<Address>,
    builtins: BTreeSet<Address>,
    /// instruction discriminator (first 8 bytes, LE) → name, for the report
    pub names: BTreeMap<u64, String>,
    /// accounts owned by the target program seen so far (kept for the final check)
    pub owned: BTreeSet<Address>,
    /// loader accounts created by `synthesize_loader_accounts`
    pub synthesized: usize,
    /// Loader accounts the replay created itself when it stubbed a program (`add_program`: no
    /// upgrade authority, sized to the stub). They are not the chain's state: a later Upgrade or
    /// SetAuthority on them replaces them once with synthesized accounts.
    replaceable: BTreeSet<Address>,
    /// accounts given today's rent minimum on top of their chain balance (see `step`)
    pub topped_up: BTreeSet<Address>,
    /// adversarial variants of each transaction: 0 none, 1 `swap`/`underfund`/`replay` (phase 1),
    /// 2 every family of `variants.rs`
    pub variants: u8,
    /// Skeleton mode (phase 2): B is a generated skeleton whose handlers fail with a sentinel code.
    pub skeleton: Option<Skeleton>,
    /// `--errors`: what each side logs of the errors, compared as hard
    pub errors: ErrorLines,
    /// program-owned accounts seen, by discriminator: swap candidates
    pub registry: crate::variants::Registry,
    /// accounts created outside the history, not yet seen: key → (owner, size)
    /// owner, size, and the data when the capture recorded it (rule 25: today's mint, for a mint no
    /// token balance of the history shows)
    pub external: BTreeMap<Address, (Address, usize, Option<Vec<u8>>)>,
    /// how many of them the replay created
    pub external_created: usize,
    /// mints created from today's chain (rule 25)
    pub external_mints: usize,
    /// accounts of other programs the target receives, not yet seen: owner and bytes today, or
    /// `None` for a program (rule 30)
    pub others: BTreeMap<Address, Option<(Address, Vec<u8>)>>,
    /// how many of them the replay created with those bytes
    pub others_created: usize,
    /// nonce accounts made an initialized nonce before a durable-nonce transaction (rule 26)
    pub nonces_synthesized: usize,
    /// accounts of the target credited by another program in a transaction the target did not run in
    pub credited: BTreeSet<Address>,
    /// real token programs and token state (rules 19-22, `tokens.rs`)
    pub tokens: TokenState,
    /// Rule 23: slot → its parent block's time, for slots from Alpenglow's activation
    /// (`capture.py clock`, `--clock`); `None` without that file (rule 16 alone)
    pub parent_time: Option<BTreeMap<u64, i64>>,
    /// transactions that ran with their parent block's time (rule 23), and those from
    /// Alpenglow's activation that had none (no `--clock`, or a slot missing from it)
    pub clock_parent: usize,
    pub clock_own_after_alpenglow: usize,
    /// Rule 29: the target's earlier versions still to run, (slot of the deployment that ended
    /// it, ELF), oldest first, and the ELFs A and B load after the last of them
    earlier: Vec<(u64, Vec<u8>)>,
    current: Option<(Vec<u8>, Vec<u8>)>,
}

/// Mainnet's Alpenglow activation, from LiteSVM's table of feature activations. From that slot the
/// `Clock` a block executes with carries its parent block's time, not its own (rule 23).
pub fn alpenglow_slot() -> Option<u64> {
    litesvm::features::MAINNET_ACTIVE_FEATURES
        .iter()
        .find(|(k, _)| k.to_string() == "A1pengvuM6JEcyNuTnMqepBKhwHE3N6PmUrdATGawhJS")
        .map(|(_, s)| *s)
}

/// The Rent sysvar mainnet had at `slot`, from LiteSVM's table of mainnet feature activations:
/// 3480 lamports/byte-year at threshold 2.0 until SIMD-0194, then lamports per byte at threshold
/// 1.0, lowered in steps by SIMD-0437 (the last active gate in Agave's order wins).
pub fn rent_at(slot: u64) -> solana_rent::Rent {
    let active = |id: &str| {
        litesvm::features::MAINNET_ACTIVE_FEATURES.iter().any(|(k, s)| k.to_string() == id && *s <= slot)
    };
    #[allow(deprecated)]
    let mut rent = solana_rent::Rent { lamports_per_byte: 3480, exemption_threshold: 2.0f64.to_le_bytes(), burn_percent: 50 };
    if active("rent6iVy6PDoViPBeJ6k5EJQrkj62h7DPyLbWGHwjrC") {
        #[allow(deprecated)]
        {
            rent.lamports_per_byte = 6960;
            rent.exemption_threshold = 1.0f64.to_le_bytes();
        }
    }
    for (id, v) in [
        ("4a6f7o7iTcA8hRDCrPLkSatnt5Ykxiu36wo5p1Tt12wC", 6333),
        ("61BtM7BkDEE8Yq5fskEVAQT9mYA8qCejJWoLe5apqg81", 5080),
        ("rntCigrTppP5JdZz7K8TyN9sMzLdAcXp8SejYpVpX6D", 2575),
        ("rntD7invRBswCAdKtRsh1G4psKjrPdS3BKqtnA78C7N", 1322),
        ("rntTjNZ9boq8owDxjGVFHPfWNQPDaKiM5JcjxmDGg47", 696),
        ("rnt8ZQpz2HYhX3DkYBDGjJS1a36mYq69oXka7JrhEdi", 6960),
    ] {
        if active(id) {
            rent.lamports_per_byte = v;
        }
    }
    rent
}

fn svm() -> LiteSVM {
    LiteSVM::new().with_sigverify(false).with_blockhash_check(false).with_transaction_history(0)
}

impl Replay {
    /// `start_slot`: the slot of the first replayed transaction. LiteSVM's clock starts at the
    /// latest feature activation (today's mainnet), far ahead of an old history; it must be set
    /// back before any program is loaded (a program loaded at a later slot is not visible yet).
    pub fn new(program: Address, elf_a: &[u8], elf_b: &[u8], stub: Vec<u8>, start_slot: u64) -> Self {
        let mut a = svm();
        let mut b = svm();
        a.warp_to_slot(start_slot);
        b.warp_to_slot(start_slot);
        a.add_program(program, elf_a).expect("load ELF A");
        b.add_program(program, elf_b).expect("load ELF B");
        Replay {
            a,
            b,
            program,
            stub,
            stubs: BTreeSet::new(),
            builtins: BUILTINS.iter().map(|s| Address::from_str(s).unwrap()).collect(),
            names: BTreeMap::new(),
            owned: BTreeSet::new(),
            synthesized: 0,
            replaceable: BTreeSet::new(),
            topped_up: BTreeSet::new(),
            variants: 0,
            skeleton: None,
            errors: ErrorLines::Ignore,
            external: BTreeMap::new(),
            external_created: 0,
            external_mints: 0,
            others: BTreeMap::new(),
            others_created: 0,
            nonces_synthesized: 0,
            credited: BTreeSet::new(),
            registry: Default::default(),
            tokens: TokenState::default(),
            parent_time: None,
            clock_parent: 0,
            clock_own_after_alpenglow: 0,
            earlier: vec![],
            current: None,
        }
    }

    /// Rule 29: the target's earlier versions (`capture.py earlier-elf`). Before a deployment in
    /// the history, the chain ran the version that deployment replaced. Those transactions run
    /// that version on both sides: they rebuild the state the current version starts from, and
    /// are not compared. `versions`: (slot of the deployment that ended it, ELF), oldest first;
    /// `elf_a` and `elf_b` are loaded back at the last of those deployments.
    pub fn set_earlier(&mut self, mut versions: Vec<(u64, Vec<u8>)>, elf_a: Vec<u8>, elf_b: Vec<u8>) {
        versions.sort_by_key(|v| v.0);
        self.earlier = versions;
        self.current = Some((elf_a, elf_b));
        if let Some((_, e)) = self.earlier.first().cloned() {
            self.a.add_program(self.program, &e).expect("load the earlier ELF on A");
            self.b.add_program(self.program, &e).expect("load the earlier ELF on B");
        }
    }

    /// Rule 29: whether the target currently runs an earlier version.
    pub fn on_earlier(&self) -> bool {
        !self.earlier.is_empty()
    }

    /// Rule 29, at a deployment of the target at `slot`: the version that ran until it is done;
    /// the next one, else the current ELFs, from now on.
    fn next_version(&mut self, slot: u64) {
        let before = self.earlier.len();
        self.earlier.retain(|(until, _)| *until > slot);
        if self.earlier.len() == before {
            return;
        }
        let (ea, eb) = match self.earlier.first() {
            Some((_, e)) => (e.clone(), e.clone()),
            None => self.current.clone().expect("current ELFs"),
        };
        self.a.add_program(self.program, &ea).expect("load ELF A");
        self.b.add_program(self.program, &eb).expect("load ELF B");
    }

    /// Rule 24, in the history: a deployment or upgrade of the target (the loader's
    /// `DeployWithMaxDataLen` or `Upgrade`, top level or through CPI, e.g. from a multisig) names
    /// the upgrade authority from then on and sets the slot: both go into the programdata header
    /// on both sides, ELF bytes untouched (today's header, `set_program_data`, may be older news
    /// for the transactions before a later change of authority). Returns whether it found one.
    pub fn apply_target_deployment(&mut self, rec: &TxRec) -> bool {
        let loader = Address::from_str("BPFLoaderUpgradeab1e11111111111111111111111").unwrap();
        let mut keys: Vec<Address> = rec.account_keys.iter().map(|k| Address::from_str(k).unwrap()).collect();
        if let Some(l) = &rec.loaded_addresses {
            keys.extend(l.writable.iter().chain(l.readonly.iter()).map(|k| Address::from_str(k).unwrap()));
        }
        let mut calls: Vec<&CompiledIx> = rec.instructions.iter().collect();
        for set in rec.inner_instructions.iter().flatten() {
            calls.extend(set.instructions.iter());
        }
        let mut found = false;
        for ix in calls {
            if keys.get(ix.program_id_index) != Some(&loader) {
                continue;
            }
            let data = bs58::decode(&ix.data).into_vec().unwrap_or_default();
            let acc = |i: usize| ix.accounts.get(i).and_then(|&j| keys.get(j)).copied();
            // DeployWithMaxDataLen: [payer, programdata, program, buffer, rent, clock, system, authority]
            // Upgrade:              [programdata, program, buffer, spill, rent, clock, authority]
            let (pd, prog, auth) = match data.get(..4).map(|t| u32::from_le_bytes(t.try_into().unwrap())) {
                Some(2) => (acc(1), acc(2), acc(7)),
                Some(3) => (acc(0), acc(1), acc(6)),
                _ => continue,
            };
            let (Some(pd), Some(prog), Some(auth)) = (pd, prog, auth) else { continue };
            if prog != self.program {
                continue;
            }
            // rule 29 first: loading an ELF rewrites the header that rule 24 then sets
            self.next_version(rec.slot);
            for svm in [&mut self.a, &mut self.b] {
                if let Some(mut a) = svm.get_account(&pd) {
                    if a.data.len() >= 45 && a.data[..4] == [3, 0, 0, 0] {
                        a.data[4..12].copy_from_slice(&rec.slot.to_le_bytes());
                        a.data[12] = 1;
                        a.data[13..45].copy_from_slice(auth.as_ref());
                        svm.set_account(pd, a).unwrap();
                    }
                }
            }
            found = true;
        }
        found
    }

    /// The transaction deploys or upgrades the target program itself (it is writable in it).
    pub fn is_target_deployment(&self, rec: &TxRec) -> bool {
        let h = rec.header.as_ref().unwrap();
        let n = rec.account_keys.len();
        rec.account_keys.iter().enumerate().any(|(i, k)| {
            *k == self.program.to_string()
                && if i < h.num_required_signatures { i < h.num_required_signatures - h.num_readonly_signed_accounts } else { i < n - h.num_readonly_unsigned_accounts }
        })
    }

    fn kind(&self, rec: &TxRec, keys: &[Address]) -> String {
        let mut kinds = vec![];
        for ix in &rec.instructions {
            if keys[ix.program_id_index] == self.program {
                let d = bs58::decode(&ix.data).into_vec().unwrap_or_default();
                let name = if d.len() >= 8 {
                    let disc = u64::from_le_bytes(d[..8].try_into().unwrap());
                    if disc == 0x0a69e9a778bcf440 {
                        // Anchor's IDL_IX_TAG, followed by the Borsh IdlInstruction variant
                        let v = ["Create", "CreateBuffer", "Write", "SetBuffer", "SetAuthority"];
                        kinds.push(format!("idl:{}", d.get(8).and_then(|&i| v.get(i as usize)).unwrap_or(&"?")));
                        continue;
                    }
                    self.names.get(&disc).cloned().unwrap_or_else(|| format!("unknown:{disc:016x}"))
                } else {
                    "short-data".into()
                };
                kinds.push(name);
            }
        }
        if kinds.is_empty() { "cpi-only".into() } else { kinds.join("+") }
    }

    /// The instructions to send for a captured transaction. A top-level instruction of a stubbed
    /// program that called the target program, or a builtin on one of the target's accounts, is
    /// replaced by the calls to the target and to builtins that stubbed programs made under it, in
    /// order, at any depth (rule 17 at stack height 2, rule 28 deeper; not those the target made
    /// itself): the stubs would make none of them.
    /// Inner instructions carry no flags: writable as in the message (an upper bound, since a
    /// CPI cannot escalate), signer when the message signed or when the account is off-curve and
    /// not the target's (the caller's PDA, signed by `invoke_signed`). Returns how many were
    /// promoted.
    fn instructions(&self, rec: &TxRec, keys: &[Address], is_signer: &dyn Fn(usize) -> bool,
                    is_writable: &dyn Fn(usize) -> bool) -> (Vec<Instruction>, usize) {
        let compile = |ix: &CompiledIx, promoted: bool| Instruction {
            program_id: keys[ix.program_id_index],
            accounts: ix
                .accounts
                .iter()
                .map(|&i| {
                    let k = keys[i];
                    let pda = promoted && !k.is_on_curve() && self.a.get_account(&k).is_none_or(|a| a.owner != self.program);
                    AccountMeta { pubkey: k, is_signer: is_signer(i) || pda, is_writable: is_writable(i) }
                })
                .collect(),
            data: bs58::decode(&ix.data).into_vec().unwrap(),
        };
        let mut out = vec![];
        let mut promoted = 0;
        for (j, ix) in rec.instructions.iter().enumerate() {
            if self.stubs.contains(&keys[ix.program_id_index]) {
                // the calls that a program that does not run made, at any depth (rule 28; rule 17
                // at stack height 2), to the target and to builtins. Not those under a call to the
                // target: the target makes them itself.
                let mut stack = vec![keys[ix.program_id_index]]; // stack[h - 1]: the program at height h
                let mut calls: Vec<&CompiledIx> = vec![];
                for c in rec.inner_instructions.iter().flatten().filter(|s| s.index == j).flat_map(|s| s.instructions.iter()) {
                    let Some(h) = c.stack_height.map(|h| h as usize) else { continue };
                    if h < 2 || h > stack.len() + 1 {
                        continue;
                    }
                    stack.truncate(h - 1);
                    // its caller does not run, and no call to the target is above it
                    let made_by_stub = self.stubs.contains(stack.last().unwrap()) && !stack.contains(&self.program);
                    let p = keys[c.program_id_index];
                    stack.push(p);
                    if made_by_stub && (p == self.program || self.builtins.contains(&p)) {
                        calls.push(c);
                    }
                }
                // it called the target, or a builtin on an account of the target (e.g. a System
                // transfer into one of its vaults)
                let touches = |c: &&CompiledIx| {
                    let p = keys[c.program_id_index];
                    p == self.program
                        || c.accounts.iter().any(|&i| self.a.get_account(&keys[i]).is_some_and(|a| a.owner == self.program))
                };
                if calls.iter().any(touches) {
                    for c in calls {
                        out.push(compile(c, true));
                        promoted += (keys[c.program_id_index] == self.program) as usize;
                    }
                    continue;
                }
            }
            out.push(compile(ix, false));
        }
        (out, promoted)
    }

    /// Replay one captured transaction on both sides.
    pub fn step(&mut self, rec: &TxRec) -> TxReport {
        let h = rec.header.clone().unwrap();
        let mut keys: Vec<Address> = rec.account_keys.iter().map(|k| Address::from_str(k).unwrap()).collect();
        let n_static = keys.len();
        let (lw, lr) = rec.loaded_addresses.as_ref().map(|l| (l.writable.clone(), l.readonly.clone())).unwrap_or_default();
        keys.extend(lw.iter().map(|k| Address::from_str(k).unwrap()));
        keys.extend(lr.iter().map(|k| Address::from_str(k).unwrap()));
        let n_lw = lw.len();
        let is_signer = |i: usize| i < h.num_required_signatures;
        let is_writable = |i: usize| {
            if i < n_static {
                if i < h.num_required_signatures {
                    i < h.num_required_signatures - h.num_readonly_signed_accounts
                } else {
                    i < n_static - h.num_readonly_unsigned_accounts
                }
            } else {
                i < n_static + n_lw
            }
        };
        // programs called, top level and through CPI
        let mut programs: BTreeSet<Address> = rec.instructions.iter().map(|ix| keys[ix.program_id_index]).collect();
        for set in rec.inner_instructions.iter().flatten() {
            for ix in &set.instructions {
                if let Some(k) = keys.get(ix.program_id_index) {
                    programs.insert(*k);
                }
            }
        }
        // ... and those it only receives as accounts (rule 30: `prover.executable`)
        let given = keys.iter().filter(|k| self.others.get(k).is_some_and(|o| o.is_none()));
        for p in programs.iter().chain(given) {
            if *p != self.program && !self.builtins.contains(p) && !self.stubs.contains(p) && !self.is_real(p) {
                self.a.add_program(*p, &self.stub).expect("stub A");
                self.b.add_program(*p, &self.stub).expect("stub B");
                self.stubs.insert(*p);
                let loader = Address::from_str("BPFLoaderUpgradeab1e11111111111111111111111").unwrap();
                self.replaceable.insert(*p);
                self.replaceable.insert(Address::find_program_address(&[p.as_ref()], &loader).0);
            }
        }
        // The clock follows the chain (slot-dependent rules, e.g. one upgrade per program per slot).
        if self.a.get_sysvar::<solana_clock::Clock>().slot < rec.slot {
            self.a.warp_to_slot(rec.slot);
            self.b.warp_to_slot(rec.slot);
        }
        // ... with the slot's epoch under mainnet's schedule: 432 000 slots, no warm-up, the
        // leader schedule one epoch ahead (rule 27; `warp_to_slot` leaves LiteSVM's epoch at 0)
        for s in [&mut self.a, &mut self.b] {
            let mut c = s.get_sysvar::<solana_clock::Clock>();
            let epoch = c.slot / 432_000;
            if c.epoch != epoch {
                c.epoch = epoch;
                c.leader_schedule_epoch = epoch + 1;
                s.set_sysvar(&c);
            }
        }
        // ... the wall clock too: the bank's `unix_timestamp` is the block time (rule 16); from
        // Alpenglow's activation, the parent block's time (rule 23, `--clock`)
        let block_time = match rec.block_time {
            Some(t) if alpenglow_slot().is_some_and(|a| rec.slot >= a) => match self.parent_time.as_ref().and_then(|m| m.get(&rec.slot)) {
                Some(&p) => {
                    self.clock_parent += 1;
                    Some(p)
                }
                None => {
                    self.clock_own_after_alpenglow += 1;
                    Some(t)
                }
            },
            t => t,
        };
        if let Some(t) = block_time {
            for s in [&mut self.a, &mut self.b] {
                let mut c = s.get_sysvar::<solana_clock::Clock>();
                if c.unix_timestamp != t {
                    c.unix_timestamp = t;
                    s.set_sysvar(&c);
                }
            }
        }
        // ... and so does rent (the program checks rent exemption against the sysvar; the runtime
        // and the builtins compute minimum balances from it).
        let rent = rent_at(rec.slot);
        if self.a.get_sysvar::<solana_rent::Rent>() != rent {
            self.a.set_sysvar(&rent);
            self.b.set_sysvar(&rent);
        }
        self.synthesize_loader_accounts(rec, &keys);
        // Accounts created outside the history: zeroed, with the chain's owner and size, at first use.
        for (i, k) in keys.iter().enumerate() {
            let Some((owner, space, data)) = self.external.remove(k) else { continue };
            let lamports = rec.pre_balances.get(i).copied().unwrap_or(0);
            if lamports == 0 || self.a.get_account(k).is_some_and(|a| a.lamports > 0) {
                continue;
            }
            let mint = data.is_some();
            let data = data.unwrap_or_else(|| vec![0; space]);
            for s in [&mut self.a, &mut self.b] {
                s.set_account(*k, Account { lamports, data: data.clone(), owner, executable: false, rent_epoch: 0 }).unwrap();
            }
            if mint {
                self.external_mints += 1;
            } else {
                self.external_created += 1;
            }
        }
        // Accounts of other programs, which do not run here: today's bytes, unless something the
        // replay ran already gave the account its own (rule 30)
        for (i, k) in keys.iter().enumerate() {
            let lamports = rec.pre_balances.get(i).copied().unwrap_or(0);
            if lamports == 0 || !self.others.get(k).is_some_and(|o| o.is_some()) {
                continue;
            }
            let (owner, data) = self.others.remove(k).flatten().unwrap();
            if self.a.get_account(k).is_some_and(|a| a.owner != Address::default() || !a.data.is_empty()) {
                continue;
            }
            for s in [&mut self.a, &mut self.b] {
                s.set_account(*k, Account { lamports, data: data.clone(), owner, executable: false, rent_epoch: 0 }).unwrap();
            }
            self.others_created += 1;
        }
        // Token accounts and mints (rules 20 to 22): before the lamports, which they then follow.
        self.token_context(rec, &keys);
        // External lamports: every account the target program does not own gets the lamports the
        // chain shows before this transaction (`preBalances`), on both sides. Those accounts are
        // also changed by transactions outside the program's history (deposits to a PDA, wallet
        // top-ups), which the replay cannot see. For System accounts lamports are the whole state;
        // for others the data stays what the replay knows.
        for (i, k) in keys.iter().enumerate() {
            if *k == self.program || self.stubs.contains(k) || self.builtins.contains(k) || k.to_string().starts_with("Sysvar") {
                continue;
            }
            let Some(&chain_pre) = rec.pre_balances.get(i) else { continue };
            // An account the chain had under today's rent minimum, before or after the transaction:
            // the runtime of the time let it pay fees or move lamports; today's rent-state rules
            // (fee payer included) refuse it.
            // Give it today's minimum on top, on both sides: the replay compares lamport deltas.
            let len = self.a.get_account(k).map(|a| a.data.len()).unwrap_or(0);
            let min = rent.minimum_balance(len);
            let chain_post = rec.post_balances.get(i).copied().unwrap_or(chain_pre);
            let under = |l: u64| l > 0 && l < min;
            let pre = if chain_pre > 0 && (under(chain_pre) || under(chain_post)) { chain_pre + min } else { chain_pre };
            if pre != chain_pre {
                self.topped_up.insert(*k);
            }
            for s in [&mut self.a, &mut self.b] {
                match s.get_account(k) {
                    // An account of the target holding fewer lamports than the chain shows was
                    // credited from outside (a transfer that does not mention the program, or
                    // another program's direct credit): only the target debits its accounts,
                    // and every transaction it runs in is in the history. Never the other way.
                    Some(mut acc) if acc.owner == self.program && !acc.executable && acc.lamports < chain_pre => {
                        acc.lamports = chain_pre;
                        s.set_account(*k, acc).unwrap();
                        self.credited.insert(*k);
                    }
                    Some(acc) if acc.owner == self.program || acc.executable => {}
                    Some(mut acc) => {
                        if acc.lamports != pre {
                            acc.lamports = pre;
                            s.set_account(*k, acc).unwrap();
                        }
                    }
                    None if pre > 0 => {
                        s.set_account(*k, Account { lamports: pre, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 }).unwrap();
                    }
                    None => {}
                }
            }
        }
        self.durable_nonce(rec, &keys);
        let (ixs, promoted) = self.instructions(rec, &keys, &is_signer, &is_writable);
        let mut kind = self.kind(rec, &keys);
        if promoted > 0 {
            // named after the promoted calls to the target
            let names: Vec<String> = ixs
                .iter()
                .filter(|ix| ix.program_id == self.program && ix.data.len() >= 8)
                .map(|ix| {
                    let d = u64::from_le_bytes(ix.data[..8].try_into().unwrap());
                    self.names.get(&d).cloned().unwrap_or_else(|| format!("unknown:{d:016x}"))
                })
                .collect();
            kind = format!("cpi:{}", names.join("+"));
        }
        let first_sig: [u8; 64] = bs58::decode(&rec.signature).into_vec().unwrap().try_into().unwrap();
        let budget = rec.transaction_config.map(v1::TransactionConfig::from);
        let build = |svm: &LiteSVM| {
            let msg = crate::variants::message(&ixs, &keys[0], svm, budget);
            let sigs = (0..msg.header().num_required_signatures as usize)
                .map(|j| {
                    let mut s = first_sig;
                    s[63] ^= j as u8;
                    Signature::from(s)
                })
                .collect();
            VersionedTransaction { signatures: sigs, message: msg }
        };
        let (ta, tb) = (build(&self.a), build(&self.b));
        let loader = Address::from_str("BPFLoaderUpgradeab1e11111111111111111111111").unwrap();
        let with_variants = self.variants > 0 && !programs.contains(&loader);
        let judge = Judge { skeleton: self.skeleton.as_ref(), errors: self.errors };
        let mut variants = vec![];
        if with_variants {
            let stubs = self.stubs.clone();
            let program = self.program;
            let skip = |k: &Address| *k == program || stubs.contains(k);
            for var in crate::variants::generate(&self.a, &ixs, keys[0], self.program, &self.registry, &rent, self.variants > 1) {
                variants.extend(crate::variants::run(&mut self.a, &mut self.b, &var, keys[0], first_sig, &skip, judge, budget));
            }
        }
        let before: Vec<(Address, Option<Account>, Option<Account>)> =
            keys.iter().map(|k| (*k, self.a.get_account(k), self.b.get_account(k))).collect();
        let (ra, la, ca, fee_a) = run(&mut self.a, ta);
        let (rb, lb, cb, _) = run(&mut self.b, tb);
        // When the target does not run in this transaction, a lamport change on one of its
        // accounts was made by another program: a credit (only the owner debits), which the stub
        // did not make. Apply the chain's delta on both sides.
        if ra == "ok" && rb == "ok" && ixs.iter().all(|ix| ix.program_id != self.program) {
            for (i, k) in keys.iter().enumerate() {
                let (Some(&pre), Some(&post)) = (rec.pre_balances.get(i), rec.post_balances.get(i)) else { continue };
                if post <= pre {
                    continue;
                }
                for s in [&mut self.a, &mut self.b] {
                    if let Some(mut acc) = s.get_account(k).filter(|a| a.owner == self.program) {
                        acc.lamports += post - pre;
                        s.set_account(*k, acc).unwrap();
                        self.credited.insert(*k);
                    }
                }
            }
        }
        self.registry.note(&self.a, &self.program, &keys);
        let mut lamport_misses = vec![];
        for (i, (k, a0, _)) in before.iter().enumerate() {
            let (Some(&pre), Some(&post)) = (rec.pre_balances.get(i), rec.post_balances.get(i)) else { continue };
            let lam = |x: &Option<Account>| x.as_ref().map(|a| a.lamports as i128).unwrap_or(0);
            let (mut chain, mut local) = (post as i128 - pre as i128, lam(&self.a.get_account(k)) - lam(a0));
            if i == 0 {
                chain += rec.fee as i128;
                local += fee_a as i128;
            }
            if chain != local {
                let len = a0.as_ref().map(|a| a.data.len()).unwrap_or(0);
                let rent_paying = pre > 0 && pre < rent.minimum_balance(len);
                let reason = if rent_paying && chain < 0 && local == 0 { "rent-collection" } else { "unexplained" };
                lamport_misses.push((k.to_string(), chain, local, reason.to_string()));
            }
        }
        let mut stub_accounts = BTreeSet::new();
        for ix in rec.instructions.iter().chain(rec.inner_instructions.iter().flatten().flat_map(|s| s.instructions.iter())) {
            if keys.get(ix.program_id_index).is_some_and(|p| self.stubs.contains(p)) {
                stub_accounts.extend(ix.accounts.iter().filter_map(|&j| keys.get(j)).map(|k| k.to_string()));
            }
        }
        for m in lamport_misses.iter_mut().filter(|m| stub_accounts.contains(&m.0)) {
            m.3 = "stub".into();
        }
        let stub_explained = lamport_misses.iter().all(|m| m.3 != "unexplained");
        let mut diffs = vec![];
        for (k, a0, b0) in &before {
            if *k == self.program || self.stubs.contains(k) {
                continue;
            }
            let (a1, b1) = (self.a.get_account(k), self.b.get_account(k));
            if a1.as_ref().map(|a| a.owner == self.program).unwrap_or(false) {
                self.owned.insert(*k);
            }
            if a0 != b0 {
                // Carried over from an earlier divergence: compare what this step changed.
                if a0 == &a1 && b0 == &b1 {
                    continue;
                }
                let lam = |x: &Option<Account>| x.as_ref().map(|a| a.lamports as i128).unwrap_or(0);
                let same_delta = lam(&a1) - lam(a0) == lam(&b1) - lam(b0)
                    && (a0.as_ref().map(|a| (&a.data, a.owner)) != b0.as_ref().map(|b| (&b.data, b.owner))
                        || a1.as_ref().map(|a| (&a.data, a.owner)) == b1.as_ref().map(|b| (&b.data, b.owner)));
                if same_delta {
                    continue;
                }
            }
            diff_account(k, a1, b1, &mut diffs);
        }
        let ev_a: Vec<&String> = la.iter().filter(|l| is_hard_log(l)).collect();
        let ev_b: Vec<&String> = lb.iter().filter(|l| is_hard_log(l)).collect();
        if ev_a != ev_b {
            diffs.push(AccountDiff { key: "<events>".into(), field: "Program data".into(), a: format!("{ev_a:?}"), b: format!("{ev_b:?}") });
        }
        diffs.extend(self.errors.diff(&ra, &rb, &la, &lb));
        let mut ab_match = ra == rb && diffs.is_empty();
        let mut skeleton_path = None;
        if let Some(sk) = &self.skeleton {
            if let Some(ok) = sk.verdict(&ra, &rb, &la, &lb) {
                // B passed validation: A must not have failed it; then B takes A's state.
                ab_match = ok;
                diffs.clear();
                skeleton_path = Some("handler".to_string());
                let keys: Vec<Address> = before.iter().map(|x| x.0).collect();
                sync_to_a(&self.a, &mut self.b, &keys, &self.program);
            } else {
                skeleton_path = Some("validation".to_string());
            }
        }
        let known_gap = if ab_match || !diffs.is_empty() { None } else { crate::variants::cu_gap(&ra, &rb, &la) };
        // after the comparison (and, for a skeleton, the sync): the same transaction again
        if with_variants && ra == "ok" && (rb == "ok" || self.skeleton.is_some()) {
            let stubs = self.stubs.clone();
            let program = self.program;
            let skip = |k: &Address| *k == program || stubs.contains(k);
            let var = crate::variants::Variant { label: "replay".into(), setup: vec![], ixs: ixs.clone(), payer: None };
            variants.extend(crate::variants::run(&mut self.a, &mut self.b, &var, keys[0], first_sig, &skip, judge, budget));
            if self.variants > 1 {
                // the program's instructions to itself through CPI (from the chain's inner instructions)
                let compiled: Vec<(usize, Vec<usize>, Vec<u8>)> = rec
                    .inner_instructions
                    .iter()
                    .flatten()
                    .flat_map(|s| s.instructions.iter())
                    .map(|ix| (ix.program_id_index, ix.accounts.clone(), bs58::decode(&ix.data).into_vec().unwrap_or_default()))
                    .collect();
                let inner = crate::variants::decompile(&keys, &is_signer, &is_writable, &compiled);
                for var in crate::variants::promoted(&self.a, &inner, keys[0], self.program, &self.registry) {
                    variants.extend(crate::variants::run(&mut self.a, &mut self.b, &var, keys[0], first_sig, &skip, judge, budget));
                }
            }
        }
        let chain_ok = rec.err.is_none();
        let fidelity_reason = (chain_ok != (ra == "ok")).then(|| {
            let stub_failed = rec.log_messages.iter().flatten().any(|l| {
                l.strip_prefix("Program ").and_then(|r| r.split_once(" failed")).is_some_and(|(p, _)| {
                    Address::from_str(p).is_ok_and(|p| self.stubs.contains(&p))
                })
            });
            if !chain_ok && ra == "ok" && stub_failed { "stub" } else { "unexplained" }.to_string()
        });
        // The chain reverted this transaction (a stubbed program failed there): so does the replay,
        // on both sides, or its effects would make later transactions diverge from the chain.
        if fidelity_reason.as_deref() == Some("stub") {
            for (k, a0, b0) in &before {
                if a0.as_ref().is_some_and(|x| x.executable) {
                    continue;
                }
                for (svm, acc) in [(&mut self.a, a0), (&mut self.b, b0)] {
                    if svm.get_account(k) != *acc {
                        let acc = acc.clone().unwrap_or(Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 });
                        svm.set_account(*k, acc).unwrap();
                    }
                }
            }
        }
        let token_misses = self.token_check(rec, &keys, &stub_accounts, chain_ok == (ra == "ok") || fidelity_reason.as_deref() == Some("stub"));
        TxReport {
            signature: rec.signature.clone(),
            slot: rec.slot,
            kind,
            chain_ok,
            fidelity: chain_ok == (ra == "ok"),
            fidelity_reason,
            a: ra,
            b: rb,
            cu_a: ca,
            cu_b: cb,
            ab_match,
            account_diffs: diffs,
            lamport_misses,
            stub_explained,
            token_misses,
            variants,
            skeleton_path,
            known_gap,
            logs_a: la.iter().rev().take(8).rev().cloned().collect(),
            logs_b: lb.iter().rev().take(8).rev().cloned().collect(),
        }
    }

    /// Rule 24, at the start: the target's ProgramData header as on chain today. LiteSVM's `add_program` writes no
    /// upgrade authority and the slot it loads at; a program may read both (`Account<ProgramData>`,
    /// an upgrade-authority check in `initialize`). The chain's deployment slot is kept only when
    /// it is not after the replay's first slot (LiteSVM loaded the code then).
    pub fn set_program_data(&mut self, slot: u64, authority: Option<Address>) {
        let loader = Address::from_str("BPFLoaderUpgradeab1e11111111111111111111111").unwrap();
        let (pd, _) = Address::find_program_address(&[self.program.as_ref()], &loader);
        for svm in [&mut self.a, &mut self.b] {
            let mut acc = svm.get_account(&pd).expect("the program's ProgramData");
            if slot <= svm.get_sysvar::<solana_clock::Clock>().slot {
                acc.data[4..12].copy_from_slice(&slot.to_le_bytes());
            }
            acc.data[12] = authority.is_some() as u8;
            acc.data[13..45].copy_from_slice(authority.as_ref().map(|a| a.as_ref()).unwrap_or(&[0u8; 32][..]));
            svm.set_account(pd, acc).unwrap();
        }
    }

    /// Rule 26, durable nonces: a transaction whose first instruction is the System program's
    /// `AdvanceNonceAccount` needs its nonce account to hold an initialized nonce with that
    /// authority, or the System program refuses it (`InvalidAccountData`) before the target runs.
    /// The account was created (or re-authorized) outside the history: when the replay does not
    /// hold it so, it becomes, on both sides, `Versions::Current(State::Initialized { authority,
    /// durable_nonce, fee_calculator })` with the instruction's authority and the transaction's
    /// `recentBlockhash`, which a durable-nonce transaction carries as the stored nonce. Lamports
    /// stay those of rule 4. Signatures and blockhashes are not checked (rule 2), so the advance
    /// itself is all that runs.
    fn durable_nonce(&mut self, rec: &TxRec, keys: &[Address]) {
        let Some(ix) = rec.instructions.first() else { return };
        if keys.get(ix.program_id_index) != Some(&Address::default()) {
            return;
        }
        let data = bs58::decode(&ix.data).into_vec().unwrap_or_default();
        if data.get(..4) != Some(&[4u8, 0, 0, 0][..]) {
            return;
        }
        let acc = |i: usize| ix.accounts.get(i).and_then(|&j| keys.get(j)).copied();
        let (Some(nonce), Some(authority)) = (acc(0), acc(2)) else { return };
        let stored: [u8; 32] = rec
            .recent_blockhash
            .as_deref()
            .and_then(|h| bs58::decode(h).into_vec().ok())
            .and_then(|v| v.try_into().ok())
            .unwrap_or([0; 32]);
        let mut state = Vec::with_capacity(80);
        state.extend_from_slice(&1u32.to_le_bytes()); // Versions::Current
        state.extend_from_slice(&1u32.to_le_bytes()); // State::Initialized
        state.extend_from_slice(authority.as_ref());
        state.extend_from_slice(&stored);
        state.extend_from_slice(&5000u64.to_le_bytes()); // fee_calculator.lamports_per_signature
        let mut made = false;
        for s in [&mut self.a, &mut self.b] {
            let cur = s.get_account(&nonce).unwrap_or_default();
            if cur.owner == Address::default() && cur.data.len() == 80 && cur.data[..40] == state[..40] {
                continue;
            }
            s.set_account(nonce, Account { lamports: cur.lamports, data: state.clone(), owner: Address::default(), executable: false, rent_epoch: 0 }).unwrap();
            made = true;
        }
        if made {
            self.nonces_synthesized += 1;
        }
    }

    /// Accounts of the upgradeable loader that the program's history never shows (the target is an
    /// upgrade authority of other programs): when this transaction calls the loader (top level or
    /// through CPI) on accounts that do not exist, create them as `UpgradeableLoaderState` with the
    /// authority the instruction names and the stub as ELF, identically on both sides.
    fn synthesize_loader_accounts(&mut self, rec: &TxRec, keys: &[Address]) {
        let loader = Address::from_str("BPFLoaderUpgradeab1e11111111111111111111111").unwrap();
        let mut calls: Vec<&CompiledIx> = rec.instructions.iter().collect();
        for set in rec.inner_instructions.iter().flatten() {
            calls.extend(set.instructions.iter());
        }
        let elf = self.stub.clone();
        // A programdata account is exactly rent-exempt for its size (the loader keeps it so), and
        // today's loader re-funds it to that minimum on Upgrade, spilling the excess: size it from
        // the lamports the chain shows, or the spill account would receive the difference.
        let rent = self.a.get_sysvar::<solana_rent::Rent>();
        let per_byte = rent.minimum_balance(1) - rent.minimum_balance(0);
        let chain_len = |k: &Address| {
            let i = keys.iter().position(|x| x == k)?;
            let l = *rec.pre_balances.get(i)?;
            (l % per_byte == 0 && l / per_byte >= 128).then(|| (l / per_byte - 128) as usize)
        };
        let state = |tag: u8, authority: &Address, with_slot: bool, len: Option<usize>| {
            let mut d = vec![tag, 0, 0, 0];
            if with_slot {
                d.extend_from_slice(&0u64.to_le_bytes());
            }
            d.push(1);
            d.extend_from_slice(authority.as_ref());
            d.extend_from_slice(&elf);
            let min = d.len() + 1024;
            d.resize(len.filter(|&l| l >= min).unwrap_or(min), 0);
            d
        };
        for ix in calls {
            if keys.get(ix.program_id_index) != Some(&loader) {
                continue;
            }
            let data = bs58::decode(&ix.data).into_vec().unwrap_or_default();
            if data.len() < 4 {
                continue;
            }
            let tag = u32::from_le_bytes(data[..4].try_into().unwrap());
            let acc = |i: usize| ix.accounts.get(i).and_then(|&j| keys.get(j)).copied();
            let mut wanted: Vec<(Address, Vec<u8>, bool)> = vec![];
            let mut refused_buffer = None;
            match tag {
                3 => {
                    // Upgrade: [programdata, program, buffer, spill, rent, clock, authority]
                    if let (Some(pd), Some(prog), Some(buf), Some(auth)) = (acc(0), acc(1), acc(2), acc(6)) {
                        let mut p = vec![2, 0, 0, 0];
                        p.extend_from_slice(pd.as_ref());
                        // The buffer's authority is set outside the history. When the chain's
                        // loader refused it, the synthesized buffer gets another authority (the
                        // upgrade fails as on chain) and stays replaceable: a later Upgrade, once
                        // the authority was fixed on chain, synthesizes it again.
                        let refused = rec.log_messages.iter().flatten().any(|l| l == "Buffer and upgrade authority don't match");
                        let buf_auth = if refused { Address::default() } else { auth };
                        // programdata before the program: LiteSVM loads a program's code from
                        // its programdata when the program account is inserted.
                        wanted.push((pd, state(3, &auth, true, chain_len(&pd)), false));
                        wanted.push((buf, state(1, &buf_auth, false, None), false));
                        wanted.push((prog, p, true));
                        refused_buffer = refused.then_some(buf);
                    }
                }
                4 | 7 => {
                    // SetAuthority(Checked): [account, current authority, (new authority)]
                    if let (Some(a0), Some(cur)) = (acc(0), acc(1)) {
                        wanted.push((a0, state(3, &cur, true, chain_len(&a0)), false));
                    }
                }
                5 => {
                    // Close: [account, recipient, authority, (program)]; with three accounts, a
                    // buffer (created outside the history, its authority handed to the program)
                    if let (Some(a0), Some(auth), None) = (acc(0), acc(2), acc(3)) {
                        wanted.push((a0, state(1, &auth, false, chain_len(&a0)), false));
                    }
                }
                _ => {}
            }
            for (k, data, executable) in wanted {
                if self.a.get_account(&k).is_some() && !self.replaceable.remove(&k) {
                    continue;
                }
                let lamports = self.a.minimum_balance_for_rent_exemption(data.len()) + 1;
                let acc = Account { lamports, data, owner: loader, executable, rent_epoch: 0 };
                self.a.set_account(k, acc.clone()).unwrap();
                self.b.set_account(k, acc).unwrap();
                self.synthesized += 1;
            }
            if let Some(buf) = refused_buffer {
                self.replaceable.insert(buf);
            }
        }
    }

    pub fn stubs(&self) -> Vec<String> {
        self.stubs.iter().map(|s| s.to_string()).collect()
    }
}

/// Skeleton differential: B runs the generated validation, then fails with `sentinel` where the
/// handler would start. When B reaches its sentinel at instruction `i`, A must not have failed
/// with a validation error at instruction `i` (codes in `validation`); anything else A did there
/// (success, a handler error, a later instruction) is the handler's business.
pub struct Skeleton {
    pub sentinel: u32,
    pub validation: Vec<(u32, u32)>,
}

impl Skeleton {
    /// Anchor framework errors raised before the handler, by profile (exit and `require!` excluded):
    /// 0.14's numbering, or the one every later profile shares (0.20 onwards, codes only added).
    pub fn for_profile(profile: &str, sentinel: u32, extra: &[(u32, u32)]) -> Self {
        let mut v = if profile == "0.14" {
            vec![(100, 163), (165, 299)]
        } else {
            vec![(100, 2499), (2507, 3003), (3005, 4999)]
        };
        v.extend_from_slice(extra);
        Skeleton { sentinel, validation: v }
    }

    /// B's validation accepted the call.
    pub fn reached(&self, rb: &str) -> bool {
        Self::custom_at(rb).is_some_and(|(_, c)| c == self.sentinel)
    }

    fn custom_at(r: &str) -> Option<(u32, u32)> {
        let rest = r.strip_prefix("InstructionError(")?;
        let (i, e) = rest.split_once(", ")?;
        let code = e.strip_prefix("Custom(")?.split(')').next()?;
        Some((i.parse().ok()?, code.parse().ok()?))
    }

    /// `Some(ok)` when B reached its sentinel; `None` when B must be compared in full.
    /// Of the runtime (non-`Custom`) errors, only `InvalidArgument` (a `Sysvar<T>` that does not
    /// deserialize) counts as a validation error, and only when A made no more CPIs than B. Other
    /// runtime errors are also what a handler's CPI raises before the callee logs anything
    /// (`MissingAccount`, `PrivilegeEscalation`, …), and a panic can be a handler's: not counted.
    pub fn verdict(&self, ra: &str, rb: &str, la: &[String], lb: &[String]) -> Option<bool> {
        let (ib, cb) = Self::custom_at(rb)?;
        if cb != self.sentinel {
            return None;
        }
        let cpis = |l: &[String]| l.iter().filter(|x| x.contains(" invoke [") && !x.contains(" invoke [1]")).count();
        Some(match Self::custom_at(ra) {
            Some((ia, ca)) if ia == ib => {
                !self.validation.iter().any(|&(lo, hi)| (lo..=hi).contains(&ca)) || Self::raised_by_handler(ca, la)
            }
            Some(_) => true,
            None => {
                let at_ib = ra.strip_prefix("InstructionError(").and_then(|r| r.split_once(", ")).and_then(|(i, _)| i.parse::<u32>().ok()) == Some(ib);
                !(at_ib && ra.ends_with(", InvalidArgument)") && cpis(la) <= cpis(lb))
            }
        })
    }
}

impl Skeleton {
    /// The errors Anchor's generated code raises without naming an account (0.27 to 1.2.2): the entry
    /// and the dispatch, the arguments, the IDL and event stubs; the `token::` (named in 1.2.2) and
    /// `mint::` constraints and the token program's; `init` of the payer.
    const UNNAMED: [(u32, u32); 7] = [(100, 102), (1000, 1002), (1500, 1500), (2014, 2018), (2021, 2039), (2043, 2044), (4100, 4101)];

    /// An account error the handler itself raised (e.g. `T::try_deserialize` on a remaining
    /// account), not the generated validation. Anchor's account validation names the *field* of
    /// every error (`AnchorError caused by account: lending_user_account`), `AccountNotEnoughKeys`
    /// and `UNNAMED` excepted. An error from the handler names no account (`AnchorError occurred`,
    /// `thrown in <file>`), or the account *type* (`#[account]`'s `try_deserialize`: `… account:
    /// TokenReserve`). Without such a log line (Anchor 0.14), the error counts as validation.
    fn raised_by_handler(code: u32, la: &[String]) -> bool {
        if code == 3005 {
            return false;
        }
        la.iter().rev().find(|l| l.contains("AnchorError ")).is_some_and(|l| match l.split_once("caused by account: ") {
            Some((_, rest)) => rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()),
            None if Self::UNNAMED.iter().any(|&(lo, hi)| (lo..=hi).contains(&code)) => l.contains("AnchorError thrown in "),
            None => l.contains("AnchorError occurred.") || l.contains("AnchorError thrown in "),
        })
    }
}

/// Give B the state A has for these accounts: data accounts first, then programs (LiteSVM loads
/// a program's code from its programdata when the program account is set). The program under
/// test itself is never touched.
pub fn sync_to_a(a: &LiteSVM, b: &mut LiteSVM, keys: &[Address], program: &Address) {
    for pass in [false, true] {
        for k in keys.iter().filter(|k| *k != program) {
            let (x, y) = (a.get_account(k), b.get_account(k));
            if x.as_ref().is_some_and(|x| x.executable) != pass || x == y {
                continue;
            }
            let acc = x.unwrap_or(Account { lamports: 0, data: vec![], owner: Address::default(), executable: false, rent_epoch: 0 });
            b.set_account(*k, acc).unwrap();
        }
    }
}

fn run(svm: &mut LiteSVM, tx: VersionedTransaction) -> (String, Vec<String>, u64, u64) {
    let r = match svm.send_transaction(tx) {
        Ok(m) => ("ok".to_string(), m.logs.iter().map(|l| norm_log(l)).collect(), m.compute_units_consumed, m.fee),
        Err(f) => (format!("{:?}", f.err), f.meta.logs.iter().map(|l| norm_log(l)).collect(), f.meta.compute_units_consumed, f.meta.fee),
    };
    svm.expire_blockhash();
    r
}

/// Load a capture (JSONL, any order) and sort it into chain order using the signature list
/// (`getSignaturesForAddress`, newest first).
pub fn load_corpus(jsonl: &str, signatures: &str) -> Vec<TxRec> {
    let order: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(&std::fs::read_to_string(signatures).unwrap())
        .unwrap()
        .iter()
        .map(|v| v["signature"].as_str().unwrap().to_string())
        .collect();
    let pos: BTreeMap<&str, usize> = order.iter().enumerate().map(|(i, s)| (s.as_str(), order.len() - i)).collect();
    let mut recs: Vec<TxRec> = std::fs::read_to_string(jsonl)
        .unwrap()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok()) // a line still being written is skipped
        .collect();
    // A transaction fetched again appears twice: keep the real record over a transient "missing"
    // answer, then the one with token balances over one captured before they were stored, then
    // the first (as `capture.py records`).
    let rank = |r: &TxRec| (!r.missing, r.pre_token_balances.is_some());
    let mut best: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    for r in &recs {
        let e = best.entry(r.signature.clone()).or_insert(rank(r));
        *e = (*e).max(rank(r));
    }
    recs.retain(|r| best[&r.signature] == rank(r));
    let mut seen = BTreeSet::new();
    recs.retain(|r| seen.insert(r.signature.clone()));
    recs.sort_by_key(|r| (r.slot, pos.get(r.signature.as_str()).copied().unwrap_or(0)));
    recs
}

pub fn hexdump(b: &[u8]) -> String {
    hex(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The skeleton reached its handler: is the original's error one its validation should have raised?
    #[test]
    fn skeleton_verdict() {
        let agrees = |code: u32, log: &str| {
            let (a, b) = (format!("InstructionError(0, Custom({code}))"), "InstructionError(0, Custom(999999))");
            Skeleton::for_profile("0.32", 999999, &[]).verdict(&a, b, &[format!("Program log: AnchorError {log}")], &[]).unwrap()
        };
        assert!(!agrees(2006, "caused by account: vault. Error Code: ConstraintSeeds."));
        // the generated code names no account in these
        for code in [101, 102, 1500, 2014, 2015, 2018, 2021, 2023, 4100, 4101] {
            assert!(!agrees(code, "occurred. Error Code: X."), "{code}");
        }
        // the handler's: `err!`, `T::try_deserialize`, `Err(ErrorCode::X.into())`
        assert!(agrees(2015, "thrown in programs/p/src/lib.rs:12. Error Code: ConstraintTokenOwner."));
        assert!(agrees(3002, "caused by account: TokenReserve. Error Code: AccountDiscriminatorMismatch."));
        assert!(agrees(3003, "occurred. Error Code: AccountDidNotDeserialize."));
    }

    /// A version 1 transaction runs with the budget its message carries, and pays its priority fee.
    #[test]
    fn version_1_budget() {
        let transfer = |limit: u32| {
            let config: TxConfig = serde_json::from_str(&format!(
                r#"{{"computeUnitLimit": {limit}, "heapSize": null, "loadedAccountsDataSizeLimit": 67108864, "priorityFee": 4000}}"#
            )).unwrap();
            let (from, to) = (Address::from([1; 32]), Address::from([2; 32]));
            let mut svm = LiteSVM::new().with_sigverify(false);
            svm.airdrop(&from, 1_000_000_000).unwrap();
            let metas = vec![AccountMeta::new(from, true), AccountMeta::new(to, false)];
            let ix = Instruction { program_id: Address::default(), accounts: metas, data: [&[2, 0, 0, 0][..], &10_000_000u64.to_le_bytes()].concat() };
            let message = crate::variants::message(&[ix], &from, &svm, Some(config.into()));
            let (result, _, cu, fee) = run(&mut svm, VersionedTransaction { signatures: vec![Signature::default()], message });
            (result, cu, fee)
        };
        assert_eq!(transfer(150), ("ok".to_string(), 150, 9000));
        assert_eq!(transfer(149).0, "InstructionError(0, ComputationalBudgetExceeded)");
    }
}

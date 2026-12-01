//! SPL Token state, program ids and associated token addresses, written by hand so the harness
//! does not depend on any particular spl-token crate version.

use {
    litesvm::LiteSVM,
    solana_account::Account,
    solana_address::{address, Address},
};

pub const SYSTEM_ID: Address = address!("11111111111111111111111111111111");
pub const TOKEN_ID: Address = address!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
pub const TOKEN_2022_ID: Address = address!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
pub const ATA_ID: Address = address!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

/// Packed `spl_token::state::Mint` (82 bytes).
pub fn mint_data(authority: &Address, supply: u64, decimals: u8) -> Vec<u8> {
    let mut d = vec![0u8; 82];
    d[0..4].copy_from_slice(&1u32.to_le_bytes());
    d[4..36].copy_from_slice(authority.as_ref());
    d[36..44].copy_from_slice(&supply.to_le_bytes());
    d[44] = decimals;
    d[45] = 1;
    d
}

/// Packed `spl_token::state::Account` (165 bytes), initialized, no delegate / close authority.
pub fn token_account_data(mint: &Address, owner: &Address, amount: u64) -> Vec<u8> {
    let mut d = vec![0u8; 165];
    d[0..32].copy_from_slice(mint.as_ref());
    d[32..64].copy_from_slice(owner.as_ref());
    d[64..72].copy_from_slice(&amount.to_le_bytes());
    d[108] = 1;
    d
}

pub fn rent_exempt(svm: &LiteSVM, len: usize) -> u64 {
    svm.minimum_balance_for_rent_exemption(len)
}

pub fn account(svm: &LiteSVM, owner: Address, data: Vec<u8>) -> Account {
    Account { lamports: rent_exempt(svm, data.len()), data, owner, executable: false, rent_epoch: 0 }
}

pub fn ata(wallet: &Address, mint: &Address, token_program: &Address) -> Address {
    Address::find_program_address(&[wallet.as_ref(), token_program.as_ref(), mint.as_ref()], &ATA_ID).0
}

pub fn token_amount(acc: &Account) -> u64 {
    u64::from_le_bytes(acc.data[64..72].try_into().unwrap())
}

pub const NATIVE_MINT: Address = address!("So11111111111111111111111111111111111111112");
pub const NATIVE_MINT_2022: Address = address!("9pan9bMn5HatX4EJdBwg9VgCa7Uz5HL8N1m5D3NdXejP");

/// `COption<T>` as `Pack` writes it: a `u32` tag (0 none, 1 some), then the value or zeros.
fn put_coption(d: &mut [u8], at: usize, value: Option<&[u8]>) {
    d[at..at + 4].copy_from_slice(&(value.is_some() as u32).to_le_bytes());
    if let Some(v) = value {
        d[at + 4..at + 4 + v.len()].copy_from_slice(v);
    }
}

/// A token account's state, as `spl_token::state::Account` packs it (the 165-byte base, shared by
/// Token-2022).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenAccountState {
    pub mint: Address,
    pub owner: Address,
    pub amount: u64,
    pub delegate: Option<Address>,
    /// 1 initialized, 2 frozen
    pub state: u8,
    /// wrapped SOL: the rent-exempt reserve the account keeps outside its amount
    pub is_native: Option<u64>,
    pub delegated_amount: u64,
    pub close_authority: Option<Address>,
}

impl TokenAccountState {
    pub fn new(mint: Address, owner: Address, amount: u64) -> Self {
        TokenAccountState { mint, owner, amount, delegate: None, state: 1, is_native: None, delegated_amount: 0, close_authority: None }
    }

    /// The base state of an initialized token account owned by Token or Token-2022 (Token-2022:
    /// 165 bytes, or more with the account type `2` at byte 165).
    pub fn unpack(acc: &Account) -> Option<Self> {
        let d = &acc.data;
        if !(acc.owner == TOKEN_ID || acc.owner == TOKEN_2022_ID) || d.len() < 165 || (d.len() > 165 && d.get(165) != Some(&2)) || d[108] == 0 {
            return None;
        }
        let key = |at: usize| Address::try_from(&d[at..at + 32]).unwrap();
        let tag = |at: usize| u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) == 1;
        let u64_at = |at: usize| u64::from_le_bytes(d[at..at + 8].try_into().unwrap());
        Some(TokenAccountState {
            mint: key(0),
            owner: key(32),
            amount: u64_at(64),
            delegate: tag(72).then(|| key(76)),
            state: d[108],
            is_native: tag(109).then(|| u64_at(113)),
            delegated_amount: u64_at(121),
            close_authority: tag(129).then(|| key(133)),
        })
    }

    /// Written over the first 165 bytes of `d` (extensions, if any, are kept).
    pub fn pack_into(&self, d: &mut [u8]) {
        d[0..32].copy_from_slice(self.mint.as_ref());
        d[32..64].copy_from_slice(self.owner.as_ref());
        d[64..72].copy_from_slice(&self.amount.to_le_bytes());
        put_coption(d, 72, self.delegate.as_ref().map(|k| k.as_ref()));
        d[108] = self.state;
        put_coption(d, 109, self.is_native.map(|v| v.to_le_bytes()).as_ref().map(|v| &v[..]));
        d[121..129].copy_from_slice(&self.delegated_amount.to_le_bytes());
        put_coption(d, 129, self.close_authority.as_ref().map(|k| k.as_ref()));
    }

    /// A new account's data: 165 bytes, or, for Token-2022 with `immutable_owner`, the base, the
    /// account type and an empty `ImmutableOwner` extension (170 bytes: what the associated-token
    /// program creates for a Token-2022 mint without extensions that accounts must carry).
    pub fn pack(&self, immutable_owner: bool) -> Vec<u8> {
        let mut d = vec![0u8; 165];
        self.pack_into(&mut d);
        if immutable_owner {
            d.push(2); // AccountType::Account
            d.extend_from_slice(&7u16.to_le_bytes()); // ExtensionType::ImmutableOwner
            d.extend_from_slice(&0u16.to_le_bytes()); // no value
        }
        d
    }
}

/// A mint's base state, as `spl_token::state::Mint` packs it (82 bytes, shared by Token-2022).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MintState {
    pub mint_authority: Option<Address>,
    pub supply: u64,
    pub decimals: u8,
    pub freeze_authority: Option<Address>,
}

impl MintState {
    /// The base state of an initialized mint owned by Token or Token-2022 (Token-2022: 82 bytes,
    /// or more with the account type `1` at byte 165).
    pub fn unpack(acc: &Account) -> Option<Self> {
        let d = &acc.data;
        if !(acc.owner == TOKEN_ID || acc.owner == TOKEN_2022_ID) || d.len() < 82 || (d.len() > 82 && d.get(165) != Some(&1)) || d[45] == 0 {
            return None;
        }
        let tag = |at: usize| u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) == 1;
        let key = |at: usize| Address::try_from(&d[at..at + 32]).unwrap();
        Some(MintState {
            mint_authority: tag(0).then(|| key(4)),
            supply: u64::from_le_bytes(d[36..44].try_into().unwrap()),
            decimals: d[44],
            freeze_authority: tag(46).then(|| key(50)),
        })
    }

    pub fn pack_into(&self, d: &mut [u8]) {
        put_coption(d, 0, self.mint_authority.as_ref().map(|k| k.as_ref()));
        d[36..44].copy_from_slice(&self.supply.to_le_bytes());
        d[44] = self.decimals;
        d[45] = 1;
        put_coption(d, 46, self.freeze_authority.as_ref().map(|k| k.as_ref()));
    }

    pub fn pack(&self) -> Vec<u8> {
        let mut d = vec![0u8; 82];
        self.pack_into(&mut d);
        d
    }
}

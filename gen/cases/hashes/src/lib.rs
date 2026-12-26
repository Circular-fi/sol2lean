//! SHA-256 and Keccak-256 of Solana's crates in constraints and seeds, by whatever name they have here.
use anchor_lang::prelude::*;
use solana_keccak_hasher::{self as keccak, hashv as keccak_all};
use solana_sha256_hasher::{hash, hashv};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod hashes {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _data: Vec<u8>, _said: [u8; 32]) -> Result<()> { Ok(()) }
    pub fn at(_ctx: Context<At>, _name: String) -> Result<()> { Ok(()) }
}
/// Not Solana's.
pub mod mine {
    pub fn hash(x: &[u8]) -> usize { x.len() }
}
pub const TAG: &[u8] = b"a tag";
pub fn leaf(tag: &[u8], who: &Pubkey, n: u64) -> [u8; 32] {
    keccak::hash(keccak::hashv(&[tag, who.as_ref(), &n.to_be_bytes()]).as_ref()).to_bytes()
}
pub fn digest(a: &[u8; 32], b: &[u8]) -> [u8; 32] {
    let first = hash(b);
    hashv(&[&a[..], first.as_ref()]).to_bytes()
}
#[derive(Accounts)]
#[instruction(what: u8, data: Vec<u8>, said: [u8; 32])]
pub struct Go<'info> {
    #[account(constraint = match what {
        0 => hash(&data).to_bytes() == said,
        1 => hashv(&[&data, s.key.as_ref()]).to_bytes() == said,
        2 => keccak::hash(data.as_slice()).to_bytes() == said,
        3 => keccak_all(&[b"tag", &s.n.to_le_bytes(), &data[..], &[what], other.key().as_ref()]).to_bytes() == said,
        4 => leaf(TAG, &s.key, s.n) == said,
        5 => digest(&s.root, &data) == said,
        6 => hash(&data).as_ref() == &said[..],
        7 => keccak::hash(&[]).to_bytes() == said,
        8 => s.leaves.iter().any(|x| hashv(&[x.as_ref(), &data]).to_bytes() == said),
        9 => Pubkey::new_from_array(hash(&data).to_bytes()) == other.key(),
        10 => hash(&data) == hash(&said),
        11 => mine::hash(&data) == 3 && hash(s.name.as_bytes()).to_bytes() == s.root,
        _ => false,
    })]
    pub s: Account<'info, S>,
    /// CHECK: a key
    pub other: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(name: String)]
pub struct At<'info> {
    #[account(seeds = [b"at", &hash(name.as_bytes()).to_bytes()], bump)]
    /// CHECK: an address
    pub a: UncheckedAccount<'info>,
    #[account(seeds = [&keccak::hash(name.as_bytes()).to_bytes(), a.key().as_ref()], bump)]
    /// CHECK: an address
    pub b: UncheckedAccount<'info>,
}
#[account]
pub struct S { pub n: u64, pub key: Pubkey, pub root: [u8; 32], pub leaves: Vec<[u8; 32]>, pub name: String }

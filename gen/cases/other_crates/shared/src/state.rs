use crate::seeds::LANES;
use anchor_lang::prelude::*;
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum Kind { Off, On }
#[account]
pub struct Pool { pub owner: Pubkey, pub kind: Kind, pub lanes: [u16; LANES], pub amount: u64 }
impl Pool { pub const LEAST: u64 = super::Limits::TOP / 100; }
#[account(zero_copy)]
pub struct Board { pub n: u64, pub owner: Pubkey }
/// The program has a `Config` too.
#[account]
pub struct Config { pub n: u64 }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Params { pub kind: Kind, pub hash: super::Hash, pub least: u64 }

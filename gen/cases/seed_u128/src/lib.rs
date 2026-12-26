//! `u128::to_le_bytes` in a seed: 16 bytes, both words.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod seed_u128 {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(seeds = [&s.big.to_le_bytes()], bump)] pub s: Account<'info, S> }
#[account]
pub struct S { pub big: u128 }

//! `\0` is one byte in a byte string, whatever digits follow.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod byte_escapes {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(seeds = [b"\012\x01a"], bump)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

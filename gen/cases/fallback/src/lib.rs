//! `fn fallback` receives every unknown instruction.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod fallback {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    pub fn fallback<'info>(_p: &Pubkey, _a: &'info [AccountInfo<'info>], _d: &[u8]) -> Result<()> { err!(E::Fell) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }
#[error_code]
pub enum E { Fell }

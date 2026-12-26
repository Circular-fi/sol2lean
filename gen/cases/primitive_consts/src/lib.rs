//! `u64::MAX` is not the crate's own `MAX`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const MAX: u64 = 5;
#[program]
pub mod primitive_consts {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n < u64::MAX)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

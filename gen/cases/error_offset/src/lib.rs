//! `#[error_code(offset = N)]`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod error_offset {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n > 1 @ E::Small)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }
#[error_code(offset = 500)]
pub enum E { Other, Small }

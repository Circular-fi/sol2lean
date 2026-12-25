//! Signed operands compare as signed.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod signed_ints {
    use super::*;
    pub fn positive(_ctx: Context<Positive>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Positive<'info> { #[account(constraint = s.delta > 0)] pub s: Account<'info, S> }
#[account]
pub struct S { pub delta: i64 }

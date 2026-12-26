//! An error whose number is 0: `Custom(0)`, never the 0 of a success.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod error_zero {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n > 1 @ E::Zero, constraint = s.n > 5 @ E::One)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }
#[error_code(offset = 0)]
pub enum E { #[msg("zero")] Zero, #[msg("one")] One }

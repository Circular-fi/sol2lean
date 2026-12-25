//! Two `#[error_code]` enums with a variant of the same name.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod error_enums {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n > 1 @ ErrA::Small)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }
#[error_code]
pub enum ErrA { Small }
#[error_code]
pub enum ErrB { Other, Small }

//! A constant declared per feature: the build's one counts (`devnet` is off).
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[cfg(not(feature = "devnet"))]
pub const FEE: u64 = 100;
#[cfg(feature = "devnet")]
pub const FEE: u64 = 1;
#[program]
pub mod cfg_const {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n > FEE)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

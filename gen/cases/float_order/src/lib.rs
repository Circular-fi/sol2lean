//! Floating-point operands: negative values have the larger bits.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod float_order {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.a > s.b)] pub s: Account<'info, S> }
#[account]
pub struct S { pub a: f64, pub b: f64 }

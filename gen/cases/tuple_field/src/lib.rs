//! A tuple in a record: every element is decoded.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod tuple_field {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n == 3)] pub s: Account<'info, S> }
#[account]
pub struct S { pub pair: (u64, u64), pub n: u64 }

//! `u128` operands: both words count.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod wide_ints {
    use super::*;
    pub fn field(_ctx: Context<Field>) -> Result<()> { Ok(()) }
    pub fn arg(_ctx: Context<Arg>, _x: u128) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Field<'info> { #[account(constraint = s.big > 5)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: u128)]
pub struct Arg<'info> { #[account(constraint = x == 0)] pub s: Account<'info, S> }
#[account]
pub struct S { pub big: u128 }

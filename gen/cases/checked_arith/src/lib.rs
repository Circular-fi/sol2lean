//! Arithmetic in a constraint panics on overflow (`overflow-checks = true`) and on a zero divisor.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod checked_arith {
    use super::*;
    pub fn sub(_ctx: Context<Sub>, _amt: u64) -> Result<()> { Ok(()) }
    pub fn add(_ctx: Context<Add>, _amt: u64) -> Result<()> { Ok(()) }
    pub fn div(_ctx: Context<Div>) -> Result<()> { Ok(()) }
    pub fn small(_ctx: Context<Small>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(amt: u64)]
pub struct Sub<'info> { #[account(constraint = s.balance - amt >= 100)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(amt: u64)]
pub struct Add<'info> { #[account(constraint = s.balance + amt <= 1000)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Div<'info> { #[account(constraint = s.balance / s.div == 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Small<'info> { #[account(constraint = s.small + 1 > 0)] pub s: Account<'info, S> }
#[account]
pub struct S { pub balance: u64, pub div: u64, pub small: u8 }

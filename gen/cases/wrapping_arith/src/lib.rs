//! Without overflow checks, `+ - *` wrap at the width of their type; a zero divisor still panics.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod wrapping_arith {
    use super::*;
    pub fn sub(_ctx: Context<Sub>, _amt: u64) -> Result<()> { Ok(()) }
    pub fn add(_ctx: Context<Add>, _amt: u64) -> Result<()> { Ok(()) }
    pub fn mul(_ctx: Context<Mul>) -> Result<()> { Ok(()) }
    pub fn div(_ctx: Context<Div>) -> Result<()> { Ok(()) }
    pub fn small_add(_ctx: Context<SmallAdd>) -> Result<()> { Ok(()) }
    pub fn small_sub(_ctx: Context<SmallSub>) -> Result<()> { Ok(()) }
    pub fn small_mul(_ctx: Context<SmallMul>) -> Result<()> { Ok(()) }
    pub fn signed(_ctx: Context<Signed>) -> Result<()> { Ok(()) }
    pub fn signed_small(_ctx: Context<SignedSmall>) -> Result<()> { Ok(()) }
    pub fn signed_div(_ctx: Context<SignedDiv>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(amt: u64)]
pub struct Sub<'info> { #[account(constraint = s.balance - amt >= 100)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(amt: u64)]
pub struct Add<'info> { #[account(constraint = s.balance + amt <= 1000)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Mul<'info> { #[account(constraint = s.balance * s.div < 1000)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Div<'info> { #[account(constraint = s.balance / s.div == 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallAdd<'info> { #[account(constraint = s.small + 1 > 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallSub<'info> { #[account(constraint = s.small - 1 < 10)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallMul<'info> { #[account(constraint = s.small * s.small < 200)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Signed<'info> { #[account(constraint = s.delta - 1 < 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SignedSmall<'info> { #[account(constraint = s.tick * 2 < 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SignedDiv<'info> { #[account(constraint = s.tick / s.unit < 0)] pub s: Account<'info, S> }
#[account]
pub struct S { pub balance: u64, pub div: u64, pub small: u8, pub delta: i64, pub tick: i16, pub unit: i16 }

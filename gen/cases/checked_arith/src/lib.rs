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
    pub fn rem(_ctx: Context<Rem>) -> Result<()> { Ok(()) }
    pub fn mul(_ctx: Context<Mul>) -> Result<()> { Ok(()) }
    pub fn small_sub(_ctx: Context<SmallSub>) -> Result<()> { Ok(()) }
    pub fn small_mul(_ctx: Context<SmallMul>) -> Result<()> { Ok(()) }
    pub fn guarded(_ctx: Context<Guarded>) -> Result<()> { Ok(()) }
    pub fn either(_ctx: Context<Either>) -> Result<()> { Ok(()) }
    pub fn chain(_ctx: Context<Chain>, _amt: u64) -> Result<()> { Ok(()) }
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
#[derive(Accounts)]
pub struct Rem<'info> { #[account(constraint = s.balance % s.div == 1)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Mul<'info> { #[account(constraint = s.balance * s.div < 1000)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallSub<'info> { #[account(constraint = s.small - 1 < 10)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallMul<'info> { #[account(constraint = s.small * s.small < 200)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Guarded<'info> { #[account(constraint = s.div != 0 && s.balance / s.div > 1)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Either<'info> { #[account(constraint = s.div == 0 || s.balance / s.div > 1)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(amt: u64)]
pub struct Chain<'info> { #[account(constraint = s.balance - amt * 2 + 1 > 0)] pub s: Account<'info, S> }
#[account]
pub struct S { pub balance: u64, pub div: u64, pub small: u8 }

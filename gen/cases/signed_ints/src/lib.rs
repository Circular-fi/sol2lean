//! Signed operands: order, literals, arithmetic, narrower types.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const LOWEST: i32 = -443_636;
#[program]
pub mod signed_ints {
    use super::*;
    pub fn positive(_ctx: Context<Positive>) -> Result<()> { Ok(()) }
    pub fn above(_ctx: Context<Above>) -> Result<()> { Ok(()) }
    pub fn below(_ctx: Context<Below>) -> Result<()> { Ok(()) }
    pub fn equal(_ctx: Context<Equal>) -> Result<()> { Ok(()) }
    pub fn sub(_ctx: Context<Sub>, _x: i64) -> Result<()> { Ok(()) }
    pub fn add(_ctx: Context<Add>) -> Result<()> { Ok(()) }
    pub fn mul(_ctx: Context<Mul>, _x: i64) -> Result<()> { Ok(()) }
    pub fn small_mul(_ctx: Context<SmallMul>) -> Result<()> { Ok(()) }
    pub fn div(_ctx: Context<Div>, _x: i64) -> Result<()> { Ok(()) }
    pub fn rem(_ctx: Context<Rem>, _x: i64) -> Result<()> { Ok(()) }
    pub fn small_div(_ctx: Context<SmallDiv>) -> Result<()> { Ok(()) }
    pub fn small_rem(_ctx: Context<SmallRem>) -> Result<()> { Ok(()) }
    pub fn neg(_ctx: Context<Neg>) -> Result<()> { Ok(()) }
    pub fn min(_ctx: Context<Min>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Positive<'info> { #[account(constraint = s.delta > 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Above<'info> { #[account(constraint = s.tick >= -5)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Below<'info> { #[account(constraint = s.tick < LOWEST + 10)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Equal<'info> { #[account(constraint = s.tick == -1)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: i64)]
pub struct Sub<'info> { #[account(constraint = s.delta - x < 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Add<'info> { #[account(constraint = s.tick + 1 > 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: i64)]
pub struct Mul<'info> { #[account(constraint = s.delta * x > 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallMul<'info> { #[account(constraint = s.tick * s.unit > 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: i64)]
pub struct Div<'info> { #[account(constraint = s.delta / x == -2)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: i64)]
pub struct Rem<'info> { #[account(constraint = s.delta % x == -1)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallDiv<'info> { #[account(constraint = s.tick / s.unit == -2)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct SmallRem<'info> { #[account(constraint = s.tick % s.unit == -1)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Neg<'info> { #[account(constraint = -s.tick > 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Min<'info> { #[account(constraint = s.delta > i64::MIN)] pub s: Account<'info, S> }
#[account]
pub struct S { pub delta: i64, pub tick: i32, pub unit: i32 }

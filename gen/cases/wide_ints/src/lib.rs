//! 128-bit operands: both words count.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod wide_ints {
    use super::*;
    pub fn field(_ctx: Context<Field>) -> Result<()> { Ok(()) }
    pub fn arg(_ctx: Context<Arg>, _x: u128) -> Result<()> { Ok(()) }
    pub fn at_most(_ctx: Context<AtMost>) -> Result<()> { Ok(()) }
    pub fn max(_ctx: Context<Max>) -> Result<()> { Ok(()) }
    pub fn literal(_ctx: Context<Literal>) -> Result<()> { Ok(()) }
    pub fn add(_ctx: Context<Add>) -> Result<()> { Ok(()) }
    pub fn sub(_ctx: Context<Sub>) -> Result<()> { Ok(()) }
    pub fn mul(_ctx: Context<Mul>) -> Result<()> { Ok(()) }
    pub fn div(_ctx: Context<Div>) -> Result<()> { Ok(()) }
    pub fn rem(_ctx: Context<Rem>) -> Result<()> { Ok(()) }
    pub fn signed(_ctx: Context<Signed>) -> Result<()> { Ok(()) }
    pub fn seed(_ctx: Context<Seed>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Field<'info> { #[account(constraint = s.big > 5)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: u128)]
pub struct Arg<'info> { #[account(constraint = x == 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct AtMost<'info> { #[account(constraint = s.big <= s.cap)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Max<'info> { #[account(constraint = s.big != u128::MAX)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Literal<'info> { #[account(constraint = s.big < 100_000_000_000_000_000_000_000)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Add<'info> { #[account(constraint = s.big + s.cap > 5)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Sub<'info> { #[account(constraint = s.big - s.cap > 5)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Mul<'info> { #[account(constraint = s.big * s.cap > 5)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Div<'info> { #[account(constraint = s.big / s.cap == 2)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Rem<'info> { #[account(constraint = s.big % s.cap == 1)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Signed<'info> { #[account(constraint = s.net > -5)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Seed<'info> { #[account(constraint = s.cap.to_le_bytes().len() == 16)] pub s: Account<'info, S> }
#[account]
pub struct S { pub big: u128, pub cap: u128, pub net: i128 }

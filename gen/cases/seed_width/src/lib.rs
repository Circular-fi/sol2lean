//! `to_le_bytes` in a seed has the width of the integer's type, whatever the expression.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const KIND: u16 = 7;
#[program]
pub mod seed_width {
    use super::*;
    pub fn constant(_ctx: Context<Constant>) -> Result<()> { Ok(()) }
    pub fn sum(_ctx: Context<Sum>) -> Result<()> { Ok(()) }
    pub fn literal(_ctx: Context<Literal>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Constant<'info> { #[account(seeds = [&KIND.to_le_bytes()], bump)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Sum<'info> { #[account(seeds = [&(s.w + 1).to_le_bytes()], bump)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Literal<'info> { #[account(seeds = [&1u8.to_le_bytes()], bump)] pub s: Account<'info, S> }
#[account]
pub struct S { pub w: u16 }

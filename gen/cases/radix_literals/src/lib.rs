//! Hexadecimal and binary literals.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod radix_literals {
    use super::*;
    pub fn hex(_ctx: Context<Hex>) -> Result<()> { Ok(()) }
    pub fn bin(_ctx: Context<Bin>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Hex<'info> { #[account(constraint = s.n == 0xff)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Bin<'info> { #[account(constraint = s.n == 0b11)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

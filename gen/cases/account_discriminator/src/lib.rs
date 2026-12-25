//! `#[account(discriminator = ..)]`: read, written back, `zero`, `init`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const TAG: &[u8] = b"a longer tag";
#[program]
pub mod account_discriminator {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    pub fn long(_ctx: Context<Long>) -> Result<()> { Ok(()) }
    pub fn fresh(_ctx: Context<Fresh>) -> Result<()> { Ok(()) }
    pub fn fresh_long(_ctx: Context<FreshLong>) -> Result<()> { Ok(()) }
    pub fn create(_ctx: Context<Create>) -> Result<()> { Ok(()) }
    pub fn ensure(_ctx: Context<Ensure>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(mut)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Long<'info> { #[account(mut)] pub l: Account<'info, L> }
#[derive(Accounts)]
pub struct Fresh<'info> { #[account(zero)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct FreshLong<'info> { #[account(zero)] pub l: Account<'info, L> }
#[derive(Accounts)]
pub struct Create<'info> {
    #[account(init, payer = payer, space = L::DISCRIMINATOR.len() + 8, seeds = [b"new"], bump)]
    pub l: Account<'info, L>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct Ensure<'info> {
    #[account(init_if_needed, payer = payer, space = S::DISCRIMINATOR.len() + 8, seeds = [b"new"], bump)]
    pub s: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[account(discriminator = [1])]
pub struct S { pub n: u64 }
#[account(discriminator = TAG)]
pub struct L { pub n: u64 }

//! A zero-copy account before Anchor 1.2: one that is too short is a panic, and only where it is loaded.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod zero_copy_032 {
    use super::*;
    pub fn read(_ctx: Context<Read>) -> Result<()> { Ok(()) }
    pub fn touch(_ctx: Context<Touch>) -> Result<()> { Ok(()) }
    pub fn owned(_ctx: Context<Owned>) -> Result<()> { Ok(()) }
    pub fn zeroed(_ctx: Context<Zeroed>) -> Result<()> { Ok(()) }
    pub fn create(_ctx: Context<Create>, _space: Vec<u8>) -> Result<()> { Ok(()) }
}
#[account(zero_copy)]
pub struct Z { pub n: u64, pub authority: Pubkey }
#[derive(Accounts)]
pub struct Read<'info> { pub z: AccountLoader<'info, Z> }
#[derive(Accounts)]
pub struct Touch<'info> { #[account(mut)] pub z: AccountLoader<'info, Z> }
#[derive(Accounts)]
pub struct Owned<'info> {
    #[account(mut, has_one = authority)]
    pub z: AccountLoader<'info, Z>,
    pub authority: Signer<'info>,
}
#[derive(Accounts)]
pub struct Zeroed<'info> { #[account(zero)] pub z: AccountLoader<'info, Z> }
#[derive(Accounts)]
#[instruction(space: Vec<u8>)]
pub struct Create<'info> {
    #[account(init, payer = payer, space = space.len(), seeds = [b"new"], bump)]
    pub z: AccountLoader<'info, Z>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

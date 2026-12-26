//! A zero-copy account keeps Rust's memory layout, not Borsh's.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod zero_copy {
    use super::*;
    pub fn zeroed(_ctx: Context<Zeroed>) -> Result<()> { Ok(()) }
    pub fn create(_ctx: Context<Create>, _space: Vec<u8>) -> Result<()> { Ok(()) }
}
#[account(zero_copy)]
pub struct Z { pub n: u64, pub k: u64 }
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

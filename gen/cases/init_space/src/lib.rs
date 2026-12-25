//! `init` with less space than the discriminator, or than the account's fields.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod init_space {
    use super::*;
    pub fn create(_ctx: Context<Create>, _space: Vec<u8>) -> Result<()> { Ok(()) }
    pub fn ensure(_ctx: Context<Ensure>, _space: Vec<u8>) -> Result<()> { Ok(()) }
    pub fn long(_ctx: Context<Long>, _space: Vec<u8>) -> Result<()> { Ok(()) }
}
#[account]
pub struct S { pub n: u64 }
#[account(discriminator = b"a longer tag")]
pub struct L { pub n: u64 }
#[derive(Accounts)]
#[instruction(space: Vec<u8>)]
pub struct Create<'info> {
    #[account(init, payer = payer, space = space.len(), seeds = [b"new"], bump)]
    pub s: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(space: Vec<u8>)]
pub struct Ensure<'info> {
    #[account(init_if_needed, payer = payer, space = space.len(), seeds = [b"new"], bump)]
    pub s: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(space: Vec<u8>)]
pub struct Long<'info> {
    #[account(init, payer = payer, space = space.len(), seeds = [b"new"], bump)]
    pub s: Account<'info, L>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

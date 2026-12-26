//! `realloc` to more than 10 240 bytes in all: the limit is on what one instruction adds.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod realloc_large {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> {
    #[account(mut, realloc = 10_500, realloc::payer = payer, realloc::zero = false)]
    pub s: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[account]
pub struct S { pub n: u64 }

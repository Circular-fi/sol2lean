//! The same account in two `realloc` fields: `AccountDuplicateReallocs` once the first resized it.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod double_realloc {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> {
    #[account(mut, dup, realloc = 24, realloc::payer = payer, realloc::zero = false)]
    pub a: Account<'info, S>,
    #[account(mut, dup, realloc = 32, realloc::payer = payer, realloc::zero = false)]
    pub b: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[account]
pub struct S { pub n: u64 }

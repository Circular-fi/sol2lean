//! `#[account(discriminator = ..)]`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod account_discriminator {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account(discriminator = [1])]
pub struct S { pub n: u64 }

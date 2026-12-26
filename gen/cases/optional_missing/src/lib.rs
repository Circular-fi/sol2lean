//! `allow-missing-optionals`: the optional accounts at the end may be left out.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod optional_missing {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    pub fn between(_ctx: Context<Between>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> {
    #[account(constraint = b.is_some() || a.n == 5)]
    pub a: Account<'info, S>,
    #[account(constraint = b.n == 6)]
    pub b: Option<Account<'info, S>>,
    #[account(zero)]
    pub c: Option<Account<'info, S>>,
}
#[derive(Accounts)]
pub struct Between<'info> {
    pub a: Option<Account<'info, S>>,
    pub b: Account<'info, S>,
}
#[account]
pub struct S { pub n: u64 }

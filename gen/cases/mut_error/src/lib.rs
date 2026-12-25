//! `mut @ E`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod mut_error {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(mut @ E::NotMut)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }
#[error_code]
pub enum E { NotMut }

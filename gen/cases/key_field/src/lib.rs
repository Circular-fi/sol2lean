//! `s.key` is the field of the account's record, not its address: that is `s.key()`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod key_field {
    use super::*;
    pub fn field(_ctx: Context<Field>) -> Result<()> { Ok(()) }
    pub fn seed(_ctx: Context<Seed>) -> Result<()> { Ok(()) }
    pub fn info(_ctx: Context<Info>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Field<'info> { #[account(constraint = s.key == crate::ID)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Seed<'info> { #[account(seeds = [s.key.as_ref()], bump)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Info<'info> { #[account(constraint = s.to_account_info().key != &s.key)] pub s: Account<'info, S> }
#[account]
pub struct S { pub key: Pubkey }

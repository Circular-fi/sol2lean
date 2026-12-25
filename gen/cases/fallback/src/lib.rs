//! `fn fallback` receives every instruction no other handler takes, the data whole.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod fallback {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    pub fn fallback<'info>(_program: &Pubkey, accounts: &'info [AccountInfo<'info>], data: &[u8]) -> Result<()> {
        require!(data.len() != 3, E::Three);
        require!(accounts.len() == 1, E::Fell);
        Ok(())
    }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }
#[error_code]
pub enum E { Fell, Three }

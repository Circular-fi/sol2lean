//! `#[event_cpi]` adds two accounts to the struct, and the program answers its own event CPI.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod event_cpi {
    use super::*;
    pub fn go(ctx: Context<Go>) -> Result<()> { emit_cpi!(Ev { n: 1 }); let _ = ctx; Ok(()) }
    pub fn plain(_ctx: Context<Plain>) -> Result<()> { Ok(()) }
}
#[event_cpi]
#[derive(Accounts)]
pub struct Go<'info> { pub user: Signer<'info> }
#[derive(Accounts)]
pub struct Plain<'info> { pub user: Signer<'info> }
#[event]
pub struct Ev { pub n: u64 }

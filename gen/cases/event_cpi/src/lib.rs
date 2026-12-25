//! `#[event_cpi]` adds two accounts to the struct.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod event_cpi {
    use super::*;
    pub fn go(ctx: Context<Go>) -> Result<()> { emit_cpi!(Ev { n: 1 }); let _ = ctx; Ok(()) }
}
#[event_cpi]
#[derive(Accounts)]
pub struct Go<'info> { pub user: Signer<'info> }
#[event]
pub struct Ev { pub n: u64 }

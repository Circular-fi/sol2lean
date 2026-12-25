//! A constant and a function imported from another crate, of the same name as the crate's own.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
use anchor_lang::solana_program::entrypoint::MAX_PERMITTED_DATA_INCREASE;
pub mod a { pub const MAX_PERMITTED_DATA_INCREASE: usize = 1; }
#[program]
pub mod imported_names {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.name.len() < MAX_PERMITTED_DATA_INCREASE)] pub s: Account<'info, S> }
#[account]
pub struct S { pub name: String }

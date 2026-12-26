//! `#[instruction(..)]` decodes the leading arguments by position; the names are free.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod instruction_args {
    use super::*;
    pub fn go(_ctx: Context<Go>, _a: u64, b: u64) -> Result<()> { let _ = b; Ok(()) }
}
#[derive(Accounts)]
#[instruction(b: u64)]
pub struct Go<'info> { #[account(constraint = b == 1)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

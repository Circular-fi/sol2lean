//! An instruction behind a feature the build does not enable is not dispatched.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod cfg_instruction {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    #[cfg(feature = "testing")]
    pub fn hidden(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

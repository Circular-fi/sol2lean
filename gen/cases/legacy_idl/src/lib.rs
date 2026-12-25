//! `#[program(legacy_idl)]`: the IDL instructions of Anchor before 1.0.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program(legacy_idl)]
pub mod legacy_idl {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

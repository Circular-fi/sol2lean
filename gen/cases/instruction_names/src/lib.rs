//! Anchor logs the instruction's name in `heck`'s camel case: `CreateAta`, `SwapV2Exact`.
#![allow(non_snake_case)]
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod instruction_names {
    use super::*;
    pub fn createATA(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    pub fn swapV2_EXACT(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

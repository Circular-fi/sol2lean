//! Borsh reads no vector whose elements take no memory, even an empty one.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
/// One byte once encoded, none in memory.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub enum Only { This }
#[account]
pub struct S { pub list: Vec<Only>, pub n: u8 }
#[program]
pub mod empty_elements {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }

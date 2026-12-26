//! `#[instruction(discriminator = ..)]` on handlers: the first one the data starts with runs.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const PAIR: &[u8] = &[9, 1];
pub mod tags {
    pub const EIGHT: [u8; 8] = [8; 8];
}
#[program]
pub mod instruction_discriminator {
    use super::*;
    #[instruction(discriminator = [7])]
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    #[instruction(discriminator = [7, 1])]
    pub fn hidden(_ctx: Context<Never>) -> Result<()> { Ok(()) }
    #[instruction(discriminator = 0x0b)]
    pub fn single(_ctx: Context<Same>, _x: u64) -> Result<()> { Ok(()) }
    #[instruction(discriminator = PAIR)]
    pub fn pair(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    #[instruction(discriminator = &tags::EIGHT)]
    pub fn eight(_ctx: Context<Same>, _x: u64) -> Result<()> { Ok(()) }
    #[instruction(discriminator = b"settle\n\x00it")]
    pub fn long(_ctx: Context<Same>, _x: u64) -> Result<()> { Ok(()) }
    pub fn plain(_ctx: Context<Same>, _x: u64) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Never<'info> { #[account(constraint = s.n == 0)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(x: u64)]
pub struct Same<'info> { #[account(constraint = s.n == x)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

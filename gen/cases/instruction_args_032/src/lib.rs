//! `#[instruction(..)]` decodes the leading arguments by position; the names are free, and so are the types:
//! the data is decoded again. (Anchor 1.2.2 asks for the same types.)
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod instruction_args_032 {
    use super::*;
    pub fn go(_ctx: Context<Go>, _a: u64, b: u64) -> Result<()> { let _ = b; Ok(()) }
    pub fn twin(_ctx: Context<Other>, _p: Pair, _n: u16) -> Result<()> { Ok(()) }
    pub fn longer(_ctx: Context<Longer>, _a: u64) -> Result<()> { Ok(()) }
    pub fn text(_ctx: Context<Text>, _a: Vec<u8>, _b: u8) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(b: u64)]
pub struct Go<'info> { #[account(constraint = b == 1)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(q: Twin)]
pub struct Other<'info> { #[account(constraint = q.x == 1 && q.y == [2, 0, 3])] pub s: Account<'info, S> }
/// More than the instruction has: the client may send it.
#[derive(Accounts)]
#[instruction(a: u64, more: u32)]
pub struct Longer<'info> { #[account(constraint = a == 1 && more == 2)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(t: String)]
pub struct Text<'info> { #[account(constraint = t == "ab")] pub s: Account<'info, S> }
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct Pair { pub a: u64, pub b: u8 }
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct Twin { pub x: u64, pub y: [u8; 3] }
#[account]
pub struct S { pub n: u64 }

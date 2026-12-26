//! Vectors and arrays whose elements hold values to check, or do not all have the same length.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum Role { Reader, Writer, Signer }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Rule { pub on: bool, pub n: u16 }
/// No value to check, but a length of its own.
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Call { pub data: Vec<u8>, pub ids: Vec<[u8; 2]> }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Batch { pub calls: Vec<Call>, pub roles: Vec<Role> }
#[account]
pub struct Book {
    pub rules: [Rule; 3],
    pub flags: [bool; 2],
    pub roles: [Role; 2],
    pub calls: Vec<Call>,
    pub names: Vec<Vec<u8>>,
    pub maybe: Vec<Option<u16>>,
    pub grid: Vec<[Rule; 2]>,
    pub batches: Vec<Batch>,
    pub last: u8,
}
#[program]
pub mod nested_values {
    use super::*;
    pub fn read(_ctx: Context<Read>, _batch: Batch, _roles: [Role; 2], _last: u8) -> Result<()> { Ok(()) }
    pub fn add(ctx: Context<Write>) -> Result<()> { ctx.accounts.book.last += 1; Ok(()) }
    pub fn set(ctx: Context<Write>, names: Vec<Vec<u8>>, rules: [Rule; 3]) -> Result<()> {
        ctx.accounts.book.names = names;
        ctx.accounts.book.rules = rules;
        Ok(())
    }
}
#[derive(Accounts)]
#[instruction(batch: Batch, roles: [Role; 2], last: u8)]
pub struct Read<'info> {
    #[account(constraint = book.last == last, constraint = book.calls.len() == batch.calls.len() && book.batches.len() <= batch.roles.len())]
    pub book: Account<'info, Book>,
}
#[derive(Accounts)]
pub struct Write<'info> {
    #[account(mut)]
    pub book: Account<'info, Book>,
}

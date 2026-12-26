//! Seeds written as big-endian integers, `to_bytes()`, `[..]`, a text; and integers converted with `as`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod seed_forms {
    use super::*;
    pub fn big_endian(_ctx: Context<BigEndian>) -> Result<()> { Ok(()) }
    pub fn slices(_ctx: Context<Slices>, _hash: [u8; 6]) -> Result<()> { Ok(()) }
    pub fn casts(_ctx: Context<Casts>) -> Result<()> { Ok(()) }
    pub fn compared(_ctx: Context<Compared>, _name: String) -> Result<()> { Ok(()) }
}
#[account]
pub struct N { pub a: u16, pub b: u32, pub c: u64, pub d: u128, pub e: i64, pub f: u8 }
#[derive(Accounts)]
pub struct BigEndian<'info> {
    #[account(seeds = [&n.a.to_be_bytes(), n.b.to_be_bytes().as_ref(), &n.c.to_be_bytes()[..], &n.e.to_be_bytes(), &n.f.to_be_bytes()], bump)]
    pub n: Account<'info, N>,
    #[account(seeds = [&n.d.to_be_bytes()], bump)]
    pub wide: Account<'info, N>,
}
#[derive(Accounts)]
#[instruction(hash: [u8; 6])]
pub struct Slices<'info> {
    /// CHECK: only its key is used
    pub owner: UncheckedAccount<'info>,
    #[account(seeds = ["the text".as_bytes(), &owner.key.to_bytes()[..], &hash[..], &n.c.to_le_bytes()[..]], bump)]
    pub n: Account<'info, N>,
    #[account(seeds = [&n.key().to_bytes(), "x".as_ref()], bump)]
    pub other: Account<'info, N>,
}
#[derive(Accounts)]
pub struct Casts<'info> {
    #[account(seeds = [&(n.c as u16).to_le_bytes(), &(n.f as u64).to_le_bytes(), &[n.c as u8], &(n.e as u32).to_be_bytes()], bump)]
    pub n: Account<'info, N>,
}
#[derive(Accounts)]
#[instruction(name: String)]
pub struct Compared<'info> {
    #[account(
        constraint = n.c as u8 == n.f,
        constraint = n.e as u64 > 5 @ Wrong::Signed,
        constraint = name.len() as u16 == n.a @ Wrong::Length,
        constraint = n.b as i64 >= n.e @ Wrong::Order,
    )]
    pub n: Account<'info, N>,
}
#[error_code]
pub enum Wrong { Signed, Length, Order }

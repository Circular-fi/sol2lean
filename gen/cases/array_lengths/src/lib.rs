//! Arrays whose length is a constant: the crate's, a module's, a type's, an expression.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const KEY: usize = 4;
pub const STEP: u8 = 3;
pub mod sizes { pub const ROWS: usize = super::KEY / 2; }
#[program]
pub mod array_lengths {
    use super::*;
    pub fn go(_ctx: Context<Go>, _key: [u8; KEY], _last: u8) -> Result<()> { Ok(()) }
    pub fn create(_ctx: Context<Create>, _space: Vec<u8>) -> Result<()> { Ok(()) }
}
impl Table {
    pub const COLS: usize = 3;
    pub const CELLS: usize = Self::COLS * sizes::ROWS - 1;
}
#[account]
pub struct Table {
    pub key: [u8; KEY],
    pub rows: [[u16; Table::COLS]; sizes::ROWS],
    pub cells: [u8; Table::CELLS],
    pub tail: Vec<[u8; STEP as usize + 1]>,
    pub last: u8,
}
/// `InitSpace` counts `KEY + 1 * 2` bytes for `sums`, and `KEY - 1 * (2 * 1)` for `less`.
#[account]
#[derive(InitSpace)]
pub struct Sums {
    pub sums: [u16; KEY + 1],
    pub less: [[u8; 2]; KEY - 1],
    pub whole: [u16; (KEY + 1)],
    pub product: Option<[u32; 2 * STEP as usize]>,
}
#[derive(Accounts)]
#[instruction(key: [u8; KEY], last: u8)]
pub struct Go<'info> {
    #[account(constraint = table.last == last)]
    pub table: Account<'info, Table>,
}
#[derive(Accounts)]
#[instruction(space: Vec<u8>)]
pub struct Create<'info> {
    #[account(init, payer = payer, space = 8 + Sums::INIT_SPACE, seeds = [b"new"], bump, constraint = Sums::INIT_SPACE == space.len())]
    pub sums: Account<'info, Sums>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

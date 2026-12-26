//! A seed longer than 32 bytes: `create_program_address` (`bump = ..`) returns an error, which is
//! `ConstraintSeeds`; `find_program_address` (`bump`) panics.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod seed_length {
    use super::*;
    pub fn given(_ctx: Context<Given>, _name: String) -> Result<()> { Ok(()) }
    pub fn found(_ctx: Context<Found>, _name: String) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(name: String)]
pub struct Given<'info> { #[account(seeds = [name.as_bytes()], bump = s.bump)] pub s: Account<'info, S> }
#[derive(Accounts)]
#[instruction(name: String)]
pub struct Found<'info> { #[account(seeds = [name.as_bytes()], bump)] pub s: Account<'info, S> }
#[account]
pub struct S { pub bump: u8 }

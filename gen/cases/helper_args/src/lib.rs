//! A helper called in a constraint: its parameters keep their values in the right operand of `&&`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const KEY1: Pubkey = Pubkey::new_from_array([1; 32]);
pub const KEY2: Pubkey = Pubkey::new_from_array([2; 32]);
pub fn same(k: Pubkey, on: bool) -> bool { on && k == KEY2 }
#[program]
pub mod helper_args {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = same(KEY1, s.n > 0))] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

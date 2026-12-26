//! Constants of the same name in two modules.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub mod a { pub const FEE: u64 = 100; }
pub mod b { pub const FEE: u64 = 1; }
#[program]
pub mod module_consts {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = s.n > a::FEE)] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

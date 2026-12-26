//! A handler's result, `Ok(value)`: Anchor gives it to `set_return_data`, in Borsh, before the exit.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod return_data {
    use super::*;
    pub fn next(ctx: Context<Go>) -> Result<u64> { Ok(ctx.accounts.s.n + 1) }
    pub fn echo(ctx: Context<Go>, v: Vec<u8>) -> Result<Echo> {
        Ok(Echo { program: *ctx.program_id, small: if ctx.accounts.s.n == 0 { None } else { Some(7) }, v })
    }
}
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct Echo { pub program: Pubkey, pub small: Option<u16>, pub v: Vec<u8> }
#[derive(Accounts)]
pub struct Go<'info> { pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

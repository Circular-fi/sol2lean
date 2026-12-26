//! Borsh reads and writes no NaN: an error in an account or in the arguments, a panic in an event or a result.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod float_nan {
    use super::*;
    pub fn go(_ctx: Context<Go>, _x: f32) -> Result<()> { Ok(()) }
    pub fn put(ctx: Context<Go>, bits: u64) -> Result<()> { ctx.accounts.s.f = f64::from_bits(bits); Ok(()) }
    pub fn log(_ctx: Context<Go>, bits: u64) -> Result<()> { emit!(E { f: f64::from_bits(bits) }); Ok(()) }
    pub fn get(_ctx: Context<Go>, bits: u64) -> Result<f64> { Ok(f64::from_bits(bits)) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(mut)] pub s: Account<'info, S> }
#[account]
pub struct S { pub f: f64, pub o: Option<f32>, pub v: Vec<P> }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct P { pub x: f32 }
#[event]
pub struct E { pub f: f64 }

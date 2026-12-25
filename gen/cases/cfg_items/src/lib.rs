//! `#[cfg]` and `#[cfg_attr]` on everything the model reads. `mainnet` is on by default, `devnet` off.
use anchor_lang::prelude::*;
#[cfg(feature = "devnet")]
declare_id!("11111111111111111111111111111112");
#[cfg(not(feature = "devnet"))]
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[cfg(all(feature = "limits", not(feature = "devnet"), target_os = "solana"))]
pub mod limits {
    pub const TOP: u64 = 10;
}
#[cfg(not(all(feature = "limits", not(feature = "devnet"), target_os = "solana")))]
pub mod limits {
    pub const TOP: u64 = 1000;
}
#[program]
pub mod cfg_items {
    use super::*;
    pub fn field(_ctx: Context<OneField>) -> Result<()> { Ok(()) }
    pub fn account(_ctx: Context<OneAccount>) -> Result<()> { Ok(()) }
    pub fn attribute(_ctx: Context<Attribute>) -> Result<()> { Ok(()) }
    pub fn helper(_ctx: Context<Helper>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct OneField<'info> { #[account(constraint = s.n == 7)] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct OneAccount<'info> {
    #[cfg(feature = "devnet")]
    pub admin: Signer<'info>,
    pub s: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Attribute<'info> {
    #[cfg_attr(feature = "mainnet", account(constraint = s.n < limits::TOP))]
    #[cfg_attr(feature = "devnet", account(constraint = s.n > limits::TOP))]
    pub s: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Helper<'info> { #[account(constraint = S::floor() < s.n)] pub s: Account<'info, S> }
#[account]
pub struct S {
    #[cfg(feature = "devnet")]
    pub pad: u64,
    pub n: u64,
}
impl S {
    #[cfg(feature = "devnet")]
    pub fn floor() -> u64 { 0 }
    #[cfg(any(feature = "mainnet", feature = "testnet"))]
    pub fn floor() -> u64 { 8 }
}

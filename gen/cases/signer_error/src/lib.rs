//! `signer @ E`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod signer_error {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> {
    /// CHECK: test
    #[account(signer @ E::NoSig)]
    pub u: AccountInfo<'info>,
}
#[error_code]
pub enum E { NoSig }

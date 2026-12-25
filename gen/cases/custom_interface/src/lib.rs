//! `Interface<T>` of a type other than `TokenInterface`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod custom_interface {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub oracle: Interface<'info, OracleInterface> }
#[derive(Clone)]
pub struct OracleInterface;
impl anchor_lang::CheckId for OracleInterface {
    fn check_id(id: &Pubkey) -> Result<()> {
        if id == &crate::ID { Ok(()) } else { Err(error::ErrorCode::InvalidProgramId.into()) }
    }
}

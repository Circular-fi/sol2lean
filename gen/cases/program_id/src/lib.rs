//! `declare_id!` of a constant: the generator asks for `--program-id`.
use anchor_lang::prelude::*;
declare_id!(ADDRESS);
pub const ADDRESS: Pubkey = pubkey!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod program_id {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { pub payer: Signer<'info> }

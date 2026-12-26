//! `Account` holds a copy: what the instruction does to the account's bytes, `exit` writes over.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Inner { pub n: u8, pub key: Pubkey, pub names: Vec<String> }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum Kind { Empty, Held(Pubkey, u8) }
#[account]
pub struct S {
    pub key: Pubkey,
    pub inner: Inner,
    pub maybe: Option<Pubkey>,
    pub list: Option<Option<Vec<u8>>>,
    pub kind: Kind,
    pub other: Option<Inner>,
    pub pair: [u16; 2],
    pub text: String,
}
#[program]
pub mod cached_copy {
    use super::*;
    pub fn wipe(ctx: Context<Wipe>) -> Result<()> {
        ctx.accounts.s.to_account_info().data.borrow_mut()[8..].fill(0xaa);
        Ok(())
    }
}
#[derive(Accounts)]
pub struct Wipe<'info> {
    #[account(mut)]
    pub s: Account<'info, S>,
}

//! The programs of anchor-spl and of Solana, by their type and by their id.
use anchor_lang::{prelude::*, solana_program::bpf_loader_upgradeable};
use anchor_spl::{associated_token::{self, AssociatedToken}, memo::{self, Memo}, metadata::{mpl_token_metadata, Metadata, ID as METADATA}, token::spl_token::native_mint, token_2022::{self, Token2022}};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod known_programs {
    use super::*;
    pub fn types(_ctx: Context<Types>) -> Result<()> { Ok(()) }
    pub fn ids(_ctx: Context<Ids>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Types<'info> {
    pub metadata: Program<'info, Metadata>,
    pub memo: Program<'info, Memo>,
    pub token: Program<'info, Token2022>,
    pub associated: Program<'info, AssociatedToken>,
}
#[derive(Accounts)]
pub struct Ids<'info> {
    /// CHECK: its address
    #[account(address = mpl_token_metadata::ID)]
    pub a: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = METADATA)]
    pub b: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = memo::ID)]
    pub c: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = associated_token::ID)]
    pub d: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = token_2022::ID)]
    pub e: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = native_mint::ID)]
    pub f: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = bpf_loader_upgradeable::ID)]
    pub g: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = System::id())]
    pub h: UncheckedAccount<'info>,
}

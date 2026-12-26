//! Names of Solana's and SPL's crates, next to items of the program that have the same.
use anchor_lang::{prelude::*, solana_program::clock::{Epoch, Slot, UnixTimestamp}};
use spl_discriminator::SplDiscriminate;
use spl_transfer_hook_interface::instruction::{ExecuteInstruction, InitializeExtraAccountMetaListInstruction as Metas, UpdateExtraAccountMetaListInstruction};
use spl_tlv_account_resolution::state::ExtraAccountMetaList;
use crate::shapes as Shapes;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub mod shapes {
    use super::*;
    #[account]
    #[derive(InitSpace)]
    pub struct Seen { pub slot: Slot, pub at: UnixTimestamp, pub epoch: Epoch }
    pub const LAST: u64 = 40;
}
pub mod messages {
    /// Not SPL's.
    pub struct TokenAccount { pub amount: [u8; 32] }
}
#[program]
pub mod known_names {
    use super::*;
    #[instruction(discriminator = ExecuteInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn hook(_ctx: Context<Look>, _amount: u64) -> Result<()> { Ok(()) }
    #[instruction(discriminator = Metas::SPL_DISCRIMINATOR_SLICE)]
    pub fn start(_ctx: Context<Look>) -> Result<()> { Ok(()) }
    #[instruction(discriminator = UpdateExtraAccountMetaListInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn update(_ctx: Context<Look>) -> Result<()> { Ok(()) }
    pub fn mint(_ctx: Context<Mint>) -> Result<()> { Ok(()) }
    pub fn sizes(_ctx: Context<Sizes>) -> Result<()> { Ok(()) }
    pub fn token(_ctx: Context<TokenAccounts>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Look<'info> {
    #[account(
        constraint = seen.slot > Shapes::LAST @ Wrong::Slot,
        constraint = seen.at < 0 @ Wrong::At,
        constraint = seen.to_account_info().data_len() == 8 + shapes::Seen::INIT_SPACE @ Wrong::Space,
    )]
    pub seen: Account<'info, Shapes::Seen>,
}
pub const COUNT: u8 = 2;
#[derive(Accounts)]
pub struct Sizes<'info> {
    /// CHECK: its length
    #[account(constraint = list.data_len() == ExtraAccountMetaList::size_of(COUNT as usize).unwrap())]
    pub list: UncheckedAccount<'info>,
    /// CHECK: its length
    #[account(constraint = none.data_len() == ExtraAccountMetaList::size_of(0).unwrap())]
    pub none: UncheckedAccount<'info>,
}
/// Accounts that have the name of SPL's type.
#[derive(Accounts)]
pub struct Mint<'info> {
    #[account(constraint = mint.decimals == 6 @ Wrong::Decimals)]
    pub mint: Account<'info, anchor_spl::token::Mint>,
}
#[derive(Accounts)]
pub struct TokenAccounts<'info> {
    #[account(constraint = token.amount > 5 @ Wrong::Amount)]
    pub token: Account<'info, anchor_spl::token::TokenAccount>,
}
#[error_code]
pub enum Wrong { Slot, At, Space, Decimals, Amount }

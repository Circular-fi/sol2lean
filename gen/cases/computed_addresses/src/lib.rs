//! Addresses the constraints compute: of a PDA, of an associated token account; and the owner of an account.
use anchor_lang::{prelude::*, system_program};
use anchor_spl::associated_token::{get_associated_token_address, get_associated_token_address_with_program_id};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub mod state {
    use super::*;
    pub const SEED: &[u8] = b"config";
    pub struct Config;
    impl Config {
        pub fn pda() -> (Pubkey, u8) { Pubkey::find_program_address(&[SEED], &crate::ID) }
    }
    pub fn vault_pda(owner: &Pubkey, n: u16) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"vault", owner.as_ref(), &n.to_le_bytes()], &crate::ID)
    }
}
use state::*;
#[error_code]
pub enum E { NotConfig }
#[program]
pub mod computed_addresses {
    use super::*;
    pub fn pdas(_ctx: Context<Pdas>, _n: u16, _bump: u8) -> Result<()> { Ok(()) }
    pub fn tokens(_ctx: Context<Tokens>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(n: u16, bump: u8)]
pub struct Pdas<'info> {
    /// CHECK: any
    pub owner: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = Config::pda().0 @ E::NotConfig)]
    pub config: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = vault_pda(&owner.key(), n).0)]
    pub vault: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(constraint = other.key() == Pubkey::find_program_address(&[b"other", &[bump]], &system_program::ID).0 || n == 9)]
    pub other: UncheckedAccount<'info>,
    /// CHECK: the bump of `config`
    #[account(constraint = Config::pda().1 == bump)]
    pub last: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Tokens<'info> {
    /// CHECK: any
    pub owner: UncheckedAccount<'info>,
    /// CHECK: any
    pub mint: UncheckedAccount<'info>,
    /// CHECK: any
    pub token_program: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = get_associated_token_address(&owner.key(), &mint.key()))]
    pub a: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = get_associated_token_address_with_program_id(&owner.key(), &mint.key(), &token_program.key()))]
    pub b: UncheckedAccount<'info>,
    /// CHECK: its owner
    #[account(constraint = *c.to_account_info().owner == mint.key())]
    pub c: UncheckedAccount<'info>,
}

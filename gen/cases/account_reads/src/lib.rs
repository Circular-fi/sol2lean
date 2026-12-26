//! What a constraint reads of an account (`owner`, `lamports()`, …), of a sysvar, and of an option.
use anchor_lang::{prelude::*, solana_program::program_option::COption};
use anchor_spl::token::{Mint, TokenAccount};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[account]
pub struct State { pub until: i64, pub closed: bool, pub next: Option<Pubkey>, pub fee: Option<u16>, pub delta: Option<i32>, pub on: Option<bool> }
fn open_at(now: i64, until: i64) -> bool { now < until }
#[program]
pub mod account_reads {
    use super::*;
    pub fn sysvars(_ctx: Context<Sysvars>) -> Result<()> { Ok(()) }
    pub fn hashes(_ctx: Context<Hashes>) -> Result<()> { Ok(()) }
    pub fn clock(_ctx: Context<ReadClock>, _late: bool) -> Result<()> { Ok(()) }
    pub fn info(_ctx: Context<Info>, _what: u8) -> Result<()> { Ok(()) }
    pub fn options(_ctx: Context<Options>, _what: u8) -> Result<()> { Ok(()) }
    pub fn tokens(_ctx: Context<Tokens>, _what: u8) -> Result<()> { Ok(()) }
    pub fn held(_ctx: Context<Held>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Sysvars<'info> {
    #[account(constraint = clock.unix_timestamp >= -5 && clock.slot != 9 && clock.epoch_start_timestamp < clock.unix_timestamp)]
    pub clock: Sysvar<'info, Clock>,
    #[account(constraint = !schedule.warmup || schedule.first_normal_slot == 7)]
    pub schedule: Sysvar<'info, EpochSchedule>,
}
#[derive(Accounts)]
pub struct Hashes<'info> {
    pub hashes: Sysvar<'info, SlotHashes>,
}
#[derive(Accounts)]
#[instruction(late: bool)]
pub struct ReadClock<'info> {
    #[account(
        constraint = late || open_at(Clock::get()?.unix_timestamp, state.until),
        constraint = !late || Clock::get().unwrap().unix_timestamp >= state.until && Clock::get()?.epoch == 3,
    )]
    pub state: Account<'info, State>,
}
#[derive(Accounts)]
#[instruction(what: u8)]
pub struct Info<'info> {
    /// CHECK: what the constraints read
    #[account(
        constraint = what != 0 || a.lamports() >= Rent::get()?.minimum_balance(0) && a.lamports() < Rent::get()?.minimum_balance(10_000),
        constraint = what != 1 || *a.owner == crate::ID,
        constraint = what != 2 || a.data_is_empty(),
        constraint = what != 3 || a.data_len() == 5 || a.to_account_info().data_len() == 6,
        constraint = what != 4 || a.is_signer,
        constraint = what != 5 || a.to_account_info().is_writable,
        constraint = what != 6 || a.executable,
        constraint = what != 7 || a.key() != Pubkey::default() && *a.owner == Pubkey::default(),
        constraint = what != 8 || a.key() < b.key(),
        constraint = what != 9 || a.key() >= b.key(),
        constraint = what != 10 || a.key() <= b.key() && !(a.key() > b.key()),
    )]
    pub a: UncheckedAccount<'info>,
    /// CHECK: any
    pub b: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(what: u8)]
pub struct Options<'info> {
    #[account(
        constraint = what != 0 || state.closed == false,
        constraint = what != 1 || state.next.unwrap_or_default() == other.key(),
        constraint = what != 2 || state.next.unwrap_or(state.key()) == other.key(),
        constraint = what != 3 || state.fee.unwrap_or(500) > 499,
        constraint = what != 4 || state.delta.unwrap_or_default() >= 0,
        constraint = what != 5 || state.on.unwrap_or(true),
        constraint = what != 6 || state.next == None,
        constraint = what != 7 || state.fee != None,
        constraint = what != 8 || true == state.closed,
        constraint = what != 9 || state.on.unwrap_or_default() == state.closed,
    )]
    pub state: Account<'info, State>,
    /// CHECK: any
    pub other: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(what: u8)]
pub struct Tokens<'info> {
    #[account(
        constraint = what != 0 || mint.mint_authority == COption::Some(other.key()),
        constraint = what != 1 || mint.freeze_authority.is_some(),
        constraint = what != 2 || mint.freeze_authority.unwrap() == other.key(),
        constraint = what != 3 || mint.is_initialized && mint.mint_authority == COption::None,
    )]
    pub mint: Account<'info, Mint>,
    #[account(
        constraint = what != 4 || vault.delegate.is_none(),
        constraint = what != 5 || vault.close_authority.unwrap_or(vault.owner) == other.key(),
        constraint = what != 6 || COption::Some(other.key()) != vault.delegate,
    )]
    pub vault: Account<'info, TokenAccount>,
    /// CHECK: any
    pub other: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Held<'info> {
    #[account(has_one = mint, has_one = owner @ Wrong::Owner)]
    pub vault: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    /// CHECK: its key
    pub owner: UncheckedAccount<'info>,
}
#[error_code]
pub enum Wrong { Owner }

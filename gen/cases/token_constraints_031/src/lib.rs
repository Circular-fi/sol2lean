//! The constraints on token accounts and mints, against accounts and against stored keys; the
//! `init` of a token account, of a mint, and of an account without a type.
use anchor_lang::{prelude::*, system_program};
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod token_constraints_031 {
    use super::*;
    pub fn stored(_ctx: Context<Stored>) -> Result<()> { Ok(()) }
    pub fn classic(_ctx: Context<Classic>) -> Result<()> { Ok(()) }
    pub fn mints(_ctx: Context<Mints>, _decimals: u8) -> Result<()> { Ok(()) }
    pub fn opened(_ctx: Context<Opened>) -> Result<()> { Ok(()) }
    pub fn new_mint(_ctx: Context<NewMint>, _decimals: u8) -> Result<()> { Ok(()) }
    pub fn plain_mint(_ctx: Context<PlainMint>) -> Result<()> { Ok(()) }
    pub fn need_mint(_ctx: Context<NeedMint>, _decimals: u8) -> Result<()> { Ok(()) }
    pub fn new_token(_ctx: Context<NewToken>) -> Result<()> { Ok(()) }
    pub fn need_token(_ctx: Context<NeedToken>) -> Result<()> { Ok(()) }
    pub fn slots(_ctx: Context<Slots>, _space: u16) -> Result<()> { Ok(()) }
    pub fn need_slot(_ctx: Context<NeedSlot>, _space: u16) -> Result<()> { Ok(()) }
}
#[account]
#[derive(InitSpace)]
pub struct Config {
    pub decimals: u8,
    pub mint: Pubkey,
    pub authority: Pubkey,
    pub program: Pubkey,
}
pub const DECIMALS: u8 = 6;
#[derive(Accounts)]
pub struct Stored<'info> {
    pub config: Account<'info, Config>,
    #[account(token::mint = config.mint, token::authority = config.authority, token::token_program = config.program)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        associated_token::mint = config.mint,
        associated_token::authority = config.authority,
        associated_token::token_program = config.program,
    )]
    pub ata: InterfaceAccount<'info, TokenAccount>,
}
pub mod classic {
    use super::*;
    use anchor_spl::token::{Mint, TokenAccount};
    #[derive(Accounts)]
    pub struct Classic<'info> {
        pub config: Account<'info, Config>,
        #[account(associated_token::mint = config.mint, associated_token::authority = config.authority)]
        pub ata: Account<'info, TokenAccount>,
        #[account(token::mint = config.mint)]
        pub a: Account<'info, TokenAccount>,
        #[account(token::authority = config.authority)]
        pub b: Account<'info, TokenAccount>,
        #[account(mint::decimals = config.decimals, mint::authority = config)]
        pub mint: Account<'info, Mint>,
    }
}
pub use classic::*;
#[derive(Accounts)]
#[instruction(decimals: u8)]
pub struct Mints<'info> {
    pub config: Account<'info, Config>,
    /// CHECK: a key
    pub authority: UncheckedAccount<'info>,
    #[account(
        mint::token_program = token_program,
        mint::freeze_authority = config.authority,
        mint::authority = authority,
        mint::decimals = decimals,
    )]
    pub a: InterfaceAccount<'info, Mint>,
    #[account(mint::decimals = DECIMALS)]
    pub b: Option<InterfaceAccount<'info, Mint>>,
    pub token_program: Interface<'info, TokenInterface>,
}
#[derive(Accounts)]
pub struct Opened<'info> {
    /// CHECK: a key
    pub owner: Option<UncheckedAccount<'info>>,
    pub mint: Option<InterfaceAccount<'info, Mint>>,
    #[account(token::authority = owner.as_ref().unwrap(), token::mint = mint.as_ref().unwrap())]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(token::authority = owner, token::mint = mint)]
    pub other: Option<InterfaceAccount<'info, TokenAccount>>,
}
#[derive(Accounts)]
#[instruction(decimals: u8)]
pub struct NewMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub config: Account<'info, Config>,
    #[account(
        init, payer = payer, seeds = [b"mint"], bump,
        mint::decimals = decimals, mint::authority = config, mint::freeze_authority = payer, mint::token_program = program,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct PlainMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init_if_needed, payer = payer, seeds = [b"mint"], bump, mint::decimals = 6, mint::authority = payer)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub other_program: Interface<'info, TokenInterface>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(decimals: u8)]
pub struct NeedMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub config: Account<'info, Config>,
    #[account(
        init_if_needed, payer = payer, seeds = [b"mint"], bump,
        mint::decimals = decimals, mint::authority = config.authority, mint::freeze_authority = config,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct NewToken<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init, payer = payer, seeds = [b"vault"], bump,
        token::mint = mint, token::authority = vault, token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct NeedToken<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(init_if_needed, payer = payer, seeds = [b"vault"], bump, token::mint = mint, token::authority = payer)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub other_program: Interface<'info, TokenInterface>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(space: u16)]
pub struct Slots<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub config: Account<'info, Config>,
    /// CHECK: created here
    #[account(init, payer = payer, space = space as usize, seeds = [b"a"], bump)]
    pub a: UncheckedAccount<'info>,
    /// CHECK: created here
    #[account(init, payer = payer, space = 0, owner = system_program::ID, seeds = [b"b"], bump)]
    pub b: AccountInfo<'info>,
    /// CHECK: created here
    #[account(init, payer = payer, space = 9, owner = config.program, seeds = [b"c"], bump)]
    pub c: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(space: u16)]
pub struct NeedSlot<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub config: Account<'info, Config>,
    /// CHECK: created here
    #[account(init_if_needed, payer = payer, space = space as usize, seeds = [b"a"], bump)]
    pub a: UncheckedAccount<'info>,
    /// CHECK: created here
    #[account(init_if_needed, payer = payer, space = 9, owner = config.program, seeds = [b"c"], bump)]
    pub c: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

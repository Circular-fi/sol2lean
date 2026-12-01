//! The IDL instructions of Anchor 0.27–0.32, as a program model for tools/s2l_gen.py: the
//! account structs verbatim from anchor-syn 0.30.1 `codegen/program/idl.rs` (identical in
//! 0.27–0.29, and in 0.32.3 but for `resize`), one instruction per `IdlInstruction` variant, in variant order.
//! The handler bodies are in the generator (`IDL_HANDLERS`): see `Idl.lean` of each program.
use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

pub const ERASED_AUTHORITY: Pubkey = Pubkey::new_from_array([0u8; 32]);

#[program]
pub mod anchor_idl {
    use super::*;
    // IdlInstruction::Create { data_len }
    pub fn idl_create_account(ctx: Context<IdlCreateAccounts>, data_len: u64) -> Result<()> { Ok(()) }
    // IdlInstruction::CreateBuffer
    pub fn idl_create_buffer(ctx: Context<IdlCreateBuffer>) -> Result<()> { Ok(()) }
    // IdlInstruction::Write { data }
    pub fn idl_write(ctx: Context<IdlAccounts>, data: Vec<u8>) -> Result<()> { Ok(()) }
    // IdlInstruction::SetBuffer
    pub fn idl_set_buffer(ctx: Context<IdlSetBuffer>) -> Result<()> { Ok(()) }
    // IdlInstruction::SetAuthority { new_authority }
    pub fn idl_set_authority(ctx: Context<IdlAccounts>, new_authority: Pubkey) -> Result<()> { Ok(()) }
    // IdlInstruction::Close
    pub fn idl_close_account(ctx: Context<IdlCloseAccount>) -> Result<()> { Ok(()) }
    // IdlInstruction::Resize { data_len }
    pub fn idl_resize_account(ctx: Context<IdlResizeAccount>, data_len: u64) -> Result<()> { Ok(()) }
}

#[account("internal")]
#[derive(Debug)]
pub struct IdlAccount {
    // Address that can modify the IDL.
    pub authority: Pubkey,
    // Length of compressed idl bytes.
    pub data_len: u32,
    // Followed by compressed idl bytes.
}

// Accounts for the Create instruction.
#[derive(Accounts)]
pub struct IdlCreateAccounts<'info> {
    // Payer of the transaction.
    #[account(signer)]
    pub from: AccountInfo<'info>,
    // The deterministically defined "state" account being created via
    // `create_account_with_seed`.
    #[account(mut)]
    pub to: AccountInfo<'info>,
    // The program-derived-address signing off on the account creation.
    // Seeds = &[] + bump seed.
    #[account(seeds = [], bump)]
    pub base: AccountInfo<'info>,
    // The system program.
    pub system_program: Program<'info, System>,
    // The program whose state is being constructed.
    #[account(executable)]
    pub program: AccountInfo<'info>,
}

// Accounts for Idl instructions.
#[derive(Accounts)]
pub struct IdlAccounts<'info> {
    #[account(mut, has_one = authority)]
    pub idl: Account<'info, IdlAccount>,
    #[account(constraint = authority.key != &ERASED_AUTHORITY)]
    pub authority: Signer<'info>,
}

// Accounts for resize account instruction
#[derive(Accounts)]
pub struct IdlResizeAccount<'info> {
    #[account(mut, has_one = authority)]
    pub idl: Account<'info, IdlAccount>,
    #[account(mut, constraint = authority.key != &ERASED_AUTHORITY)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

// Accounts for creating an idl buffer.
#[derive(Accounts)]
pub struct IdlCreateBuffer<'info> {
    #[account(zero)]
    pub buffer: Account<'info, IdlAccount>,
    #[account(constraint = authority.key != &ERASED_AUTHORITY)]
    pub authority: Signer<'info>,
}

// Accounts for upgrading the canonical IdlAccount with the buffer.
#[derive(Accounts)]
pub struct IdlSetBuffer<'info> {
    // The buffer with the new idl data.
    #[account(mut, constraint = buffer.authority == idl.authority)]
    pub buffer: Account<'info, IdlAccount>,
    // The idl account to be updated with the buffer's data.
    #[account(mut, has_one = authority)]
    pub idl: Account<'info, IdlAccount>,
    #[account(constraint = authority.key != &ERASED_AUTHORITY)]
    pub authority: Signer<'info>,
}

// Accounts for closing the canonical Idl buffer.
#[derive(Accounts)]
pub struct IdlCloseAccount<'info> {
    #[account(mut, has_one = authority, close = sol_destination)]
    pub account: Account<'info, IdlAccount>,
    #[account(constraint = authority.key != &ERASED_AUTHORITY)]
    pub authority: Signer<'info>,
    #[account(mut)]
    pub sol_destination: AccountInfo<'info>,
}

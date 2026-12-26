//! Constants of Solana's crates, `__program_id`, and `#[max_len(32 * 4)]`: before Anchor 1.1 its macro takes the numbers and
//! the names one by one, so it is 32.
use anchor_lang::prelude::*;
use {solana_hash::HASH_BYTES, solana_native_token::*, solana_secp256k1_recover::SECP256K1_PUBLIC_KEY_LENGTH};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const N: usize = 5;
#[program]
pub mod named_values_032 {
    use super::*;
    pub fn make(_ctx: Context<Make>) -> Result<()> { Ok(()) }
    pub fn read(_ctx: Context<Read>, _a: u64, _b: [u8; HASH_BYTES]) -> Result<()> { Ok(()) }
}
#[account]
#[derive(InitSpace)]
pub struct Held { #[max_len(32 * 4)] pub a: Vec<u8>, #[max_len(N + 1)] pub b: String, #[max_len(2, 3 + 4)] pub c: Vec<Vec<u16>>, pub d: [u8; HASH_BYTES] }
#[account]
pub struct Signers { pub keys: Vec<[u8; SECP256K1_PUBLIC_KEY_LENGTH]>, pub hash: [u8; HASH_BYTES] }
#[derive(Accounts)]
pub struct Make<'info> {
    #[account(init, payer = payer, space = 8 + Held::INIT_SPACE, seeds = [b"held"], bump)]
    pub held: Account<'info, Held>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(a: u64, b: [u8; HASH_BYTES])]
pub struct Read<'info> {
    #[account(
        constraint = signers.hash == b,
        constraint = signers.keys.len() * SECP256K1_PUBLIC_KEY_LENGTH == 128,
        constraint = a == 2 * LAMPORTS_PER_SOL + anchor_lang::solana_program::pubkey::MAX_SEED_LEN as u64,
    )]
    pub signers: Account<'info, Signers>,
    /// CHECK: its owner
    #[account(constraint = who.owner == __program_id)]
    pub who: UncheckedAccount<'info>,
}

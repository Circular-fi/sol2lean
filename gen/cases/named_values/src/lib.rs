//! Values the program names without saying them: constants of Solana's crates, enums that no account holds,
//! names that `use` changes, types that derive Borsh's own traits.
use anchor_lang::prelude::*;
use anchor_lang::prelude::borsh::{BorshDeserialize, BorshSerialize};
use anchor_lang::solana_program::pubkey::{MAX_SEED_LEN, PUBKEY_BYTES};
use common::{Level, Tag, Text};
use early::{Kind as OldKind, LIMIT as OLD_LIMIT, fits as fitted};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");

pub const RENT: Pubkey = Pubkey::from_str_const("SysvarRent111111111111111111111111111111111");
pub mod early {
    pub const LIMIT: u64 = 10;
    pub enum Kind { First, Second }
    pub fn fits(n: u64) -> bool { n <= LIMIT }
}
pub mod late {
    pub const LIMIT: u64 = 20;
    pub fn fits(n: u64) -> bool { n >= LIMIT }
}
/// Only its numbers are used.
#[derive(Clone, Copy)]
pub enum Mode { Slow, Fast }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, PartialOrd, InitSpace)]
pub enum Stage { New, Ready, Running, Done }
#[derive(BorshSerialize, BorshDeserialize, Clone, Copy, PartialEq, InitSpace)]
#[borsh(crate = "anchor_lang::prelude::borsh")]
pub struct Hash(pub [u8; PUBKEY_BYTES]);
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub struct Pair { pub hash: Hash, pub n: u64, pub stage: Stage, pub name: String, pub on: bool, pub cap: Option<u64> }

#[account]
pub struct State { pub mode: u8, pub stage: Stage, pub least: Stage, pub hash: Hash, pub other: Hash, pub one: Pair, pub two: Pair, pub hashes: Vec<Hash>, pub keys: Vec<Pubkey>, pub tags: Vec<Tag>, pub texts: Vec<Text> }
#[account]
#[derive(InitSpace)]
pub struct Held { #[max_len(2)] pub texts: Vec<Text>, pub one: Text, pub hash: Hash, pub stage: Stage }

fn bytes_of(keys: &[Pubkey], tags: &[Tag], more: &[u16]) -> usize {
    std::mem::size_of_val(keys) + std::mem::size_of_val(tags) + core::mem::size_of_val(more)
}
fn vault(of: &Pubkey) -> Pubkey {
    let (address, _) = Pubkey::find_program_address(&[b"vault", of.as_ref()], &crate::ID);
    address
}
type Small = u8;
fn twice(n: Small) -> Small { n * 2 }

#[program]
pub mod named_values {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _a: u64, _b: [u8; PUBKEY_BYTES]) -> Result<()> { Ok(()) }
    pub fn make(_ctx: Context<Make>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(what: u8, a: u64, b: [u8; PUBKEY_BYTES])]
pub struct Go<'info> {
    #[account(
        constraint = what != 0 || state.mode == Mode::Fast as u8,
        constraint = what != 1 || a == Level::Low as u64 + Level::High as u64 * 100 + Level::Higher as u64 * 10_000 + Level::Top as u64 * 1_000_000,
        constraint = what != 2 || state.stage >= Stage::Ready,
        constraint = what != 3 || state.stage < state.least,
        constraint = what != 4 || state.hash == state.other,
        constraint = what != 5 || state.one != state.two,
        constraint = what != 6 || state.hashes.contains(&state.hash),
        constraint = what != 7 || state.hashes.iter().any(|x| *x == state.hash && x.0[0] as u64 == a),
        constraint = what != 8 || state.one.hash != state.two.hash,
        constraint = what != 9 || a as usize == MAX_SEED_LEN + PUBKEY_BYTES * 2 + anchor_lang::solana_program::pubkey::MAX_SEEDS,
        constraint = what != 10 || who.key() == RENT,
        constraint = what != 11 || state.one.stage as u64 == a,
        constraint = what != 12 || who.key() == Pubkey::from(b),
        constraint = what != 13 || who.key() == Pubkey::new_from_array(b),
        constraint = what != 14 || vault(&crate::ID) == who.key(),
        constraint = what != 15 || bytes_of(&state.keys, &state.tags, &[]) as u64 == a,
        constraint = what != 16 || a <= OLD_LIMIT && a != OldKind::Second as u64,
        constraint = what != 17 || fitted(a),
        constraint = what != 18 || Text::sizes(&state.texts) as u64 == a,
        constraint = what != 19 || twice(3) as u64 == a,
        constraint = what != 20 || state.stage <= Stage::Ready || state.stage > Stage::Running,
        constraint = what != 21 || state.texts.iter().any(|t| t.size() as u64 == a),
    )]
    pub state: Account<'info, State>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Make<'info> {
    #[account(init, payer = payer, space = 8 + Held::INIT_SPACE, seeds = [b"held"], bump)]
    pub held: Account<'info, Held>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

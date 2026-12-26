//! The methods that a type has from a trait, or from what it dereferences to.
use anchor_lang::prelude::*;
use common::{program::BaseProgram, Bytes32, Kind, Named, Normal, Tagged, Theirs, Two, Versioned};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[account]
pub struct State { pub version: u8, pub hash: Bytes32, pub tagged: Tagged, pub two: Two, pub kind: Kind, pub who: Pubkey, pub at: Slot }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Slot(pub u64);
impl std::ops::Deref for Slot { type Target = u64; fn deref(&self) -> &u64 { &self.0 } }
impl Versioned for State {
    const MAX: u8 = 5;
    const LEAST: u8 = 2;
    fn version(&self) -> u8 { self.version }
}
trait Owned2 { fn is_of(&self, who: &Pubkey) -> bool; fn is_mine(&self) -> bool { self.is_of(&crate::ID) } }
impl Owned2 for State { fn is_of(&self, who: &Pubkey) -> bool { self.who.normal() == *who } }
#[program]
pub mod trait_methods {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _hash: Bytes32, _a: u64) -> Result<()> { Ok(()) }
    pub fn seeds(_ctx: Context<Seeds>, _hash: Bytes32, _tagged: Tagged, _two: Two, _kind: Kind, _to: Pubkey) -> Result<()> { Ok(()) }
    pub fn theirs(_ctx: Context<OfTheirs>, _hash: Bytes32) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(what: u8, hash: Bytes32, a: u64)]
pub struct Go<'info> {
    #[account(
        constraint = what != 0 || state.is_latest(),
        constraint = what != 1 || state.is_known(),
        constraint = what != 2 || state.is_of(&who.key()),
        constraint = what != 3 || state.is_mine(),
        constraint = what != 4 || state.hash[..] == hash[..],
        constraint = what != 5 || state.hash.as_ref() == who.key().as_ref(),
        constraint = what != 6 || state.hash[a as usize] == 7,
        constraint = what != 7 || state.hash.iter().any(|x| *x as u64 == a),
        constraint = what != 8 || state.tagged.code() == a,
        constraint = what != 9 || state.kind.code() == a,
        constraint = what != 10 || state.tagged.as_ref() == hash.as_ref(),
        constraint = what != 11 || state.two[..] == (a as u32).to_le_bytes(),
        constraint = what != 12 || state.two.as_ref() == (a as u32).to_le_bytes(),
        constraint = what != 13 || who.key().normal() == state.who,
        constraint = what != 14 || state.version >= State::LEAST && Theirs::MAX as u64 == a,
        constraint = what != 15 || state.at.saturating_sub(5) == a,
        constraint = what != 16 || state.hash.len() as u64 + state.tagged.len() as u64 == a,
        constraint = what != 17 || state.tagged.label() == b"tagged" && state.kind.label() == b"far",
        constraint = what != 18 || state.hash.contains(&(a as u8)),
        constraint = what != 19 || state.kind.as_bytes().len() as u64 == a,
    )]
    pub state: Account<'info, State>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(hash: Bytes32, tagged: Tagged, two: Two, kind: Kind, to: Pubkey)]
pub struct Seeds<'info> {
    /// CHECK: its address
    #[account(seeds = [hash.as_ref(), &tagged[..]], bump)]
    pub a: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(seeds = [two.as_ref(), &two[..], kind.as_bytes(), Kind::Far.as_bytes()], bump)]
    pub b: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(seeds = [to.normal().as_ref(), kind.label(), tagged.label()], bump)]
    pub c: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = BaseProgram::id())]
    pub d: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(hash: Bytes32)]
pub struct OfTheirs<'info> {
    #[account(seeds = [hash.as_ref()], bump, seeds::program = common::ID, constraint = theirs.is_latest(), constraint = theirs.id.as_ref() == hash.as_ref())]
    pub theirs: Account<'info, Theirs>,
}

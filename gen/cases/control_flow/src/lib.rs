//! What a constraint computes with functions of the program, `if`, `match`, `let`, closures and enums.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
const FLOOR: u64 = 3;
#[error_code]
pub enum Oops { Small, Closed, NoKey }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum Phase { Open, Paused, Closed }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum Rule { Free, Min(u64), Range { lo: u16, hi: u64 }, Only(bool, Option<Pubkey>), Both(Phase, u32) }
#[account]
pub struct State { pub phase: Phase, pub rule: Rule, pub n: u64, pub cap: Option<u64>, pub next: Option<Pubkey> }
#[account(zero_copy)]
pub struct Pool { pub n: u64, pub to: Pubkey }
impl Phase {
    pub fn runs(&self) -> bool { matches!(self, Phase::Open | Self::Paused) }
    pub fn weight(self) -> u64 {
        match self { Phase::Open => 1, Phase::Paused => 10, _ => 100 }
    }
    pub fn sure(self) -> u64 {
        match self { Phase::Open => 1, _ => panic!("not open") }
    }
    pub fn space(self) -> usize { 8 + if self == Phase::Open { 90 } else { 100 } }
}
impl Rule {
    fn allows(&self, n: u64, who: &Pubkey) -> bool {
        match self {
            Rule::Free => true,
            Rule::Min(low) => n >= *low,
            Rule::Range { lo, hi } if *lo == 7 => n == *hi,
            Rule::Range { lo, hi } => (u64::from(*lo)..*hi).contains(&n),
            Rule::Only(true, Some(k)) => k == who,
            Rule::Only(on, k) => !on && k.is_none(),
            Rule::Both(phase, x) => phase.weight() == *x as u64,
        }
    }
}
impl State {
    fn limit(&self) -> u64 {
        if self.cap.is_some() { self.cap.unwrap() } else if self.n > 100 { 100 } else { FLOOR }
    }
    fn check(&self, n: u64) -> Result<bool> {
        require!(n > FLOOR, Oops::Small);
        if n == 50 {
            return Ok(false);
        }
        let room = self.limit() - n;
        if self.phase == Phase::Closed {
            return Err(error!(Oops::Closed));
        }
        Ok(room > 5)
    }
    fn next_or(&self, other: Pubkey) -> Pubkey {
        let Some(k) = self.next else { return other; };
        k
    }
    fn needs(&self) -> Result<Pubkey> {
        let k = self.next.ok_or(Oops::NoKey)?;
        Ok(k)
    }
    fn twice(&self) -> u64 {
        let low = match &self.rule { Rule::Min(x) => *x, _ => return 1000 };
        low * 2
    }
    fn split(&self) -> (u64, bool) { (self.n / 2, self.n % 2 == 1) }
}
impl Pool {
    fn above(&self, x: u64) -> bool { self.n > x }
}
// their names are those of accounts and arguments too
fn same(k: Pubkey, other: Pubkey) -> bool {
    let owner = other;
    k == owner
}
fn among(some: Option<Pubkey>, k: Pubkey) -> bool { some.map_or(false, |owner| owner == k) }
fn percent(n: u8) -> bool { n * 100 > 50 }
#[program]
pub mod control_flow {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _n: u64) -> Result<()> { Ok(()) }
    pub fn pool(_ctx: Context<ReadPool>, _n: u64) -> Result<()> { Ok(()) }
    pub fn maybe(_ctx: Context<Maybe>, _what: u8, _n: u64) -> Result<()> { Ok(()) }
    pub fn address(_ctx: Context<Addressed>, _bump: u8) -> Result<()> { Ok(()) }
    pub fn make(_ctx: Context<Make>, _phase: Phase) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(what: u8, n: u64)]
pub struct Go<'info> {
    #[account(
        constraint = what != 0 || state.rule.allows(n, &who.key()),
        constraint = what != 1 || state.check(n)?,
        constraint = what != 2 || state.limit() == n && State::limit(&state) == n,
        constraint = what != 3 || state.phase.runs(),
        constraint = what != 4 || state.phase.weight() == n,
        constraint = what != 5 || state.next_or(who.key()) == owner.key(),
        constraint = what != 6 || same(owner.key(), who.key()),
        constraint = what != 7 || among(state.next, owner.key()),
        constraint = what != 8 || state.next.map_or(n == 0, |k| k == who.key()),
        constraint = what != 9 || state.next.is_some_and(|k| k == who.key()) || state.next.is_none_or(|k| k == owner.key()),
        constraint = what != 10 || state.cap.map(|c| c + 1).unwrap_or(n) == n,
        constraint = what != 11 || state.cap.and_then(|c| c.checked_sub(5)).unwrap_or_else(|| 77) == n,
        constraint = what != 12 || state.next.ok_or(Oops::NoKey)? == who.key(),
        constraint = what != 13 || state.cap.ok_or_else(|| Oops::NoKey)? == n,
        constraint = what != 14 || { let (half, odd) = state.split(); if odd { half == n } else { half + 1 == n } },
        constraint = what != 15 || match (state.phase, state.cap) { (Phase::Open, Some(c)) => c == n, (Phase::Open, None) => n == 0, (_, Some(c)) if c > 10 => n == 1, _ => n == 2 },
        constraint = what != 16 || state.phase as u64 == n && Phase::Closed as u64 != n,
        constraint = what != 17 || match n { 0 | 1 => true, 2 => state.phase == Phase::Open, FLOOR => state.phase != Phase::Open, _ => false },
        constraint = what != 18 || state.rule == Rule::Free || Rule::Free != state.rule && n == 1,
        constraint = what != 19 || if let Rule::Min(x) = state.rule { x == n } else { n == 9 },
        constraint = what != 20 || matches!(state.next, Some(k) if k == who.key()),
        constraint = what != 21 || state.next == if n == 1 { None } else { Some(who.key()) },
        constraint = what != 22 || state.needs()? == who.key(),
        constraint = what != 23 || state.twice() == n,
        constraint = what != 24 || state.phase.sure() == n,
        constraint = what != 25 || percent(n as u8),
        constraint = what != 26 || state.cap.map_or(state.n - 1, |c| c) == n,
        constraint = what != 27 || state.cap.map_or(false, |n| n == state.n),
    )]
    pub state: Account<'info, State>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
    /// CHECK: any
    pub owner: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(n: u64)]
pub struct ReadPool<'info> {
    #[account(constraint = pool.load()?.above(n))]
    pub pool: AccountLoader<'info, Pool>,
}
#[derive(Accounts)]
#[instruction(what: u8, n: u64)]
pub struct Maybe<'info> {
    pub other: Option<Account<'info, State>>,
    #[account(
        constraint = what != 0 || other.as_ref().map_or(n == 3, |o| o.n == state.n),
        constraint = what != 1 || match &other { Some(o) => o.phase == state.phase && o.limit() == n, None => n == 5 },
        constraint = what != 2 || if let Some(o) = other.as_ref() { o.next_or(crate::ID) == crate::ID } else { state.n == n },
        constraint = what != 3 || other.as_ref().is_some_and(|o| o.n > n),
    )]
    pub state: Account<'info, State>,
}
#[derive(Accounts)]
#[instruction(bump: u8)]
pub struct Addressed<'info> {
    pub state: Account<'info, State>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(seeds = [b"at", &[state.phase as u8], state.next_or(who.key()).as_ref()], bump = bump)]
    pub at: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = if state.n > 5 { who.key() } else { state.needs()? } @ Oops::Small)]
    pub to: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(phase: Phase)]
pub struct Make<'info> {
    #[account(init, payer = payer, space = phase.space(), seeds = [b"new"], bump)]
    pub made: Account<'info, State2>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[account]
pub struct State2 { pub n: u64 }

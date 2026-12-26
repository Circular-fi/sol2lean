//! `contains`, `any`, `all`, `sum`, `get`, … on the arrays and the vectors that a constraint reads.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum Mode { On, Off }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Mark { pub who: Pubkey, pub n: u16, pub on: bool }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Remote { pub address: Vec<u8> }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Row { pub tags: Vec<u16>, pub cap: Option<u32>, pub mark: Mark, pub names: Vec<u8> }
#[account]
pub struct State {
    pub keys: Vec<Pubkey>, pub nums: Vec<u64>, pub small: [i16; 4], pub marks: Vec<Mark>, pub names: Vec<String>, pub remote: Vec<Remote>,
    pub bytes: Vec<u8>, pub modes: Vec<Mode>, pub rows: Vec<Row>, pub caps: Vec<Option<u64>>, pub grid: Vec<[u8; 4]>,
}
#[account]
pub struct Names { pub names: Vec<String> }
#[account(zero_copy)]
pub struct Pool { pub slots: [u64; 4], pub owners: [Pubkey; 2] }
impl Remote {
    pub fn space(&self) -> usize { 4 + self.address.len() }
}
impl State {
    fn apart(&self, n: u64) -> bool { self.nums.iter().any(|x| self.nums.iter().any(|y| *y == *x + n)) }
    fn listed(&self, who: &Pubkey) -> Result<()> {
        require!(self.keys.contains(who), Oops::Unknown);
        Ok(())
    }
}
#[error_code]
pub enum Oops { Unknown }
#[program]
pub mod vectors {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _a: u64) -> Result<()> { Ok(()) }
    pub fn pool(_ctx: Context<ReadPool>, _what: u8, _a: u64) -> Result<()> { Ok(()) }
    pub fn make(_ctx: Context<Make>, _names: Vec<String>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(what: u8, a: u64)]
pub struct Go<'info> {
    #[account(
        constraint = what != 0 || state.keys.contains(&who.key()),
        constraint = what != 1 || state.keys.iter().any(|x| *x == who.key()),
        constraint = what != 2 || state.nums.iter().all(|x| *x > a),
        constraint = what != 3 || state.nums.iter().any(|&x| x == a),
        constraint = what != 4 || state.nums.iter().sum::<u64>() == a,
        constraint = what != 5 || state.nums.iter().filter(|x| **x > a).count() == 2,
        constraint = what != 6 || state.small.iter().all(|x| *x >= -3) && state.small.contains(&-3),
        constraint = what != 7 || state.marks.iter().any(|m| m.who == who.key() && m.n as u64 > a && m.on),
        constraint = what != 8 || state.marks.iter().map(|m| m.n as u64).sum::<u64>() == a,
        constraint = what != 9 || state.names.iter().any(|x| *x == "bob"),
        constraint = what != 10 || state.remote.iter().map(Remote::space).sum::<usize>() as u64 == a,
        constraint = what != 11 || state.names.iter().map(|x| 4 + x.len()).sum::<usize>() as u64 == a,
        constraint = what != 12 || state.bytes.contains(&(a as u8)),
        constraint = what != 13 || state.modes.contains(&Mode::Off),
        constraint = what != 14 || state.keys.first() == Some(&who.key()),
        constraint = what != 15 || state.nums.last().map_or(a == 0, |x| *x == a),
        constraint = what != 16 || state.nums.get(a as usize).is_some_and(|x| *x == 7),
        constraint = what != 17 || state.keys.is_empty() && state.nums.len() as u64 == a,
        constraint = what != 18 || state.marks[a as usize].who == who.key(),
        constraint = what != 19 || state.keys.iter().filter(|x| **x != owner.key()).any(|x| *x == who.key()),
        constraint = what != 20 || state.apart(a),
        constraint = what != 21 || state.small.iter().map(|x| if *x < 0 { 1u64 } else { 2 }).sum::<u64>() == a,
        constraint = what != 22 || state.rows.iter().any(|r| r.mark.who == who.key() && r.tags.len() as u64 == a && r.names.contains(&9)),
        constraint = what != 23 || state.keys.iter().all(|x| state.nums.contains(&a) || *x == who.key()),
        constraint = what != 24 || state.caps.contains(&Some(a)) && !state.caps.contains(&None),
        constraint = what != 25 || state.grid.contains(&[1, 2, 3, 4]),
        constraint = what != 26 || state.rows.iter().all(|r| r.cap.map_or(a == 0, |c| c as u64 == a) && r.mark.n == 6),
        constraint = what != 27 || { state.listed(&who.key())?; true },
    )]
    pub state: Account<'info, State>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
    /// CHECK: any
    pub owner: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(what: u8, a: u64)]
pub struct ReadPool<'info> {
    #[account(
        constraint = what != 0 || pool.load()?.slots.iter().any(|x| *x == a),
        constraint = what != 1 || pool.load()?.owners.contains(&who.key()),
        constraint = what != 2 || pool.load()?.slots.iter().sum::<u64>() == a,
    )]
    pub pool: AccountLoader<'info, Pool>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(names: Vec<String>)]
pub struct Make<'info> {
    #[account(init, payer = payer, space = 8 + 4 + names.iter().map(|x| 4 + x.len()).sum::<usize>(), seeds = [b"new"], bump)]
    pub made: Account<'info, Names>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

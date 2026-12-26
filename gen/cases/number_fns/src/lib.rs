//! `min`, `saturating_sub`, `checked_add`, `try_from`, bit operations, ranges and elements in the constraints.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[error_code]
pub enum Oops { Big, Low }
#[account]
pub struct State { pub arr: [u16; 3], pub keys: [Pubkey; 2], pub bytes: [u8; 4], pub list: Vec<i32>, pub names: Vec<Pubkey>, pub flags: Vec<bool> }
const BIT: u64 = 1 << 40;
const LAST: usize = 2;
#[program]
pub mod number_fns {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _a: u64, _b: u64, _r: u64) -> Result<()> { Ok(()) }
    pub fn at(_ctx: Context<At>, _what: u8, _i: u64, _r: i64) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(what: u8, a: u64, b: u64, r: u64)]
pub struct Go<'info> {
    /// CHECK: the constraints read the arguments
    #[account(
        constraint = what != 0 || a.min(b) == r,
        constraint = what != 1 || a.max(b) == r,
        constraint = what != 2 || (a as i64).min(b as i64) as u64 == r,
        constraint = what != 3 || (a as i64).max(b as i64) as u64 == r,
        constraint = what != 4 || std::cmp::max(a, 7) == r && core::cmp::min(7, b) == r,
        constraint = what != 5 || a.saturating_sub(b) == r,
        constraint = what != 6 || a.saturating_add(b) == r,
        constraint = what != 7 || a.saturating_mul(b) == r,
        constraint = what != 8 || (a as u32).saturating_sub(b as u32) as u64 == r,
        constraint = what != 9 || (a as u32).saturating_add(b as u32) as u64 == r,
        constraint = what != 10 || (a as u8).saturating_mul(b as u8) as u64 == r,
        constraint = what != 11 || a.checked_add(b).map_or(r == 0, |x| x == r),
        constraint = what != 12 || a.checked_sub(b).map_or(r == 0, |x| x == r),
        constraint = what != 13 || a.checked_mul(b).map_or(r == 0, |x| x == r),
        constraint = what != 14 || a.checked_div(b).map_or(r == 0, |x| x == r),
        constraint = what != 15 || a.checked_rem(b).map_or(r == 0, |x| x == r),
        constraint = what != 16 || (a as u16).checked_mul(b as u16).map_or(r == 0, |x| x as u64 == r),
        constraint = what != 17 || (a as u8).checked_add(b as u8).is_none(),
        constraint = what != 18 || a.checked_sub(b).unwrap() == r,
        constraint = what != 19 || a.checked_sub(b).ok_or(Oops::Low)? == r,
        constraint = what != 20 || a.checked_add(b) == Some(r),
        constraint = what != 21 || u8::try_from(a).unwrap_or(9) as u64 == r,
        constraint = what != 22 || i64::try_from(a).unwrap() as u64 == r,
        constraint = what != 23 || u32::try_from(a).map_err(|_| Oops::Big)? as u64 == r,
        constraint = what != 24 || u64::from(a as u8) == r && u64::from(b > 3) == 1,
        constraint = what != 25 || u128::from(a) * u128::from(b) / 1_000 == u128::from(r),
        constraint = what != 26 || a & b == r,
        constraint = what != 27 || a | b == r,
        constraint = what != 28 || a ^ b == r,
        constraint = what != 29 || a >> 3 == r && b << 60 == r << 60,
        constraint = what != 30 || ((a as u8) << 3) as u64 == r && ((b as u32) >> 31) == 1,
        constraint = what != 31 || a & BIT != 0 && a & (1 << 2) == 0,
        constraint = what != 32 || (1..=9).contains(&a) && (b..100).contains(&r),
        constraint = what != 33 || (a > 1) & (b > 1) | (r == 0) && (a > 5) ^ (b > 5),
        constraint = what != 34 || if a > 5 { a } else { b } + 1 == r,
        constraint = what != 35 || (a % 10).min(b % 10) + 1 == r,
    )]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(what: u8, i: u64, r: i64)]
pub struct At<'info> {
    #[account(
        constraint = what != 0 || state.arr[i as usize] as i64 == r,
        constraint = what != 1 || state.arr[LAST] as i64 == r && state.arr[0] == 1,
        constraint = what != 2 || state.keys[i as usize] == who.key(),
        constraint = what != 3 || state.bytes[i as usize] as i64 == r,
        constraint = what != 4 || state.list[i as usize] as i64 == r,
        constraint = what != 5 || state.names[i as usize] == who.key(),
        constraint = what != 6 || state.flags[i as usize] && state.flags.len() == 3,
        constraint = what != 7 || state.list[state.list.len() - 1] as i64 == r,
    )]
    pub state: Account<'info, State>,
    /// CHECK: any
    pub who: UncheckedAccount<'info>,
}

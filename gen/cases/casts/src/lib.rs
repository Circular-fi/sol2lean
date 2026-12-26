//! `as` between integers: a narrower one takes the low bits, a wider one the sign of what it was.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod casts {
    use super::*;
    pub fn cast(_ctx: Context<Cast>, _x: i128, _kind: u8, _to: i128) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(x: i128, kind: u8, to: i128)]
pub struct Cast<'info> {
    /// CHECK: any
    #[account(
        constraint = kind != 0 || x as u8 as i128 == to,
        constraint = kind != 1 || x as i8 as i128 == to,
        constraint = kind != 2 || x as u16 as i128 == to,
        constraint = kind != 3 || x as i16 as i128 == to,
        constraint = kind != 4 || x as u32 as i128 == to,
        constraint = kind != 5 || x as i32 as i128 == to,
        constraint = kind != 6 || x as u64 as i128 == to,
        constraint = kind != 7 || x as i64 as i128 == to,
        constraint = kind != 8 || x as u128 as i128 == to,
        constraint = kind != 9 || x as i64 as u32 as i128 == to,
        constraint = kind != 10 || x as i64 as u128 as i128 == to,
        constraint = kind != 11 || x as u64 as i32 as i128 == to,
        constraint = kind != 12 || x as i16 as u64 as i128 == to,
        constraint = kind != 13 || x as i8 as u16 as i128 == to,
        constraint = kind != 14 || x as i32 as i8 as i128 == to,
        constraint = kind != 15 || (x > 5) as i128 == to,
        constraint = kind != 16 || (x as i8) < 0 && -7i8 as i128 == to,
        constraint = kind != 17 || (x as i64 as u128) / 3 == to as u128,
    )]
    pub any: UncheckedAccount<'info>,
}

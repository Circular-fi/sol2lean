//! Borsh reads and writes no NaN, in an array or a vector either.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Point { pub x: f32, pub k: u8 }
#[account]
pub struct S { pub pair: [f32; 2], pub list: Vec<f64>, pub points: Vec<Point>, pub n: u8 }
#[program]
pub mod float_elements {
    use super::*;
    /// The bits of the second value of `pair`, of the only one of `list`, of the first point's.
    pub fn put(ctx: Context<Put>, pair: u32, list: u64, point: u32) -> Result<()> {
        let s = &mut ctx.accounts.s;
        s.pair[1] = f32::from_bits(pair);
        s.list = vec![f64::from_bits(list)];
        s.points[0].x = f32::from_bits(point);
        Ok(())
    }
}
#[derive(Accounts)]
pub struct Put<'info> {
    #[account(mut)]
    pub s: Account<'info, S>,
}

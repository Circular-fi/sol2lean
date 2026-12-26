//! Integers written in decimal, in seeds and next to a text.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod decimal_text {
    use super::*;
    pub fn seeds(_ctx: Context<Seeds>, _tick: i32, _seed: u64, _index: u8) -> Result<()> { Ok(()) }
    pub fn text(_ctx: Context<Text>, _n: i64, _text: String) -> Result<()> { Ok(()) }
    pub fn length(_ctx: Context<Length>, _n: i64, _len: u16) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(tick: i32, seed: u64, index: u8)]
pub struct Seeds<'info> {
    /// CHECK: its address
    #[account(seeds = [b"tick", tick.to_string().as_bytes(), seed.to_string().as_ref(), &index.to_string().into_bytes()], bump)]
    pub at: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(n: i64, text: String)]
pub struct Text<'info> {
    /// CHECK: any
    #[account(constraint = text == n.to_string())]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(n: i64, len: u16)]
pub struct Length<'info> {
    /// CHECK: any
    #[account(constraint = n.to_string().len() == len as usize && !n.to_string().is_empty())]
    pub any: UncheckedAccount<'info>,
}

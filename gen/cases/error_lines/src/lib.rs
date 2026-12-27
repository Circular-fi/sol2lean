//! What Anchor logs of the errors made in the functions a constraint calls: their file and line, and
//! the values that a `require_eq!` compares.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub mod checks;
#[error_code]
pub enum Oops { Low, Old, Same, Small, One, Who, Own, NoKey, No }
#[account]
pub struct State { pub n: u64, pub i: i64, pub small: u8, pub who: Pubkey, pub next: Option<Pubkey> }
#[program]
pub mod error_lines {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _n: u64, _i: i64) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(what: u8, n: u64, i: i64)]
pub struct Go<'info> {
    #[account(
        constraint = what != 0 || state.numbers(n, i)?,
        constraint = what != 1 || checks::keys(&state, who.key())? == who.key() @ Oops::No,
    )]
    pub state: Account<'info, State>,
    /// CHECK: a key
    pub who: UncheckedAccount<'info>,
}

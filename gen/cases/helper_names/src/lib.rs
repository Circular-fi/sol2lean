//! Two helpers of the same name, of which the one called has a body the generator does not translate.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub mod near {
    pub fn over(n: u64) -> bool {
        let limit = 5;
        n > limit
    }
}
pub mod far {
    pub fn over(n: u64) -> bool { n > 50 }
}
use near::over;
#[program]
pub mod helper_names {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = over(s.n))] pub s: Account<'info, S> }
#[account]
pub struct S { pub n: u64 }

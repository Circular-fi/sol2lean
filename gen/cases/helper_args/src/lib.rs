//! Helpers called in a constraint: their parameters keep their values in the right operand of `&&`;
//! by their module, by their type, and one with the name of another; lists of slices.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const KEY1: Pubkey = Pubkey::new_from_array([1; 32]);
pub const KEY2: Pubkey = Pubkey::new_from_array([2; 32]);
pub fn same(k: Pubkey, on: bool) -> bool { on && k == KEY2 }
pub mod limits {
    pub mod low {
        pub fn over(n: u64) -> bool { n > 5 }
    }
}
#[program]
pub mod helper_args {
    use super::*;
    pub fn go(_ctx: Context<Go>) -> Result<()> { Ok(()) }
    pub fn paths(_ctx: Context<Paths>) -> Result<()> { Ok(()) }
    pub fn lists(_ctx: Context<Lists>, _n: u8) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Go<'info> { #[account(constraint = same(KEY1, s.n > 0))] pub s: Account<'info, S> }
#[derive(Accounts)]
pub struct Paths<'info> {
    #[account(constraint = crate::limits::low::over(s.n), constraint = S::fits(s.n))]
    pub s: Account<'info, S>,
}
/// A list of slices given to a function, and by it to another.
pub fn at(seeds: &[&[u8]], program: &Pubkey) -> Pubkey { Pubkey::find_program_address(seeds, program).0 }
pub fn mine(seeds: &[&[u8]; 3]) -> Pubkey { at(seeds, &crate::ID) }
#[derive(Accounts)]
#[instruction(n: u8)]
pub struct Lists<'info> {
    pub s: Account<'info, S>,
    #[account(address = at(&[b"one", s.key().as_ref(), &s.n.to_le_bytes()], &KEY1))]
    /// CHECK: an address
    pub a: UncheckedAccount<'info>,
    #[account(constraint = mine(&[b"two", &[n], a.key().as_ref()]) == b.key())]
    /// CHECK: an address
    pub b: UncheckedAccount<'info>,
}
#[account]
pub struct S { pub n: u64 }
impl S {
    pub const MOST: u64 = 10;
    pub fn fits(n: u64) -> bool { n <= Self::MOST && !Self::odd(n) }
    pub fn odd(n: u64) -> bool { n % 2 == 1 }
}

//! Accounts structs in accounts structs: each goes through the whole of its own `try_accounts`,
//! constraints included, before the next field of the struct around it.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod nested_accounts {
    use super::*;
    pub fn go(_ctx: Context<Go>, _what: u8, _n: u64, _kind: u8, _least: u64) -> Result<()> { Ok(()) }
    pub fn deep(_ctx: Context<Deep>, _n: u64) -> Result<()> { Ok(()) }
    pub fn sides(ctx: Context<Sides>) -> Result<()> {
        ctx.accounts.left.one.n += 1;
        ctx.accounts.right.one.n += 10;
        ctx.accounts.own.n += 100;
        Ok(())
    }
    pub fn make(_ctx: Context<Make>, _least: u64, _n: u64) -> Result<()> { Ok(()) }
    pub fn resize(_ctx: Context<Resize>, _second: u16, _first: u16) -> Result<()> { Ok(()) }
    pub fn shut(_ctx: Context<Shut>) -> Result<()> { Ok(()) }
}

/// The arguments after those of the struct around it: Anchor gives it the data that one left.
#[derive(Accounts)]
#[instruction(kind: u8, least: u64)]
pub struct Venue<'info> {
    #[account(mut, seeds = [b"pool", owner.key().as_ref()], bump = pool.bump, has_one = owner)]
    pub pool: Account<'info, Pool>,
    /// CHECK: a key
    pub owner: UncheckedAccount<'info>,
    #[account(constraint = kind > 100 || vault.n >= least @ Oops::Small)]
    pub vault: Account<'info, Pool>,
    pub maybe: Option<Account<'info, Pool>>,
    pub big: AccountLoader<'info, Big>,
}
#[derive(Accounts)]
#[instruction(what: u8, n: u64)]
pub struct Go<'info> {
    pub first: Signer<'info>,
    #[account(constraint = venue.pool.n != 13 @ Oops::Thirteen)]
    pub venue: Venue<'info>,
    #[account(mut, constraint = match what {
        0 => state.n == venue.pool.n,
        1 => venue.owner.key() == first.key(),
        2 => venue.vault.owner == venue.pool.key(),
        3 => fits(&venue.pool, n),
        4 => venue.maybe.as_ref().map_or(n == 9, |m| m.n == n),
        5 => venue.maybe.is_none(),
        6 => venue.big.load()?.n == state.n,
        7 => venue.pool.to_account_info().data_len() == venue.vault.to_account_info().data_len(),
        8 => venue.vault.to_account_info().key() == venue.pool.key(),
        _ => true,
    })]
    pub state: Account<'info, Pool>,
    #[account(address = venue.pool.owner @ Oops::Other)]
    pub last: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct Low<'info> {
    #[account(constraint = a.n > 0 @ Oops::Small)]
    pub a: Account<'info, Pool>,
}
#[derive(Accounts)]
#[instruction(n: u64)]
pub struct Mid<'info> {
    pub low: Low<'info>,
    #[account(constraint = low.a.n < x.n)]
    pub x: Account<'info, Pool>,
    #[account(seeds = [b"mid", &n.to_le_bytes(), low.a.key().as_ref()], bump)]
    /// CHECK: an address
    pub at: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Deep<'info> {
    pub mid: Mid<'info>,
    #[account(constraint = mid.low.a.n + mid.x.n == y.n)]
    pub y: Account<'info, Pool>,
    #[account(seeds = [b"deep", mid.low.a.owner.as_ref(), &[mid.x.bump]], bump = mid.low.a.bump)]
    /// CHECK: an address
    pub at: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct Side<'info> {
    #[account(mut, constraint = one.n != 13 @ Oops::Thirteen)]
    pub one: Account<'info, Pool>,
    #[account(mut)]
    pub two: Option<Account<'info, Pool>>,
    #[account(mut, dup)]
    pub three: Account<'info, Pool>,
}
#[derive(Accounts)]
pub struct Sides<'info> {
    pub left: Side<'info>,
    #[account(mut, constraint = own.n != left.one.n @ Oops::Other)]
    pub own: Account<'info, Pool>,
    pub right: Side<'info>,
}

#[derive(Accounts)]
#[instruction(n: u64)]
pub struct Made<'info> {
    #[account(init, payer = payer, space = 8 + Pool::INIT_SPACE, seeds = [b"inner", n.to_le_bytes().as_ref()], bump)]
    pub inner: Account<'info, Pool>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(least: u64)]
pub struct Make<'info> {
    pub made: Made<'info>,
    #[account(init, payer = made.payer, space = 8 + Pool::INIT_SPACE, seeds = [b"outer", made.inner.key().as_ref()], bump)]
    pub outer: Account<'info, Pool>,
    #[account(constraint = made.inner.n == 0 && other.n >= least @ Oops::Small)]
    pub other: Account<'info, Pool>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(size: u16)]
pub struct Sized<'info> {
    #[account(mut, realloc = size as usize, realloc::payer = payer, realloc::zero = false)]
    pub a: Account<'info, Pool>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(second: u16)]
pub struct Resize<'info> {
    #[account(mut, dup, realloc = second as usize, realloc::payer = sized.payer, realloc::zero = false)]
    pub b: Account<'info, Pool>,
    pub sized: Sized<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Old<'info> {
    #[account(mut, close = to)]
    pub old: Account<'info, Pool>,
    #[account(mut)]
    /// CHECK: takes the lamports
    pub to: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Shut<'info> {
    pub inner: Old<'info>,
    #[account(mut)]
    pub other: Account<'info, Pool>,
}

pub fn fits(p: &Pool, n: u64) -> bool { p.n > n }

#[account]
#[derive(InitSpace)]
pub struct Pool { pub n: u64, pub owner: Pubkey, pub bump: u8 }
#[account(zero_copy)]
pub struct Big { pub n: u64 }
#[error_code]
pub enum Oops { Small, Thirteen, Other }

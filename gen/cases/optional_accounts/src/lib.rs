//! `Option<…>` accounts: the program's own id stands for `None`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod optional_accounts {
    use super::*;
    pub fn read(_ctx: Context<Read>) -> Result<()> { Ok(()) }
    pub fn owned(_ctx: Context<Owned>) -> Result<()> { Ok(()) }
    pub fn named(_ctx: Context<Named>) -> Result<()> { Ok(()) }
    pub fn either(_ctx: Context<Either>) -> Result<()> { Ok(()) }
    pub fn opened(_ctx: Context<Opened>) -> Result<()> { Ok(()) }
    pub fn required(_ctx: Context<Required>) -> Result<()> { Ok(()) }
    pub fn found(_ctx: Context<Found>) -> Result<()> { Ok(()) }
    pub fn add(ctx: Context<Add>) -> Result<()> {
        if let Some(a) = &mut ctx.accounts.a {
            a.n += 1;
        }
        if let Some(b) = &mut ctx.accounts.b {
            b.n += 1;
        }
        ctx.accounts.c.n += 1;
        Ok(())
    }
    pub fn shut(_ctx: Context<Shut>) -> Result<()> { Ok(()) }
    pub fn create(_ctx: Context<Create>) -> Result<()> { Ok(()) }
    pub fn ensure(_ctx: Context<Ensure>) -> Result<()> { Ok(()) }
    pub fn fresh(_ctx: Context<Fresh>) -> Result<()> { Ok(()) }
    pub fn grow(_ctx: Context<Grow>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Read<'info> {
    #[account(constraint = a.n == 5)]
    pub a: Option<Account<'info, S>>,
    pub user: Option<Signer<'info>>,
    pub last: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Owned<'info> {
    #[account(has_one = owner)]
    pub a: Account<'info, O>,
    pub owner: Option<UncheckedAccount<'info>>,
    #[account(has_one = owner @ E::NotOwner)]
    pub b: Option<Box<Account<'info, O>>>,
}
#[derive(Accounts)]
pub struct Named<'info> {
    #[account(has_one = owner @ E::NotOwner)]
    pub a: Option<Account<'info, O>>,
    pub owner: Option<Signer<'info>>,
}
#[derive(Accounts)]
pub struct Either<'info> {
    #[account(constraint = b.is_some() || a.n == 5)]
    pub a: Account<'info, S>,
    #[account(constraint = c.is_none())]
    pub b: Option<Account<'info, S>>,
    pub c: Option<UncheckedAccount<'info>>,
}
#[derive(Accounts)]
pub struct Opened<'info> {
    #[account(constraint = b.is_none() || b.as_ref().unwrap().n > a.n)]
    pub a: Account<'info, S>,
    pub b: Option<Account<'info, S>>,
    #[account(constraint = c.key() == b.as_ref().unwrap().key())]
    pub c: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Required<'info> {
    #[account(seeds = [b"of", who.as_ref().ok_or(E::NoOne)?.key().as_ref()], bump)]
    pub a: Account<'info, S>,
    pub who: Option<UncheckedAccount<'info>>,
}
#[derive(Accounts)]
pub struct Found<'info> {
    #[account(seeds = [b"pda"], bump, constraint = a.n == 5)]
    pub a: Option<Account<'info, S>>,
    #[account(seeds = [b"kept"], bump = b.bump)]
    pub b: Option<Account<'info, B>>,
}
#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)]
    pub a: Option<Account<'info, S>>,
    #[account(mut)]
    pub b: Option<Account<'info, S>>,
    #[account(mut)]
    pub c: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Shut<'info> {
    #[account(mut, close = to)]
    pub a: Option<Account<'info, S>>,
    /// CHECK: any account
    #[account(mut)]
    pub to: Option<UncheckedAccount<'info>>,
}
#[derive(Accounts)]
pub struct Create<'info> {
    #[account(init, payer = payer, space = 16, seeds = [b"new"], bump)]
    pub a: Option<Account<'info, S>>,
    #[account(mut)]
    pub payer: Option<Signer<'info>>,
    pub system_program: Option<Program<'info, System>>,
}
#[derive(Accounts)]
pub struct Ensure<'info> {
    #[account(init_if_needed, payer = payer, space = 16, seeds = [b"new"], bump)]
    pub a: Option<Account<'info, S>>,
    #[account(mut)]
    pub payer: Option<Signer<'info>>,
    pub system_program: Option<Program<'info, System>>,
}
#[derive(Accounts)]
pub struct Fresh<'info> {
    #[account(zero, dup)]
    pub a: Option<Account<'info, S>>,
    #[account(zero, dup)]
    pub b: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Grow<'info> {
    #[account(mut, dup, realloc = 24, realloc::payer = payer, realloc::zero = false)]
    pub a: Option<Account<'info, S>>,
    #[account(mut, dup, realloc = 32, realloc::payer = payer, realloc::zero = false)]
    pub b: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[account]
pub struct S { pub n: u64 }
#[account]
pub struct B { pub bump: u8 }
#[account]
pub struct O { pub owner: Pubkey }
#[error_code]
pub enum E { NotOwner, NoOne }

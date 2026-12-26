//! Types, constants, functions, errors and a program of a crate given by a path.
use anchor_lang::prelude::*;
use common::{prelude::*, seeds as shared_seeds, state::Config as SharedConfig};
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub mod own {
    use anchor_lang::prelude::*;
    #[account]
    pub struct Config { pub n: u64 }
    pub const LANES: u64 = 7;
    pub mod other_program {
        use anchor_lang::prelude::*;
        declare_id!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
        #[derive(Clone)]
        pub struct Other;
        impl anchor_lang::Id for Other { fn id() -> Pubkey { ID } }
    }
}
use own::other_program::Other;
pub struct Limits;
impl Limits { pub const TOP: u64 = 5; }
#[program]
pub mod other_crates {
    use super::*;
    pub fn pool(_ctx: Context<PoolOf>, _params: Params, _digest: Digest) -> Result<()> { Ok(()) }
    pub fn configs(ctx: Context<Configs>) -> Result<()> {
        ctx.accounts.ours.n += 1;
        ctx.accounts.shared.n += 1;
        Ok(())
    }
    pub fn programs(_ctx: Context<Programs>) -> Result<()> { Ok(()) }
    pub fn board(_ctx: Context<BoardOf>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct BoardOf<'info> {
    #[account(mut, has_one = owner, constraint = board.load()?.n == 5)]
    pub board: AccountLoader<'info, Board>,
    pub owner: Signer<'info>,
}
#[derive(Accounts)]
#[instruction(params: Params, digest: Digest)]
pub struct PoolOf<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner @ SharedError::Zero,
        seeds = [POOL, params.hash.as_ref(), &shared_seeds::LANES.to_le_bytes()], bump, seeds::program = common::ID,
        constraint = common::at_least(pool.amount, params.least) @ SharedError::TooSmall,
        constraint = pool.amount > Limits::TOP && pool.amount > own::LANES,
        constraint = pool.amount >= Pool::LEAST @ common::error::SharedError::TooSmall,
    )]
    pub pool: Account<'info, Pool>,
}
#[derive(Accounts)]
pub struct Configs<'info> {
    #[account(mut)]
    pub ours: Account<'info, own::Config>,
    #[account(mut)]
    pub shared: Account<'info, SharedConfig>,
}
#[derive(Accounts)]
pub struct Programs<'info> {
    pub shared: Program<'info, common::program::SharedTypes>,
    pub other: Program<'info, Other>,
    /// CHECK: its owner
    #[account(owner = common::ID)]
    pub owned: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(address = common::id())]
    pub same: UncheckedAccount<'info>,
}

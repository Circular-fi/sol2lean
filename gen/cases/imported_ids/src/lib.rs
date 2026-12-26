//! Ids of other crates under the names a `use` gives them, of modules named as those, and those an account holds.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[account]
pub struct Config { pub router: Pubkey, pub inner: Inner }
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Inner { pub router: Pubkey }
#[error_code]
pub enum E { NotTheirs }
pub mod far {
    use super::*;
    // `ID` is not this program's here
    use anchor_lang::{solana_program::bpf_loader_upgradeable as loader, system_program::ID};
    #[derive(Accounts)]
    pub struct Far<'info> {
        /// CHECK: the System program
        #[account(address = ID)]
        pub system: UncheckedAccount<'info>,
        /// CHECK: the upgradeable loader
        #[account(address = loader::ID)]
        pub loader: UncheckedAccount<'info>,
        /// CHECK: this program
        #[account(address = crate::ID)]
        pub own: UncheckedAccount<'info>,
    }
}
use far::*;
// not the programs of these names
pub mod memo {
    use super::*;
    pub const ID: Pubkey = anchor_lang::system_program::ID;
}
pub mod metadata {
    use super::*;
    pub fn id() -> Pubkey { crate::memo::ID }
}
#[program]
pub mod imported_ids {
    use super::*;
    pub fn far(_ctx: Context<Far>) -> Result<()> { Ok(()) }
    pub fn named(_ctx: Context<Named>) -> Result<()> { Ok(()) }
    pub fn held(_ctx: Context<Held>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Named<'info> {
    /// CHECK: the System program
    #[account(address = memo::ID)]
    pub a: UncheckedAccount<'info>,
    /// CHECK: the System program
    #[account(constraint = b.key() == metadata::id())]
    pub b: UncheckedAccount<'info>,
    /// CHECK: this program, whatever `ID` is elsewhere
    #[account(address = ID)]
    pub c: UncheckedAccount<'info>,
    /// CHECK: this program
    #[account(constraint = d.key() == crate::id() && d.key() != memo::ID)]
    pub d: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct Held<'info> {
    pub config: Account<'info, Config>,
    /// CHECK: its owner
    #[account(owner = config.router)]
    pub a: UncheckedAccount<'info>,
    /// CHECK: its owner
    #[account(owner = config.inner.router @ E::NotTheirs)]
    pub b: UncheckedAccount<'info>,
    /// CHECK: its owner
    #[account(owner = program.key())]
    pub c: UncheckedAccount<'info>,
    /// CHECK: its address
    #[account(seeds = [b"x"], bump, seeds::program = config.inner.router)]
    pub d: UncheckedAccount<'info>,
    /// any program
    pub program: Program<'info>,
}

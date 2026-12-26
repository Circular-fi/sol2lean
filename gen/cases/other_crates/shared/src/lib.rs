//! A crate two programs share: its accounts belong to the program of this id.
use anchor_lang::prelude::*;
pub mod state;
pub mod seeds {
    pub const POOL: &[u8] = b"pool";
    #[cfg(feature = "wide")]
    pub const LANES: usize = 3;
    #[cfg(not(feature = "wide"))]
    pub const LANES: usize = 1;
}
pub mod prelude {
    pub use crate::{error::SharedError, seeds::*, state::*};
    pub use super::Hash as Digest;
}
pub mod error {
    use anchor_lang::prelude::*;
    #[error_code]
    pub enum SharedError { Zero, TooSmall }
}
declare_id!("SharedSharedSharedSharedSharedSharedSharedS");
pub type Hash = [u8; 2 * seeds::LANES];
pub fn at_least(n: u64, least: u64) -> bool { n >= least && n < Limits::TOP }
/// Not what `Limits` is in the program.
pub struct Limits;
impl Limits { pub const TOP: u64 = 10 * UNIT; }
const UNIT: u64 = 100;
#[program]
pub mod shared_types {
    use super::*;
    pub fn nothing(_ctx: Context<Nothing>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Nothing {}

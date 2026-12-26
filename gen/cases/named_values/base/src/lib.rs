//! What `named_values` takes from another crate.
use anchor_lang::prelude::*;
declare_id!("SharedSharedSharedSharedSharedSharedSharedS");

/// An enum that no account holds: only its numbers are used.
#[repr(u8)]
#[derive(Clone, Copy)]
pub enum Level { Low, High = 5, Higher, Top = 10 }

/// Its `INIT_SPACE` is its own, without a `max_len`.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq)]
pub struct Text(Vec<u8>);
impl Space for Text { const INIT_SPACE: usize = PREFIX + 3; }
const PREFIX: usize = 4;
impl Text {
    pub fn size(&self) -> usize { self.0.len() }
    /// All the texts, as Borsh writes them.
    pub fn sizes(texts: &[Text]) -> usize { texts.iter().map(|t| PREFIX + t.size()).sum() }
}
pub type Tag = [u8; 20];

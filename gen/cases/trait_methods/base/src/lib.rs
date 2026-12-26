//! Types with methods of their own and of traits, for the program next to it.
use anchor_lang::prelude::*;
use std::ops::Deref;
declare_id!("SharedSharedSharedSharedSharedSharedSharedS");
pub trait Versioned {
    const MAX: u8;
    const LEAST: u8 = 1;
    fn version(&self) -> u8;
    fn is_latest(&self) -> bool { self.version() == Self::MAX }
    fn is_known(&self) -> bool { self.version() >= Self::LEAST && self.version() <= Self::MAX }
}
pub trait Named {
    fn label(&self) -> &'static [u8];
    fn code(&self) -> u64 { 100 }
}
pub trait Normal { fn normal(&self) -> Pubkey; }
pub const NATIVE: Pubkey = pubkey!("SysvarC1ock11111111111111111111111111111111");
pub const WRAPPED: Pubkey = pubkey!("SysvarRent111111111111111111111111111111111");
impl Normal for Pubkey {
    fn normal(&self) -> Pubkey { if *self == NATIVE { WRAPPED } else { *self } }
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
pub struct Bytes32([u8; 32]);
impl Deref for Bytes32 {
    type Target = [u8; 32];
    fn deref(&self) -> &Self::Target { &self.0 }
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
pub struct Tagged(pub Bytes32, pub u64);
impl Deref for Tagged {
    type Target = Bytes32;
    fn deref(&self) -> &Bytes32 { &self.0 }
}
impl Tagged {
    pub fn code(&self) -> u64 { self.1 }
}
impl Named for Tagged {
    fn label(&self) -> &'static [u8] { b"tagged" }
}
/// Not the same bytes by `as_ref` and by `*`.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
pub struct Two { pub a: [u8; 4], pub b: [u8; 4] }
impl Deref for Two {
    type Target = [u8; 4];
    fn deref(&self) -> &[u8; 4] { &self.a }
}
impl AsRef<[u8]> for Two { fn as_ref(&self) -> &[u8] { &self.b } }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
pub enum Kind { Near, Far }
impl Kind {
    pub const fn as_bytes(&self) -> &'static [u8] { match self { Kind::Near => b"near", Kind::Far => b"far" } }
}
impl Named for Kind {
    fn label(&self) -> &'static [u8] { self.as_bytes() }
    fn code(&self) -> u64 { *self as u64 + 7 }
}
#[account]
#[derive(InitSpace)]
pub struct Theirs { pub version: u8, pub id: Bytes32 }
impl Versioned for Theirs {
    const MAX: u8 = 3;
    fn version(&self) -> u8 { self.version }
}
#[program]
pub mod base_program {
    use super::*;
    pub fn nothing(_ctx: Context<Nothing>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
pub struct Nothing {}

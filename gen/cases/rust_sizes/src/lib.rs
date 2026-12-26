//! `size_of` of what the attributes lay out: packed, `repr(C)`, enums of other widths, options that take no byte more.
use anchor_lang::prelude::*;
use std::mem::size_of;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[account(zero_copy(unsafe))]
pub struct Packed { pub a: u8, pub n: u64, pub inner: Inner, pub on: bool }
#[zero_copy(unsafe)]
pub struct Inner { pub k: u32, pub b: u8 }
#[account(zero_copy(unsafe))]
#[repr(C)]
pub struct Padded { pub a: u8, pub n: u64, pub inner: Inner, pub b: u8 }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Free { pub a: u8, pub n: u64, pub b: u16, pub on: bool }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
#[repr(C)]
pub struct Ordered { pub a: u8, pub n: u64, pub b: u16 }
#[zero_copy(unsafe)]
#[repr(C, packed)]
pub struct Tight { pub a: u8, pub n: u64 }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub enum Only { A }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
#[repr(u32)]
pub enum Wide { A, B }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub enum Kind { A, B }
/// The bool in it leaves the option its values.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Options { pub a: Option<Free>, pub b: Option<Ordered>, pub c: Option<Option<bool>>, pub d: Option<[Kind; 3]>, pub e: Option<Option<u32>>, pub f: (u8, u32) }
#[program]
pub mod rust_sizes {
    use super::*;
    pub fn accounts(_ctx: Context<Sizes>, _packed: u64, _inner: u64, _padded: u64) -> Result<()> { Ok(()) }
    pub fn structs(_ctx: Context<Structs>, _free: u64, _ordered: u64, _tight: u64, _options: u64) -> Result<()> { Ok(()) }
    pub fn enums(_ctx: Context<Enums>, _only: u64, _wide: u64, _kind: u64) -> Result<()> { Ok(()) }
}
#[error_code]
pub enum E { First, Second, Third, Fourth }
#[derive(Accounts)]
#[instruction(packed: u64, inner: u64, padded: u64)]
pub struct Sizes<'info> {
    /// CHECK: any
    #[account(
        constraint = packed == size_of::<Packed>() as u64 @ E::First,
        constraint = inner == size_of::<Inner>() as u64 @ E::Second,
        constraint = padded == size_of::<Padded>() as u64 @ E::Third,
    )]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(free: u64, ordered: u64, tight: u64, options: u64)]
pub struct Structs<'info> {
    /// CHECK: any
    #[account(
        constraint = free == size_of::<Free>() as u64 @ E::First,
        constraint = ordered == size_of::<Ordered>() as u64 @ E::Second,
        constraint = tight == size_of::<Tight>() as u64 @ E::Third,
        constraint = options == size_of::<Options>() as u64 @ E::Fourth,
    )]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(only: u64, wide: u64, kind: u64)]
pub struct Enums<'info> {
    /// CHECK: any
    #[account(
        constraint = only == size_of::<Only>() as u64 @ E::First,
        constraint = wide == size_of::<Wide>() as u64 @ E::Second,
        constraint = kind == size_of::<Kind>() as u64 @ E::Third,
    )]
    pub any: UncheckedAccount<'info>,
}

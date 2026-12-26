//! A zero-copy account keeps Rust's memory layout, not Borsh's.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[program]
pub mod zero_copy {
    use super::*;
    pub fn zeroed(_ctx: Context<Zeroed>) -> Result<()> { Ok(()) }
    pub fn create(_ctx: Context<Create>, _space: Vec<u8>) -> Result<()> { Ok(()) }
    pub fn needed(_ctx: Context<Needed>) -> Result<()> { Ok(()) }
    pub fn read(_ctx: Context<Read>) -> Result<()> { Ok(()) }
    pub fn touch(_ctx: Context<Touch>) -> Result<()> { Ok(()) }
    pub fn numbers(_ctx: Context<Numbers>) -> Result<()> { Ok(()) }
    pub fn owned(_ctx: Context<Owned>) -> Result<()> { Ok(()) }
    pub fn vault(_ctx: Context<Vault>) -> Result<()> { Ok(()) }
    pub fn packed(_ctx: Context<InPacked>) -> Result<()> { Ok(()) }
    pub fn early(_ctx: Context<Early>) -> Result<()> { Ok(()) }
    pub fn maybe(_ctx: Context<Maybe>) -> Result<()> { Ok(()) }
    pub fn shut(_ctx: Context<Shut>) -> Result<()> { Ok(()) }
    pub fn twice(_ctx: Context<Two>) -> Result<()> { Ok(()) }
}
#[error_code]
pub enum E { First, Second, Third, Fourth, Fifth, Sixth }
#[account(zero_copy)]
pub struct Z { pub n: u64, pub k: u64 }
/// 32 + 8 + 16 + 4 + 1 + 3 + 16 + 32 bytes, without padding: a `u128` is aligned to 8.
#[account(zero_copy)]
pub struct Pool { pub authority: Pubkey, pub amount: u64, pub total: u128, pub delta: i32, pub bump: u8, pub tag: [u8; 3], pub first: Part, pub parts: [Part; 2] }
#[zero_copy]
pub struct Part { pub x: u64, pub y: i16, pub z: [u8; 6] }
/// Fields at 0, 1, 33 and 41.
#[account(zero_copy(unsafe))]
pub struct Packed { pub flag: u8, pub owner: Pubkey, pub n: u64, pub m: u16 }
/// `on` at 0, `n` at 8, `k` at 16: padding after the first.
#[account(zero_copy(unsafe))]
#[repr(C)]
pub struct Padded { pub on: bool, pub n: u64, pub k: u16 }
#[derive(Accounts)]
pub struct Zeroed<'info> { #[account(zero)] pub z: AccountLoader<'info, Z> }
#[derive(Accounts)]
#[instruction(space: Vec<u8>)]
pub struct Create<'info> {
    #[account(init, payer = payer, space = space.len(), seeds = [b"new"], bump)]
    pub z: AccountLoader<'info, Z>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct Needed<'info> {
    #[account(init_if_needed, payer = payer, space = 8 + std::mem::size_of::<Z>(), seeds = [b"new"], bump)]
    pub z: AccountLoader<'info, Z>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct Read<'info> { pub z: AccountLoader<'info, Z> }
#[derive(Accounts)]
pub struct Touch<'info> { #[account(mut)] pub z: AccountLoader<'info, Z> }
#[derive(Accounts)]
pub struct Numbers<'info> {
    #[account(
        constraint = pool.load()?.amount > 10 @ E::First,
        constraint = pool.load()?.total >= 18_446_744_073_709_551_616 @ E::Second,
        constraint = pool.load()?.delta < 0 @ E::Third,
        constraint = pool.load()?.first.y == -2 @ E::Fourth,
        constraint = pool.load()?.parts[1].x == 7 @ E::Fifth,
        constraint = pool.load()?.tag == [1, 2, 3] @ E::Sixth,
    )]
    pub pool: AccountLoader<'info, Pool>,
}
#[derive(Accounts)]
pub struct Owned<'info> {
    #[account(mut, has_one = authority)]
    pub pool: AccountLoader<'info, Pool>,
    pub authority: Signer<'info>,
}
#[derive(Accounts)]
pub struct Vault<'info> {
    pub pool: AccountLoader<'info, Pool>,
    /// CHECK: a PDA
    #[account(seeds = [b"vault", pool.load()?.authority.as_ref(), &pool.load()?.amount.to_le_bytes(), pool.load()?.tag.as_ref()], bump = pool.load()?.bump)]
    pub vault: UncheckedAccount<'info>,
    #[account(address = pool.load()?.authority)]
    pub authority: Signer<'info>,
}
#[derive(Accounts)]
pub struct InPacked<'info> {
    #[account(
        has_one = owner @ E::First,
        constraint = packed.load()?.n == 5 @ E::Second,
        constraint = packed.load()?.m == 300 @ E::Third,
    )]
    pub packed: AccountLoader<'info, Packed>,
    /// CHECK: compared with the field
    pub owner: UncheckedAccount<'info>,
    #[account(mut, constraint = padded.load()?.on @ E::Fourth, constraint = padded.load()?.n == 5 @ E::Fifth, constraint = padded.load()?.k == 300 @ E::Sixth)]
    pub padded: AccountLoader<'info, Padded>,
}
/// `z` has no discriminator before the end of the instruction.
#[derive(Accounts)]
pub struct Early<'info> {
    #[account(zero)]
    pub z: AccountLoader<'info, Z>,
    #[account(constraint = z.load()?.n == 0)]
    pub other: Signer<'info>,
}
#[derive(Accounts)]
pub struct Maybe<'info> {
    #[account(mut)]
    pub z: Option<AccountLoader<'info, Z>>,
    #[account(constraint = z.as_ref().unwrap().load()?.n == 3 @ E::First)]
    pub other: Signer<'info>,
}
#[derive(Accounts)]
pub struct Shut<'info> {
    #[account(mut, close = payer)]
    pub z: AccountLoader<'info, Z>,
    #[account(mut)]
    pub payer: Signer<'info>,
}
/// The same account twice is accepted: a loader writes nothing back but the discriminator.
#[derive(Accounts)]
pub struct Two<'info> {
    #[account(mut)]
    pub a: AccountLoader<'info, Z>,
    #[account(mut)]
    pub b: AccountLoader<'info, Z>,
}

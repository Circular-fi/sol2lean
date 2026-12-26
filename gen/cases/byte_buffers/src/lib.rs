//! Parts of bytes, the integers in them, arrays filled from slices, methods given to `&[u8]`.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
pub const AT: usize = 4;
pub trait BytesUtils {
    fn to_u32(&self, start: usize) -> u32;
    fn to_pubkey(&self, start: usize) -> Pubkey;
}
impl BytesUtils for &[u8] {
    fn to_u32(&self, start: usize) -> u32 {
        let mut bytes: [u8; 4] = [0; 4];
        bytes.copy_from_slice(&self[start..start + 4]);
        u32::from_be_bytes(bytes)
    }
    fn to_pubkey(&self, start: usize) -> Pubkey {
        let mut bytes = [0; 32];
        bytes.copy_from_slice(&self[start..start + 32]);
        Pubkey::new_from_array(bytes)
    }
}
fn eid(message: &[u8]) -> u32 { message.to_u32(AT) }
/// Right-aligned in 32 bytes.
fn word(bytes: &[u8]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[32 - bytes.len()..].copy_from_slice(bytes);
    w
}
fn message_id(nonce: u64, to: &Pubkey) -> [u8; 72] {
    let mut data = [0xffu8; 32 + 32 + 8];
    data[0..32].copy_from_slice(&word(&nonce.to_be_bytes()));
    data[32..64].copy_from_slice(to.as_ref());
    data
}
#[program]
pub mod byte_buffers {
    use super::*;
    pub fn method(_ctx: Context<Method>, _data: Vec<u8>, _eid: u32) -> Result<()> { Ok(()) }
    pub fn key_at(_ctx: Context<KeyAt>, _data: Vec<u8>, _at: u8) -> Result<()> { Ok(()) }
    pub fn aligned(_ctx: Context<Aligned>, _data: Vec<u8>, _word: [u8; 32]) -> Result<()> { Ok(()) }
    pub fn message(_ctx: Context<Message>, _nonce: u64, _id: Vec<u8>) -> Result<()> { Ok(()) }
    pub fn numbers(_ctx: Context<Numbers>, _data: [u8; 16], _kind: u8, _n: i128) -> Result<()> { Ok(()) }
    pub fn part(_ctx: Context<Part>, _data: Vec<u8>, _from: u8, _to: u8, _found: Vec<u8>) -> Result<()> { Ok(()) }
    pub fn size(_ctx: Context<Size>, _data: Vec<u8>, _n: u64) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(data: Vec<u8>, id: u32)]
pub struct Method<'info> {
    /// CHECK: any
    #[account(constraint = eid(&data) == id)]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(data: Vec<u8>, at: u8)]
pub struct KeyAt<'info> {
    /// CHECK: its address
    #[account(address = data.as_slice().to_pubkey(at as usize))]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(data: Vec<u8>, aligned: [u8; 32])]
pub struct Aligned<'info> {
    /// CHECK: any
    #[account(constraint = word(&data) == aligned)]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(nonce: u64, id: Vec<u8>)]
pub struct Message<'info> {
    /// CHECK: any
    #[account(constraint = message_id(nonce, any.key)[..] == id[..])]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(data: [u8; 16], kind: u8, n: i128)]
pub struct Numbers<'info> {
    /// CHECK: any
    #[account(
        constraint = kind != 0 || u16::from_be_bytes(data[1..3].try_into().unwrap()) as i128 == n,
        constraint = kind != 1 || i32::from_be_bytes(data[..4].try_into().unwrap()) as i128 == n,
        constraint = kind != 2 || i64::from_le_bytes(data[8..].try_into().unwrap()) as i128 == n,
        constraint = kind != 3 || i128::from_be_bytes(data) == n,
        constraint = kind != 4 || u64::from_be_bytes(data[3..11].try_into().unwrap()) as i128 == n,
        constraint = kind != 5 || i8::from_be_bytes([data[0]]) as i128 == n,
    )]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(data: Vec<u8>, from: u8, to: u8, found: Vec<u8>)]
pub struct Part<'info> {
    /// CHECK: any
    #[account(constraint = data[from as usize..to as usize] == found[..], constraint = data[from as usize..].len() + data[..from as usize].len() == data.len())]
    pub any: UncheckedAccount<'info>,
}
#[derive(Accounts)]
#[instruction(data: Vec<u8>, n: u64)]
pub struct Size<'info> {
    /// CHECK: any
    #[account(constraint = u64::from_le_bytes(data[..].try_into().unwrap()) == n)]
    pub any: UncheckedAccount<'info>,
}

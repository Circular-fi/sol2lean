//! Tuples: in an account, a vector, an array, an argument, an event and a result; and tuple structs.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Tag(pub [u8; 4], pub bool);
#[account]
#[derive(InitSpace)]
pub struct S {
    pub pair: (u64, u64),
    pub n: u64,
    pub tag: Tag,
    #[max_len(2)]
    pub list: Vec<(u8, Option<(bool, Pubkey)>)>,
    pub deep: ((u16, bool), [(u8, bool); 2]),
}
#[event]
pub struct Told { pub deep: ((u16, bool), [(u8, bool); 2]), pub one: (u8,) }
#[program]
pub mod tuple_field {
    use super::*;
    pub fn go(_ctx: Context<Go>, _at: (u16, bool)) -> Result<()> { Ok(()) }
    pub fn put(ctx: Context<Put>, list: Vec<(u8, Option<(bool, Pubkey)>)>, pair: (u64, u64)) -> Result<(u64, bool)> {
        let s = &mut ctx.accounts.s;
        s.list = list;
        s.pair = pair;
        emit!(Told { deep: s.deep.clone(), one: (7,) });
        Ok((s.pair.1, s.tag.1))
    }
    pub fn make(_ctx: Context<Make>) -> Result<()> { Ok(()) }
}
#[derive(Accounts)]
#[instruction(at: (u16, bool))]
pub struct Go<'info> {
    #[account(constraint = s.n == 3, constraint = s.pair.1 > s.pair.0, constraint = s.deep.0.0 == at.0, constraint = s.tag.1 == at.1)]
    pub s: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Put<'info> {
    #[account(mut)]
    pub s: Account<'info, S>,
}
#[derive(Accounts)]
pub struct Make<'info> {
    #[account(init, payer = payer, space = 8 + S::INIT_SPACE, seeds = [b"tuple"], bump)]
    pub s: Account<'info, S>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

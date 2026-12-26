//! Enums whose variants hold values: in an account, a vector, an argument, an event and a result.
use anchor_lang::prelude::*;
declare_id!("GapsGapsGapsGapsGapsGapsGapsGapsGapsGapsGap");
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum Kind { A, B }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Bounds { pub low: u32, pub strict: bool }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum Step { Stop, Pay(u64), Flag(bool) }
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum Rule {
    Free,
    Cap(u64, Option<Kind>),
    Between { bounds: Bounds, table: [bool; 2] },
    Only(Pubkey),
    Named(#[max_len(8)] String),
    Many(#[max_len(2)] Vec<Step>),
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum Rate { Fixed(u16), Live(f32) }
#[account]
#[derive(InitSpace)]
pub struct Plan {
    pub owner: Pubkey,
    pub rule: Rule,
    #[max_len(3)]
    pub steps: Vec<Step>,
    pub last: Option<Step>,
    pub rate: Rate,
    pub end: u64,
}
#[event]
pub struct Told { pub rule: Rule, pub end: u64 }
#[program]
pub mod data_enums {
    use super::*;
    pub fn read(_ctx: Context<Read>) -> Result<()> { Ok(()) }
    /// Another rule, another last step, and the bits of a live rate.
    pub fn put(ctx: Context<Put>, rule: Rule, step: Step, rate: u32) -> Result<()> {
        let plan = &mut ctx.accounts.plan;
        plan.rule = rule;
        plan.last = Some(step);
        plan.rate = Rate::Live(f32::from_bits(rate));
        Ok(())
    }
    pub fn make(ctx: Context<Make>, rule: Rule) -> Result<()> {
        let plan = &mut ctx.accounts.plan;
        plan.rule = rule;
        plan.rate = Rate::Fixed(3);
        Ok(())
    }
    /// The account's rule in an event, its last step as the result.
    pub fn tell(ctx: Context<Read>) -> Result<Option<Step>> {
        let plan = &ctx.accounts.plan;
        emit!(Told { rule: plan.rule.clone(), end: plan.end });
        Ok(plan.last.clone())
    }
}
#[derive(Accounts)]
pub struct Read<'info> {
    #[account(constraint = plan.end == 7)]
    pub plan: Account<'info, Plan>,
}
#[derive(Accounts)]
pub struct Put<'info> {
    #[account(mut)]
    pub plan: Account<'info, Plan>,
}
#[derive(Accounts)]
pub struct Make<'info> {
    #[account(init, payer = payer, space = 8 + Plan::INIT_SPACE, seeds = [b"plan"], bump)]
    pub plan: Account<'info, Plan>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

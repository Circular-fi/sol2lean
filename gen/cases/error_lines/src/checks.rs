use crate::{Oops, State};
use anchor_lang::prelude::*;

impl State {
    pub fn numbers(&self, n: u64, i: i64) -> Result<bool> {
        require_gte!(self.n, 5, Oops::Low);
        require_gt!(i, self.i, Oops::Old);
        require_neq!(
            self.n,
            n,
            Oops::Same
        );
        require_eq!(self.small, 3, Oops::Small);
        if n == 1 {
            return err!(Oops::One);
        }
        Ok(self.n > n)
    }
}

pub fn keys(state: &State, who: Pubkey) -> Result<Pubkey> {
    require_keys_eq!(state.who, who, Oops::Who);
    require_keys_neq!(who, crate::ID, Oops::Own);
    let k = state.next.ok_or(error!(Oops::NoKey))?;
    Ok(k)
}

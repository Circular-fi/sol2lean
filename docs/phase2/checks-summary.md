| Program | Checks | Removal caught | Survivors |
|---|---|---|---|
| multisig | 26 | 26 | — |
| serum-multisig | 34 | 34 | — |
| favorites | 10 | 8 | `SetFavorites.favorites.init-owner`; `SetFavorites.favorites.rent_exempt` |
| realloc | 13 | 10 | `Initialize.message_account.mut`; `Initialize.message_account.signer`; `Initialize.message_account.rent_exempt` |
| anchor-vault | 83 | 74 | `Initialize.vault.mut`; `Initialize.vault.rent_exempt`; `Initialize.vault_tokens.mut`; `Initialize.vault_tokens.rent_exempt`; `Initialize.owner.mut`; `Deposit.vault.has_one:owner`; `Withdraw.vault.has_one:owner`; `Withdraw.vault.has_one:mint`; `IdlResizeAccount.authority.raw` |
| escrow | 67 | 53 | `MakeOffer.offer.mut`; `MakeOffer.offer.rent_exempt`; `MakeOffer.vault.mut`; `MakeOffer.vault.rent_exempt`; `MakeOffer.maker.mut`; `MakeOffer.token_mint_a.mint`; `TakeOffer.taker_token_account_a.rent_exempt`; `TakeOffer.maker_token_account_b.rent_exempt`; `TakeOffer.offer.has_one:maker`; `TakeOffer.offer.has_one:token_mint_a`; `TakeOffer.offer.close`; `RefundOffer.offer.has_one:maker`; `RefundOffer.offer.has_one:token_mint_a`; `RefundOffer.offer.close` |
| token-swap | 134 | 107 | `CreateAmm.amm.mut`; `CreateAmm.amm.rent_exempt`; `CreateAmm.payer.mut`; `CreatePool.pool.mut`; `CreatePool.pool.rent_exempt`; `CreatePool.mint_liquidity.mut`; `CreatePool.mint_liquidity.rent_exempt`; `CreatePool.pool_account_a.mut`; `CreatePool.pool_account_a.rent_exempt`; `CreatePool.pool_account_b.mut`; `CreatePool.pool_account_b.rent_exempt`; `CreatePool.amm.seeds`; `CreatePool.pool_authority.seeds`; `CreatePool.payer.mut`; `DepositLiquidity.depositor_account_liquidity.rent_exempt`; `DepositLiquidity.pool.seeds`; `DepositLiquidity.mint_liquidity.seeds`; `WithdrawLiquidity.depositor_account_a.rent_exempt`; `WithdrawLiquidity.depositor_account_b.rent_exempt`; `WithdrawLiquidity.amm.seeds`; `WithdrawLiquidity.pool.seeds`; `WithdrawLiquidity.pool.has_one:mint_a`; `SwapExactTokensForTokens.trader_account_a.rent_exempt`; `SwapExactTokensForTokens.trader_account_b.rent_exempt`; `SwapExactTokensForTokens.amm.seeds`; `SwapExactTokensForTokens.pool.seeds`; `SwapExactTokensForTokens.pool.has_one:mint_a` |

**Total: 312 / 367 caught.** Survivors by reason:

- 21 × after `init`: the System program requires a writable signer and `init` funds the account
- 9 × after `init_if_needed`: the checked deserialization / `init-space` / `init-rent` came first
- 6 × masked: an associated token account checked or created before derives from it
- 6 × seeds over the account's own stored fields: every account the program creates satisfies them
- 5 × `has_one` on an account whose seeds contain the target: the seeds check comes first
- 4 × payer of an `init` / `realloc` of the same instruction: the System CPI needs it writable first
- 2 × `close`: the destination is a System account or a signer, the closed account a PDA of the program
- 1 × the erased IDL authority is the System program's address, which is never writable: `mut` comes first
- 1 × masked: the associated token accounts `init` creates first derive their address from it


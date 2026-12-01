#![feature(prelude_import)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;
pub mod constants {







    use anchor_lang::prelude::*;
    pub const SEED: &str = "anchor";
    pub const ANCHOR_DISCRIMINATOR: usize = 8;
}
pub mod error {
    use anchor_lang::prelude::*;
    #[repr(u32)]
    pub enum ErrorCode { CustomError, }
    #[automatically_derived]
    impl ::core::fmt::Debug for ErrorCode {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "CustomError")
        }
    }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for ErrorCode { }
    #[automatically_derived]
    impl ::core::clone::Clone for ErrorCode {
        #[inline]
        fn clone(&self) -> ErrorCode { *self }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for ErrorCode { }
    impl ErrorCode {
        #[doc = r" Gets the name of this [#enum_name]."]
        pub fn name(&self) -> String {
            match self {
                ErrorCode::CustomError => "CustomError".to_string(),
            }
        }
    }
    impl From<ErrorCode> for u32 {
        fn from(e: ErrorCode) -> u32 {
            e as u32 + anchor_lang::error::ERROR_CODE_OFFSET
        }
    }
    impl From<ErrorCode> for anchor_lang::error::Error {
        fn from(error_code: ErrorCode) -> anchor_lang::error::Error {
            anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                    error_name: error_code.name(),
                    error_code_number: error_code.into(),
                    error_msg: error_code.to_string(),
                    error_origin: None,
                    compared_values: None,
                })
        }
    }
    impl ::std::fmt::Display for ErrorCode {
        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>)
            -> ::std::result::Result<(), ::std::fmt::Error> {
            match self {
                ErrorCode::CustomError =>
                    fmt.write_fmt(format_args!("Custom error message")),
            }
        }
    }
}
pub mod instructions {
    pub mod make_offer {
        use anchor_lang::prelude::*;
        use anchor_spl::{
            associated_token::AssociatedToken,
            token_interface::{Mint, TokenAccount, TokenInterface},
        };
        use crate::{Offer, ANCHOR_DISCRIMINATOR};
        use super::transfer_tokens;
        #[instruction(id: u64)]
        pub struct MakeOffer<'info> {
            #[account(mut)]
            pub maker: Signer<'info>,
            #[account(mint::token_program = token_program)]
            pub token_mint_a: InterfaceAccount<'info, Mint>,
            #[account(mint::token_program = token_program)]
            pub token_mint_b: InterfaceAccount<'info, Mint>,
            #[account(mut, associated_token::mint = token_mint_a,
            associated_token::authority = maker,
            associated_token::token_program = token_program)]
            pub maker_token_account_a: InterfaceAccount<'info, TokenAccount>,
            #[account(init, payer = maker, space = ANCHOR_DISCRIMINATOR +
            Offer::INIT_SPACE, seeds =
            [b"offer", maker.key().as_ref(), id.to_le_bytes().as_ref()],
            bump)]
            pub offer: Account<'info, Offer>,
            #[account(init, payer = maker, associated_token::mint =
            token_mint_a, associated_token::authority = offer,
            associated_token::token_program = token_program)]
            pub vault: InterfaceAccount<'info, TokenAccount>,
            pub associated_token_program: Program<'info, AssociatedToken>,
            pub token_program: Interface<'info, TokenInterface>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> MakeOffer<'info> where 'info: 'info {
            #[doc(hidden)]
            pub const __ANCHOR_IX_PARAM_COUNT: usize = 1usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __anchor_validate_ix_arg_type_0(_arg: &u64) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_1<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_2<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_3<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_4<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_5<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_6<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_7<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_8<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_9<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_10<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_11<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_12<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_13<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_14<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_15<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_16<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_17<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_18<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_19<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_20<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_21<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_22<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_23<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_24<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_25<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_26<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_27<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_28<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_29<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_30<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_31<__T>(_arg: &__T) {}
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, MakeOfferBumps> for
            MakeOffer<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut MakeOfferBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let mut __ix_data = __ix_data;
                let id: u64 =
                    <u64 as
                                    anchor_lang::AnchorDeserialize>::deserialize(&mut __ix_data).map_err(|_|
                                anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
                let maker: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("maker"))?;
                let token_mint_a:
                        anchor_lang::accounts::interface_account::InterfaceAccount<Mint> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_mint_a"))?;
                let token_mint_b:
                        anchor_lang::accounts::interface_account::InterfaceAccount<Mint> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_mint_b"))?;
                let maker_token_account_a:
                        anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("maker_token_account_a"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let offer = &__accounts[0];
                *__accounts = &__accounts[1..];
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let vault = &__accounts[0];
                *__accounts = &__accounts[1..];
                let associated_token_program:
                        anchor_lang::accounts::program::Program<'info,
                        AssociatedToken> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("associated_token_program"))?;
                let token_program:
                        anchor_lang::accounts::interface::Interface<TokenInterface> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[b"offer",
                                    maker.key().as_ref(), id.to_le_bytes().as_ref()],
                        __program_id);
                __bumps.offer = __bump;
                if offer.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("offer").with_pubkeys((offer.key(),
                                    __pda_address)));
                }
                let offer =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let actual_field = AsRef::<AccountInfo>::as_ref(&offer);
                                            let actual_owner = actual_field.owner;
                                            let space = ANCHOR_DISCRIMINATOR + Offer::INIT_SPACE;
                                            let pa: anchor_lang::accounts::account::Account<Offer> =
                                                if !false ||
                                                        actual_owner ==
                                                            &anchor_lang::solana_program::system_program::ID {
                                                    let __current_lamports = offer.lamports();
                                                    if __current_lamports == 0 {
                                                        let space = space;
                                                        let lamports = __anchor_rent.minimum_balance(space);
                                                        let cpi_accounts =
                                                            anchor_lang::system_program::CreateAccount {
                                                                from: maker.to_account_info(),
                                                                to: offer.to_account_info(),
                                                            };
                                                        let cpi_context =
                                                            anchor_lang::context::CpiContext::new(system_program.key(),
                                                                cpi_accounts);
                                                        anchor_lang::system_program::create_account(cpi_context.with_signer(&[&[b"offer",
                                                                                                maker.key().as_ref(), id.to_le_bytes().as_ref(),
                                                                                                &[__bump][..]][..]]), lamports, space as u64,
                                                                __program_id)?;
                                                    } else {
                                                        if maker.key() == offer.key() {
                                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                                error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                                error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                                error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                            filename: "programs/escrow/src/instructions/make_offer.rs",
                                                                                            line: 13u32,
                                                                                        })),
                                                                                compared_values: None,
                                                                            }).with_pubkeys((maker.key(), offer.key())));
                                                        };
                                                        let required_lamports =
                                                            __anchor_rent.minimum_balance(space).max(1).saturating_sub(__current_lamports);
                                                        let cpi_accounts =
                                                            anchor_lang::system_program::CreateAccountAllowPrefund {
                                                                from: maker.to_account_info(),
                                                                to: offer.to_account_info(),
                                                            };
                                                        let cpi_context =
                                                            anchor_lang::context::CpiContext::new(system_program.key(),
                                                                cpi_accounts);
                                                        anchor_lang::system_program::create_account_allow_prefund(cpi_context.with_signer(&[&[b"offer",
                                                                                                maker.key().as_ref(), id.to_le_bytes().as_ref(),
                                                                                                &[__bump][..]][..]]), required_lamports, space as u64,
                                                                __program_id)?;
                                                    }
                                                    match anchor_lang::accounts::account::Account::try_from_unchecked(&offer)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("offer")),
                                                    }
                                                } else {
                                                    match anchor_lang::accounts::account::Account::try_from(&offer)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("offer")),
                                                    }
                                                };
                                            if false {
                                                if space != actual_field.data_len() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSpace).with_account_name("offer").with_values((space,
                                                                    actual_field.data_len())));
                                                }
                                                if actual_owner != __program_id {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintOwner).with_account_name("offer").with_pubkeys((*actual_owner,
                                                                    *__program_id)));
                                                }
                                                {
                                                    let required_lamports =
                                                        __anchor_rent.minimum_balance(space);
                                                    if anchor_lang::Lamports::get_lamports(actual_field) <
                                                            required_lamports {
                                                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("offer"));
                                                    }
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(&offer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("offer"));
                }
                if !__anchor_rent.is_exempt(offer.to_account_info().lamports(),
                            offer.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("offer"));
                }
                let __anchor_rent = Rent::get()?;
                let vault:
                        anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(&vault).owner;
                                            if !false ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: maker.to_account_info(),
                                                                associated_token: vault.to_account_info(),
                                                                authority: offer.to_account_info(),
                                                                mint: token_mint_a.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount> =
                                                match anchor_lang::accounts::interface_account::InterfaceAccount::try_from_unchecked(&vault)
                                                    {
                                                    Ok(val) => val,
                                                    Err(e) => return Err(e.with_account_name("vault")),
                                                };
                                            if false {
                                                if pa.mint != token_mint_a.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("vault").with_pubkeys((pa.mint,
                                                                    token_mint_a.key())));
                                                }
                                                if pa.owner != offer.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("vault").with_pubkeys((pa.owner,
                                                                    offer.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("vault").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&offer.key(),
                                                            &token_mint_a.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("vault"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(&vault).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("vault"));
                }
                if !__anchor_rent.is_exempt(vault.to_account_info().lamports(),
                            vault.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("vault"));
                }
                {
                    let mut __mutable_accounts =
                        ::std::collections::HashSet::new();
                    if let Some(key) = Some(maker_token_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("maker_token_account_a"));
                        }
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&maker).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("maker"));
                }
                {
                    if AsRef::<AccountInfo>::as_ref(&token_mint_a).owner !=
                            &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintMintTokenProgram.into());
                    }
                }
                {
                    if AsRef::<AccountInfo>::as_ref(&token_mint_b).owner !=
                            &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintMintTokenProgram.into());
                    }
                }
                {
                    if AsRef::<AccountInfo>::as_ref(&maker_token_account_a).owner
                            != &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram.into());
                    }
                    let my_owner = maker_token_account_a.owner;
                    let wallet_address = maker.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("maker_token_account_a").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&wallet_address,
                            &token_mint_a.key(), &token_program.key());
                    let my_key = maker_token_account_a.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("maker_token_account_a").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&maker_token_account_a).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("maker_token_account_a"));
                }
                Ok(MakeOffer {
                        maker,
                        token_mint_a,
                        token_mint_b,
                        maker_token_account_a,
                        offer,
                        vault,
                        associated_token_program,
                        token_program,
                        system_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for MakeOffer<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.maker.to_account_infos());
                account_infos.extend(self.token_mint_a.to_account_infos());
                account_infos.extend(self.token_mint_b.to_account_infos());
                account_infos.extend(self.maker_token_account_a.to_account_infos());
                account_infos.extend(self.offer.to_account_infos());
                account_infos.extend(self.vault.to_account_infos());
                account_infos.extend(self.associated_token_program.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for MakeOffer<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.maker.to_account_metas(None));
                account_metas.extend(self.token_mint_a.to_account_metas(None));
                account_metas.extend(self.token_mint_b.to_account_metas(None));
                account_metas.extend(self.maker_token_account_a.to_account_metas(None));
                account_metas.extend(self.offer.to_account_metas(None));
                account_metas.extend(self.vault.to_account_metas(None));
                account_metas.extend(self.associated_token_program.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for MakeOffer<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.maker,
                            program_id).map_err(|e| e.with_account_name("maker"))?;
                anchor_lang::AccountsExit::exit(&self.maker_token_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("maker_token_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.offer,
                            program_id).map_err(|e| e.with_account_name("offer"))?;
                anchor_lang::AccountsExit::exit(&self.vault,
                            program_id).map_err(|e| e.with_account_name("vault"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            MakeOffer<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys.push(self.maker_token_account_a.key());
                keys
            }
        }
        #[automatically_derived]
        impl<'info> MakeOffer<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut MakeOffer<'__info>)
                -> &'__a mut MakeOffer<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct MakeOfferBumps {
            pub offer: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for MakeOfferBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field1_finish(f,
                    "MakeOfferBumps", "offer", &&self.offer)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for MakeOfferBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for MakeOfferBumps {
            #[inline]
            fn clone(&self) -> MakeOfferBumps {
                let _: ::core::clone::AssertParamIsClone<u8>;
                *self
            }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for MakeOfferBumps { }
        impl Default for MakeOfferBumps {
            fn default() -> Self { MakeOfferBumps { offer: u8::MAX } }
        }
        impl<'info> anchor_lang::Bumps for MakeOffer<'info> where 'info: 'info
            {
            type Bumps = MakeOfferBumps;
        }
        #[doc = r" An internal, Anchor generated module. This is used (as an"]
        #[doc = r" implementation detail), to generate a struct for a given"]
        #[doc =
        r" `#[derive(Accounts)]` implementation, where each field is a Pubkey,"]
        #[doc =
        r" instead of an `AccountInfo`. This is useful for clients that want"]
        #[doc =
        r" to generate a list of accounts, without explicitly knowing the"]
        #[doc = r" order all the fields should be in."]
        #[doc = r""]
        #[doc =
        r" To access the struct in this module, one should use the sibling"]
        #[doc =
        r" `accounts` module (also generated), which re-exports this."]
        #[doc(hidden)]
        pub mod __client_accounts_make_offer {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`MakeOffer`]."]
            pub struct MakeOffer {
                pub maker: Pubkey,
                pub token_mint_a: Pubkey,
                pub token_mint_b: Pubkey,
                pub maker_token_account_a: Pubkey,
                pub offer: Pubkey,
                pub vault: Pubkey,
                pub associated_token_program: Pubkey,
                pub token_program: Pubkey,
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                MakeOffer {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker_token_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.offer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.vault,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.associated_token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for MakeOffer {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["maker", "token_mint_a", "token_mint_b",
                                    "maker_token_account_a", "offer", "vault",
                                    "associated_token_program", "token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.maker, &self.token_mint_a, &self.token_mint_b,
                                    &self.maker_token_account_a, &self.offer, &self.vault,
                                    &self.associated_token_program, &self.token_program,
                                    &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "MakeOffer", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for MakeOffer {
                #[inline]
                fn default() -> MakeOffer {
                    MakeOffer {
                        maker: ::core::default::Default::default(),
                        token_mint_a: ::core::default::Default::default(),
                        token_mint_b: ::core::default::Default::default(),
                        maker_token_account_a: ::core::default::Default::default(),
                        offer: ::core::default::Default::default(),
                        vault: ::core::default::Default::default(),
                        associated_token_program: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for MakeOffer { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for MakeOffer { }
            #[automatically_derived]
            impl ::core::clone::Clone for MakeOffer {
                #[inline]
                fn clone(&self) -> MakeOffer {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for MakeOffer {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.maker,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_mint_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.maker_token_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.offer,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.associated_token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.system_program,
                            false));
                    account_metas
                }
            }
        }
        #[doc = r" An internal, Anchor generated module. This is used (as an"]
        #[doc =
        r" implementation detail), to generate a CPI struct for a given"]
        #[doc =
        r" `#[derive(Accounts)]` implementation, where each field is an"]
        #[doc = r" AccountInfo."]
        #[doc = r""]
        #[doc =
        r" To access the struct in this module, one should use the sibling"]
        #[doc =
        r" [`cpi::accounts`] module (also generated), which re-exports this."]
        #[doc(hidden)]
        pub mod __cpi_client_accounts_make_offer {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`MakeOffer`]."]
            pub struct MakeOffer<'info> {
                pub maker: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_mint_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub maker_token_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub offer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub vault: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for MakeOffer<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["maker", "token_mint_a", "token_mint_b",
                                    "maker_token_account_a", "offer", "vault",
                                    "associated_token_program", "token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.maker, &self.token_mint_a, &self.token_mint_b,
                                    &self.maker_token_account_a, &self.offer, &self.vault,
                                    &self.associated_token_program, &self.token_program,
                                    &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "MakeOffer", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for MakeOffer<'info> {
                #[inline]
                fn clone(&self) -> MakeOffer<'info> {
                    MakeOffer {
                        maker: ::core::clone::Clone::clone(&self.maker),
                        token_mint_a: ::core::clone::Clone::clone(&self.token_mint_a),
                        token_mint_b: ::core::clone::Clone::clone(&self.token_mint_b),
                        maker_token_account_a: ::core::clone::Clone::clone(&self.maker_token_account_a),
                        offer: ::core::clone::Clone::clone(&self.offer),
                        vault: ::core::clone::Clone::clone(&self.vault),
                        associated_token_program: ::core::clone::Clone::clone(&self.associated_token_program),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for MakeOffer<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.maker),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_mint_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.maker_token_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.offer),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.associated_token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                MakeOffer<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.maker));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_mint_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.maker_token_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.offer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
        pub fn send_offered_tokens_to_vault(context: &Context<MakeOffer>,
            token_a_offered_amount: u64) -> Result<()> {
            transfer_tokens(&context.accounts.maker_token_account_a,
                &context.accounts.vault, &token_a_offered_amount,
                &context.accounts.token_mint_a, &context.accounts.maker,
                &context.accounts.token_program)
        }
        pub fn save_offer(context: Context<MakeOffer>, id: u64,
            token_b_wanted_amount: u64) -> Result<()> {
            context.accounts.offer.set_inner(Offer {
                    id,
                    maker: context.accounts.maker.key(),
                    token_mint_a: context.accounts.token_mint_a.key(),
                    token_mint_b: context.accounts.token_mint_b.key(),
                    token_b_wanted_amount,
                    bump: context.bumps.offer,
                });
            Ok(())
        }
    }
    pub use make_offer::*;
    pub mod take_offer {
        use anchor_lang::prelude::*;
        use anchor_spl::{
            associated_token::AssociatedToken,
            token_interface::{
                close_account, transfer_checked, CloseAccount, Mint,
                TokenAccount, TokenInterface, TransferChecked,
            },
        };
        use crate::Offer;
        use super::transfer_tokens;
        pub struct TakeOffer<'info> {
            #[account(mut)]
            pub taker: Signer<'info>,
            #[account(mut)]
            pub maker: SystemAccount<'info>,
            pub token_mint_a: InterfaceAccount<'info, Mint>,
            pub token_mint_b: InterfaceAccount<'info, Mint>,
            #[account(init_if_needed, payer = taker, associated_token::mint =
            token_mint_a, associated_token::authority = taker,
            associated_token::token_program = token_program,)]
            pub taker_token_account_a: Box<InterfaceAccount<'info,
            TokenAccount>>,
            #[account(mut, associated_token::mint = token_mint_b,
            associated_token::authority = taker,
            associated_token::token_program = token_program,)]
            pub taker_token_account_b: Box<InterfaceAccount<'info,
            TokenAccount>>,
            #[account(init_if_needed, payer = taker, associated_token::mint =
            token_mint_b, associated_token::authority = maker,
            associated_token::token_program = token_program,)]
            pub maker_token_account_b: Box<InterfaceAccount<'info,
            TokenAccount>>,
            #[account(mut, close = maker, has_one = maker, has_one =
            token_mint_a, has_one = token_mint_b, seeds =
            [b"offer", maker.key().as_ref(), offer.id.to_le_bytes().as_ref()],
            bump = offer.bump)]
            offer: Account<'info, Offer>,
            #[account(mut, associated_token::mint = token_mint_a,
            associated_token::authority = offer,
            associated_token::token_program = token_program,)]
            pub vault: InterfaceAccount<'info, TokenAccount>,
            pub associated_token_program: Program<'info, AssociatedToken>,
            pub token_program: Interface<'info, TokenInterface>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> TakeOffer<'info> where 'info: 'info {
            #[doc(hidden)]
            pub const __ANCHOR_IX_PARAM_COUNT: usize = 0;
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_0<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_1<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_2<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_3<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_4<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_5<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_6<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_7<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_8<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_9<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_10<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_11<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_12<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_13<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_14<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_15<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_16<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_17<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_18<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_19<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_20<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_21<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_22<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_23<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_24<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_25<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_26<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_27<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_28<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_29<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_30<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_31<__T>(_arg: &__T) {}
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, TakeOfferBumps> for
            TakeOffer<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut TakeOfferBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let taker: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("taker"))?;
                let maker: SystemAccount =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("maker"))?;
                let token_mint_a:
                        anchor_lang::accounts::interface_account::InterfaceAccount<Mint> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_mint_a"))?;
                let token_mint_b:
                        anchor_lang::accounts::interface_account::InterfaceAccount<Mint> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_mint_b"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let taker_token_account_a = &__accounts[0];
                *__accounts = &__accounts[1..];
                let taker_token_account_b:
                        Box<anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("taker_token_account_b"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let maker_token_account_b = &__accounts[0];
                *__accounts = &__accounts[1..];
                let offer: anchor_lang::accounts::account::Account<Offer> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("offer"))?;
                let vault:
                        anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("vault"))?;
                let associated_token_program:
                        anchor_lang::accounts::program::Program<'info,
                        AssociatedToken> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("associated_token_program"))?;
                let token_program:
                        anchor_lang::accounts::interface::Interface<TokenInterface> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let taker_token_account_a:
                        Box<anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(taker_token_account_a.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: taker.to_account_info(),
                                                                associated_token: taker_token_account_a.to_account_info(),
                                                                authority: taker.to_account_info(),
                                                                mint: token_mint_a.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::interface_account::InterfaceAccount::try_from_unchecked(&taker_token_account_a)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("taker_token_account_a")),
                                                    });
                                            if true {
                                                if pa.mint != token_mint_a.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("taker_token_account_a").with_pubkeys((pa.mint,
                                                                    token_mint_a.key())));
                                                }
                                                if pa.owner != taker.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("taker_token_account_a").with_pubkeys((pa.owner,
                                                                    taker.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("taker_token_account_a").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&taker.key(),
                                                            &token_mint_a.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("taker_token_account_a"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(taker_token_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("taker_token_account_a"));
                }
                if !__anchor_rent.is_exempt(taker_token_account_a.to_account_info().lamports(),
                            taker_token_account_a.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("taker_token_account_a"));
                }
                let __anchor_rent = Rent::get()?;
                let maker_token_account_b:
                        Box<anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(maker_token_account_b.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: taker.to_account_info(),
                                                                associated_token: maker_token_account_b.to_account_info(),
                                                                authority: maker.to_account_info(),
                                                                mint: token_mint_b.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::interface_account::InterfaceAccount::try_from_unchecked(&maker_token_account_b)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("maker_token_account_b")),
                                                    });
                                            if true {
                                                if pa.mint != token_mint_b.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("maker_token_account_b").with_pubkeys((pa.mint,
                                                                    token_mint_b.key())));
                                                }
                                                if pa.owner != maker.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("maker_token_account_b").with_pubkeys((pa.owner,
                                                                    maker.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("maker_token_account_b").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&maker.key(),
                                                            &token_mint_b.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("maker_token_account_b"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(maker_token_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("maker_token_account_b"));
                }
                if !__anchor_rent.is_exempt(maker_token_account_b.to_account_info().lamports(),
                            maker_token_account_b.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("maker_token_account_b"));
                }
                {
                    let mut __mutable_accounts =
                        ::std::collections::HashSet::new();
                    if let Some(key) = Some(taker_token_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("taker_token_account_a"));
                        }
                    }
                    if let Some(key) = Some(taker_token_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("taker_token_account_b"));
                        }
                    }
                    if let Some(key) = Some(maker_token_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("maker_token_account_b"));
                        }
                    }
                    if let Some(key) = Some(offer.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("offer"));
                        }
                    }
                    if let Some(key) = Some(vault.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("vault"));
                        }
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&taker).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("taker"));
                }
                if !AsRef::<AccountInfo>::as_ref(&maker).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("maker"));
                }
                {
                    if AsRef::<AccountInfo>::as_ref(taker_token_account_b.as_ref()).owner
                            != &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram.into());
                    }
                    let my_owner = taker_token_account_b.owner;
                    let wallet_address = taker.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("taker_token_account_b").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&wallet_address,
                            &token_mint_b.key(), &token_program.key());
                    let my_key = taker_token_account_b.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("taker_token_account_b").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(taker_token_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("taker_token_account_b"));
                }
                let __pda_address =
                    Pubkey::create_program_address(&[b"offer",
                                            maker.key().as_ref(), offer.id.to_le_bytes().as_ref(),
                                            &[offer.bump][..]],
                                &__program_id).map_err(|_|
                                anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("offer"))?;
                if offer.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("offer").with_pubkeys((offer.key(),
                                    __pda_address)));
                }
                if !AsRef::<AccountInfo>::as_ref(&offer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("offer"));
                }
                {
                    let my_key = offer.maker;
                    let target_key = maker.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("offer").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = offer.token_mint_a;
                    let target_key = token_mint_a.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("offer").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = offer.token_mint_b;
                    let target_key = token_mint_b.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("offer").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    if offer.key() == maker.key() {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintClose).with_account_name("offer"));
                    }
                }
                {
                    if AsRef::<AccountInfo>::as_ref(&vault).owner !=
                            &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram.into());
                    }
                    let my_owner = vault.owner;
                    let wallet_address = offer.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("vault").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&wallet_address,
                            &token_mint_a.key(), &token_program.key());
                    let my_key = vault.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("vault").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&vault).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("vault"));
                }
                Ok(TakeOffer {
                        taker,
                        maker,
                        token_mint_a,
                        token_mint_b,
                        taker_token_account_a,
                        taker_token_account_b,
                        maker_token_account_b,
                        offer,
                        vault,
                        associated_token_program,
                        token_program,
                        system_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for TakeOffer<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.taker.to_account_infos());
                account_infos.extend(self.maker.to_account_infos());
                account_infos.extend(self.token_mint_a.to_account_infos());
                account_infos.extend(self.token_mint_b.to_account_infos());
                account_infos.extend(self.taker_token_account_a.to_account_infos());
                account_infos.extend(self.taker_token_account_b.to_account_infos());
                account_infos.extend(self.maker_token_account_b.to_account_infos());
                account_infos.extend(self.offer.to_account_infos());
                account_infos.extend(self.vault.to_account_infos());
                account_infos.extend(self.associated_token_program.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for TakeOffer<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.taker.to_account_metas(None));
                account_metas.extend(self.maker.to_account_metas(None));
                account_metas.extend(self.token_mint_a.to_account_metas(None));
                account_metas.extend(self.token_mint_b.to_account_metas(None));
                account_metas.extend(self.taker_token_account_a.to_account_metas(None));
                account_metas.extend(self.taker_token_account_b.to_account_metas(None));
                account_metas.extend(self.maker_token_account_b.to_account_metas(None));
                account_metas.extend(self.offer.to_account_metas(None));
                account_metas.extend(self.vault.to_account_metas(None));
                account_metas.extend(self.associated_token_program.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for TakeOffer<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.taker,
                            program_id).map_err(|e| e.with_account_name("taker"))?;
                anchor_lang::AccountsExit::exit(&self.maker,
                            program_id).map_err(|e| e.with_account_name("maker"))?;
                anchor_lang::AccountsExit::exit(&self.taker_token_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("taker_token_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.taker_token_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("taker_token_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.maker_token_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("maker_token_account_b"))?;
                {
                    let maker = &self.maker;
                    anchor_lang::AccountsClose::close(&self.offer,
                                maker.to_account_info()).map_err(|e|
                                e.with_account_name("offer"))?;
                }
                anchor_lang::AccountsExit::exit(&self.vault,
                            program_id).map_err(|e| e.with_account_name("vault"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            TakeOffer<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys.push(self.taker_token_account_a.key());
                keys.push(self.taker_token_account_b.key());
                keys.push(self.maker_token_account_b.key());
                keys.push(self.offer.key());
                keys.push(self.vault.key());
                keys
            }
        }
        #[automatically_derived]
        impl<'info> TakeOffer<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut TakeOffer<'__info>)
                -> &'__a mut TakeOffer<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct TakeOfferBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for TakeOfferBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "TakeOfferBumps")
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for TakeOfferBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for TakeOfferBumps {
            #[inline]
            fn clone(&self) -> TakeOfferBumps { *self }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for TakeOfferBumps { }
        impl Default for TakeOfferBumps {
            fn default() -> Self { TakeOfferBumps {} }
        }
        impl<'info> anchor_lang::Bumps for TakeOffer<'info> where 'info: 'info
            {
            type Bumps = TakeOfferBumps;
        }
        #[doc = r" An internal, Anchor generated module. This is used (as an"]
        #[doc = r" implementation detail), to generate a struct for a given"]
        #[doc =
        r" `#[derive(Accounts)]` implementation, where each field is a Pubkey,"]
        #[doc =
        r" instead of an `AccountInfo`. This is useful for clients that want"]
        #[doc =
        r" to generate a list of accounts, without explicitly knowing the"]
        #[doc = r" order all the fields should be in."]
        #[doc = r""]
        #[doc =
        r" To access the struct in this module, one should use the sibling"]
        #[doc =
        r" `accounts` module (also generated), which re-exports this."]
        #[doc(hidden)]
        pub mod __client_accounts_take_offer {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`TakeOffer`]."]
            pub struct TakeOffer {
                pub taker: Pubkey,
                pub maker: Pubkey,
                pub token_mint_a: Pubkey,
                pub token_mint_b: Pubkey,
                pub taker_token_account_a: Pubkey,
                pub taker_token_account_b: Pubkey,
                pub maker_token_account_b: Pubkey,
                pub offer: Pubkey,
                pub vault: Pubkey,
                pub associated_token_program: Pubkey,
                pub token_program: Pubkey,
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                TakeOffer {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.taker,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.taker_token_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.taker_token_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker_token_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.offer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.vault,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.associated_token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for TakeOffer {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["taker", "maker", "token_mint_a", "token_mint_b",
                                    "taker_token_account_a", "taker_token_account_b",
                                    "maker_token_account_b", "offer", "vault",
                                    "associated_token_program", "token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.taker, &self.maker, &self.token_mint_a,
                                    &self.token_mint_b, &self.taker_token_account_a,
                                    &self.taker_token_account_b, &self.maker_token_account_b,
                                    &self.offer, &self.vault, &self.associated_token_program,
                                    &self.token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "TakeOffer", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for TakeOffer {
                #[inline]
                fn default() -> TakeOffer {
                    TakeOffer {
                        taker: ::core::default::Default::default(),
                        maker: ::core::default::Default::default(),
                        token_mint_a: ::core::default::Default::default(),
                        token_mint_b: ::core::default::Default::default(),
                        taker_token_account_a: ::core::default::Default::default(),
                        taker_token_account_b: ::core::default::Default::default(),
                        maker_token_account_b: ::core::default::Default::default(),
                        offer: ::core::default::Default::default(),
                        vault: ::core::default::Default::default(),
                        associated_token_program: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for TakeOffer { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for TakeOffer { }
            #[automatically_derived]
            impl ::core::clone::Clone for TakeOffer {
                #[inline]
                fn clone(&self) -> TakeOffer {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for TakeOffer {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.taker,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.maker,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_mint_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.taker_token_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.taker_token_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.maker_token_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.offer,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.associated_token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.system_program,
                            false));
                    account_metas
                }
            }
        }
        #[doc = r" An internal, Anchor generated module. This is used (as an"]
        #[doc =
        r" implementation detail), to generate a CPI struct for a given"]
        #[doc =
        r" `#[derive(Accounts)]` implementation, where each field is an"]
        #[doc = r" AccountInfo."]
        #[doc = r""]
        #[doc =
        r" To access the struct in this module, one should use the sibling"]
        #[doc =
        r" [`cpi::accounts`] module (also generated), which re-exports this."]
        #[doc(hidden)]
        pub mod __cpi_client_accounts_take_offer {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`TakeOffer`]."]
            pub struct TakeOffer<'info> {
                pub taker: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub maker: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_mint_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub taker_token_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub taker_token_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub maker_token_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub offer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub vault: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for TakeOffer<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["taker", "maker", "token_mint_a", "token_mint_b",
                                    "taker_token_account_a", "taker_token_account_b",
                                    "maker_token_account_b", "offer", "vault",
                                    "associated_token_program", "token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.taker, &self.maker, &self.token_mint_a,
                                    &self.token_mint_b, &self.taker_token_account_a,
                                    &self.taker_token_account_b, &self.maker_token_account_b,
                                    &self.offer, &self.vault, &self.associated_token_program,
                                    &self.token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "TakeOffer", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for TakeOffer<'info> {
                #[inline]
                fn clone(&self) -> TakeOffer<'info> {
                    TakeOffer {
                        taker: ::core::clone::Clone::clone(&self.taker),
                        maker: ::core::clone::Clone::clone(&self.maker),
                        token_mint_a: ::core::clone::Clone::clone(&self.token_mint_a),
                        token_mint_b: ::core::clone::Clone::clone(&self.token_mint_b),
                        taker_token_account_a: ::core::clone::Clone::clone(&self.taker_token_account_a),
                        taker_token_account_b: ::core::clone::Clone::clone(&self.taker_token_account_b),
                        maker_token_account_b: ::core::clone::Clone::clone(&self.maker_token_account_b),
                        offer: ::core::clone::Clone::clone(&self.offer),
                        vault: ::core::clone::Clone::clone(&self.vault),
                        associated_token_program: ::core::clone::Clone::clone(&self.associated_token_program),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for TakeOffer<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.taker),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.maker),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_mint_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.taker_token_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.taker_token_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.maker_token_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.offer),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.associated_token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                TakeOffer<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.taker));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.maker));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_mint_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.taker_token_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.taker_token_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.maker_token_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.offer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
        pub fn send_wanted_tokens_to_maker(ctx: &Context<TakeOffer>)
            -> Result<()> {
            transfer_tokens(&ctx.accounts.taker_token_account_b,
                &ctx.accounts.maker_token_account_b,
                &ctx.accounts.offer.token_b_wanted_amount,
                &ctx.accounts.token_mint_b, &ctx.accounts.taker,
                &ctx.accounts.token_program)
        }
        pub fn withdraw_and_close_vault(ctx: Context<TakeOffer>)
            -> Result<()> {
            let seeds =
                &[b"offer", ctx.accounts.maker.to_account_info().key.as_ref(),
                            &ctx.accounts.offer.id.to_le_bytes()[..],
                            &[ctx.accounts.offer.bump]];
            let signer_seeds = [&seeds[..]];
            let accounts =
                TransferChecked {
                    from: ctx.accounts.vault.to_account_info(),
                    mint: ctx.accounts.token_mint_a.to_account_info(),
                    to: ctx.accounts.taker_token_account_a.to_account_info(),
                    authority: ctx.accounts.offer.to_account_info(),
                };
            let cpi_context =
                CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                    accounts, &signer_seeds);
            transfer_checked(cpi_context, ctx.accounts.vault.amount,
                    ctx.accounts.token_mint_a.decimals)?;
            let accounts =
                CloseAccount {
                    account: ctx.accounts.vault.to_account_info(),
                    destination: ctx.accounts.maker.to_account_info(),
                    authority: ctx.accounts.offer.to_account_info(),
                };
            let cpi_context =
                CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                    accounts, &signer_seeds);
            close_account(cpi_context)
        }
    }
    pub use take_offer::*;
    pub mod refund_offer {
        use anchor_lang::prelude::*;
        use anchor_spl::token_interface::{
            close_account, transfer_checked, CloseAccount, Mint, TokenAccount,
            TokenInterface, TransferChecked,
        };
        use crate::Offer;
        pub struct RefundOffer<'info> {
            #[account(mut)]
            pub maker: Signer<'info>,
            pub token_mint_a: InterfaceAccount<'info, Mint>,
            #[account(mut, associated_token::mint = token_mint_a,
            associated_token::authority = maker,
            associated_token::token_program = token_program,)]
            pub maker_token_account_a: InterfaceAccount<'info, TokenAccount>,
            #[account(mut, close = maker, has_one = maker, has_one =
            token_mint_a, seeds =
            [b"offer", maker.key().as_ref(), offer.id.to_le_bytes().as_ref()],
            bump = offer.bump)]
            offer: Account<'info, Offer>,
            #[account(mut, associated_token::mint = token_mint_a,
            associated_token::authority = offer,
            associated_token::token_program = token_program,)]
            pub vault: InterfaceAccount<'info, TokenAccount>,
            pub token_program: Interface<'info, TokenInterface>,
        }
        #[automatically_derived]
        impl<'info> RefundOffer<'info> where 'info: 'info {
            #[doc(hidden)]
            pub const __ANCHOR_IX_PARAM_COUNT: usize = 0;
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_0<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_1<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_2<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_3<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_4<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_5<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_6<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_7<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_8<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_9<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_10<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_11<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_12<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_13<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_14<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_15<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_16<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_17<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_18<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_19<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_20<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_21<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_22<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_23<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_24<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_25<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_26<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_27<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_28<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_29<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_30<__T>(_arg: &__T) {}
            #[doc(hidden)]
            #[inline(always)]
            #[allow(unused)]
            pub fn __anchor_validate_ix_arg_type_31<__T>(_arg: &__T) {}
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, RefundOfferBumps> for
            RefundOffer<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut RefundOfferBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let maker: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("maker"))?;
                let token_mint_a:
                        anchor_lang::accounts::interface_account::InterfaceAccount<Mint> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_mint_a"))?;
                let maker_token_account_a:
                        anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("maker_token_account_a"))?;
                let offer: anchor_lang::accounts::account::Account<Offer> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("offer"))?;
                let vault:
                        anchor_lang::accounts::interface_account::InterfaceAccount<TokenAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("vault"))?;
                let token_program:
                        anchor_lang::accounts::interface::Interface<TokenInterface> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                {
                    let mut __mutable_accounts =
                        ::std::collections::HashSet::new();
                    if let Some(key) = Some(maker_token_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("maker_token_account_a"));
                        }
                    }
                    if let Some(key) = Some(offer.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("offer"));
                        }
                    }
                    if let Some(key) = Some(vault.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("vault"));
                        }
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&maker).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("maker"));
                }
                {
                    if AsRef::<AccountInfo>::as_ref(&maker_token_account_a).owner
                            != &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram.into());
                    }
                    let my_owner = maker_token_account_a.owner;
                    let wallet_address = maker.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("maker_token_account_a").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&wallet_address,
                            &token_mint_a.key(), &token_program.key());
                    let my_key = maker_token_account_a.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("maker_token_account_a").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&maker_token_account_a).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("maker_token_account_a"));
                }
                let __pda_address =
                    Pubkey::create_program_address(&[b"offer",
                                            maker.key().as_ref(), offer.id.to_le_bytes().as_ref(),
                                            &[offer.bump][..]],
                                &__program_id).map_err(|_|
                                anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("offer"))?;
                if offer.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("offer").with_pubkeys((offer.key(),
                                    __pda_address)));
                }
                if !AsRef::<AccountInfo>::as_ref(&offer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("offer"));
                }
                {
                    let my_key = offer.maker;
                    let target_key = maker.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("offer").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = offer.token_mint_a;
                    let target_key = token_mint_a.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("offer").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    if offer.key() == maker.key() {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintClose).with_account_name("offer"));
                    }
                }
                {
                    if AsRef::<AccountInfo>::as_ref(&vault).owner !=
                            &token_program.key() {
                        return Err(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram.into());
                    }
                    let my_owner = vault.owner;
                    let wallet_address = offer.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("vault").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&wallet_address,
                            &token_mint_a.key(), &token_program.key());
                    let my_key = vault.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("vault").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&vault).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("vault"));
                }
                Ok(RefundOffer {
                        maker,
                        token_mint_a,
                        maker_token_account_a,
                        offer,
                        vault,
                        token_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for RefundOffer<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.maker.to_account_infos());
                account_infos.extend(self.token_mint_a.to_account_infos());
                account_infos.extend(self.maker_token_account_a.to_account_infos());
                account_infos.extend(self.offer.to_account_infos());
                account_infos.extend(self.vault.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for RefundOffer<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.maker.to_account_metas(None));
                account_metas.extend(self.token_mint_a.to_account_metas(None));
                account_metas.extend(self.maker_token_account_a.to_account_metas(None));
                account_metas.extend(self.offer.to_account_metas(None));
                account_metas.extend(self.vault.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for RefundOffer<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.maker,
                            program_id).map_err(|e| e.with_account_name("maker"))?;
                anchor_lang::AccountsExit::exit(&self.maker_token_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("maker_token_account_a"))?;
                {
                    let maker = &self.maker;
                    anchor_lang::AccountsClose::close(&self.offer,
                                maker.to_account_info()).map_err(|e|
                                e.with_account_name("offer"))?;
                }
                anchor_lang::AccountsExit::exit(&self.vault,
                            program_id).map_err(|e| e.with_account_name("vault"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            RefundOffer<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys.push(self.maker_token_account_a.key());
                keys.push(self.offer.key());
                keys.push(self.vault.key());
                keys
            }
        }
        #[automatically_derived]
        impl<'info> RefundOffer<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut RefundOffer<'__info>)
                -> &'__a mut RefundOffer<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct RefundOfferBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for RefundOfferBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "RefundOfferBumps")
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for RefundOfferBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for RefundOfferBumps {
            #[inline]
            fn clone(&self) -> RefundOfferBumps { *self }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for RefundOfferBumps { }
        impl Default for RefundOfferBumps {
            fn default() -> Self { RefundOfferBumps {} }
        }
        impl<'info> anchor_lang::Bumps for RefundOffer<'info> where
            'info: 'info {
            type Bumps = RefundOfferBumps;
        }
        #[doc = r" An internal, Anchor generated module. This is used (as an"]
        #[doc = r" implementation detail), to generate a struct for a given"]
        #[doc =
        r" `#[derive(Accounts)]` implementation, where each field is a Pubkey,"]
        #[doc =
        r" instead of an `AccountInfo`. This is useful for clients that want"]
        #[doc =
        r" to generate a list of accounts, without explicitly knowing the"]
        #[doc = r" order all the fields should be in."]
        #[doc = r""]
        #[doc =
        r" To access the struct in this module, one should use the sibling"]
        #[doc =
        r" `accounts` module (also generated), which re-exports this."]
        #[doc(hidden)]
        pub mod __client_accounts_refund_offer {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`RefundOffer`]."]
            pub struct RefundOffer {
                pub maker: Pubkey,
                pub token_mint_a: Pubkey,
                pub maker_token_account_a: Pubkey,
                pub offer: Pubkey,
                pub vault: Pubkey,
                pub token_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                RefundOffer {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker_token_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.offer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.vault,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for RefundOffer {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["maker", "token_mint_a", "maker_token_account_a", "offer",
                                    "vault", "token_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.maker, &self.token_mint_a,
                                    &self.maker_token_account_a, &self.offer, &self.vault,
                                    &&self.token_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "RefundOffer", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for RefundOffer {
                #[inline]
                fn default() -> RefundOffer {
                    RefundOffer {
                        maker: ::core::default::Default::default(),
                        token_mint_a: ::core::default::Default::default(),
                        maker_token_account_a: ::core::default::Default::default(),
                        offer: ::core::default::Default::default(),
                        vault: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for RefundOffer { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for RefundOffer { }
            #[automatically_derived]
            impl ::core::clone::Clone for RefundOffer {
                #[inline]
                fn clone(&self) -> RefundOffer {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for RefundOffer {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.maker,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.maker_token_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.offer,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas
                }
            }
        }
        #[doc = r" An internal, Anchor generated module. This is used (as an"]
        #[doc =
        r" implementation detail), to generate a CPI struct for a given"]
        #[doc =
        r" `#[derive(Accounts)]` implementation, where each field is an"]
        #[doc = r" AccountInfo."]
        #[doc = r""]
        #[doc =
        r" To access the struct in this module, one should use the sibling"]
        #[doc =
        r" [`cpi::accounts`] module (also generated), which re-exports this."]
        #[doc(hidden)]
        pub mod __cpi_client_accounts_refund_offer {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`RefundOffer`]."]
            pub struct RefundOffer<'info> {
                pub maker: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub maker_token_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub offer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub vault: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for RefundOffer<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["maker", "token_mint_a", "maker_token_account_a", "offer",
                                    "vault", "token_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.maker, &self.token_mint_a,
                                    &self.maker_token_account_a, &self.offer, &self.vault,
                                    &&self.token_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "RefundOffer", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for RefundOffer<'info> {
                #[inline]
                fn clone(&self) -> RefundOffer<'info> {
                    RefundOffer {
                        maker: ::core::clone::Clone::clone(&self.maker),
                        token_mint_a: ::core::clone::Clone::clone(&self.token_mint_a),
                        maker_token_account_a: ::core::clone::Clone::clone(&self.maker_token_account_a),
                        offer: ::core::clone::Clone::clone(&self.offer),
                        vault: ::core::clone::Clone::clone(&self.vault),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for RefundOffer<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.maker),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.maker_token_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.offer),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                RefundOffer<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.maker));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.maker_token_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.offer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos
                }
            }
        }
        pub fn withdraw_and_close_vault_for_refund(ctx: Context<RefundOffer>)
            -> Result<()> {
            let seeds =
                &[b"offer", ctx.accounts.maker.to_account_info().key.as_ref(),
                            &ctx.accounts.offer.id.to_le_bytes()[..],
                            &[ctx.accounts.offer.bump]];
            let signer_seeds = [&seeds[..]];
            let accounts =
                TransferChecked {
                    from: ctx.accounts.vault.to_account_info(),
                    mint: ctx.accounts.token_mint_a.to_account_info(),
                    to: ctx.accounts.maker_token_account_a.to_account_info(),
                    authority: ctx.accounts.offer.to_account_info(),
                };
            let cpi_context =
                CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                    accounts, &signer_seeds);
            transfer_checked(cpi_context, ctx.accounts.vault.amount,
                    ctx.accounts.token_mint_a.decimals)?;
            let accounts =
                CloseAccount {
                    account: ctx.accounts.vault.to_account_info(),
                    destination: ctx.accounts.maker.to_account_info(),
                    authority: ctx.accounts.offer.to_account_info(),
                };
            let cpi_context =
                CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                    accounts, &signer_seeds);
            close_account(cpi_context)
        }
    }
    pub use refund_offer::*;
    pub mod shared {
        use anchor_lang::prelude::*;
        use anchor_spl::token_interface::{
            transfer_checked, Mint, TokenAccount, TokenInterface,
            TransferChecked,
        };
        pub fn transfer_tokens<'info>(from:
                &InterfaceAccount<'info, TokenAccount>,
            to: &InterfaceAccount<'info, TokenAccount>, amount: &u64,
            mint: &InterfaceAccount<'info, Mint>, authority: &Signer<'info>,
            token_program: &Interface<'info, TokenInterface>) -> Result<()> {
            let transfer_accounts =
                TransferChecked {
                    from: from.to_account_info(),
                    mint: mint.to_account_info(),
                    to: to.to_account_info(),
                    authority: authority.to_account_info(),
                };
            let cpi_context =
                CpiContext::new(token_program.key(), transfer_accounts);
            transfer_checked(cpi_context, *amount, mint.decimals)
        }
    }
    pub use shared::*;
}
pub mod state {
    pub mod offer {
        use anchor_lang::prelude::*;
        pub struct Offer {
            pub id: u64,
            pub maker: Pubkey,
            pub token_mint_a: Pubkey,
            pub token_mint_b: Pubkey,
            pub token_b_wanted_amount: u64,
            pub bump: u8,
        }
        #[automatically_derived]
        impl anchor_lang::Space for Offer {
            const INIT_SPACE: usize = 0 + 8 + 32 + 32 + 32 + 8 + 1;
        }
        #[automatically_derived]
        impl anchor_lang::prelude::borsh::ser::BorshSerialize for Offer {
            fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                writer: &mut __W)
                ->
                    ::core::result::Result<(),
                    anchor_lang::prelude::borsh::io::Error> {
                anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.id,
                        writer)?;
                anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.maker,
                        writer)?;
                anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_a,
                        writer)?;
                anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_mint_b,
                        writer)?;
                anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_b_wanted_amount,
                        writer)?;
                anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.bump,
                        writer)?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl anchor_lang::prelude::borsh::de::BorshDeserialize for Offer {
            fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                    &mut __R)
                ->
                    ::core::result::Result<Self,
                    anchor_lang::prelude::borsh::io::Error> {
                Ok(Self {
                        id: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                        maker: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                        token_mint_a: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                        token_mint_b: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                        token_b_wanted_amount: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                        bump: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    })
            }
        }
        #[automatically_derived]
        impl ::core::clone::Clone for Offer {
            #[inline]
            fn clone(&self) -> Offer {
                Offer {
                    id: ::core::clone::Clone::clone(&self.id),
                    maker: ::core::clone::Clone::clone(&self.maker),
                    token_mint_a: ::core::clone::Clone::clone(&self.token_mint_a),
                    token_mint_b: ::core::clone::Clone::clone(&self.token_mint_b),
                    token_b_wanted_amount: ::core::clone::Clone::clone(&self.token_b_wanted_amount),
                    bump: ::core::clone::Clone::clone(&self.bump),
                }
            }
        }
        #[automatically_derived]
        impl anchor_lang::AccountSerialize for Offer {
            fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
                -> anchor_lang::Result<()> {
                if writer.write_all(Offer::DISCRIMINATOR).is_err() {
                    return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
                }
                if AnchorSerialize::serialize(self, writer).is_err() {
                    return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
                }
                Ok(())
            }
        }
        #[automatically_derived]
        impl anchor_lang::AccountDeserialize for Offer {
            fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
                if buf.len() < Offer::DISCRIMINATOR.len() {
                    return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
                }
                let given_disc = &buf[..Offer::DISCRIMINATOR.len()];
                if Offer::DISCRIMINATOR != given_disc {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                        error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                        error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                        error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                        error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                    filename: "programs/escrow/src/state/offer.rs",
                                                    line: 3u32,
                                                })),
                                        compared_values: None,
                                    }).with_account_name("Offer"));
                }
                Self::try_deserialize_unchecked(buf)
            }
            fn try_deserialize_unchecked(buf: &mut &[u8])
                -> anchor_lang::Result<Self> {
                let mut data: &[u8] = &buf[Offer::DISCRIMINATOR.len()..];
                AnchorDeserialize::deserialize(&mut data).map_err(|_|
                        anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
            }
        }
        #[automatically_derived]
        impl anchor_lang::Discriminator for Offer {
            const DISCRIMINATOR: &'static [u8] =
                &[215, 88, 60, 71, 170, 162, 73, 229];
        }
        #[automatically_derived]
        impl anchor_lang::Owner for Offer {
            fn owner() -> Pubkey { { crate::ID } }
        }
    }
    pub use offer::*;
}
use anchor_lang::prelude::*;
pub use constants::*;
pub use instructions::*;
pub use state::*;
#[doc = r" The static program ID"]
pub static ID: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("3o3jk7aj2aGCGsbChkgeNdHcBmeEmGA7BtpnTXdVSgtr");
#[doc = r" Const version of `ID`"]
pub const ID_CONST: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("3o3jk7aj2aGCGsbChkgeNdHcBmeEmGA7BtpnTXdVSgtr");
#[doc = r" Confirms that a given pubkey is equivalent to the program ID"]
pub fn check_id(id: &anchor_lang::solana_program::pubkey::Pubkey) -> bool {
    id == &ID
}
#[doc = r" Returns the program ID"]
pub fn id() -> anchor_lang::solana_program::pubkey::Pubkey { ID }
#[doc = r" Const version of `ID`"]
pub const fn id_const() -> anchor_lang::solana_program::pubkey::Pubkey {
    ID_CONST
}
use self::escrow::*;
/// # Safety
#[no_mangle]
pub unsafe extern "C" fn entrypoint(input: *mut u8) -> u64 {
    let (program_id, accounts, instruction_data) =
        unsafe { ::solana_program_entrypoint::deserialize(input) };
    match entry(program_id, &accounts, instruction_data) {
        Ok(()) => ::solana_program_entrypoint::SUCCESS,
        Err(error) => error.into(),
    }
}
#[doc =
r" The Anchor codegen exposes a programming model where a user defines"]
#[doc = r" a set of methods inside of a `#[program]` module in a way similar"]
#[doc =
r" to writing RPC request handlers. The macro then generates a bunch of"]
#[doc =
r" code wrapping these user defined methods into something that can be"]
#[doc = r" executed on Solana."]
#[doc = r""]
#[doc = r" These methods fall into one category for now."]
#[doc = r""]
#[doc = r" Global methods - regular methods inside of the `#[program]`."]
#[doc = r""]
#[doc = r" Care must be taken by the codegen to prevent collisions between"]
#[doc =
r" methods in these different namespaces. For this reason, Anchor uses"]
#[doc = r" a variant of sighash to perform method dispatch, rather than"]
#[doc = r" something like a simple enum variant discriminator."]
#[doc = r""]
#[doc = r" The execution flow of the generated code can be roughly outlined:"]
#[doc = r""]
#[doc = r" * Start program via the entrypoint."]
#[doc = r" * Check whether the declared program id matches the input program"]
#[doc = r"   id. If it's not, return an error."]
#[doc =
r" * Find and invoke the method based on whether the instruction data"]
#[doc = r"   starts with the method's discriminator."]
#[doc = r" * Run the method handler wrapper. This wraps the code the user"]
#[doc = r"   actually wrote, deserializing the accounts, constructing the"]
#[doc = r"   context, invoking the user's code, and finally running the exit"]
#[doc = r"   routine, which typically persists account changes."]
#[doc = r""]
#[doc = r" The `entry` function here, defines the standard entry to a Solana"]
#[doc = r" program, where execution begins."]
pub fn entry<'info>(program_id: &'info Pubkey,
    accounts: &'info [AccountInfo<'info>], data: &'info [u8])
    -> anchor_lang::solana_program::entrypoint::ProgramResult {
    try_entry(program_id, accounts, data).map_err(|e| { e.log(); e.into() })
}
fn try_entry<'info>(program_id: &'info Pubkey,
    accounts: &'info [AccountInfo<'info>], data: &'info [u8])
    -> anchor_lang::Result<()> {
    if *program_id != ID {
        return Err(anchor_lang::error::ErrorCode::DeclaredProgramIdMismatch.into());
    }
    dispatch(program_id, accounts, data)
}
#[doc = r" Module representing the program."]
pub mod program {
    use super::*;
    #[doc = r" Type representing the program."]
    pub struct Escrow;
    #[automatically_derived]
    impl ::core::clone::Clone for Escrow {
        #[inline]
        fn clone(&self) -> Escrow { Escrow }
    }
    impl anchor_lang::Id for Escrow {
        fn id() -> Pubkey { ID }
    }
}
#[doc = r" Performs method dispatch."]
#[doc = r""]
#[doc =
r" Each instruction's discriminator is checked until the given instruction data starts with"]
#[doc = r" the current discriminator."]
#[doc = r""]
#[doc =
r" If a match is found, the instruction handler is called using the given instruction data"]
#[doc = r" excluding the prepended discriminator bytes."]
#[doc = r""]
#[doc =
r" If no match is found, the fallback function is executed if it exists, or an error is"]
#[doc = r" returned if it doesn't exist."]
fn dispatch<'info>(program_id: &'info Pubkey,
    accounts: &'info [AccountInfo<'info>], data: &'info [u8])
    -> anchor_lang::Result<()> {
    if data.starts_with(instruction::MakeOffer::DISCRIMINATOR) {
        return __private::__global::make_offer(program_id, accounts,
                &data[instruction::MakeOffer::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::TakeOffer::DISCRIMINATOR) {
        return __private::__global::take_offer(program_id, accounts,
                &data[instruction::TakeOffer::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::RefundOffer::DISCRIMINATOR) {
        return __private::__global::refund_offer(program_id, accounts,
                &data[instruction::RefundOffer::DISCRIMINATOR.len()..])
    }
    if data.starts_with(anchor_lang::event::EVENT_IX_TAG_LE) {
        return Err(anchor_lang::error::ErrorCode::EventInstructionStub.into());
    }
    Err(anchor_lang::error::ErrorCode::InstructionFallbackNotFound.into())
}
#[doc = r" Create a private module to not clutter the program's namespace."]
#[doc = r" Defines an entrypoint for each individual instruction handler"]
#[doc = r" wrapper."]
mod __private {
    use super::*;
    #[doc =
    r" __global mod defines wrapped handlers for global instructions."]
    pub mod __global {
        use super::*;
        #[inline(never)]
        pub fn make_offer<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: MakeOffer");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        MakeOffer::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 3usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `MakeOffer<\'_>` expects MORE args, the ix `make_offer(...)` has only 3 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            MakeOffer::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            MakeOffer::__anchor_validate_ix_arg_type_1;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            MakeOffer::__anchor_validate_ix_arg_type_2;
                    };
            let ix =
                instruction::MakeOffer::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::MakeOffer {
                    id, token_a_offered_amount, token_b_wanted_amount } = ix;
            let mut __bumps =
                <MakeOffer as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                MakeOffer::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                escrow::make_offer(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                MakeOffer::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), id, token_a_offered_amount,
                        token_b_wanted_amount)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn take_offer<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: TakeOffer");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        TakeOffer::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 0usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `TakeOffer<\'_>` expects MORE args, the ix `take_offer(...)` has only 0 args."));
                        };
                    }
                };
            let ix =
                instruction::TakeOffer::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::TakeOffer = ix;
            let mut __bumps =
                <TakeOffer as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                TakeOffer::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                escrow::take_offer(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                TakeOffer::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps))?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn refund_offer<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: RefundOffer");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        RefundOffer::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 0usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `RefundOffer<\'_>` expects MORE args, the ix `refund_offer(...)` has only 0 args."));
                        };
                    }
                };
            let ix =
                instruction::RefundOffer::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::RefundOffer = ix;
            let mut __bumps =
                <RefundOffer as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                RefundOffer::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                escrow::refund_offer(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                RefundOffer::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps))?;
            __accounts.exit(__program_id)
        }
    }
}
pub mod escrow {
    use super::*;
    pub fn make_offer(context: Context<MakeOffer>, id: u64,
        token_a_offered_amount: u64, token_b_wanted_amount: u64)
        -> Result<()> {
        instructions::make_offer::send_offered_tokens_to_vault(&context,
                token_a_offered_amount)?;
        instructions::make_offer::save_offer(context, id,
            token_b_wanted_amount)
    }
    pub fn take_offer(context: Context<TakeOffer>) -> Result<()> {
        instructions::take_offer::send_wanted_tokens_to_maker(&context)?;
        instructions::take_offer::withdraw_and_close_vault(context)
    }
    pub fn refund_offer(context: Context<RefundOffer>) -> Result<()> {
        instructions::refund_offer::withdraw_and_close_vault_for_refund(context)
    }
}
#[doc = r" An Anchor generated module containing the program's set of"]
#[doc =
r" instructions, where each method handler in the `#[program]` mod is"]
#[doc = r" associated with a struct defining the input arguments to the"]
#[doc =
r" method. These should be used directly, when one wants to serialize"]
#[doc = r" Anchor instruction data, for example, when specifying"]
#[doc = r" instructions on a client."]
pub mod instruction {
    use super::*;
    #[doc = r" Instruction."]
    pub struct MakeOffer {
        pub id: u64,
        pub token_a_offered_amount: u64,
        pub token_b_wanted_amount: u64,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for MakeOffer {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.id,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_a_offered_amount,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_b_wanted_amount,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for MakeOffer {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    id: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    token_a_offered_amount: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    token_b_wanted_amount: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for MakeOffer {
        #[inline]
        fn clone(&self) -> MakeOffer {
            MakeOffer {
                id: ::core::clone::Clone::clone(&self.id),
                token_a_offered_amount: ::core::clone::Clone::clone(&self.token_a_offered_amount),
                token_b_wanted_amount: ::core::clone::Clone::clone(&self.token_b_wanted_amount),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for MakeOffer {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f, "MakeOffer",
                "id", &self.id, "token_a_offered_amount",
                &self.token_a_offered_amount, "token_b_wanted_amount",
                &&self.token_b_wanted_amount)
        }
    }
    impl anchor_lang::Discriminator for MakeOffer {
        const DISCRIMINATOR: &'static [u8] =
            &[214, 98, 97, 35, 59, 12, 44, 178];
    }
    impl anchor_lang::InstructionData for MakeOffer {}
    impl anchor_lang::Owner for MakeOffer {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct TakeOffer;
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for TakeOffer {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for TakeOffer {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {})
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for TakeOffer {
        #[inline]
        fn clone(&self) -> TakeOffer { TakeOffer }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TakeOffer {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "TakeOffer")
        }
    }
    impl anchor_lang::Discriminator for TakeOffer {
        const DISCRIMINATOR: &'static [u8] =
            &[128, 156, 242, 207, 237, 192, 103, 240];
    }
    impl anchor_lang::InstructionData for TakeOffer {}
    impl anchor_lang::Owner for TakeOffer {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct RefundOffer;
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for RefundOffer {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for RefundOffer {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {})
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for RefundOffer {
        #[inline]
        fn clone(&self) -> RefundOffer { RefundOffer }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for RefundOffer {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "RefundOffer")
        }
    }
    impl anchor_lang::Discriminator for RefundOffer {
        const DISCRIMINATOR: &'static [u8] =
            &[171, 18, 70, 32, 244, 121, 60, 75];
    }
    impl anchor_lang::InstructionData for RefundOffer {}
    impl anchor_lang::Owner for RefundOffer {
        fn owner() -> Pubkey { ID }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_refund_offer::*;
    pub use crate::__client_accounts_take_offer::*;
    pub use crate::__client_accounts_make_offer::*;
}

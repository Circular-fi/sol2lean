#![feature(prelude_import)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;
use anchor_lang::prelude::*;

mod constants {

    // Set the correct key here






    use anchor_lang::prelude::*;
    pub const MINIMUM_LIQUIDITY: u64 = 100;
    pub const AUTHORITY_SEED: &[u8] = b"authority";
    pub const LIQUIDITY_SEED: &[u8] = b"liquidity";
}
mod errors {
    use anchor_lang::prelude::*;
    #[repr(u32)]
    pub enum TutorialError {
        InvalidFee,
        InvalidMint,
        DepositTooSmall,
        OutputTooSmall,
        InvariantViolated,
        MathOverflow,
        InvalidPoolState,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TutorialError {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f,
                match self {
                    TutorialError::InvalidFee => "InvalidFee",
                    TutorialError::InvalidMint => "InvalidMint",
                    TutorialError::DepositTooSmall => "DepositTooSmall",
                    TutorialError::OutputTooSmall => "OutputTooSmall",
                    TutorialError::InvariantViolated => "InvariantViolated",
                    TutorialError::MathOverflow => "MathOverflow",
                    TutorialError::InvalidPoolState => "InvalidPoolState",
                })
        }
    }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for TutorialError { }
    #[automatically_derived]
    impl ::core::clone::Clone for TutorialError {
        #[inline]
        fn clone(&self) -> TutorialError { *self }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for TutorialError { }
    impl TutorialError {
        #[doc = r" Gets the name of this [#enum_name]."]
        pub fn name(&self) -> String {
            match self {
                TutorialError::InvalidFee => "InvalidFee".to_string(),
                TutorialError::InvalidMint => "InvalidMint".to_string(),
                TutorialError::DepositTooSmall =>
                    "DepositTooSmall".to_string(),
                TutorialError::OutputTooSmall => "OutputTooSmall".to_string(),
                TutorialError::InvariantViolated =>
                    "InvariantViolated".to_string(),
                TutorialError::MathOverflow => "MathOverflow".to_string(),
                TutorialError::InvalidPoolState =>
                    "InvalidPoolState".to_string(),
            }
        }
    }
    impl From<TutorialError> for u32 {
        fn from(e: TutorialError) -> u32 {
            e as u32 + anchor_lang::error::ERROR_CODE_OFFSET
        }
    }
    impl From<TutorialError> for anchor_lang::error::Error {
        fn from(error_code: TutorialError) -> anchor_lang::error::Error {
            anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                    error_name: error_code.name(),
                    error_code_number: error_code.into(),
                    error_msg: error_code.to_string(),
                    error_origin: None,
                    compared_values: None,
                })
        }
    }
    impl ::std::fmt::Display for TutorialError {
        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>)
            -> ::std::result::Result<(), ::std::fmt::Error> {
            match self {
                TutorialError::InvalidFee =>
                    fmt.write_fmt(format_args!("Invalid fee value")),
                TutorialError::InvalidMint =>
                    fmt.write_fmt(format_args!("Invalid mint for the pool")),
                TutorialError::DepositTooSmall =>
                    fmt.write_fmt(format_args!("Depositing too little liquidity")),
                TutorialError::OutputTooSmall =>
                    fmt.write_fmt(format_args!("Output is below the minimum expected")),
                TutorialError::InvariantViolated =>
                    fmt.write_fmt(format_args!("Invariant does not hold")),
                TutorialError::MathOverflow =>
                    fmt.write_fmt(format_args!("Math overflowed")),
                TutorialError::InvalidPoolState =>
                    fmt.write_fmt(format_args!("Pool must have reserves of both tokens")),
            }
        }
    }
}
mod instructions {
    mod create_amm {
        use anchor_lang::prelude::*;
        use crate::{errors::*, state::Amm};
        pub fn create_amm(ctx: Context<CreateAmm>, id: Pubkey, fee: u16)
            -> Result<()> {
            let amm = &mut ctx.accounts.amm;
            amm.id = id;
            amm.admin = ctx.accounts.admin.key();
            amm.fee = fee;
            Ok(())
        }
        #[instruction(id: Pubkey, fee: u16)]
        pub struct CreateAmm<'info> {
            #[account(init, payer = payer, space = Amm::LEN, seeds =
            [id.as_ref()], bump, constraint = fee < 10000 @
            TutorialError::InvalidFee,)]
            pub amm: Account<'info, Amm>,
            /// The admin of the AMM
            /// CHECK: Read only, delegatable creation
            pub admin: AccountInfo<'info>,
            /// The account paying for all rents
            #[account(mut)]
            pub payer: Signer<'info>,
            /// Solana ecosystem accounts
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> CreateAmm<'info> where 'info: 'info {
            #[doc(hidden)]
            pub const __ANCHOR_IX_PARAM_COUNT: usize = 2usize;
            #[doc(hidden)]
            #[inline(always)]
            pub fn __anchor_validate_ix_arg_type_0(_arg: &Pubkey) {}
            #[doc(hidden)]
            #[inline(always)]
            pub fn __anchor_validate_ix_arg_type_1(_arg: &u16) {}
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
        impl<'info> anchor_lang::Accounts<'info, CreateAmmBumps> for
            CreateAmm<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut CreateAmmBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let mut __ix_data = __ix_data;
                let id: Pubkey =
                    <Pubkey as
                                    anchor_lang::AnchorDeserialize>::deserialize(&mut __ix_data).map_err(|_|
                                anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
                let fee: u16 =
                    <u16 as
                                    anchor_lang::AnchorDeserialize>::deserialize(&mut __ix_data).map_err(|_|
                                anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let amm = &__accounts[0];
                *__accounts = &__accounts[1..];
                let admin: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("admin"))?;
                ::anchor_lang::deprecated_account_info_usage();
                let payer: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("payer"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[id.as_ref()], __program_id);
                __bumps.amm = __bump;
                if amm.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("amm").with_pubkeys((amm.key(),
                                    __pda_address)));
                }
                let amm =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let actual_field = AsRef::<AccountInfo>::as_ref(&amm);
                                            let actual_owner = actual_field.owner;
                                            let space = Amm::LEN;
                                            let pa: anchor_lang::accounts::account::Account<Amm> =
                                                if !false ||
                                                        actual_owner ==
                                                            &anchor_lang::solana_program::system_program::ID {
                                                    let __current_lamports = amm.lamports();
                                                    if __current_lamports == 0 {
                                                        let space = space;
                                                        let lamports = __anchor_rent.minimum_balance(space);
                                                        let cpi_accounts =
                                                            anchor_lang::system_program::CreateAccount {
                                                                from: payer.to_account_info(),
                                                                to: amm.to_account_info(),
                                                            };
                                                        let cpi_context =
                                                            anchor_lang::context::CpiContext::new(system_program.key(),
                                                                cpi_accounts);
                                                        anchor_lang::system_program::create_account(cpi_context.with_signer(&[&[id.as_ref(),
                                                                                                &[__bump][..]][..]]), lamports, space as u64,
                                                                __program_id)?;
                                                    } else {
                                                        if payer.key() == amm.key() {
                                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                                error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                                error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                                error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                            filename: "programs/token-swap/src/instructions/create_amm.rs",
                                                                                            line: 14u32,
                                                                                        })),
                                                                                compared_values: None,
                                                                            }).with_pubkeys((payer.key(), amm.key())));
                                                        };
                                                        let required_lamports =
                                                            __anchor_rent.minimum_balance(space).max(1).saturating_sub(__current_lamports);
                                                        let cpi_accounts =
                                                            anchor_lang::system_program::CreateAccountAllowPrefund {
                                                                from: payer.to_account_info(),
                                                                to: amm.to_account_info(),
                                                            };
                                                        let cpi_context =
                                                            anchor_lang::context::CpiContext::new(system_program.key(),
                                                                cpi_accounts);
                                                        anchor_lang::system_program::create_account_allow_prefund(cpi_context.with_signer(&[&[id.as_ref(),
                                                                                                &[__bump][..]][..]]), required_lamports, space as u64,
                                                                __program_id)?;
                                                    }
                                                    match anchor_lang::accounts::account::Account::try_from_unchecked(&amm)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("amm")),
                                                    }
                                                } else {
                                                    match anchor_lang::accounts::account::Account::try_from(&amm)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("amm")),
                                                    }
                                                };
                                            if false {
                                                if space != actual_field.data_len() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSpace).with_account_name("amm").with_values((space,
                                                                    actual_field.data_len())));
                                                }
                                                if actual_owner != __program_id {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintOwner).with_account_name("amm").with_pubkeys((*actual_owner,
                                                                    *__program_id)));
                                                }
                                                {
                                                    let required_lamports =
                                                        __anchor_rent.minimum_balance(space);
                                                    if anchor_lang::Lamports::get_lamports(actual_field) <
                                                            required_lamports {
                                                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("amm"));
                                                    }
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(&amm).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("amm"));
                }
                if !(fee < 10000) {
                    return Err(anchor_lang::error::Error::from(TutorialError::InvalidFee).with_account_name("amm"));
                }
                if !__anchor_rent.is_exempt(amm.to_account_info().lamports(),
                            amm.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("amm"));
                }
                if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
                }
                Ok(CreateAmm { amm, admin, payer, system_program })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for CreateAmm<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.amm.to_account_infos());
                account_infos.extend(self.admin.to_account_infos());
                account_infos.extend(self.payer.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for CreateAmm<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.amm.to_account_metas(None));
                account_metas.extend(self.admin.to_account_metas(None));
                account_metas.extend(self.payer.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for CreateAmm<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.amm,
                            program_id).map_err(|e| e.with_account_name("amm"))?;
                anchor_lang::AccountsExit::exit(&self.payer,
                            program_id).map_err(|e| e.with_account_name("payer"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            CreateAmm<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys
            }
        }
        #[automatically_derived]
        impl<'info> CreateAmm<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut CreateAmm<'__info>)
                -> &'__a mut CreateAmm<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct CreateAmmBumps {
            pub amm: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for CreateAmmBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field1_finish(f,
                    "CreateAmmBumps", "amm", &&self.amm)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for CreateAmmBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for CreateAmmBumps {
            #[inline]
            fn clone(&self) -> CreateAmmBumps {
                let _: ::core::clone::AssertParamIsClone<u8>;
                *self
            }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for CreateAmmBumps { }
        impl Default for CreateAmmBumps {
            fn default() -> Self { CreateAmmBumps { amm: u8::MAX } }
        }
        impl<'info> anchor_lang::Bumps for CreateAmm<'info> where 'info: 'info
            {
            type Bumps = CreateAmmBumps;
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
        pub mod __client_accounts_create_amm {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`CreateAmm`]."]
            pub struct CreateAmm {
                pub amm: Pubkey,
                #[doc = r#"The admin of the AMM"#]
                pub admin: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub payer: Pubkey,
                #[doc = r#"Solana ecosystem accounts"#]
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                CreateAmm {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amm,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.admin,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for CreateAmm {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    ::core::fmt::Formatter::debug_struct_field4_finish(f,
                        "CreateAmm", "amm", &self.amm, "admin", &self.admin,
                        "payer", &self.payer, "system_program",
                        &&self.system_program)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for CreateAmm {
                #[inline]
                fn default() -> CreateAmm {
                    CreateAmm {
                        amm: ::core::default::Default::default(),
                        admin: ::core::default::Default::default(),
                        payer: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for CreateAmm { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for CreateAmm { }
            #[automatically_derived]
            impl ::core::clone::Clone for CreateAmm {
                #[inline]
                fn clone(&self) -> CreateAmm {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for CreateAmm {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.amm,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.admin,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                            is_signer.unwrap_or(true)));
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
        pub mod __cpi_client_accounts_create_amm {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`CreateAmm`]."]
            pub struct CreateAmm<'info> {
                pub amm: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The admin of the AMM"#]
                pub admin: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"Solana ecosystem accounts"#]
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for CreateAmm<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    ::core::fmt::Formatter::debug_struct_field4_finish(f,
                        "CreateAmm", "amm", &self.amm, "admin", &self.admin,
                        "payer", &self.payer, "system_program",
                        &&self.system_program)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for CreateAmm<'info> {
                #[inline]
                fn clone(&self) -> CreateAmm<'info> {
                    CreateAmm {
                        amm: ::core::clone::Clone::clone(&self.amm),
                        admin: ::core::clone::Clone::clone(&self.admin),
                        payer: ::core::clone::Clone::clone(&self.payer),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for CreateAmm<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.amm),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.admin),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                CreateAmm<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.amm));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.admin));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
    }
    mod create_pool {
        use anchor_lang::prelude::*;
        use anchor_spl::{
            associated_token::AssociatedToken,
            token::{Mint, Token, TokenAccount},
        };
        use crate::{
            constants::{AUTHORITY_SEED, LIQUIDITY_SEED},
            state::{Amm, Pool},
        };
        pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
            let pool = &mut ctx.accounts.pool;
            pool.amm = ctx.accounts.amm.key();
            pool.mint_a = ctx.accounts.mint_a.key();
            pool.mint_b = ctx.accounts.mint_b.key();
            Ok(())
        }
        pub struct CreatePool<'info> {
            #[account(seeds = [amm.id.as_ref()], bump,)]
            pub amm: Box<Account<'info, Amm>>,
            #[account(init, payer = payer, space = Pool::LEN, seeds =
            [amm.key().as_ref(), mint_a.key().as_ref(),
            mint_b.key().as_ref(),], bump,)]
            pub pool: Box<Account<'info, Pool>>,
            /// CHECK: Read only authority
            #[account(seeds =
            [amm.key().as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            AUTHORITY_SEED,], bump,)]
            pub pool_authority: AccountInfo<'info>,
            #[account(init, payer = payer, seeds =
            [amm.key().as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            LIQUIDITY_SEED,], bump, mint::decimals = 6, mint::authority =
            pool_authority,)]
            pub mint_liquidity: Box<Account<'info, Mint>>,
            pub mint_a: Box<Account<'info, Mint>>,
            pub mint_b: Box<Account<'info, Mint>>,
            #[account(init, payer = payer, associated_token::mint = mint_a,
            associated_token::authority = pool_authority,)]
            pub pool_account_a: Box<Account<'info, TokenAccount>>,
            #[account(init, payer = payer, associated_token::mint = mint_b,
            associated_token::authority = pool_authority,)]
            pub pool_account_b: Box<Account<'info, TokenAccount>>,
            /// The account paying for all rents
            #[account(mut)]
            pub payer: Signer<'info>,
            /// Solana ecosystem accounts
            pub token_program: Program<'info, Token>,
            pub associated_token_program: Program<'info, AssociatedToken>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> CreatePool<'info> where 'info: 'info {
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
        impl<'info> anchor_lang::Accounts<'info, CreatePoolBumps> for
            CreatePool<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut CreatePoolBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let amm: Box<anchor_lang::accounts::account::Account<Amm>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("amm"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let pool = &__accounts[0];
                *__accounts = &__accounts[1..];
                let pool_authority: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_authority"))?;
                ::anchor_lang::deprecated_account_info_usage();
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let mint_liquidity = &__accounts[0];
                *__accounts = &__accounts[1..];
                let mint_a:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_a"))?;
                let mint_b:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_b"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let pool_account_a = &__accounts[0];
                *__accounts = &__accounts[1..];
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let pool_account_b = &__accounts[0];
                *__accounts = &__accounts[1..];
                let payer: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("payer"))?;
                let token_program:
                        anchor_lang::accounts::program::Program<'info, Token> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                let associated_token_program:
                        anchor_lang::accounts::program::Program<'info,
                        AssociatedToken> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("associated_token_program"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[amm.key().as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref()],
                        __program_id);
                __bumps.pool = __bump;
                if pool.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool").with_pubkeys((pool.key(),
                                    __pda_address)));
                }
                let pool =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let actual_field =
                                                AsRef::<AccountInfo>::as_ref(pool.as_ref());
                                            let actual_owner = actual_field.owner;
                                            let space = Pool::LEN;
                                            let pa: Box<anchor_lang::accounts::account::Account<Pool>> =
                                                if !false ||
                                                        actual_owner ==
                                                            &anchor_lang::solana_program::system_program::ID {
                                                    let __current_lamports = pool.lamports();
                                                    if __current_lamports == 0 {
                                                        let space = space;
                                                        let lamports = __anchor_rent.minimum_balance(space);
                                                        let cpi_accounts =
                                                            anchor_lang::system_program::CreateAccount {
                                                                from: payer.to_account_info(),
                                                                to: pool.to_account_info(),
                                                            };
                                                        let cpi_context =
                                                            anchor_lang::context::CpiContext::new(system_program.key(),
                                                                cpi_accounts);
                                                        anchor_lang::system_program::create_account(cpi_context.with_signer(&[&[amm.key().as_ref(),
                                                                                                mint_a.key().as_ref(), mint_b.key().as_ref(),
                                                                                                &[__bump][..]][..]]), lamports, space as u64,
                                                                __program_id)?;
                                                    } else {
                                                        if payer.key() == pool.key() {
                                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                                error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                                error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                                error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                            filename: "programs/token-swap/src/instructions/create_pool.rs",
                                                                                            line: 21u32,
                                                                                        })),
                                                                                compared_values: None,
                                                                            }).with_pubkeys((payer.key(), pool.key())));
                                                        };
                                                        let required_lamports =
                                                            __anchor_rent.minimum_balance(space).max(1).saturating_sub(__current_lamports);
                                                        let cpi_accounts =
                                                            anchor_lang::system_program::CreateAccountAllowPrefund {
                                                                from: payer.to_account_info(),
                                                                to: pool.to_account_info(),
                                                            };
                                                        let cpi_context =
                                                            anchor_lang::context::CpiContext::new(system_program.key(),
                                                                cpi_accounts);
                                                        anchor_lang::system_program::create_account_allow_prefund(cpi_context.with_signer(&[&[amm.key().as_ref(),
                                                                                                mint_a.key().as_ref(), mint_b.key().as_ref(),
                                                                                                &[__bump][..]][..]]), required_lamports, space as u64,
                                                                __program_id)?;
                                                    }
                                                    Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&pool)
                                                            {
                                                            Ok(val) => val,
                                                            Err(e) => return Err(e.with_account_name("pool")),
                                                        })
                                                } else {
                                                    Box::new(match anchor_lang::accounts::account::Account::try_from(&pool)
                                                            {
                                                            Ok(val) => val,
                                                            Err(e) => return Err(e.with_account_name("pool")),
                                                        })
                                                };
                                            if false {
                                                if space != actual_field.data_len() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSpace).with_account_name("pool").with_values((space,
                                                                    actual_field.data_len())));
                                                }
                                                if actual_owner != __program_id {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintOwner).with_account_name("pool").with_pubkeys((*actual_owner,
                                                                    *__program_id)));
                                                }
                                                {
                                                    let required_lamports =
                                                        __anchor_rent.minimum_balance(space);
                                                    if anchor_lang::Lamports::get_lamports(actual_field) <
                                                            required_lamports {
                                                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("pool"));
                                                    }
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(pool.as_ref()).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool"));
                }
                if !__anchor_rent.is_exempt(pool.to_account_info().lamports(),
                            pool.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("pool"));
                }
                let __anchor_rent = Rent::get()?;
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[amm.key().as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    LIQUIDITY_SEED], __program_id);
                __bumps.mint_liquidity = __bump;
                if mint_liquidity.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("mint_liquidity").with_pubkeys((mint_liquidity.key(),
                                    __pda_address)));
                }
                let mint_liquidity:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(&mint_liquidity).owner;
                                            if !false ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                let __current_lamports = mint_liquidity.lamports();
                                                if __current_lamports == 0 {
                                                    let space = ::anchor_spl::token::Mint::LEN;
                                                    let lamports = __anchor_rent.minimum_balance(space);
                                                    let cpi_accounts =
                                                        anchor_lang::system_program::CreateAccount {
                                                            from: payer.to_account_info(),
                                                            to: mint_liquidity.to_account_info(),
                                                        };
                                                    let cpi_context =
                                                        anchor_lang::context::CpiContext::new(system_program.key(),
                                                            cpi_accounts);
                                                    anchor_lang::system_program::create_account(cpi_context.with_signer(&[&[amm.key().as_ref(),
                                                                                            mint_a.key().as_ref(), mint_b.key().as_ref(),
                                                                                            LIQUIDITY_SEED, &[__bump][..]][..]]), lamports,
                                                            space as u64, &token_program.key())?;
                                                } else {
                                                    if payer.key() == mint_liquidity.key() {
                                                        return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                            error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                            error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                            error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                        filename: "programs/token-swap/src/instructions/create_pool.rs",
                                                                                        line: 21u32,
                                                                                    })),
                                                                            compared_values: None,
                                                                        }).with_pubkeys((payer.key(), mint_liquidity.key())));
                                                    };
                                                    let required_lamports =
                                                        __anchor_rent.minimum_balance(::anchor_spl::token::Mint::LEN).max(1).saturating_sub(__current_lamports);
                                                    let cpi_accounts =
                                                        anchor_lang::system_program::CreateAccountAllowPrefund {
                                                            from: payer.to_account_info(),
                                                            to: mint_liquidity.to_account_info(),
                                                        };
                                                    let cpi_context =
                                                        anchor_lang::context::CpiContext::new(system_program.key(),
                                                            cpi_accounts);
                                                    anchor_lang::system_program::create_account_allow_prefund(cpi_context.with_signer(&[&[amm.key().as_ref(),
                                                                                            mint_a.key().as_ref(), mint_b.key().as_ref(),
                                                                                            LIQUIDITY_SEED, &[__bump][..]][..]]), required_lamports,
                                                            ::anchor_spl::token::Mint::LEN as u64,
                                                            &token_program.key())?;
                                                }
                                                let cpi_program_id = token_program.key();
                                                if let Some(extensions) =
                                                        Option::<&::anchor_spl::token_interface::ExtensionsVec>::None
                                                    {
                                                    for e in extensions {
                                                        match e {
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::GroupPointer
                                                                => {
                                                                ::anchor_spl::token_interface::group_pointer_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::GroupPointerInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }), Option::<anchor_lang::prelude::Pubkey>::None,
                                                                        Option::<anchor_lang::prelude::Pubkey>::None)?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::GroupMemberPointer
                                                                => {
                                                                ::anchor_spl::token_interface::group_member_pointer_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::GroupMemberPointerInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }), Option::<anchor_lang::prelude::Pubkey>::None,
                                                                        Option::<anchor_lang::prelude::Pubkey>::None)?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::MetadataPointer
                                                                => {
                                                                ::anchor_spl::token_interface::metadata_pointer_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::MetadataPointerInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }), Option::<anchor_lang::prelude::Pubkey>::None,
                                                                        Option::<anchor_lang::prelude::Pubkey>::None)?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::MintCloseAuthority
                                                                => {
                                                                ::anchor_spl::token_interface::mint_close_authority_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::MintCloseAuthorityInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }), Option::<&anchor_lang::prelude::Pubkey>::None)?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::TransferHook
                                                                => {
                                                                ::anchor_spl::token_interface::transfer_hook_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::TransferHookInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }), Option::<anchor_lang::prelude::Pubkey>::None,
                                                                        Option::<anchor_lang::prelude::Pubkey>::None)?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::NonTransferable
                                                                => {
                                                                ::anchor_spl::token_interface::non_transferable_mint_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::NonTransferableMintInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }))?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::PermanentDelegate
                                                                => {
                                                                ::anchor_spl::token_interface::permanent_delegate_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::PermanentDelegateInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }),
                                                                        Option::<&anchor_lang::prelude::Pubkey>::None.unwrap())?;
                                                            }
                                                            ::anchor_spl::token_interface::spl_token_2022::extension::ExtensionType::Pausable
                                                                => {
                                                                ::anchor_spl::token_interface::pausable_initialize(anchor_lang::context::CpiContext::new(cpi_program_id,
                                                                            ::anchor_spl::token_interface::PausableInitialize {
                                                                                token_program_id: token_program.to_account_info(),
                                                                                mint: mint_liquidity.to_account_info(),
                                                                            }), Option::<anchor_lang::prelude::Pubkey>::None.unwrap())?;
                                                            }
                                                            _ => {
                                                                ::core::panicking::panic_fmt(format_args!("not implemented: {0}",
                                                                        format_args!("{0:?}", e)));
                                                            }
                                                        }
                                                    };
                                                }
                                                let accounts =
                                                    ::anchor_spl::token_interface::InitializeMint2 {
                                                        mint: mint_liquidity.to_account_info(),
                                                    };
                                                let cpi_ctx =
                                                    anchor_lang::context::CpiContext::new(cpi_program_id,
                                                        accounts);
                                                ::anchor_spl::token_interface::initialize_mint2(cpi_ctx, 6,
                                                        &pool_authority.key(),
                                                        Option::<&anchor_lang::prelude::Pubkey>::None)?;
                                            }
                                            let pa: Box<anchor_lang::accounts::account::Account<Mint>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&mint_liquidity)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("mint_liquidity")),
                                                    });
                                            if false {
                                                if pa.mint_authority !=
                                                        anchor_lang::solana_program::program_option::COption::Some(pool_authority.key())
                                                    {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMintMintAuthority).with_account_name("mint_liquidity"));
                                                }
                                                if pa.freeze_authority.as_ref().map(|actual_freeze_authority|
                                                                Option::<&anchor_lang::prelude::Pubkey>::None.as_ref().map(|expected_freeze_authority|
                                                                            actual_freeze_authority !=
                                                                                *expected_freeze_authority).unwrap_or(true)).unwrap_or(Option::<&anchor_lang::prelude::Pubkey>::None.is_some())
                                                    {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMintFreezeAuthority).with_account_name("mint_liquidity"));
                                                }
                                                if pa.decimals != 6 {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMintDecimals).with_account_name("mint_liquidity").with_values((pa.decimals,
                                                                    6)));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMintTokenProgram).with_account_name("mint_liquidity").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(mint_liquidity.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("mint_liquidity"));
                }
                if !__anchor_rent.is_exempt(mint_liquidity.to_account_info().lamports(),
                            mint_liquidity.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("mint_liquidity"));
                }
                let __anchor_rent = Rent::get()?;
                let pool_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(pool_account_a.as_ref()).owner;
                                            if !false ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: pool_account_a.to_account_info(),
                                                                authority: pool_authority.to_account_info(),
                                                                mint: mint_a.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&pool_account_a)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("pool_account_a")),
                                                    });
                                            if false {
                                                if pa.mint != mint_a.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("pool_account_a").with_pubkeys((pa.mint,
                                                                    mint_a.key())));
                                                }
                                                if pa.owner != pool_authority.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_a").with_pubkeys((pa.owner,
                                                                    pool_authority.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("pool_account_a").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&pool_authority.key(),
                                                            &mint_a.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("pool_account_a"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(pool_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_a"));
                }
                if !__anchor_rent.is_exempt(pool_account_a.to_account_info().lamports(),
                            pool_account_a.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("pool_account_a"));
                }
                let __anchor_rent = Rent::get()?;
                let pool_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(pool_account_b.as_ref()).owner;
                                            if !false ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: pool_account_b.to_account_info(),
                                                                authority: pool_authority.to_account_info(),
                                                                mint: mint_b.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&pool_account_b)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) => return Err(e.with_account_name("pool_account_b")),
                                                    });
                                            if false {
                                                if pa.mint != mint_b.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("pool_account_b").with_pubkeys((pa.mint,
                                                                    mint_b.key())));
                                                }
                                                if pa.owner != pool_authority.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_b").with_pubkeys((pa.owner,
                                                                    pool_authority.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("pool_account_b").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&pool_authority.key(),
                                                            &mint_b.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("pool_account_b"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(pool_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_b"));
                }
                if !__anchor_rent.is_exempt(pool_account_b.to_account_info().lamports(),
                            pool_account_b.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("pool_account_b"));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[amm.id.as_ref()],
                        &__program_id);
                __bumps.amm = __bump;
                if amm.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("amm").with_pubkeys((amm.key(),
                                    __pda_address)));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[amm.key().as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    AUTHORITY_SEED], &__program_id);
                __bumps.pool_authority = __bump;
                if pool_authority.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool_authority").with_pubkeys((pool_authority.key(),
                                    __pda_address)));
                }
                if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
                }
                Ok(CreatePool {
                        amm,
                        pool,
                        pool_authority,
                        mint_liquidity,
                        mint_a,
                        mint_b,
                        pool_account_a,
                        pool_account_b,
                        payer,
                        token_program,
                        associated_token_program,
                        system_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for CreatePool<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.amm.to_account_infos());
                account_infos.extend(self.pool.to_account_infos());
                account_infos.extend(self.pool_authority.to_account_infos());
                account_infos.extend(self.mint_liquidity.to_account_infos());
                account_infos.extend(self.mint_a.to_account_infos());
                account_infos.extend(self.mint_b.to_account_infos());
                account_infos.extend(self.pool_account_a.to_account_infos());
                account_infos.extend(self.pool_account_b.to_account_infos());
                account_infos.extend(self.payer.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos.extend(self.associated_token_program.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for CreatePool<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.amm.to_account_metas(None));
                account_metas.extend(self.pool.to_account_metas(None));
                account_metas.extend(self.pool_authority.to_account_metas(None));
                account_metas.extend(self.mint_liquidity.to_account_metas(None));
                account_metas.extend(self.mint_a.to_account_metas(None));
                account_metas.extend(self.mint_b.to_account_metas(None));
                account_metas.extend(self.pool_account_a.to_account_metas(None));
                account_metas.extend(self.pool_account_b.to_account_metas(None));
                account_metas.extend(self.payer.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas.extend(self.associated_token_program.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for CreatePool<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.pool,
                            program_id).map_err(|e| e.with_account_name("pool"))?;
                anchor_lang::AccountsExit::exit(&self.mint_liquidity,
                            program_id).map_err(|e|
                            e.with_account_name("mint_liquidity"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.payer,
                            program_id).map_err(|e| e.with_account_name("payer"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            CreatePool<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys
            }
        }
        #[automatically_derived]
        impl<'info> CreatePool<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut CreatePool<'__info>)
                -> &'__a mut CreatePool<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct CreatePoolBumps {
            pub amm: u8,
            pub pool: u8,
            pub pool_authority: u8,
            pub mint_liquidity: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for CreatePoolBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field4_finish(f,
                    "CreatePoolBumps", "amm", &self.amm, "pool", &self.pool,
                    "pool_authority", &self.pool_authority, "mint_liquidity",
                    &&self.mint_liquidity)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for CreatePoolBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for CreatePoolBumps {
            #[inline]
            fn clone(&self) -> CreatePoolBumps {
                let _: ::core::clone::AssertParamIsClone<u8>;
                *self
            }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for CreatePoolBumps { }
        impl Default for CreatePoolBumps {
            fn default() -> Self {
                CreatePoolBumps {
                    amm: u8::MAX,
                    pool: u8::MAX,
                    pool_authority: u8::MAX,
                    mint_liquidity: u8::MAX,
                }
            }
        }
        impl<'info> anchor_lang::Bumps for CreatePool<'info> where
            'info: 'info {
            type Bumps = CreatePoolBumps;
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
        pub mod __client_accounts_create_pool {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`CreatePool`]."]
            pub struct CreatePool {
                pub amm: Pubkey,
                pub pool: Pubkey,
                pub pool_authority: Pubkey,
                pub mint_liquidity: Pubkey,
                pub mint_a: Pubkey,
                pub mint_b: Pubkey,
                pub pool_account_a: Pubkey,
                pub pool_account_b: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub payer: Pubkey,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: Pubkey,
                pub associated_token_program: Pubkey,
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                CreatePool {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amm,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_authority,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_liquidity,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.associated_token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for CreatePool {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["amm", "pool", "pool_authority", "mint_liquidity",
                                    "mint_a", "mint_b", "pool_account_a", "pool_account_b",
                                    "payer", "token_program", "associated_token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.amm, &self.pool, &self.pool_authority,
                                    &self.mint_liquidity, &self.mint_a, &self.mint_b,
                                    &self.pool_account_a, &self.pool_account_b, &self.payer,
                                    &self.token_program, &self.associated_token_program,
                                    &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "CreatePool", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for CreatePool {
                #[inline]
                fn default() -> CreatePool {
                    CreatePool {
                        amm: ::core::default::Default::default(),
                        pool: ::core::default::Default::default(),
                        pool_authority: ::core::default::Default::default(),
                        mint_liquidity: ::core::default::Default::default(),
                        mint_a: ::core::default::Default::default(),
                        mint_b: ::core::default::Default::default(),
                        pool_account_a: ::core::default::Default::default(),
                        pool_account_b: ::core::default::Default::default(),
                        payer: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                        associated_token_program: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for CreatePool { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for CreatePool { }
            #[automatically_derived]
            impl ::core::clone::Clone for CreatePool {
                #[inline]
                fn clone(&self) -> CreatePool {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for CreatePool {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.amm,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool_authority,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.mint_liquidity,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.associated_token_program,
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
        pub mod __cpi_client_accounts_create_pool {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`CreatePool`]."]
            pub struct CreatePool<'info> {
                pub amm: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_liquidity: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for CreatePool<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["amm", "pool", "pool_authority", "mint_liquidity",
                                    "mint_a", "mint_b", "pool_account_a", "pool_account_b",
                                    "payer", "token_program", "associated_token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.amm, &self.pool, &self.pool_authority,
                                    &self.mint_liquidity, &self.mint_a, &self.mint_b,
                                    &self.pool_account_a, &self.pool_account_b, &self.payer,
                                    &self.token_program, &self.associated_token_program,
                                    &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "CreatePool", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for CreatePool<'info> {
                #[inline]
                fn clone(&self) -> CreatePool<'info> {
                    CreatePool {
                        amm: ::core::clone::Clone::clone(&self.amm),
                        pool: ::core::clone::Clone::clone(&self.pool),
                        pool_authority: ::core::clone::Clone::clone(&self.pool_authority),
                        mint_liquidity: ::core::clone::Clone::clone(&self.mint_liquidity),
                        mint_a: ::core::clone::Clone::clone(&self.mint_a),
                        mint_b: ::core::clone::Clone::clone(&self.mint_b),
                        pool_account_a: ::core::clone::Clone::clone(&self.pool_account_a),
                        pool_account_b: ::core::clone::Clone::clone(&self.pool_account_b),
                        payer: ::core::clone::Clone::clone(&self.payer),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                        associated_token_program: ::core::clone::Clone::clone(&self.associated_token_program),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for CreatePool<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.amm),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool_authority),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.mint_liquidity),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.associated_token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                CreatePool<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.amm));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_authority));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_liquidity));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
    }
    mod deposit_liquidity {
        use anchor_lang::prelude::*;
        use anchor_spl::{
            associated_token::AssociatedToken,
            token::{self, Mint, MintTo, Token, TokenAccount, Transfer},
        };
        use crate::{
            constants::{AUTHORITY_SEED, LIQUIDITY_SEED, MINIMUM_LIQUIDITY},
            errors::TutorialError, state::Pool,
        };
        pub fn deposit_liquidity(ctx: Context<DepositLiquidity>,
            amount_a: u64, amount_b: u64) -> Result<()> {
            let mut amount_a =
                if amount_a > ctx.accounts.depositor_account_a.amount {
                    ctx.accounts.depositor_account_a.amount
                } else { amount_a };
            let mut amount_b =
                if amount_b > ctx.accounts.depositor_account_b.amount {
                    ctx.accounts.depositor_account_b.amount
                } else { amount_b };
            let pool_a = &ctx.accounts.pool_account_a;
            let pool_b = &ctx.accounts.pool_account_b;
            let pool_creation = pool_a.amount == 0 && pool_b.amount == 0;
            (amount_a, amount_b) =
                if pool_creation {
                    (amount_a, amount_b)
                } else {
                    if !(pool_a.amount > 0 && pool_b.amount > 0) {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                        error_name: TutorialError::InvalidPoolState.name(),
                                        error_code_number: TutorialError::InvalidPoolState.into(),
                                        error_msg: TutorialError::InvalidPoolState.to_string(),
                                        error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                    filename: "programs/token-swap/src/instructions/deposit_liquidity.rs",
                                                    line: 35u32,
                                                })),
                                        compared_values: None,
                                    }));
                    };
                    let amount_a_u128 = amount_a as u128;
                    let amount_b_u128 = amount_b as u128;
                    let pool_a_u128 = pool_a.amount as u128;
                    let pool_b_u128 = pool_b.amount as u128;
                    let amount_b_required =
                        amount_a_u128.checked_mul(pool_b_u128).ok_or(TutorialError::MathOverflow)?.checked_div(pool_a_u128).ok_or(TutorialError::MathOverflow)?;
                    if amount_b_required <= amount_b_u128 {
                        (amount_a, amount_b_required as u64)
                    } else {
                        let amount_a_required =
                            amount_b_u128.checked_mul(pool_a_u128).ok_or(TutorialError::MathOverflow)?.checked_div(pool_b_u128).ok_or(TutorialError::MathOverflow)?;
                        (amount_a_required as u64, amount_b)
                    }
                };
            let liquidity =
                if pool_creation {
                    let initial =
                        ((amount_a as u128) * (amount_b as u128)).isqrt() as u64;
                    initial.checked_sub(MINIMUM_LIQUIDITY).ok_or(TutorialError::DepositTooSmall)?
                } else {
                    let supply =
                        ctx.accounts.mint_liquidity.supply as u128 +
                            MINIMUM_LIQUIDITY as u128;
                    let shares_a =
                        (amount_a as
                                                        u128).checked_mul(supply).ok_or(TutorialError::MathOverflow)?.checked_div(pool_a.amount
                                        as u128).ok_or(TutorialError::MathOverflow)?;
                    let shares_b =
                        (amount_b as
                                                        u128).checked_mul(supply).ok_or(TutorialError::MathOverflow)?.checked_div(pool_b.amount
                                        as u128).ok_or(TutorialError::MathOverflow)?;
                    u64::try_from(shares_a.min(shares_b)).map_err(|_|
                                TutorialError::MathOverflow)?
                };
            if !(liquidity > 0) {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: TutorialError::DepositTooSmall.name(),
                                error_code_number: TutorialError::DepositTooSmall.into(),
                                error_msg: TutorialError::DepositTooSmall.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "programs/token-swap/src/instructions/deposit_liquidity.rs",
                                            line: 83u32,
                                        })),
                                compared_values: None,
                            }));
            };
            token::transfer(CpiContext::new(ctx.accounts.token_program.key(),
                        Transfer {
                            from: ctx.accounts.depositor_account_a.to_account_info(),
                            to: ctx.accounts.pool_account_a.to_account_info(),
                            authority: ctx.accounts.depositor.to_account_info(),
                        }), amount_a)?;
            token::transfer(CpiContext::new(ctx.accounts.token_program.key(),
                        Transfer {
                            from: ctx.accounts.depositor_account_b.to_account_info(),
                            to: ctx.accounts.pool_account_b.to_account_info(),
                            authority: ctx.accounts.depositor.to_account_info(),
                        }), amount_b)?;
            let authority_bump = ctx.bumps.pool_authority;
            let authority_seeds =
                &[&ctx.accounts.pool.amm.to_bytes(),
                            &ctx.accounts.mint_a.key().to_bytes(),
                            &ctx.accounts.mint_b.key().to_bytes(), AUTHORITY_SEED,
                            &[authority_bump]];
            let signer_seeds = &[&authority_seeds[..]];
            token::mint_to(CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                        MintTo {
                            mint: ctx.accounts.mint_liquidity.to_account_info(),
                            to: ctx.accounts.depositor_account_liquidity.to_account_info(),
                            authority: ctx.accounts.pool_authority.to_account_info(),
                        }, signer_seeds), liquidity)?;
            Ok(())
        }
        pub struct DepositLiquidity<'info> {
            #[account(seeds =
            [pool.amm.as_ref(), pool.mint_a.key().as_ref(),
            pool.mint_b.key().as_ref(),], bump, has_one = mint_a, has_one =
            mint_b,)]
            pub pool: Box<Account<'info, Pool>>,
            /// CHECK: Read only authority
            #[account(seeds =
            [pool.amm.as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            AUTHORITY_SEED,], bump,)]
            pub pool_authority: AccountInfo<'info>,
            /// The account paying for all rents
            pub depositor: Signer<'info>,
            #[account(mut, seeds =
            [pool.amm.as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            LIQUIDITY_SEED,], bump,)]
            pub mint_liquidity: Box<Account<'info, Mint>>,
            pub mint_a: Box<Account<'info, Mint>>,
            pub mint_b: Box<Account<'info, Mint>>,
            #[account(mut, associated_token::mint = mint_a,
            associated_token::authority = pool_authority,)]
            pub pool_account_a: Box<Account<'info, TokenAccount>>,
            #[account(mut, associated_token::mint = mint_b,
            associated_token::authority = pool_authority,)]
            pub pool_account_b: Box<Account<'info, TokenAccount>>,
            #[account(init_if_needed, payer = payer, associated_token::mint =
            mint_liquidity, associated_token::authority = depositor,)]
            pub depositor_account_liquidity: Box<Account<'info,
            TokenAccount>>,
            #[account(mut, associated_token::mint = mint_a,
            associated_token::authority = depositor,)]
            pub depositor_account_a: Box<Account<'info, TokenAccount>>,
            #[account(mut, associated_token::mint = mint_b,
            associated_token::authority = depositor,)]
            pub depositor_account_b: Box<Account<'info, TokenAccount>>,
            /// The account paying for all rents
            #[account(mut)]
            pub payer: Signer<'info>,
            /// Solana ecosystem accounts
            pub token_program: Program<'info, Token>,
            pub associated_token_program: Program<'info, AssociatedToken>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> DepositLiquidity<'info> where 'info: 'info {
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
        impl<'info> anchor_lang::Accounts<'info, DepositLiquidityBumps> for
            DepositLiquidity<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut DepositLiquidityBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let pool: Box<anchor_lang::accounts::account::Account<Pool>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("pool"))?;
                let pool_authority: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_authority"))?;
                ::anchor_lang::deprecated_account_info_usage();
                let depositor: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("depositor"))?;
                let mint_liquidity:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("mint_liquidity"))?;
                let mint_a:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_a"))?;
                let mint_b:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_b"))?;
                let pool_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_account_a"))?;
                let pool_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_account_b"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let depositor_account_liquidity = &__accounts[0];
                *__accounts = &__accounts[1..];
                let depositor_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("depositor_account_a"))?;
                let depositor_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("depositor_account_b"))?;
                let payer: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("payer"))?;
                let token_program:
                        anchor_lang::accounts::program::Program<'info, Token> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                let associated_token_program:
                        anchor_lang::accounts::program::Program<'info,
                        AssociatedToken> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("associated_token_program"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let depositor_account_liquidity:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(depositor_account_liquidity.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: depositor_account_liquidity.to_account_info(),
                                                                authority: depositor.to_account_info(),
                                                                mint: mint_liquidity.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&depositor_account_liquidity)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("depositor_account_liquidity")),
                                                    });
                                            if true {
                                                if pa.mint != mint_liquidity.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("depositor_account_liquidity").with_pubkeys((pa.mint,
                                                                    mint_liquidity.key())));
                                                }
                                                if pa.owner != depositor.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("depositor_account_liquidity").with_pubkeys((pa.owner,
                                                                    depositor.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("depositor_account_liquidity").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&depositor.key(),
                                                            &mint_liquidity.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("depositor_account_liquidity"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(depositor_account_liquidity.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("depositor_account_liquidity"));
                }
                if !__anchor_rent.is_exempt(depositor_account_liquidity.to_account_info().lamports(),
                            depositor_account_liquidity.to_account_info().try_data_len()?)
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("depositor_account_liquidity"));
                }
                {
                    let mut __mutable_accounts =
                        ::std::collections::HashSet::new();
                    if let Some(key) = Some(mint_liquidity.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("mint_liquidity"));
                        }
                    }
                    if let Some(key) = Some(pool_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("pool_account_a"));
                        }
                    }
                    if let Some(key) = Some(pool_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("pool_account_b"));
                        }
                    }
                    if let Some(key) = Some(depositor_account_liquidity.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("depositor_account_liquidity"));
                        }
                    }
                    if let Some(key) = Some(depositor_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("depositor_account_a"));
                        }
                    }
                    if let Some(key) = Some(depositor_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("depositor_account_b"));
                        }
                    }
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    pool.mint_a.key().as_ref(), pool.mint_b.key().as_ref()],
                        &__program_id);
                __bumps.pool = __bump;
                if pool.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool").with_pubkeys((pool.key(),
                                    __pda_address)));
                }
                {
                    let my_key = pool.mint_a;
                    let target_key = mint_a.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = pool.mint_b;
                    let target_key = mint_b.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    AUTHORITY_SEED], &__program_id);
                __bumps.pool_authority = __bump;
                if pool_authority.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool_authority").with_pubkeys((pool_authority.key(),
                                    __pda_address)));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    LIQUIDITY_SEED], &__program_id);
                __bumps.mint_liquidity = __bump;
                if mint_liquidity.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("mint_liquidity").with_pubkeys((mint_liquidity.key(),
                                    __pda_address)));
                }
                if !AsRef::<AccountInfo>::as_ref(mint_liquidity.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("mint_liquidity"));
                }
                {
                    let my_owner = pool_account_a.owner;
                    let wallet_address = pool_authority.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_a").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_a.key());
                    let my_key = pool_account_a.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("pool_account_a").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(pool_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_a"));
                }
                {
                    let my_owner = pool_account_b.owner;
                    let wallet_address = pool_authority.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_b").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_b.key());
                    let my_key = pool_account_b.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("pool_account_b").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(pool_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_b"));
                }
                {
                    let my_owner = depositor_account_a.owner;
                    let wallet_address = depositor.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("depositor_account_a").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_a.key());
                    let my_key = depositor_account_a.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("depositor_account_a").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(depositor_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("depositor_account_a"));
                }
                {
                    let my_owner = depositor_account_b.owner;
                    let wallet_address = depositor.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("depositor_account_b").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_b.key());
                    let my_key = depositor_account_b.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("depositor_account_b").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(depositor_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("depositor_account_b"));
                }
                if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
                }
                Ok(DepositLiquidity {
                        pool,
                        pool_authority,
                        depositor,
                        mint_liquidity,
                        mint_a,
                        mint_b,
                        pool_account_a,
                        pool_account_b,
                        depositor_account_liquidity,
                        depositor_account_a,
                        depositor_account_b,
                        payer,
                        token_program,
                        associated_token_program,
                        system_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            DepositLiquidity<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.pool.to_account_infos());
                account_infos.extend(self.pool_authority.to_account_infos());
                account_infos.extend(self.depositor.to_account_infos());
                account_infos.extend(self.mint_liquidity.to_account_infos());
                account_infos.extend(self.mint_a.to_account_infos());
                account_infos.extend(self.mint_b.to_account_infos());
                account_infos.extend(self.pool_account_a.to_account_infos());
                account_infos.extend(self.pool_account_b.to_account_infos());
                account_infos.extend(self.depositor_account_liquidity.to_account_infos());
                account_infos.extend(self.depositor_account_a.to_account_infos());
                account_infos.extend(self.depositor_account_b.to_account_infos());
                account_infos.extend(self.payer.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos.extend(self.associated_token_program.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for DepositLiquidity<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.pool.to_account_metas(None));
                account_metas.extend(self.pool_authority.to_account_metas(None));
                account_metas.extend(self.depositor.to_account_metas(None));
                account_metas.extend(self.mint_liquidity.to_account_metas(None));
                account_metas.extend(self.mint_a.to_account_metas(None));
                account_metas.extend(self.mint_b.to_account_metas(None));
                account_metas.extend(self.pool_account_a.to_account_metas(None));
                account_metas.extend(self.pool_account_b.to_account_metas(None));
                account_metas.extend(self.depositor_account_liquidity.to_account_metas(None));
                account_metas.extend(self.depositor_account_a.to_account_metas(None));
                account_metas.extend(self.depositor_account_b.to_account_metas(None));
                account_metas.extend(self.payer.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas.extend(self.associated_token_program.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            DepositLiquidity<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.mint_liquidity,
                            program_id).map_err(|e|
                            e.with_account_name("mint_liquidity"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.depositor_account_liquidity,
                            program_id).map_err(|e|
                            e.with_account_name("depositor_account_liquidity"))?;
                anchor_lang::AccountsExit::exit(&self.depositor_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("depositor_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.depositor_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("depositor_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.payer,
                            program_id).map_err(|e| e.with_account_name("payer"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            DepositLiquidity<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys.push(self.mint_liquidity.key());
                keys.push(self.pool_account_a.key());
                keys.push(self.pool_account_b.key());
                keys.push(self.depositor_account_liquidity.key());
                keys.push(self.depositor_account_a.key());
                keys.push(self.depositor_account_b.key());
                keys
            }
        }
        #[automatically_derived]
        impl<'info> DepositLiquidity<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut DepositLiquidity<'__info>)
                -> &'__a mut DepositLiquidity<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct DepositLiquidityBumps {
            pub pool: u8,
            pub pool_authority: u8,
            pub mint_liquidity: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for DepositLiquidityBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field3_finish(f,
                    "DepositLiquidityBumps", "pool", &self.pool,
                    "pool_authority", &self.pool_authority, "mint_liquidity",
                    &&self.mint_liquidity)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for DepositLiquidityBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for DepositLiquidityBumps {
            #[inline]
            fn clone(&self) -> DepositLiquidityBumps {
                let _: ::core::clone::AssertParamIsClone<u8>;
                *self
            }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for DepositLiquidityBumps { }
        impl Default for DepositLiquidityBumps {
            fn default() -> Self {
                DepositLiquidityBumps {
                    pool: u8::MAX,
                    pool_authority: u8::MAX,
                    mint_liquidity: u8::MAX,
                }
            }
        }
        impl<'info> anchor_lang::Bumps for DepositLiquidity<'info> where
            'info: 'info {
            type Bumps = DepositLiquidityBumps;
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
        pub mod __client_accounts_deposit_liquidity {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`DepositLiquidity`]."]
            pub struct DepositLiquidity {
                pub pool: Pubkey,
                pub pool_authority: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub depositor: Pubkey,
                pub mint_liquidity: Pubkey,
                pub mint_a: Pubkey,
                pub mint_b: Pubkey,
                pub pool_account_a: Pubkey,
                pub pool_account_b: Pubkey,
                pub depositor_account_liquidity: Pubkey,
                pub depositor_account_a: Pubkey,
                pub depositor_account_b: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub payer: Pubkey,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: Pubkey,
                pub associated_token_program: Pubkey,
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                DepositLiquidity {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_authority,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_liquidity,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor_account_liquidity,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.associated_token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for DepositLiquidity {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["pool", "pool_authority", "depositor", "mint_liquidity",
                                    "mint_a", "mint_b", "pool_account_a", "pool_account_b",
                                    "depositor_account_liquidity", "depositor_account_a",
                                    "depositor_account_b", "payer", "token_program",
                                    "associated_token_program", "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.pool, &self.pool_authority, &self.depositor,
                                    &self.mint_liquidity, &self.mint_a, &self.mint_b,
                                    &self.pool_account_a, &self.pool_account_b,
                                    &self.depositor_account_liquidity,
                                    &self.depositor_account_a, &self.depositor_account_b,
                                    &self.payer, &self.token_program,
                                    &self.associated_token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "DepositLiquidity", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for DepositLiquidity {
                #[inline]
                fn default() -> DepositLiquidity {
                    DepositLiquidity {
                        pool: ::core::default::Default::default(),
                        pool_authority: ::core::default::Default::default(),
                        depositor: ::core::default::Default::default(),
                        mint_liquidity: ::core::default::Default::default(),
                        mint_a: ::core::default::Default::default(),
                        mint_b: ::core::default::Default::default(),
                        pool_account_a: ::core::default::Default::default(),
                        pool_account_b: ::core::default::Default::default(),
                        depositor_account_liquidity: ::core::default::Default::default(),
                        depositor_account_a: ::core::default::Default::default(),
                        depositor_account_b: ::core::default::Default::default(),
                        payer: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                        associated_token_program: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for DepositLiquidity { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for DepositLiquidity { }
            #[automatically_derived]
            impl ::core::clone::Clone for DepositLiquidity {
                #[inline]
                fn clone(&self) -> DepositLiquidity {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for DepositLiquidity {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool_authority,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.depositor,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.mint_liquidity,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.depositor_account_liquidity,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.depositor_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.depositor_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.associated_token_program,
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
        pub mod __cpi_client_accounts_deposit_liquidity {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`DepositLiquidity`]."]
            pub struct DepositLiquidity<'info> {
                pub pool: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub depositor: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_liquidity: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub depositor_account_liquidity: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub depositor_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub depositor_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for DepositLiquidity<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["pool", "pool_authority", "depositor", "mint_liquidity",
                                    "mint_a", "mint_b", "pool_account_a", "pool_account_b",
                                    "depositor_account_liquidity", "depositor_account_a",
                                    "depositor_account_b", "payer", "token_program",
                                    "associated_token_program", "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.pool, &self.pool_authority, &self.depositor,
                                    &self.mint_liquidity, &self.mint_a, &self.mint_b,
                                    &self.pool_account_a, &self.pool_account_b,
                                    &self.depositor_account_liquidity,
                                    &self.depositor_account_a, &self.depositor_account_b,
                                    &self.payer, &self.token_program,
                                    &self.associated_token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "DepositLiquidity", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for DepositLiquidity<'info> {
                #[inline]
                fn clone(&self) -> DepositLiquidity<'info> {
                    DepositLiquidity {
                        pool: ::core::clone::Clone::clone(&self.pool),
                        pool_authority: ::core::clone::Clone::clone(&self.pool_authority),
                        depositor: ::core::clone::Clone::clone(&self.depositor),
                        mint_liquidity: ::core::clone::Clone::clone(&self.mint_liquidity),
                        mint_a: ::core::clone::Clone::clone(&self.mint_a),
                        mint_b: ::core::clone::Clone::clone(&self.mint_b),
                        pool_account_a: ::core::clone::Clone::clone(&self.pool_account_a),
                        pool_account_b: ::core::clone::Clone::clone(&self.pool_account_b),
                        depositor_account_liquidity: ::core::clone::Clone::clone(&self.depositor_account_liquidity),
                        depositor_account_a: ::core::clone::Clone::clone(&self.depositor_account_a),
                        depositor_account_b: ::core::clone::Clone::clone(&self.depositor_account_b),
                        payer: ::core::clone::Clone::clone(&self.payer),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                        associated_token_program: ::core::clone::Clone::clone(&self.associated_token_program),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for
                DepositLiquidity<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool_authority),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.depositor),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.mint_liquidity),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.depositor_account_liquidity),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.depositor_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.depositor_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.associated_token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                DepositLiquidity<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_authority));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_liquidity));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor_account_liquidity));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
    }
    mod swap_exact_tokens_for_tokens {
        use anchor_lang::prelude::*;
        use anchor_spl::{
            associated_token::AssociatedToken,
            token::{self, Mint, Token, TokenAccount, Transfer},
        };
        use crate::{constants::AUTHORITY_SEED, errors::*, state::{Amm, Pool}};
        pub fn swap_exact_tokens_for_tokens(ctx:
                Context<SwapExactTokensForTokens>, swap_a: bool,
            input_amount: u64, min_output_amount: u64) -> Result<()> {
            let input =
                if swap_a &&
                        input_amount > ctx.accounts.trader_account_a.amount {
                    ctx.accounts.trader_account_a.amount
                } else if !swap_a &&
                        input_amount > ctx.accounts.trader_account_b.amount {
                    ctx.accounts.trader_account_b.amount
                } else { input_amount };
            let amm = &ctx.accounts.amm;
            let fee_amount =
                (input as
                                                    u128).checked_mul(amm.fee as
                                                u128).ok_or(TutorialError::MathOverflow)?.checked_div(10000).ok_or(TutorialError::MathOverflow)?
                    as u64;
            let taxed_input =
                input.checked_sub(fee_amount).ok_or(TutorialError::MathOverflow)?;
            let pool_a = &ctx.accounts.pool_account_a;
            let pool_b = &ctx.accounts.pool_account_b;
            let output =
                if swap_a {
                        (taxed_input as
                                                        u128).checked_mul(pool_b.amount as
                                                    u128).ok_or(TutorialError::MathOverflow)?.checked_div((pool_a.amount
                                                        as
                                                        u128).checked_add(taxed_input as
                                                    u128).ok_or(TutorialError::MathOverflow)?).ok_or(TutorialError::MathOverflow)?
                    } else {
                        (taxed_input as
                                                        u128).checked_mul(pool_a.amount as
                                                    u128).ok_or(TutorialError::MathOverflow)?.checked_div((pool_b.amount
                                                        as
                                                        u128).checked_add(taxed_input as
                                                    u128).ok_or(TutorialError::MathOverflow)?).ok_or(TutorialError::MathOverflow)?
                    } as u64;
            if output < min_output_amount {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: TutorialError::OutputTooSmall.name(),
                                error_code_number: TutorialError::OutputTooSmall.into(),
                                error_msg: TutorialError::OutputTooSmall.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "programs/token-swap/src/instructions/swap_exact_tokens_for_tokens.rs",
                                            line: 57u32,
                                        })),
                                compared_values: None,
                            }));
            }
            let invariant = (pool_a.amount as u128) * (pool_b.amount as u128);
            let authority_bump = ctx.bumps.pool_authority;
            let authority_seeds =
                &[&ctx.accounts.pool.amm.to_bytes(),
                            &ctx.accounts.mint_a.key().to_bytes(),
                            &ctx.accounts.mint_b.key().to_bytes(), AUTHORITY_SEED,
                            &[authority_bump]];
            let signer_seeds = &[&authority_seeds[..]];
            if swap_a {
                token::transfer(CpiContext::new(ctx.accounts.token_program.key(),
                            Transfer {
                                from: ctx.accounts.trader_account_a.to_account_info(),
                                to: ctx.accounts.pool_account_a.to_account_info(),
                                authority: ctx.accounts.trader.to_account_info(),
                            }), input)?;
                token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                            Transfer {
                                from: ctx.accounts.pool_account_b.to_account_info(),
                                to: ctx.accounts.trader_account_b.to_account_info(),
                                authority: ctx.accounts.pool_authority.to_account_info(),
                            }, signer_seeds), output)?;
            } else {
                token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                            Transfer {
                                from: ctx.accounts.pool_account_a.to_account_info(),
                                to: ctx.accounts.trader_account_a.to_account_info(),
                                authority: ctx.accounts.pool_authority.to_account_info(),
                            }, signer_seeds), output)?;
                token::transfer(CpiContext::new(ctx.accounts.token_program.key(),
                            Transfer {
                                from: ctx.accounts.trader_account_b.to_account_info(),
                                to: ctx.accounts.pool_account_b.to_account_info(),
                                authority: ctx.accounts.trader.to_account_info(),
                            }), input)?;
            }
            ::solana_msg::sol_log(&::alloc::__export::must_use({
                            ::alloc::fmt::format(format_args!("Traded {0} tokens ({1} after fees) for {2}",
                                    input, taxed_input, output))
                        }));
            ctx.accounts.pool_account_a.reload()?;
            ctx.accounts.pool_account_b.reload()?;
            let new_invariant =
                (ctx.accounts.pool_account_a.amount as u128) *
                    (ctx.accounts.pool_account_b.amount as u128);
            if invariant > new_invariant {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: TutorialError::InvariantViolated.name(),
                                error_code_number: TutorialError::InvariantViolated.into(),
                                error_msg: TutorialError::InvariantViolated.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "programs/token-swap/src/instructions/swap_exact_tokens_for_tokens.rs",
                                            line: 137u32,
                                        })),
                                compared_values: None,
                            }));
            }
            Ok(())
        }
        pub struct SwapExactTokensForTokens<'info> {
            #[account(seeds = [amm.id.as_ref()], bump,)]
            pub amm: Account<'info, Amm>,
            #[account(seeds =
            [pool.amm.as_ref(), pool.mint_a.key().as_ref(),
            pool.mint_b.key().as_ref(),], bump, has_one = amm, has_one =
            mint_a, has_one = mint_b,)]
            pub pool: Account<'info, Pool>,
            /// CHECK: Read only authority
            #[account(seeds =
            [pool.amm.as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            AUTHORITY_SEED,], bump,)]
            pub pool_authority: AccountInfo<'info>,
            /// The account doing the swap
            pub trader: Signer<'info>,
            pub mint_a: Box<Account<'info, Mint>>,
            pub mint_b: Box<Account<'info, Mint>>,
            #[account(mut, associated_token::mint = mint_a,
            associated_token::authority = pool_authority,)]
            pub pool_account_a: Box<Account<'info, TokenAccount>>,
            #[account(mut, associated_token::mint = mint_b,
            associated_token::authority = pool_authority,)]
            pub pool_account_b: Box<Account<'info, TokenAccount>>,
            #[account(init_if_needed, payer = payer, associated_token::mint =
            mint_a, associated_token::authority = trader,)]
            pub trader_account_a: Box<Account<'info, TokenAccount>>,
            #[account(init_if_needed, payer = payer, associated_token::mint =
            mint_b, associated_token::authority = trader,)]
            pub trader_account_b: Box<Account<'info, TokenAccount>>,
            /// The account paying for all rents
            #[account(mut)]
            pub payer: Signer<'info>,
            /// Solana ecosystem accounts
            pub token_program: Program<'info, Token>,
            pub associated_token_program: Program<'info, AssociatedToken>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> SwapExactTokensForTokens<'info> where 'info: 'info {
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
        impl<'info>
            anchor_lang::Accounts<'info, SwapExactTokensForTokensBumps> for
            SwapExactTokensForTokens<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut SwapExactTokensForTokensBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let amm: anchor_lang::accounts::account::Account<Amm> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("amm"))?;
                let pool: anchor_lang::accounts::account::Account<Pool> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("pool"))?;
                let pool_authority: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_authority"))?;
                ::anchor_lang::deprecated_account_info_usage();
                let trader: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("trader"))?;
                let mint_a:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_a"))?;
                let mint_b:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_b"))?;
                let pool_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_account_a"))?;
                let pool_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_account_b"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let trader_account_a = &__accounts[0];
                *__accounts = &__accounts[1..];
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let trader_account_b = &__accounts[0];
                *__accounts = &__accounts[1..];
                let payer: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("payer"))?;
                let token_program:
                        anchor_lang::accounts::program::Program<'info, Token> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                let associated_token_program:
                        anchor_lang::accounts::program::Program<'info,
                        AssociatedToken> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("associated_token_program"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let trader_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(trader_account_a.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: trader_account_a.to_account_info(),
                                                                authority: trader.to_account_info(),
                                                                mint: mint_a.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&trader_account_a)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("trader_account_a")),
                                                    });
                                            if true {
                                                if pa.mint != mint_a.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("trader_account_a").with_pubkeys((pa.mint,
                                                                    mint_a.key())));
                                                }
                                                if pa.owner != trader.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("trader_account_a").with_pubkeys((pa.owner,
                                                                    trader.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("trader_account_a").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&trader.key(),
                                                            &mint_a.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("trader_account_a"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(trader_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("trader_account_a"));
                }
                if !__anchor_rent.is_exempt(trader_account_a.to_account_info().lamports(),
                            trader_account_a.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("trader_account_a"));
                }
                let __anchor_rent = Rent::get()?;
                let trader_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(trader_account_b.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: trader_account_b.to_account_info(),
                                                                authority: trader.to_account_info(),
                                                                mint: mint_b.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&trader_account_b)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("trader_account_b")),
                                                    });
                                            if true {
                                                if pa.mint != mint_b.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("trader_account_b").with_pubkeys((pa.mint,
                                                                    mint_b.key())));
                                                }
                                                if pa.owner != trader.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("trader_account_b").with_pubkeys((pa.owner,
                                                                    trader.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("trader_account_b").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&trader.key(),
                                                            &mint_b.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("trader_account_b"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(trader_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("trader_account_b"));
                }
                if !__anchor_rent.is_exempt(trader_account_b.to_account_info().lamports(),
                            trader_account_b.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("trader_account_b"));
                }
                {
                    let mut __mutable_accounts =
                        ::std::collections::HashSet::new();
                    if let Some(key) = Some(pool_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("pool_account_a"));
                        }
                    }
                    if let Some(key) = Some(pool_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("pool_account_b"));
                        }
                    }
                    if let Some(key) = Some(trader_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("trader_account_a"));
                        }
                    }
                    if let Some(key) = Some(trader_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("trader_account_b"));
                        }
                    }
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[amm.id.as_ref()],
                        &__program_id);
                __bumps.amm = __bump;
                if amm.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("amm").with_pubkeys((amm.key(),
                                    __pda_address)));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    pool.mint_a.key().as_ref(), pool.mint_b.key().as_ref()],
                        &__program_id);
                __bumps.pool = __bump;
                if pool.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool").with_pubkeys((pool.key(),
                                    __pda_address)));
                }
                {
                    let my_key = pool.amm;
                    let target_key = amm.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = pool.mint_a;
                    let target_key = mint_a.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = pool.mint_b;
                    let target_key = mint_b.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    AUTHORITY_SEED], &__program_id);
                __bumps.pool_authority = __bump;
                if pool_authority.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool_authority").with_pubkeys((pool_authority.key(),
                                    __pda_address)));
                }
                {
                    let my_owner = pool_account_a.owner;
                    let wallet_address = pool_authority.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_a").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_a.key());
                    let my_key = pool_account_a.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("pool_account_a").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(pool_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_a"));
                }
                {
                    let my_owner = pool_account_b.owner;
                    let wallet_address = pool_authority.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_b").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_b.key());
                    let my_key = pool_account_b.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("pool_account_b").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(pool_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_b"));
                }
                if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
                }
                Ok(SwapExactTokensForTokens {
                        amm,
                        pool,
                        pool_authority,
                        trader,
                        mint_a,
                        mint_b,
                        pool_account_a,
                        pool_account_b,
                        trader_account_a,
                        trader_account_b,
                        payer,
                        token_program,
                        associated_token_program,
                        system_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            SwapExactTokensForTokens<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.amm.to_account_infos());
                account_infos.extend(self.pool.to_account_infos());
                account_infos.extend(self.pool_authority.to_account_infos());
                account_infos.extend(self.trader.to_account_infos());
                account_infos.extend(self.mint_a.to_account_infos());
                account_infos.extend(self.mint_b.to_account_infos());
                account_infos.extend(self.pool_account_a.to_account_infos());
                account_infos.extend(self.pool_account_b.to_account_infos());
                account_infos.extend(self.trader_account_a.to_account_infos());
                account_infos.extend(self.trader_account_b.to_account_infos());
                account_infos.extend(self.payer.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos.extend(self.associated_token_program.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for
            SwapExactTokensForTokens<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.amm.to_account_metas(None));
                account_metas.extend(self.pool.to_account_metas(None));
                account_metas.extend(self.pool_authority.to_account_metas(None));
                account_metas.extend(self.trader.to_account_metas(None));
                account_metas.extend(self.mint_a.to_account_metas(None));
                account_metas.extend(self.mint_b.to_account_metas(None));
                account_metas.extend(self.pool_account_a.to_account_metas(None));
                account_metas.extend(self.pool_account_b.to_account_metas(None));
                account_metas.extend(self.trader_account_a.to_account_metas(None));
                account_metas.extend(self.trader_account_b.to_account_metas(None));
                account_metas.extend(self.payer.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas.extend(self.associated_token_program.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            SwapExactTokensForTokens<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.pool_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.trader_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("trader_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.trader_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("trader_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.payer,
                            program_id).map_err(|e| e.with_account_name("payer"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            SwapExactTokensForTokens<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys.push(self.pool_account_a.key());
                keys.push(self.pool_account_b.key());
                keys.push(self.trader_account_a.key());
                keys.push(self.trader_account_b.key());
                keys
            }
        }
        #[automatically_derived]
        impl<'info> SwapExactTokensForTokens<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value:
                    &'__a mut SwapExactTokensForTokens<'__info>)
                -> &'__a mut SwapExactTokensForTokens<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct SwapExactTokensForTokensBumps {
            pub amm: u8,
            pub pool: u8,
            pub pool_authority: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for SwapExactTokensForTokensBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field3_finish(f,
                    "SwapExactTokensForTokensBumps", "amm", &self.amm, "pool",
                    &self.pool, "pool_authority", &&self.pool_authority)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for
            SwapExactTokensForTokensBumps {
        }
        #[automatically_derived]
        impl ::core::clone::Clone for SwapExactTokensForTokensBumps {
            #[inline]
            fn clone(&self) -> SwapExactTokensForTokensBumps {
                let _: ::core::clone::AssertParamIsClone<u8>;
                *self
            }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for SwapExactTokensForTokensBumps { }
        impl Default for SwapExactTokensForTokensBumps {
            fn default() -> Self {
                SwapExactTokensForTokensBumps {
                    amm: u8::MAX,
                    pool: u8::MAX,
                    pool_authority: u8::MAX,
                }
            }
        }
        impl<'info> anchor_lang::Bumps for SwapExactTokensForTokens<'info>
            where 'info: 'info {
            type Bumps = SwapExactTokensForTokensBumps;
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
        pub mod __client_accounts_swap_exact_tokens_for_tokens {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc =
            " Generated client accounts for [`SwapExactTokensForTokens`]."]
            pub struct SwapExactTokensForTokens {
                pub amm: Pubkey,
                pub pool: Pubkey,
                pub pool_authority: Pubkey,
                #[doc = r#"The account doing the swap"#]
                pub trader: Pubkey,
                pub mint_a: Pubkey,
                pub mint_b: Pubkey,
                pub pool_account_a: Pubkey,
                pub pool_account_b: Pubkey,
                pub trader_account_a: Pubkey,
                pub trader_account_b: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub payer: Pubkey,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: Pubkey,
                pub associated_token_program: Pubkey,
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                SwapExactTokensForTokens {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amm,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_authority,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.trader,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.trader_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.trader_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.associated_token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for SwapExactTokensForTokens {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["amm", "pool", "pool_authority", "trader", "mint_a",
                                    "mint_b", "pool_account_a", "pool_account_b",
                                    "trader_account_a", "trader_account_b", "payer",
                                    "token_program", "associated_token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.amm, &self.pool, &self.pool_authority, &self.trader,
                                    &self.mint_a, &self.mint_b, &self.pool_account_a,
                                    &self.pool_account_b, &self.trader_account_a,
                                    &self.trader_account_b, &self.payer, &self.token_program,
                                    &self.associated_token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "SwapExactTokensForTokens", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for SwapExactTokensForTokens {
                #[inline]
                fn default() -> SwapExactTokensForTokens {
                    SwapExactTokensForTokens {
                        amm: ::core::default::Default::default(),
                        pool: ::core::default::Default::default(),
                        pool_authority: ::core::default::Default::default(),
                        trader: ::core::default::Default::default(),
                        mint_a: ::core::default::Default::default(),
                        mint_b: ::core::default::Default::default(),
                        pool_account_a: ::core::default::Default::default(),
                        pool_account_b: ::core::default::Default::default(),
                        trader_account_a: ::core::default::Default::default(),
                        trader_account_b: ::core::default::Default::default(),
                        payer: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                        associated_token_program: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for SwapExactTokensForTokens { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for
                SwapExactTokensForTokens {
            }
            #[automatically_derived]
            impl ::core::clone::Clone for SwapExactTokensForTokens {
                #[inline]
                fn clone(&self) -> SwapExactTokensForTokens {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for SwapExactTokensForTokens {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.amm,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool_authority,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.trader,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.trader_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.trader_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.associated_token_program,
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
        pub mod __cpi_client_accounts_swap_exact_tokens_for_tokens {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`SwapExactTokensForTokens`]."]
            pub struct SwapExactTokensForTokens<'info> {
                pub amm: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account doing the swap"#]
                pub trader: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub trader_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub trader_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for SwapExactTokensForTokens<'info>
                {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["amm", "pool", "pool_authority", "trader", "mint_a",
                                    "mint_b", "pool_account_a", "pool_account_b",
                                    "trader_account_a", "trader_account_b", "payer",
                                    "token_program", "associated_token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.amm, &self.pool, &self.pool_authority, &self.trader,
                                    &self.mint_a, &self.mint_b, &self.pool_account_a,
                                    &self.pool_account_b, &self.trader_account_a,
                                    &self.trader_account_b, &self.payer, &self.token_program,
                                    &self.associated_token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "SwapExactTokensForTokens", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for
                SwapExactTokensForTokens<'info> {
                #[inline]
                fn clone(&self) -> SwapExactTokensForTokens<'info> {
                    SwapExactTokensForTokens {
                        amm: ::core::clone::Clone::clone(&self.amm),
                        pool: ::core::clone::Clone::clone(&self.pool),
                        pool_authority: ::core::clone::Clone::clone(&self.pool_authority),
                        trader: ::core::clone::Clone::clone(&self.trader),
                        mint_a: ::core::clone::Clone::clone(&self.mint_a),
                        mint_b: ::core::clone::Clone::clone(&self.mint_b),
                        pool_account_a: ::core::clone::Clone::clone(&self.pool_account_a),
                        pool_account_b: ::core::clone::Clone::clone(&self.pool_account_b),
                        trader_account_a: ::core::clone::Clone::clone(&self.trader_account_a),
                        trader_account_b: ::core::clone::Clone::clone(&self.trader_account_b),
                        payer: ::core::clone::Clone::clone(&self.payer),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                        associated_token_program: ::core::clone::Clone::clone(&self.associated_token_program),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for
                SwapExactTokensForTokens<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.amm),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool_authority),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.trader),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.trader_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.trader_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.associated_token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                SwapExactTokensForTokens<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.amm));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_authority));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.trader));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.trader_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.trader_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
    }
    mod withdraw_liquidity {
        use anchor_lang::prelude::*;
        use anchor_spl::{
            associated_token::AssociatedToken,
            token::{self, Burn, Mint, Token, TokenAccount, Transfer},
        };
        use crate::{
            constants::{AUTHORITY_SEED, LIQUIDITY_SEED, MINIMUM_LIQUIDITY},
            state::{Amm, Pool},
        };
        pub fn withdraw_liquidity(ctx: Context<WithdrawLiquidity>,
            amount: u64) -> Result<()> {
            let authority_bump = ctx.bumps.pool_authority;
            let authority_seeds =
                &[&ctx.accounts.pool.amm.to_bytes(),
                            &ctx.accounts.mint_a.key().to_bytes(),
                            &ctx.accounts.mint_b.key().to_bytes(), AUTHORITY_SEED,
                            &[authority_bump]];
            let signer_seeds = &[&authority_seeds[..]];
            let amount_a =
                (amount as
                                            u128).checked_mul(ctx.accounts.pool_account_a.amount as
                                        u128).unwrap().checked_div(ctx.accounts.mint_liquidity.supply
                                    as u128 + MINIMUM_LIQUIDITY as u128).unwrap() as u64;
            token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                        Transfer {
                            from: ctx.accounts.pool_account_a.to_account_info(),
                            to: ctx.accounts.depositor_account_a.to_account_info(),
                            authority: ctx.accounts.pool_authority.to_account_info(),
                        }, signer_seeds), amount_a)?;
            let amount_b =
                (amount as
                                            u128).checked_mul(ctx.accounts.pool_account_b.amount as
                                        u128).unwrap().checked_div(ctx.accounts.mint_liquidity.supply
                                    as u128 + MINIMUM_LIQUIDITY as u128).unwrap() as u64;
            token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.key(),
                        Transfer {
                            from: ctx.accounts.pool_account_b.to_account_info(),
                            to: ctx.accounts.depositor_account_b.to_account_info(),
                            authority: ctx.accounts.pool_authority.to_account_info(),
                        }, signer_seeds), amount_b)?;
            token::burn(CpiContext::new(ctx.accounts.token_program.key(),
                        Burn {
                            mint: ctx.accounts.mint_liquidity.to_account_info(),
                            from: ctx.accounts.depositor_account_liquidity.to_account_info(),
                            authority: ctx.accounts.depositor.to_account_info(),
                        }), amount)?;
            Ok(())
        }
        pub struct WithdrawLiquidity<'info> {
            #[account(seeds = [amm.id.as_ref()], bump,)]
            pub amm: Account<'info, Amm>,
            #[account(seeds =
            [pool.amm.as_ref(), pool.mint_a.key().as_ref(),
            pool.mint_b.key().as_ref(),], bump, has_one = mint_a, has_one =
            mint_b,)]
            pub pool: Account<'info, Pool>,
            /// CHECK: Read only authority
            #[account(seeds =
            [pool.amm.as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            AUTHORITY_SEED,], bump,)]
            pub pool_authority: AccountInfo<'info>,
            /// The account paying for all rents
            pub depositor: Signer<'info>,
            #[account(mut, seeds =
            [pool.amm.as_ref(), mint_a.key().as_ref(), mint_b.key().as_ref(),
            LIQUIDITY_SEED,], bump,)]
            pub mint_liquidity: Box<Account<'info, Mint>>,
            #[account(mut)]
            pub mint_a: Box<Account<'info, Mint>>,
            #[account(mut)]
            pub mint_b: Box<Account<'info, Mint>>,
            #[account(mut, associated_token::mint = mint_a,
            associated_token::authority = pool_authority,)]
            pub pool_account_a: Box<Account<'info, TokenAccount>>,
            #[account(mut, associated_token::mint = mint_b,
            associated_token::authority = pool_authority,)]
            pub pool_account_b: Box<Account<'info, TokenAccount>>,
            #[account(mut, associated_token::mint = mint_liquidity,
            associated_token::authority = depositor,)]
            pub depositor_account_liquidity: Box<Account<'info,
            TokenAccount>>,
            #[account(init_if_needed, payer = payer, associated_token::mint =
            mint_a, associated_token::authority = depositor,)]
            pub depositor_account_a: Box<Account<'info, TokenAccount>>,
            #[account(init_if_needed, payer = payer, associated_token::mint =
            mint_b, associated_token::authority = depositor,)]
            pub depositor_account_b: Box<Account<'info, TokenAccount>>,
            /// The account paying for all rents
            #[account(mut)]
            pub payer: Signer<'info>,
            /// Solana ecosystem accounts
            pub token_program: Program<'info, Token>,
            pub associated_token_program: Program<'info, AssociatedToken>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> WithdrawLiquidity<'info> where 'info: 'info {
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
        impl<'info> anchor_lang::Accounts<'info, WithdrawLiquidityBumps> for
            WithdrawLiquidity<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut WithdrawLiquidityBumps,
                __reallocs:
                    &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let amm: anchor_lang::accounts::account::Account<Amm> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("amm"))?;
                let pool: anchor_lang::accounts::account::Account<Pool> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("pool"))?;
                let pool_authority: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_authority"))?;
                ::anchor_lang::deprecated_account_info_usage();
                let depositor: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("depositor"))?;
                let mint_liquidity:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("mint_liquidity"))?;
                let mint_a:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_a"))?;
                let mint_b:
                        Box<anchor_lang::accounts::account::Account<Mint>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("mint_b"))?;
                let pool_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_account_a"))?;
                let pool_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("pool_account_b"))?;
                let depositor_account_liquidity:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("depositor_account_liquidity"))?;
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let depositor_account_a = &__accounts[0];
                *__accounts = &__accounts[1..];
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let depositor_account_b = &__accounts[0];
                *__accounts = &__accounts[1..];
                let payer: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("payer"))?;
                let token_program:
                        anchor_lang::accounts::program::Program<'info, Token> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("token_program"))?;
                let associated_token_program:
                        anchor_lang::accounts::program::Program<'info,
                        AssociatedToken> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("associated_token_program"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<'info, System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let __anchor_rent = Rent::get()?;
                let depositor_account_a:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(depositor_account_a.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: depositor_account_a.to_account_info(),
                                                                authority: depositor.to_account_info(),
                                                                mint: mint_a.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&depositor_account_a)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("depositor_account_a")),
                                                    });
                                            if true {
                                                if pa.mint != mint_a.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("depositor_account_a").with_pubkeys((pa.mint,
                                                                    mint_a.key())));
                                                }
                                                if pa.owner != depositor.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("depositor_account_a").with_pubkeys((pa.owner,
                                                                    depositor.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("depositor_account_a").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&depositor.key(),
                                                            &mint_a.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("depositor_account_a"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(depositor_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("depositor_account_a"));
                }
                if !__anchor_rent.is_exempt(depositor_account_a.to_account_info().lamports(),
                            depositor_account_a.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("depositor_account_a"));
                }
                let __anchor_rent = Rent::get()?;
                let depositor_account_b:
                        Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                    ({

                                    #[inline(never)]
                                    ||
                                        {
                                            let owner_program =
                                                AsRef::<AccountInfo>::as_ref(depositor_account_b.as_ref()).owner;
                                            if !true ||
                                                    owner_program ==
                                                        &anchor_lang::solana_program::system_program::ID {
                                                ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.key(),
                                                            ::anchor_spl::associated_token::Create {
                                                                payer: payer.to_account_info(),
                                                                associated_token: depositor_account_b.to_account_info(),
                                                                authority: depositor.to_account_info(),
                                                                mint: mint_b.to_account_info(),
                                                                system_program: system_program.to_account_info(),
                                                                token_program: token_program.to_account_info(),
                                                            }))?;
                                            }
                                            let pa:
                                                    Box<anchor_lang::accounts::account::Account<TokenAccount>> =
                                                Box::new(match anchor_lang::accounts::account::Account::try_from_unchecked(&depositor_account_b)
                                                        {
                                                        Ok(val) => val,
                                                        Err(e) =>
                                                            return Err(e.with_account_name("depositor_account_b")),
                                                    });
                                            if true {
                                                if pa.mint != mint_b.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("depositor_account_b").with_pubkeys((pa.mint,
                                                                    mint_b.key())));
                                                }
                                                if pa.owner != depositor.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("depositor_account_b").with_pubkeys((pa.owner,
                                                                    depositor.key())));
                                                }
                                                if owner_program != &token_program.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("depositor_account_b").with_pubkeys((*owner_program,
                                                                    token_program.key())));
                                                }
                                                if pa.key() !=
                                                        ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&depositor.key(),
                                                            &mint_b.key(), &token_program.key()) {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("depositor_account_b"));
                                                }
                                            }
                                            Ok(pa)
                                        }
                                })()?;
                if !AsRef::<AccountInfo>::as_ref(depositor_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("depositor_account_b"));
                }
                if !__anchor_rent.is_exempt(depositor_account_b.to_account_info().lamports(),
                            depositor_account_b.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("depositor_account_b"));
                }
                {
                    let mut __mutable_accounts =
                        ::std::collections::HashSet::new();
                    if let Some(key) = Some(mint_liquidity.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("mint_liquidity"));
                        }
                    }
                    if let Some(key) = Some(mint_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("mint_a"));
                        }
                    }
                    if let Some(key) = Some(mint_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("mint_b"));
                        }
                    }
                    if let Some(key) = Some(pool_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("pool_account_a"));
                        }
                    }
                    if let Some(key) = Some(pool_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("pool_account_b"));
                        }
                    }
                    if let Some(key) = Some(depositor_account_liquidity.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("depositor_account_liquidity"));
                        }
                    }
                    if let Some(key) = Some(depositor_account_a.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("depositor_account_a"));
                        }
                    }
                    if let Some(key) = Some(depositor_account_b.key()) {
                        if !__mutable_accounts.insert(key) {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("depositor_account_b"));
                        }
                    }
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[amm.id.as_ref()],
                        &__program_id);
                __bumps.amm = __bump;
                if amm.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("amm").with_pubkeys((amm.key(),
                                    __pda_address)));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    pool.mint_a.key().as_ref(), pool.mint_b.key().as_ref()],
                        &__program_id);
                __bumps.pool = __bump;
                if pool.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool").with_pubkeys((pool.key(),
                                    __pda_address)));
                }
                {
                    let my_key = pool.mint_a;
                    let target_key = mint_a.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    let my_key = pool.mint_b;
                    let target_key = mint_b.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("pool").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    AUTHORITY_SEED], &__program_id);
                __bumps.pool_authority = __bump;
                if pool_authority.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("pool_authority").with_pubkeys((pool_authority.key(),
                                    __pda_address)));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[pool.amm.as_ref(),
                                    mint_a.key().as_ref(), mint_b.key().as_ref(),
                                    LIQUIDITY_SEED], &__program_id);
                __bumps.mint_liquidity = __bump;
                if mint_liquidity.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("mint_liquidity").with_pubkeys((mint_liquidity.key(),
                                    __pda_address)));
                }
                if !AsRef::<AccountInfo>::as_ref(mint_liquidity.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("mint_liquidity"));
                }
                if !AsRef::<AccountInfo>::as_ref(mint_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("mint_a"));
                }
                if !AsRef::<AccountInfo>::as_ref(mint_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("mint_b"));
                }
                {
                    let my_owner = pool_account_a.owner;
                    let wallet_address = pool_authority.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_a").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_a.key());
                    let my_key = pool_account_a.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("pool_account_a").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(pool_account_a.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_a"));
                }
                {
                    let my_owner = pool_account_b.owner;
                    let wallet_address = pool_authority.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("pool_account_b").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_b.key());
                    let my_key = pool_account_b.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("pool_account_b").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(pool_account_b.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("pool_account_b"));
                }
                {
                    let my_owner = depositor_account_liquidity.owner;
                    let wallet_address = depositor.key();
                    if my_owner != wallet_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("depositor_account_liquidity").with_pubkeys((my_owner,
                                        wallet_address)));
                    }
                    let __associated_token_address =
                        ::anchor_spl::associated_token::get_associated_token_address(&wallet_address,
                            &mint_liquidity.key());
                    let my_key = depositor_account_liquidity.key();
                    if my_key != __associated_token_address {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociated).with_account_name("depositor_account_liquidity").with_pubkeys((my_key,
                                        __associated_token_address)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(depositor_account_liquidity.as_ref()).is_writable
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("depositor_account_liquidity"));
                }
                if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
                }
                Ok(WithdrawLiquidity {
                        amm,
                        pool,
                        pool_authority,
                        depositor,
                        mint_liquidity,
                        mint_a,
                        mint_b,
                        pool_account_a,
                        pool_account_b,
                        depositor_account_liquidity,
                        depositor_account_a,
                        depositor_account_b,
                        payer,
                        token_program,
                        associated_token_program,
                        system_program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            WithdrawLiquidity<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.amm.to_account_infos());
                account_infos.extend(self.pool.to_account_infos());
                account_infos.extend(self.pool_authority.to_account_infos());
                account_infos.extend(self.depositor.to_account_infos());
                account_infos.extend(self.mint_liquidity.to_account_infos());
                account_infos.extend(self.mint_a.to_account_infos());
                account_infos.extend(self.mint_b.to_account_infos());
                account_infos.extend(self.pool_account_a.to_account_infos());
                account_infos.extend(self.pool_account_b.to_account_infos());
                account_infos.extend(self.depositor_account_liquidity.to_account_infos());
                account_infos.extend(self.depositor_account_a.to_account_infos());
                account_infos.extend(self.depositor_account_b.to_account_infos());
                account_infos.extend(self.payer.to_account_infos());
                account_infos.extend(self.token_program.to_account_infos());
                account_infos.extend(self.associated_token_program.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for WithdrawLiquidity<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.amm.to_account_metas(None));
                account_metas.extend(self.pool.to_account_metas(None));
                account_metas.extend(self.pool_authority.to_account_metas(None));
                account_metas.extend(self.depositor.to_account_metas(None));
                account_metas.extend(self.mint_liquidity.to_account_metas(None));
                account_metas.extend(self.mint_a.to_account_metas(None));
                account_metas.extend(self.mint_b.to_account_metas(None));
                account_metas.extend(self.pool_account_a.to_account_metas(None));
                account_metas.extend(self.pool_account_b.to_account_metas(None));
                account_metas.extend(self.depositor_account_liquidity.to_account_metas(None));
                account_metas.extend(self.depositor_account_a.to_account_metas(None));
                account_metas.extend(self.depositor_account_b.to_account_metas(None));
                account_metas.extend(self.payer.to_account_metas(None));
                account_metas.extend(self.token_program.to_account_metas(None));
                account_metas.extend(self.associated_token_program.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            WithdrawLiquidity<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.mint_liquidity,
                            program_id).map_err(|e|
                            e.with_account_name("mint_liquidity"))?;
                anchor_lang::AccountsExit::exit(&self.mint_a,
                            program_id).map_err(|e| e.with_account_name("mint_a"))?;
                anchor_lang::AccountsExit::exit(&self.mint_b,
                            program_id).map_err(|e| e.with_account_name("mint_b"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.pool_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("pool_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.depositor_account_liquidity,
                            program_id).map_err(|e|
                            e.with_account_name("depositor_account_liquidity"))?;
                anchor_lang::AccountsExit::exit(&self.depositor_account_a,
                            program_id).map_err(|e|
                            e.with_account_name("depositor_account_a"))?;
                anchor_lang::AccountsExit::exit(&self.depositor_account_b,
                            program_id).map_err(|e|
                            e.with_account_name("depositor_account_b"))?;
                anchor_lang::AccountsExit::exit(&self.payer,
                            program_id).map_err(|e| e.with_account_name("payer"))?;
                Ok(())
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::DuplicateMutableAccountKeys for
            WithdrawLiquidity<'info> where 'info: 'info {
            fn duplicate_mutable_account_keys(&self)
                -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
                let mut keys = Vec::new();
                keys.push(self.mint_liquidity.key());
                keys.push(self.mint_a.key());
                keys.push(self.mint_b.key());
                keys.push(self.pool_account_a.key());
                keys.push(self.pool_account_b.key());
                keys.push(self.depositor_account_liquidity.key());
                keys.push(self.depositor_account_a.key());
                keys.push(self.depositor_account_b.key());
                keys
            }
        }
        #[automatically_derived]
        impl<'info> WithdrawLiquidity<'info> where 'info: 'info {
            #[doc(hidden)]
            #[inline(always)]
            pub unsafe fn __shorten_invariant_lifetime<'__a,
                '__info: '__a>(value: &'__a mut WithdrawLiquidity<'__info>)
                -> &'__a mut WithdrawLiquidity<'__a> {
                unsafe { ::core::mem::transmute(value) }
            }
        }
        pub struct WithdrawLiquidityBumps {
            pub amm: u8,
            pub pool: u8,
            pub pool_authority: u8,
            pub mint_liquidity: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for WithdrawLiquidityBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field4_finish(f,
                    "WithdrawLiquidityBumps", "amm", &self.amm, "pool",
                    &self.pool, "pool_authority", &self.pool_authority,
                    "mint_liquidity", &&self.mint_liquidity)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        unsafe impl ::core::clone::TrivialClone for WithdrawLiquidityBumps { }
        #[automatically_derived]
        impl ::core::clone::Clone for WithdrawLiquidityBumps {
            #[inline]
            fn clone(&self) -> WithdrawLiquidityBumps {
                let _: ::core::clone::AssertParamIsClone<u8>;
                *self
            }
        }
        #[automatically_derived]
        impl ::core::marker::Copy for WithdrawLiquidityBumps { }
        impl Default for WithdrawLiquidityBumps {
            fn default() -> Self {
                WithdrawLiquidityBumps {
                    amm: u8::MAX,
                    pool: u8::MAX,
                    pool_authority: u8::MAX,
                    mint_liquidity: u8::MAX,
                }
            }
        }
        impl<'info> anchor_lang::Bumps for WithdrawLiquidity<'info> where
            'info: 'info {
            type Bumps = WithdrawLiquidityBumps;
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
        pub mod __client_accounts_withdraw_liquidity {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`WithdrawLiquidity`]."]
            pub struct WithdrawLiquidity {
                pub amm: Pubkey,
                pub pool: Pubkey,
                pub pool_authority: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub depositor: Pubkey,
                pub mint_liquidity: Pubkey,
                pub mint_a: Pubkey,
                pub mint_b: Pubkey,
                pub pool_account_a: Pubkey,
                pub pool_account_b: Pubkey,
                pub depositor_account_liquidity: Pubkey,
                pub depositor_account_a: Pubkey,
                pub depositor_account_b: Pubkey,
                #[doc = r#"The account paying for all rents"#]
                pub payer: Pubkey,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: Pubkey,
                pub associated_token_program: Pubkey,
                pub system_program: Pubkey,
            }
            #[automatically_derived]
            impl anchor_lang::prelude::borsh::ser::BorshSerialize for
                WithdrawLiquidity {
                fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
                    writer: &mut __W)
                    ->
                        ::core::result::Result<(),
                        anchor_lang::prelude::borsh::io::Error> {
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amm,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_authority,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_liquidity,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pool_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor_account_liquidity,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor_account_a,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.depositor_account_b,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.associated_token_program,
                            writer)?;
                    anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl ::core::fmt::Debug for WithdrawLiquidity {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["amm", "pool", "pool_authority", "depositor",
                                    "mint_liquidity", "mint_a", "mint_b", "pool_account_a",
                                    "pool_account_b", "depositor_account_liquidity",
                                    "depositor_account_a", "depositor_account_b", "payer",
                                    "token_program", "associated_token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.amm, &self.pool, &self.pool_authority,
                                    &self.depositor, &self.mint_liquidity, &self.mint_a,
                                    &self.mint_b, &self.pool_account_a, &self.pool_account_b,
                                    &self.depositor_account_liquidity,
                                    &self.depositor_account_a, &self.depositor_account_b,
                                    &self.payer, &self.token_program,
                                    &self.associated_token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "WithdrawLiquidity", names, values)
                }
            }
            #[automatically_derived]
            impl ::core::default::Default for WithdrawLiquidity {
                #[inline]
                fn default() -> WithdrawLiquidity {
                    WithdrawLiquidity {
                        amm: ::core::default::Default::default(),
                        pool: ::core::default::Default::default(),
                        pool_authority: ::core::default::Default::default(),
                        depositor: ::core::default::Default::default(),
                        mint_liquidity: ::core::default::Default::default(),
                        mint_a: ::core::default::Default::default(),
                        mint_b: ::core::default::Default::default(),
                        pool_account_a: ::core::default::Default::default(),
                        pool_account_b: ::core::default::Default::default(),
                        depositor_account_liquidity: ::core::default::Default::default(),
                        depositor_account_a: ::core::default::Default::default(),
                        depositor_account_b: ::core::default::Default::default(),
                        payer: ::core::default::Default::default(),
                        token_program: ::core::default::Default::default(),
                        associated_token_program: ::core::default::Default::default(),
                        system_program: ::core::default::Default::default(),
                    }
                }
            }
            #[automatically_derived]
            impl ::core::marker::Copy for WithdrawLiquidity { }
            #[automatically_derived]
            #[doc(hidden)]
            unsafe impl ::core::clone::TrivialClone for WithdrawLiquidity { }
            #[automatically_derived]
            impl ::core::clone::Clone for WithdrawLiquidity {
                #[inline]
                fn clone(&self) -> WithdrawLiquidity {
                    let _: ::core::clone::AssertParamIsClone<Pubkey>;
                    *self
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for WithdrawLiquidity {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.amm,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.pool_authority,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.depositor,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.mint_liquidity,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.mint_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.mint_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.pool_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.depositor_account_liquidity,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.depositor_account_a,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.depositor_account_b,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.associated_token_program,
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
        pub mod __cpi_client_accounts_withdraw_liquidity {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`WithdrawLiquidity`]."]
            pub struct WithdrawLiquidity<'info> {
                pub amm: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub depositor: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_liquidity: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub mint_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub pool_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub depositor_account_liquidity: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub depositor_account_a: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub depositor_account_b: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"The account paying for all rents"#]
                pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                #[doc = r#"Solana ecosystem accounts"#]
                pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> ::core::fmt::Debug for WithdrawLiquidity<'info> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter)
                    -> ::core::fmt::Result {
                    let names: &'static _ =
                        &["amm", "pool", "pool_authority", "depositor",
                                    "mint_liquidity", "mint_a", "mint_b", "pool_account_a",
                                    "pool_account_b", "depositor_account_liquidity",
                                    "depositor_account_a", "depositor_account_b", "payer",
                                    "token_program", "associated_token_program",
                                    "system_program"];
                    let values: &[&dyn ::core::fmt::Debug] =
                        &[&self.amm, &self.pool, &self.pool_authority,
                                    &self.depositor, &self.mint_liquidity, &self.mint_a,
                                    &self.mint_b, &self.pool_account_a, &self.pool_account_b,
                                    &self.depositor_account_liquidity,
                                    &self.depositor_account_a, &self.depositor_account_b,
                                    &self.payer, &self.token_program,
                                    &self.associated_token_program, &&self.system_program];
                    ::core::fmt::Formatter::debug_struct_fields_finish(f,
                        "WithdrawLiquidity", names, values)
                }
            }
            #[automatically_derived]
            impl<'info> ::core::clone::Clone for WithdrawLiquidity<'info> {
                #[inline]
                fn clone(&self) -> WithdrawLiquidity<'info> {
                    WithdrawLiquidity {
                        amm: ::core::clone::Clone::clone(&self.amm),
                        pool: ::core::clone::Clone::clone(&self.pool),
                        pool_authority: ::core::clone::Clone::clone(&self.pool_authority),
                        depositor: ::core::clone::Clone::clone(&self.depositor),
                        mint_liquidity: ::core::clone::Clone::clone(&self.mint_liquidity),
                        mint_a: ::core::clone::Clone::clone(&self.mint_a),
                        mint_b: ::core::clone::Clone::clone(&self.mint_b),
                        pool_account_a: ::core::clone::Clone::clone(&self.pool_account_a),
                        pool_account_b: ::core::clone::Clone::clone(&self.pool_account_b),
                        depositor_account_liquidity: ::core::clone::Clone::clone(&self.depositor_account_liquidity),
                        depositor_account_a: ::core::clone::Clone::clone(&self.depositor_account_a),
                        depositor_account_b: ::core::clone::Clone::clone(&self.depositor_account_b),
                        payer: ::core::clone::Clone::clone(&self.payer),
                        token_program: ::core::clone::Clone::clone(&self.token_program),
                        associated_token_program: ::core::clone::Clone::clone(&self.associated_token_program),
                        system_program: ::core::clone::Clone::clone(&self.system_program),
                    }
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for
                WithdrawLiquidity<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.amm),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.pool_authority),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.depositor),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.mint_liquidity),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.mint_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.mint_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.pool_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.depositor_account_liquidity),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.depositor_account_a),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.depositor_account_b),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                            is_signer.unwrap_or(true)));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.associated_token_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                WithdrawLiquidity<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.amm));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_authority));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_liquidity));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.pool_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor_account_liquidity));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor_account_a));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.depositor_account_b));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
    }
    pub use create_amm::*;
    pub use create_pool::*;
    pub use deposit_liquidity::*;
    pub use swap_exact_tokens_for_tokens::*;
    pub use withdraw_liquidity::*;
}
pub mod state {
    use anchor_lang::prelude::*;
    pub struct Amm {
        #[doc = " The primary key of the AMM"]
        pub id: Pubkey,
        #[doc = " Account that has admin authority over the AMM"]
        pub admin: Pubkey,
        #[doc = " The LP fee taken on each trade, in basis points"]
        pub fee: u16,
    }
    #[automatically_derived]
    impl ::core::default::Default for Amm {
        #[inline]
        fn default() -> Amm {
            Amm {
                id: ::core::default::Default::default(),
                admin: ::core::default::Default::default(),
                fee: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Amm {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.id,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.admin,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.fee,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for Amm {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    id: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    admin: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    fee: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Amm {
        #[inline]
        fn clone(&self) -> Amm {
            Amm {
                id: ::core::clone::Clone::clone(&self.id),
                admin: ::core::clone::Clone::clone(&self.admin),
                fee: ::core::clone::Clone::clone(&self.fee),
            }
        }
    }
    #[automatically_derived]
    impl anchor_lang::AccountSerialize for Amm {
        fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
            -> anchor_lang::Result<()> {
            if writer.write_all(Amm::DISCRIMINATOR).is_err() {
                return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
            }
            if AnchorSerialize::serialize(self, writer).is_err() {
                return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
            }
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::AccountDeserialize for Amm {
        fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
            if buf.len() < Amm::DISCRIMINATOR.len() {
                return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
            }
            let given_disc = &buf[..Amm::DISCRIMINATOR.len()];
            if Amm::DISCRIMINATOR != given_disc {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                    error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                    error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                    error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                    error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                filename: "programs/token-swap/src/state.rs",
                                                line: 3u32,
                                            })),
                                    compared_values: None,
                                }).with_account_name("Amm"));
            }
            Self::try_deserialize_unchecked(buf)
        }
        fn try_deserialize_unchecked(buf: &mut &[u8])
            -> anchor_lang::Result<Self> {
            let mut data: &[u8] = &buf[Amm::DISCRIMINATOR.len()..];
            AnchorDeserialize::deserialize(&mut data).map_err(|_|
                    anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
        }
    }
    #[automatically_derived]
    impl anchor_lang::Discriminator for Amm {
        const DISCRIMINATOR: &'static [u8] =
            &[143, 245, 200, 17, 74, 214, 196, 135];
    }
    #[automatically_derived]
    impl anchor_lang::Owner for Amm {
        fn owner() -> Pubkey { { crate::ID } }
    }
    impl Amm {
        pub const LEN: usize = 8 + 32 + 32 + 2;
    }
    pub struct Pool {
        #[doc = " Primary key of the AMM"]
        pub amm: Pubkey,
        #[doc = " Mint of token A"]
        pub mint_a: Pubkey,
        #[doc = " Mint of token B"]
        pub mint_b: Pubkey,
    }
    #[automatically_derived]
    impl ::core::default::Default for Pool {
        #[inline]
        fn default() -> Pool {
            Pool {
                amm: ::core::default::Default::default(),
                mint_a: ::core::default::Default::default(),
                mint_b: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Pool {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amm,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_a,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.mint_b,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for Pool {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    amm: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    mint_a: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    mint_b: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Pool {
        #[inline]
        fn clone(&self) -> Pool {
            Pool {
                amm: ::core::clone::Clone::clone(&self.amm),
                mint_a: ::core::clone::Clone::clone(&self.mint_a),
                mint_b: ::core::clone::Clone::clone(&self.mint_b),
            }
        }
    }
    #[automatically_derived]
    impl anchor_lang::AccountSerialize for Pool {
        fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
            -> anchor_lang::Result<()> {
            if writer.write_all(Pool::DISCRIMINATOR).is_err() {
                return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
            }
            if AnchorSerialize::serialize(self, writer).is_err() {
                return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
            }
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::AccountDeserialize for Pool {
        fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
            if buf.len() < Pool::DISCRIMINATOR.len() {
                return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
            }
            let given_disc = &buf[..Pool::DISCRIMINATOR.len()];
            if Pool::DISCRIMINATOR != given_disc {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                    error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                    error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                    error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                    error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                filename: "programs/token-swap/src/state.rs",
                                                line: 20u32,
                                            })),
                                    compared_values: None,
                                }).with_account_name("Pool"));
            }
            Self::try_deserialize_unchecked(buf)
        }
        fn try_deserialize_unchecked(buf: &mut &[u8])
            -> anchor_lang::Result<Self> {
            let mut data: &[u8] = &buf[Pool::DISCRIMINATOR.len()..];
            AnchorDeserialize::deserialize(&mut data).map_err(|_|
                    anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
        }
    }
    #[automatically_derived]
    impl anchor_lang::Discriminator for Pool {
        const DISCRIMINATOR: &'static [u8] =
            &[241, 154, 109, 4, 17, 177, 109, 188];
    }
    #[automatically_derived]
    impl anchor_lang::Owner for Pool {
        fn owner() -> Pubkey { { crate::ID } }
    }
    impl Pool {
        pub const LEN: usize = 8 + 32 + 32 + 32;
    }
}
#[doc = r" The static program ID"]
pub static ID: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("UPxp2moQFWsGqfFd3ynqG2W9mj9CTjH68NN2bYUAqV1");
#[doc = r" Const version of `ID`"]
pub const ID_CONST: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("UPxp2moQFWsGqfFd3ynqG2W9mj9CTjH68NN2bYUAqV1");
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
use self::swap_example::*;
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
    pub struct SwapExample;
    #[automatically_derived]
    impl ::core::clone::Clone for SwapExample {
        #[inline]
        fn clone(&self) -> SwapExample { SwapExample }
    }
    impl anchor_lang::Id for SwapExample {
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
    if data.starts_with(instruction::CreateAmm::DISCRIMINATOR) {
        return __private::__global::create_amm(program_id, accounts,
                &data[instruction::CreateAmm::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::CreatePool::DISCRIMINATOR) {
        return __private::__global::create_pool(program_id, accounts,
                &data[instruction::CreatePool::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::DepositLiquidity::DISCRIMINATOR) {
        return __private::__global::deposit_liquidity(program_id, accounts,
                &data[instruction::DepositLiquidity::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::WithdrawLiquidity::DISCRIMINATOR) {
        return __private::__global::withdraw_liquidity(program_id, accounts,
                &data[instruction::WithdrawLiquidity::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::SwapExactTokensForTokens::DISCRIMINATOR)
        {
        return __private::__global::swap_exact_tokens_for_tokens(program_id,
                accounts,
                &data[instruction::SwapExactTokensForTokens::DISCRIMINATOR.len()..])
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
        pub fn create_amm<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: CreateAmm");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        CreateAmm::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 2usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `CreateAmm<\'_>` expects MORE args, the ix `create_amm(...)` has only 2 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&Pubkey) =
                            CreateAmm::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u16) =
                            CreateAmm::__anchor_validate_ix_arg_type_1;
                    };
            let ix =
                instruction::CreateAmm::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::CreateAmm { id, fee } = ix;
            let mut __bumps =
                <CreateAmm as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                CreateAmm::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                swap_example::create_amm(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                CreateAmm::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), id, fee)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn create_pool<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: CreatePool");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        CreatePool::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 0usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `CreatePool<\'_>` expects MORE args, the ix `create_pool(...)` has only 0 args."));
                        };
                    }
                };
            let ix =
                instruction::CreatePool::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::CreatePool = ix;
            let mut __bumps =
                <CreatePool as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                CreatePool::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                swap_example::create_pool(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                CreatePool::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps))?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn deposit_liquidity<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: DepositLiquidity");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        DepositLiquidity::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 2usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `DepositLiquidity<\'_>` expects MORE args, the ix `deposit_liquidity(...)` has only 2 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            DepositLiquidity::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            DepositLiquidity::__anchor_validate_ix_arg_type_1;
                    };
            let ix =
                instruction::DepositLiquidity::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::DepositLiquidity { amount_a, amount_b } = ix;
            let mut __bumps =
                <DepositLiquidity as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                DepositLiquidity::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                swap_example::deposit_liquidity(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                DepositLiquidity::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), amount_a, amount_b)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn withdraw_liquidity<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: WithdrawLiquidity");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        WithdrawLiquidity::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 1usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `WithdrawLiquidity<\'_>` expects MORE args, the ix `withdraw_liquidity(...)` has only 1 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            WithdrawLiquidity::__anchor_validate_ix_arg_type_0;
                    };
            let ix =
                instruction::WithdrawLiquidity::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::WithdrawLiquidity { amount } = ix;
            let mut __bumps =
                <WithdrawLiquidity as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                WithdrawLiquidity::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                swap_example::withdraw_liquidity(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                WithdrawLiquidity::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), amount)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn swap_exact_tokens_for_tokens<'info>(__program_id:
                &'info Pubkey, __accounts: &'info [AccountInfo<'info>],
            __ix_data: &'info [u8]) -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: SwapExactTokensForTokens");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        SwapExactTokensForTokens::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 3usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `SwapExactTokensForTokens<\'_>` expects MORE args, the ix `swap_exact_tokens_for_tokens(...)` has only 3 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&bool) =
                            SwapExactTokensForTokens::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            SwapExactTokensForTokens::__anchor_validate_ix_arg_type_1;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            SwapExactTokensForTokens::__anchor_validate_ix_arg_type_2;
                    };
            let ix =
                instruction::SwapExactTokensForTokens::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::SwapExactTokensForTokens {
                    swap_a, input_amount, min_output_amount } = ix;
            let mut __bumps =
                <SwapExactTokensForTokens as
                        anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                SwapExactTokensForTokens::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                swap_example::swap_exact_tokens_for_tokens(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                SwapExactTokensForTokens::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), swap_a, input_amount, min_output_amount)?;
            __accounts.exit(__program_id)
        }
    }
}
pub mod swap_example {
    pub use super::instructions::*;
    use super::*;
    pub fn create_amm(ctx: Context<CreateAmm>, id: Pubkey, fee: u16)
        -> Result<()> {
        instructions::create_amm(ctx, id, fee)
    }
    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        instructions::create_pool(ctx)
    }
    pub fn deposit_liquidity(ctx: Context<DepositLiquidity>, amount_a: u64,
        amount_b: u64) -> Result<()> {
        instructions::deposit_liquidity(ctx, amount_a, amount_b)
    }
    pub fn withdraw_liquidity(ctx: Context<WithdrawLiquidity>, amount: u64)
        -> Result<()> {
        instructions::withdraw_liquidity(ctx, amount)
    }
    pub fn swap_exact_tokens_for_tokens(ctx:
            Context<SwapExactTokensForTokens>, swap_a: bool,
        input_amount: u64, min_output_amount: u64) -> Result<()> {
        instructions::swap_exact_tokens_for_tokens(ctx, swap_a, input_amount,
            min_output_amount)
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
    pub struct CreateAmm {
        pub id: Pubkey,
        pub fee: u16,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for CreateAmm {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.id,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.fee,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for CreateAmm {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    id: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    fee: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for CreateAmm {
        #[inline]
        fn clone(&self) -> CreateAmm {
            CreateAmm {
                id: ::core::clone::Clone::clone(&self.id),
                fee: ::core::clone::Clone::clone(&self.fee),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for CreateAmm {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(f, "CreateAmm",
                "id", &self.id, "fee", &&self.fee)
        }
    }
    impl anchor_lang::Discriminator for CreateAmm {
        const DISCRIMINATOR: &'static [u8] =
            &[242, 91, 21, 170, 5, 68, 125, 64];
    }
    impl anchor_lang::InstructionData for CreateAmm {}
    impl anchor_lang::Owner for CreateAmm {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct CreatePool;
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for CreatePool {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for CreatePool {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {})
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for CreatePool {
        #[inline]
        fn clone(&self) -> CreatePool { CreatePool }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for CreatePool {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "CreatePool")
        }
    }
    impl anchor_lang::Discriminator for CreatePool {
        const DISCRIMINATOR: &'static [u8] =
            &[233, 146, 209, 142, 207, 104, 64, 188];
    }
    impl anchor_lang::InstructionData for CreatePool {}
    impl anchor_lang::Owner for CreatePool {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct DepositLiquidity {
        pub amount_a: u64,
        pub amount_b: u64,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for DepositLiquidity
        {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amount_a,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amount_b,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for
        DepositLiquidity {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    amount_a: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    amount_b: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for DepositLiquidity {
        #[inline]
        fn clone(&self) -> DepositLiquidity {
            DepositLiquidity {
                amount_a: ::core::clone::Clone::clone(&self.amount_a),
                amount_b: ::core::clone::Clone::clone(&self.amount_b),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for DepositLiquidity {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(f,
                "DepositLiquidity", "amount_a", &self.amount_a, "amount_b",
                &&self.amount_b)
        }
    }
    impl anchor_lang::Discriminator for DepositLiquidity {
        const DISCRIMINATOR: &'static [u8] =
            &[245, 99, 59, 25, 151, 71, 233, 249];
    }
    impl anchor_lang::InstructionData for DepositLiquidity {}
    impl anchor_lang::Owner for DepositLiquidity {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct WithdrawLiquidity {
        pub amount: u64,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for
        WithdrawLiquidity {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.amount,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for
        WithdrawLiquidity {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    amount: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for WithdrawLiquidity {
        #[inline]
        fn clone(&self) -> WithdrawLiquidity {
            WithdrawLiquidity {
                amount: ::core::clone::Clone::clone(&self.amount),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for WithdrawLiquidity {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f,
                "WithdrawLiquidity", "amount", &&self.amount)
        }
    }
    impl anchor_lang::Discriminator for WithdrawLiquidity {
        const DISCRIMINATOR: &'static [u8] =
            &[149, 158, 33, 185, 47, 243, 253, 31];
    }
    impl anchor_lang::InstructionData for WithdrawLiquidity {}
    impl anchor_lang::Owner for WithdrawLiquidity {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct SwapExactTokensForTokens {
        pub swap_a: bool,
        pub input_amount: u64,
        pub min_output_amount: u64,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for
        SwapExactTokensForTokens {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.swap_a,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.input_amount,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.min_output_amount,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for
        SwapExactTokensForTokens {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    swap_a: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    input_amount: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    min_output_amount: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for SwapExactTokensForTokens {
        #[inline]
        fn clone(&self) -> SwapExactTokensForTokens {
            SwapExactTokensForTokens {
                swap_a: ::core::clone::Clone::clone(&self.swap_a),
                input_amount: ::core::clone::Clone::clone(&self.input_amount),
                min_output_amount: ::core::clone::Clone::clone(&self.min_output_amount),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for SwapExactTokensForTokens {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "SwapExactTokensForTokens", "swap_a", &self.swap_a,
                "input_amount", &self.input_amount, "min_output_amount",
                &&self.min_output_amount)
        }
    }
    impl anchor_lang::Discriminator for SwapExactTokensForTokens {
        const DISCRIMINATOR: &'static [u8] =
            &[249, 86, 253, 50, 177, 221, 73, 162];
    }
    impl anchor_lang::InstructionData for SwapExactTokensForTokens {}
    impl anchor_lang::Owner for SwapExactTokensForTokens {
        fn owner() -> Pubkey { ID }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_deposit_liquidity::*;
    pub use crate::__client_accounts_swap_exact_tokens_for_tokens::*;
    pub use crate::__client_accounts_create_amm::*;
    pub use crate::__client_accounts_withdraw_liquidity::*;
    pub use crate::__client_accounts_create_pool::*;
}

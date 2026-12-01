#![feature(prelude_import)]
//! A token vault, written with Anchor.
//!
//! It exists to exercise what Anchor programs do when they call other
//! programs: create accounts through the system program under a derived
//! signature, have the Associated Token Account program (itself a Rust
//! program that calls two more) open a token account, move tokens with and
//! without a derived signer, and emit events.
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

#[doc = r" The static program ID"]
pub static ID: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::new_from_array([97u8, 68u8,
                56u8, 163u8, 21u8, 93u8, 104u8, 124u8, 241u8, 241u8, 173u8,
                161u8, 42u8, 161u8, 103u8, 62u8, 52u8, 178u8, 129u8, 181u8,
                219u8, 105u8, 121u8, 97u8, 126u8, 155u8, 47u8, 84u8, 246u8,
                238u8, 195u8, 47u8]);
#[doc = r" Const version of `ID`"]
pub const ID_CONST: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::new_from_array([97u8, 68u8,
                56u8, 163u8, 21u8, 93u8, 104u8, 124u8, 241u8, 241u8, 173u8,
                161u8, 42u8, 161u8, 103u8, 62u8, 52u8, 178u8, 129u8, 181u8,
                219u8, 105u8, 121u8, 97u8, 126u8, 155u8, 47u8, 84u8, 246u8,
                238u8, 195u8, 47u8]);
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

use self::anchor_vault::*;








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
pub fn entry<'info>(program_id: &Pubkey,
    accounts: &'info [AccountInfo<'info>], data: &[u8])
    -> anchor_lang::solana_program::entrypoint::ProgramResult {
    try_entry(program_id, accounts, data).map_err(|e| { e.log(); e.into() })
}
fn try_entry<'info>(program_id: &Pubkey,
    accounts: &'info [AccountInfo<'info>], data: &[u8])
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
    pub struct AnchorVault;
    #[automatically_derived]
    impl ::core::clone::Clone for AnchorVault {
        #[inline]
        fn clone(&self) -> AnchorVault { AnchorVault }
    }
    impl anchor_lang::Id for AnchorVault {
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
fn dispatch<'info>(program_id: &Pubkey, accounts: &'info [AccountInfo<'info>],
    data: &[u8]) -> anchor_lang::Result<()> {
    if data.starts_with(instruction::Initialize::DISCRIMINATOR) {
        return __private::__global::initialize(program_id, accounts,
                &data[instruction::Initialize::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::Deposit::DISCRIMINATOR) {
        return __private::__global::deposit(program_id, accounts,
                &data[instruction::Deposit::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::Withdraw::DISCRIMINATOR) {
        return __private::__global::withdraw(program_id, accounts,
                &data[instruction::Withdraw::DISCRIMINATOR.len()..])
    }
    if data.starts_with(anchor_lang::idl::IDL_IX_TAG_LE) {
        return __private::__idl::__idl_dispatch(program_id, accounts,
                &data[anchor_lang::idl::IDL_IX_TAG_LE.len()..]);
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
    r" __idl mod defines handlers for injected Anchor IDL instructions."]
    pub mod __idl {
        use super::*;
        #[inline(never)]
        pub fn __idl_dispatch<'info>(program_id: &Pubkey,
            accounts: &'info [AccountInfo<'info>], idl_ix_data: &[u8])
            -> anchor_lang::Result<()> {
            let mut accounts = accounts;
            let mut data: &[u8] = idl_ix_data;
            let ix =
                anchor_lang::idl::IdlInstruction::deserialize(&mut data).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            match ix {
                anchor_lang::idl::IdlInstruction::Create { data_len } => {
                    let mut bumps =
                        <IdlCreateAccounts as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlCreateAccounts::try_accounts(program_id, &mut accounts,
                                &[], &mut bumps, &mut reallocs)?;
                    __idl_create_account(program_id, &mut accounts, data_len)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::Resize { data_len } => {
                    let mut bumps =
                        <IdlResizeAccount as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlResizeAccount::try_accounts(program_id, &mut accounts,
                                &[], &mut bumps, &mut reallocs)?;
                    __idl_resize_account(program_id, &mut accounts, data_len)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::Close => {
                    let mut bumps =
                        <IdlCloseAccount as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlCloseAccount::try_accounts(program_id, &mut accounts,
                                &[], &mut bumps, &mut reallocs)?;
                    __idl_close_account(program_id, &mut accounts)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::CreateBuffer => {
                    let mut bumps =
                        <IdlCreateBuffer as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlCreateBuffer::try_accounts(program_id, &mut accounts,
                                &[], &mut bumps, &mut reallocs)?;
                    __idl_create_buffer(program_id, &mut accounts)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::Write { data } => {
                    let mut bumps =
                        <IdlAccounts as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlAccounts::try_accounts(program_id, &mut accounts, &[],
                                &mut bumps, &mut reallocs)?;
                    __idl_write(program_id, &mut accounts, data)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::SetAuthority { new_authority
                    } => {
                    let mut bumps =
                        <IdlAccounts as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlAccounts::try_accounts(program_id, &mut accounts, &[],
                                &mut bumps, &mut reallocs)?;
                    __idl_set_authority(program_id, &mut accounts,
                            new_authority)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::SetBuffer => {
                    let mut bumps =
                        <IdlSetBuffer as anchor_lang::Bumps>::Bumps::default();
                    let mut reallocs = std::collections::BTreeSet::new();
                    let mut accounts =
                        IdlSetBuffer::try_accounts(program_id, &mut accounts, &[],
                                &mut bumps, &mut reallocs)?;
                    __idl_set_buffer(program_id, &mut accounts)?;
                    accounts.exit(program_id)?;
                }
            }
            Ok(())
        }
        use anchor_lang::idl::ERASED_AUTHORITY;
        pub struct IdlAccount {
            pub authority: Pubkey,
            pub data_len: u32,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlAccount {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field2_finish(f,
                    "IdlAccount", "authority", &self.authority, "data_len",
                    &&self.data_len)
            }
        }
        impl borsh::ser::BorshSerialize for IdlAccount where
            Pubkey: borsh::ser::BorshSerialize,
            u32: borsh::ser::BorshSerialize {
            fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
                -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                borsh::BorshSerialize::serialize(&self.authority, writer)?;
                borsh::BorshSerialize::serialize(&self.data_len, writer)?;
                Ok(())
            }
        }
        impl borsh::de::BorshDeserialize for IdlAccount where
            Pubkey: borsh::BorshDeserialize, u32: borsh::BorshDeserialize {
            fn deserialize_reader<R: borsh::maybestd::io::Read>(reader:
                    &mut R)
                -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
                Ok(Self {
                        authority: borsh::BorshDeserialize::deserialize_reader(reader)?,
                        data_len: borsh::BorshDeserialize::deserialize_reader(reader)?,
                    })
            }
        }
        #[automatically_derived]
        impl ::core::clone::Clone for IdlAccount {
            #[inline]
            fn clone(&self) -> IdlAccount {
                IdlAccount {
                    authority: ::core::clone::Clone::clone(&self.authority),
                    data_len: ::core::clone::Clone::clone(&self.data_len),
                }
            }
        }
        #[automatically_derived]
        impl anchor_lang::AccountSerialize for IdlAccount {
            fn try_serialize<W: std::io::Write>(&self, writer: &mut W)
                -> anchor_lang::Result<()> {
                if writer.write_all(IdlAccount::DISCRIMINATOR).is_err() {
                    return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
                }
                if AnchorSerialize::serialize(self, writer).is_err() {
                    return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
                }
                Ok(())
            }
        }
        #[automatically_derived]
        impl anchor_lang::AccountDeserialize for IdlAccount {
            fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
                if buf.len() < IdlAccount::DISCRIMINATOR.len() {
                    return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
                }
                let given_disc = &buf[..IdlAccount::DISCRIMINATOR.len()];
                if IdlAccount::DISCRIMINATOR != given_disc {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                        error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                        error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                        error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                        error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                    filename: "src/lib.rs",
                                                    line: 15u32,
                                                })),
                                        compared_values: None,
                                    }).with_account_name("IdlAccount"));
                }
                Self::try_deserialize_unchecked(buf)
            }
            fn try_deserialize_unchecked(buf: &mut &[u8])
                -> anchor_lang::Result<Self> {
                let mut data: &[u8] = &buf[IdlAccount::DISCRIMINATOR.len()..];
                AnchorDeserialize::deserialize(&mut data).map_err(|_|
                        anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
            }
        }
        #[automatically_derived]
        impl anchor_lang::Discriminator for IdlAccount {
            const DISCRIMINATOR: &'static [u8] =
                &[24, 70, 98, 191, 58, 144, 123, 158];
        }
        impl IdlAccount {
            pub fn address(program_id: &Pubkey) -> Pubkey {
                let program_signer =
                    Pubkey::find_program_address(&[], program_id).0;
                Pubkey::create_with_seed(&program_signer, IdlAccount::seed(),
                        program_id).expect("Seed is always valid")
            }
            pub fn seed() -> &'static str { "anchor:idl" }
        }
        impl anchor_lang::Owner for IdlAccount {
            fn owner() -> Pubkey { crate::ID }
        }
        pub struct IdlCreateAccounts<'info> {
            #[account(signer)]
            pub from: AccountInfo<'info>,
            #[account(mut)]
            pub to: AccountInfo<'info>,
            #[account(seeds = [], bump)]
            pub base: AccountInfo<'info>,
            pub system_program: Program<'info, System>,
            #[account(executable)]
            pub program: AccountInfo<'info>,
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, IdlCreateAccountsBumps> for
            IdlCreateAccounts<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut IdlCreateAccountsBumps,
                __reallocs:
                    &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let from: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("from"))?;
                let to: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("to"))?;
                let base: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("base"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                let program: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("program"))?;
                if !&from.is_signer {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSigner).with_account_name("from"));
                }
                if !&to.is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("to"));
                }
                let (__pda_address, __bump) =
                    Pubkey::find_program_address(&[], &__program_id);
                __bumps.base = __bump;
                if base.key() != __pda_address {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("base").with_pubkeys((base.key(),
                                    __pda_address)));
                }
                if !&program.executable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintExecutable).with_account_name("program"));
                }
                Ok(IdlCreateAccounts {
                        from,
                        to,
                        base,
                        system_program,
                        program,
                    })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            IdlCreateAccounts<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.from.to_account_infos());
                account_infos.extend(self.to.to_account_infos());
                account_infos.extend(self.base.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos.extend(self.program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for IdlCreateAccounts<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.from.to_account_metas(Some(true)));
                account_metas.extend(self.to.to_account_metas(None));
                account_metas.extend(self.base.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas.extend(self.program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            IdlCreateAccounts<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.to,
                            program_id).map_err(|e| e.with_account_name("to"))?;
                Ok(())
            }
        }
        pub struct IdlCreateAccountsBumps {
            pub base: u8,
        }
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlCreateAccountsBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field1_finish(f,
                    "IdlCreateAccountsBumps", "base", &&self.base)
            }
        }
        impl Default for IdlCreateAccountsBumps {
            fn default() -> Self { IdlCreateAccountsBumps { base: u8::MAX } }
        }
        impl<'info> anchor_lang::Bumps for IdlCreateAccounts<'info> where
            'info: 'info {
            type Bumps = IdlCreateAccountsBumps;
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
        pub(crate) mod __client_accounts_idl_create_accounts {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`IdlCreateAccounts`]."]
            pub struct IdlCreateAccounts {
                pub from: Pubkey,
                pub to: Pubkey,
                pub base: Pubkey,
                pub system_program: Pubkey,
                pub program: Pubkey,
            }
            impl borsh::ser::BorshSerialize for IdlCreateAccounts where
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize {
                fn serialize<W: borsh::maybestd::io::Write>(&self,
                    writer: &mut W)
                    -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                    borsh::BorshSerialize::serialize(&self.from, writer)?;
                    borsh::BorshSerialize::serialize(&self.to, writer)?;
                    borsh::BorshSerialize::serialize(&self.base, writer)?;
                    borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    borsh::BorshSerialize::serialize(&self.program, writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for IdlCreateAccounts {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.from,
                            true));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.to,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.base,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.system_program,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.program,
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
        pub(crate) mod __cpi_client_accounts_idl_create_accounts {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`IdlCreateAccounts`]."]
            pub struct IdlCreateAccounts<'info> {
                pub from: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub to: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub base: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for
                IdlCreateAccounts<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.from),
                            true));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.to),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.base),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                IdlCreateAccounts<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.from));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.to));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.base));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.program));
                    account_infos
                }
            }
        }
        pub struct IdlAccounts<'info> {
            #[account(mut, has_one = authority)]
            pub idl: Account<'info, IdlAccount>,
            #[account(constraint = authority.key != & ERASED_AUTHORITY)]
            pub authority: Signer<'info>,
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, IdlAccountsBumps> for
            IdlAccounts<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut IdlAccountsBumps,
                __reallocs:
                    &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let idl: anchor_lang::accounts::account::Account<IdlAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("idl"))?;
                let authority: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("authority"))?;
                if !AsRef::<AccountInfo>::as_ref(&idl).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("idl"));
                }
                {
                    let my_key = idl.authority;
                    let target_key = authority.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("idl").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                if !(authority.key != &ERASED_AUTHORITY) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRaw).with_account_name("authority"));
                }
                Ok(IdlAccounts { idl, authority })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for IdlAccounts<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.idl.to_account_infos());
                account_infos.extend(self.authority.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for IdlAccounts<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.idl.to_account_metas(None));
                account_metas.extend(self.authority.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for IdlAccounts<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.idl,
                            program_id).map_err(|e| e.with_account_name("idl"))?;
                Ok(())
            }
        }
        pub struct IdlAccountsBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlAccountsBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "IdlAccountsBumps")
            }
        }
        impl Default for IdlAccountsBumps {
            fn default() -> Self { IdlAccountsBumps {} }
        }
        impl<'info> anchor_lang::Bumps for IdlAccounts<'info> where
            'info: 'info {
            type Bumps = IdlAccountsBumps;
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
        pub(crate) mod __client_accounts_idl_accounts {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`IdlAccounts`]."]
            pub struct IdlAccounts {
                pub idl: Pubkey,
                pub authority: Pubkey,
            }
            impl borsh::ser::BorshSerialize for IdlAccounts where
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize {
                fn serialize<W: borsh::maybestd::io::Write>(&self,
                    writer: &mut W)
                    -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                    borsh::BorshSerialize::serialize(&self.idl, writer)?;
                    borsh::BorshSerialize::serialize(&self.authority, writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for IdlAccounts {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.idl,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.authority,
                            true));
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
        pub(crate) mod __cpi_client_accounts_idl_accounts {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`IdlAccounts`]."]
            pub struct IdlAccounts<'info> {
                pub idl: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for IdlAccounts<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.idl),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.authority),
                            true));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                IdlAccounts<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.idl));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.authority));
                    account_infos
                }
            }
        }
        pub struct IdlResizeAccount<'info> {
            #[account(mut, has_one = authority)]
            pub idl: Account<'info, IdlAccount>,
            #[account(mut, constraint = authority.key != & ERASED_AUTHORITY)]
            pub authority: Signer<'info>,
            pub system_program: Program<'info, System>,
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, IdlResizeAccountBumps> for
            IdlResizeAccount<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut IdlResizeAccountBumps,
                __reallocs:
                    &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let idl: anchor_lang::accounts::account::Account<IdlAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("idl"))?;
                let authority: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("authority"))?;
                let system_program:
                        anchor_lang::accounts::program::Program<System> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("system_program"))?;
                if !AsRef::<AccountInfo>::as_ref(&idl).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("idl"));
                }
                {
                    let my_key = idl.authority;
                    let target_key = authority.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("idl").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                if !AsRef::<AccountInfo>::as_ref(&authority).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("authority"));
                }
                if !(authority.key != &ERASED_AUTHORITY) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRaw).with_account_name("authority"));
                }
                Ok(IdlResizeAccount { idl, authority, system_program })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            IdlResizeAccount<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.idl.to_account_infos());
                account_infos.extend(self.authority.to_account_infos());
                account_infos.extend(self.system_program.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for IdlResizeAccount<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.idl.to_account_metas(None));
                account_metas.extend(self.authority.to_account_metas(None));
                account_metas.extend(self.system_program.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            IdlResizeAccount<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.idl,
                            program_id).map_err(|e| e.with_account_name("idl"))?;
                anchor_lang::AccountsExit::exit(&self.authority,
                            program_id).map_err(|e| e.with_account_name("authority"))?;
                Ok(())
            }
        }
        pub struct IdlResizeAccountBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlResizeAccountBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "IdlResizeAccountBumps")
            }
        }
        impl Default for IdlResizeAccountBumps {
            fn default() -> Self { IdlResizeAccountBumps {} }
        }
        impl<'info> anchor_lang::Bumps for IdlResizeAccount<'info> where
            'info: 'info {
            type Bumps = IdlResizeAccountBumps;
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
        pub(crate) mod __client_accounts_idl_resize_account {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`IdlResizeAccount`]."]
            pub struct IdlResizeAccount {
                pub idl: Pubkey,
                pub authority: Pubkey,
                pub system_program: Pubkey,
            }
            impl borsh::ser::BorshSerialize for IdlResizeAccount where
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize {
                fn serialize<W: borsh::maybestd::io::Write>(&self,
                    writer: &mut W)
                    -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                    borsh::BorshSerialize::serialize(&self.idl, writer)?;
                    borsh::BorshSerialize::serialize(&self.authority, writer)?;
                    borsh::BorshSerialize::serialize(&self.system_program,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for IdlResizeAccount {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.idl,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.authority,
                            true));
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
        pub(crate) mod __cpi_client_accounts_idl_resize_account {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`IdlResizeAccount`]."]
            pub struct IdlResizeAccount<'info> {
                pub idl: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for
                IdlResizeAccount<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.idl),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.authority),
                            true));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                IdlResizeAccount<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.idl));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.authority));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
                    account_infos
                }
            }
        }
        pub struct IdlCreateBuffer<'info> {
            #[account(zero)]
            pub buffer: Account<'info, IdlAccount>,
            #[account(constraint = authority.key != & ERASED_AUTHORITY)]
            pub authority: Signer<'info>,
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, IdlCreateBufferBumps> for
            IdlCreateBuffer<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut IdlCreateBufferBumps,
                __reallocs:
                    &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                if __accounts.is_empty() {
                    return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
                }
                let buffer = &__accounts[0];
                *__accounts = &__accounts[1..];
                let authority: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("authority"))?;
                let __anchor_rent = Rent::get()?;
                let buffer:
                        anchor_lang::accounts::account::Account<IdlAccount> =
                    {
                        let mut __data: &[u8] = &buffer.try_borrow_data()?;
                        let __disc = &__data[..IdlAccount::DISCRIMINATOR.len()];
                        let __has_disc = __disc.iter().any(|b| *b != 0);
                        if __has_disc {
                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintZero).with_account_name("buffer"));
                        }
                        match anchor_lang::accounts::account::Account::try_from_unchecked(&buffer)
                            {
                            Ok(val) => val,
                            Err(e) => return Err(e.with_account_name("buffer")),
                        }
                    };
                if !AsRef::<AccountInfo>::as_ref(&buffer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("buffer"));
                }
                if !__anchor_rent.is_exempt(buffer.to_account_info().lamports(),
                            buffer.to_account_info().try_data_len()?) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("buffer"));
                }
                if !(authority.key != &ERASED_AUTHORITY) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRaw).with_account_name("authority"));
                }
                Ok(IdlCreateBuffer { buffer, authority })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            IdlCreateBuffer<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.buffer.to_account_infos());
                account_infos.extend(self.authority.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for IdlCreateBuffer<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.buffer.to_account_metas(None));
                account_metas.extend(self.authority.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            IdlCreateBuffer<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.buffer,
                            program_id).map_err(|e| e.with_account_name("buffer"))?;
                Ok(())
            }
        }
        pub struct IdlCreateBufferBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlCreateBufferBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "IdlCreateBufferBumps")
            }
        }
        impl Default for IdlCreateBufferBumps {
            fn default() -> Self { IdlCreateBufferBumps {} }
        }
        impl<'info> anchor_lang::Bumps for IdlCreateBuffer<'info> where
            'info: 'info {
            type Bumps = IdlCreateBufferBumps;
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
        pub(crate) mod __client_accounts_idl_create_buffer {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`IdlCreateBuffer`]."]
            pub struct IdlCreateBuffer {
                pub buffer: Pubkey,
                pub authority: Pubkey,
            }
            impl borsh::ser::BorshSerialize for IdlCreateBuffer where
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize {
                fn serialize<W: borsh::maybestd::io::Write>(&self,
                    writer: &mut W)
                    -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                    borsh::BorshSerialize::serialize(&self.buffer, writer)?;
                    borsh::BorshSerialize::serialize(&self.authority, writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for IdlCreateBuffer {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.buffer,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.authority,
                            true));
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
        pub(crate) mod __cpi_client_accounts_idl_create_buffer {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`IdlCreateBuffer`]."]
            pub struct IdlCreateBuffer<'info> {
                pub buffer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for IdlCreateBuffer<'info>
                {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.buffer),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.authority),
                            true));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                IdlCreateBuffer<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.buffer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.authority));
                    account_infos
                }
            }
        }
        pub struct IdlSetBuffer<'info> {
            #[account(mut, constraint = buffer.authority == idl.authority)]
            pub buffer: Account<'info, IdlAccount>,
            #[account(mut, has_one = authority)]
            pub idl: Account<'info, IdlAccount>,
            #[account(constraint = authority.key != & ERASED_AUTHORITY)]
            pub authority: Signer<'info>,
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, IdlSetBufferBumps> for
            IdlSetBuffer<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut IdlSetBufferBumps,
                __reallocs:
                    &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let buffer:
                        anchor_lang::accounts::account::Account<IdlAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("buffer"))?;
                let idl: anchor_lang::accounts::account::Account<IdlAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("idl"))?;
                let authority: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("authority"))?;
                if !AsRef::<AccountInfo>::as_ref(&buffer).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("buffer"));
                }
                if !(buffer.authority == idl.authority) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRaw).with_account_name("buffer"));
                }
                if !AsRef::<AccountInfo>::as_ref(&idl).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("idl"));
                }
                {
                    let my_key = idl.authority;
                    let target_key = authority.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("idl").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                if !(authority.key != &ERASED_AUTHORITY) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRaw).with_account_name("authority"));
                }
                Ok(IdlSetBuffer { buffer, idl, authority })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for IdlSetBuffer<'info>
            where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.buffer.to_account_infos());
                account_infos.extend(self.idl.to_account_infos());
                account_infos.extend(self.authority.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for IdlSetBuffer<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.buffer.to_account_metas(None));
                account_metas.extend(self.idl.to_account_metas(None));
                account_metas.extend(self.authority.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for IdlSetBuffer<'info>
            where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                anchor_lang::AccountsExit::exit(&self.buffer,
                            program_id).map_err(|e| e.with_account_name("buffer"))?;
                anchor_lang::AccountsExit::exit(&self.idl,
                            program_id).map_err(|e| e.with_account_name("idl"))?;
                Ok(())
            }
        }
        pub struct IdlSetBufferBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlSetBufferBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "IdlSetBufferBumps")
            }
        }
        impl Default for IdlSetBufferBumps {
            fn default() -> Self { IdlSetBufferBumps {} }
        }
        impl<'info> anchor_lang::Bumps for IdlSetBuffer<'info> where
            'info: 'info {
            type Bumps = IdlSetBufferBumps;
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
        pub(crate) mod __client_accounts_idl_set_buffer {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`IdlSetBuffer`]."]
            pub struct IdlSetBuffer {
                pub buffer: Pubkey,
                pub idl: Pubkey,
                pub authority: Pubkey,
            }
            impl borsh::ser::BorshSerialize for IdlSetBuffer where
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize {
                fn serialize<W: borsh::maybestd::io::Write>(&self,
                    writer: &mut W)
                    -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                    borsh::BorshSerialize::serialize(&self.buffer, writer)?;
                    borsh::BorshSerialize::serialize(&self.idl, writer)?;
                    borsh::BorshSerialize::serialize(&self.authority, writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for IdlSetBuffer {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.buffer,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.idl,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.authority,
                            true));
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
        pub(crate) mod __cpi_client_accounts_idl_set_buffer {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`IdlSetBuffer`]."]
            pub struct IdlSetBuffer<'info> {
                pub buffer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub idl: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for IdlSetBuffer<'info> {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.buffer),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.idl),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.authority),
                            true));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                IdlSetBuffer<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.buffer));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.idl));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.authority));
                    account_infos
                }
            }
        }
        pub struct IdlCloseAccount<'info> {
            #[account(mut, has_one = authority, close = sol_destination)]
            pub account: Account<'info, IdlAccount>,
            #[account(constraint = authority.key != & ERASED_AUTHORITY)]
            pub authority: Signer<'info>,
            #[account(mut)]
            pub sol_destination: AccountInfo<'info>,
        }
        #[automatically_derived]
        impl<'info> anchor_lang::Accounts<'info, IdlCloseAccountBumps> for
            IdlCloseAccount<'info> where 'info: 'info {
            #[inline(never)]
            fn try_accounts(__program_id:
                    &anchor_lang::solana_program::pubkey::Pubkey,
                __accounts:
                    &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
                __ix_data: &[u8], __bumps: &mut IdlCloseAccountBumps,
                __reallocs:
                    &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
                -> anchor_lang::Result<Self> {
                let account:
                        anchor_lang::accounts::account::Account<IdlAccount> =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("account"))?;
                let authority: Signer =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e| e.with_account_name("authority"))?;
                let sol_destination: AccountInfo =
                    anchor_lang::Accounts::try_accounts(__program_id,
                                __accounts, __ix_data, __bumps,
                                __reallocs).map_err(|e|
                                e.with_account_name("sol_destination"))?;
                if !AsRef::<AccountInfo>::as_ref(&account).is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("account"));
                }
                {
                    let my_key = account.authority;
                    let target_key = authority.key();
                    if my_key != target_key {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("account").with_pubkeys((my_key,
                                        target_key)));
                    }
                }
                {
                    if account.key() == sol_destination.key() {
                        return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintClose).with_account_name("account"));
                    }
                }
                if !(authority.key != &ERASED_AUTHORITY) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRaw).with_account_name("authority"));
                }
                if !&sol_destination.is_writable {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("sol_destination"));
                }
                Ok(IdlCloseAccount { account, authority, sol_destination })
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountInfos<'info> for
            IdlCloseAccount<'info> where 'info: 'info {
            fn to_account_infos(&self)
                ->
                    Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                let mut account_infos = ::alloc::vec::Vec::new();
                account_infos.extend(self.account.to_account_infos());
                account_infos.extend(self.authority.to_account_infos());
                account_infos.extend(self.sol_destination.to_account_infos());
                account_infos
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::ToAccountMetas for IdlCloseAccount<'info> {
            fn to_account_metas(&self, is_signer: Option<bool>)
                ->
                    Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                let mut account_metas = ::alloc::vec::Vec::new();
                account_metas.extend(self.account.to_account_metas(None));
                account_metas.extend(self.authority.to_account_metas(None));
                account_metas.extend(self.sol_destination.to_account_metas(None));
                account_metas
            }
        }
        #[automatically_derived]
        impl<'info> anchor_lang::AccountsExit<'info> for
            IdlCloseAccount<'info> where 'info: 'info {
            fn exit(&self,
                program_id: &anchor_lang::solana_program::pubkey::Pubkey)
                -> anchor_lang::Result<()> {
                {
                    let sol_destination = &self.sol_destination;
                    anchor_lang::AccountsClose::close(&self.account,
                                sol_destination.to_account_info()).map_err(|e|
                                e.with_account_name("account"))?;
                }
                anchor_lang::AccountsExit::exit(&self.sol_destination,
                            program_id).map_err(|e|
                            e.with_account_name("sol_destination"))?;
                Ok(())
            }
        }
        pub struct IdlCloseAccountBumps {}
        #[automatically_derived]
        impl ::core::fmt::Debug for IdlCloseAccountBumps {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter)
                -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(f, "IdlCloseAccountBumps")
            }
        }
        impl Default for IdlCloseAccountBumps {
            fn default() -> Self { IdlCloseAccountBumps {} }
        }
        impl<'info> anchor_lang::Bumps for IdlCloseAccount<'info> where
            'info: 'info {
            type Bumps = IdlCloseAccountBumps;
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
        pub(crate) mod __client_accounts_idl_close_account {
            use super::*;
            use anchor_lang::prelude::borsh;
            #[doc = " Generated client accounts for [`IdlCloseAccount`]."]
            pub struct IdlCloseAccount {
                pub account: Pubkey,
                pub authority: Pubkey,
                pub sol_destination: Pubkey,
            }
            impl borsh::ser::BorshSerialize for IdlCloseAccount where
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize,
                Pubkey: borsh::ser::BorshSerialize {
                fn serialize<W: borsh::maybestd::io::Write>(&self,
                    writer: &mut W)
                    -> ::core::result::Result<(), borsh::maybestd::io::Error> {
                    borsh::BorshSerialize::serialize(&self.account, writer)?;
                    borsh::BorshSerialize::serialize(&self.authority, writer)?;
                    borsh::BorshSerialize::serialize(&self.sol_destination,
                            writer)?;
                    Ok(())
                }
            }
            #[automatically_derived]
            impl anchor_lang::ToAccountMetas for IdlCloseAccount {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.account,
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.authority,
                            true));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.sol_destination,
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
        pub(crate) mod __cpi_client_accounts_idl_close_account {
            use super::*;
            #[doc =
            " Generated CPI struct of the accounts for [`IdlCloseAccount`]."]
            pub struct IdlCloseAccount<'info> {
                pub account: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub authority: anchor_lang::solana_program::account_info::AccountInfo<'info>,
                pub sol_destination: anchor_lang::solana_program::account_info::AccountInfo<'info>,
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountMetas for IdlCloseAccount<'info>
                {
                fn to_account_metas(&self, is_signer: Option<bool>)
                    ->
                        Vec<anchor_lang::solana_program::instruction::AccountMeta> {
                    let mut account_metas = ::alloc::vec::Vec::new();
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.account),
                            false));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.authority),
                            true));
                    account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.sol_destination),
                            false));
                    account_metas
                }
            }
            #[automatically_derived]
            impl<'info> anchor_lang::ToAccountInfos<'info> for
                IdlCloseAccount<'info> {
                fn to_account_infos(&self)
                    ->
                        Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
                    let mut account_infos = ::alloc::vec::Vec::new();
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.account));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.authority));
                    account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.sol_destination));
                    account_infos
                }
            }
        }
        use std::cell::{Ref, RefMut};
        pub trait IdlTrailingData<'info> {
            fn trailing_data(self)
            -> Ref<'info, [u8]>;
            fn trailing_data_mut(self)
            -> RefMut<'info, [u8]>;
        }
        impl<'a, 'info: 'a> IdlTrailingData<'a> for
            &'a Account<'info, IdlAccount> {
            fn trailing_data(self) -> Ref<'a, [u8]> {
                let info: &AccountInfo<'info> = self.as_ref();
                Ref::map(info.try_borrow_data().unwrap(), |d| &d[44..])
            }
            fn trailing_data_mut(self) -> RefMut<'a, [u8]> {
                let info: &AccountInfo<'info> = self.as_ref();
                RefMut::map(info.try_borrow_mut_data().unwrap(),
                    |d| &mut d[44..])
            }
        }
        #[inline(never)]
        pub fn __idl_create_account(program_id: &Pubkey,
            accounts: &mut IdlCreateAccounts, data_len: u64)
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlCreateAccount");
            if program_id != accounts.program.key {
                return Err(anchor_lang::error::ErrorCode::IdlInstructionInvalidProgram.into());
            }
            let from = accounts.from.key;
            let (base, nonce) = Pubkey::find_program_address(&[], program_id);
            let seed = IdlAccount::seed();
            let owner = accounts.program.key;
            let to = Pubkey::create_with_seed(&base, seed, owner).unwrap();
            let space =
                std::cmp::min(IdlAccount::DISCRIMINATOR.len() + 32 + 4 +
                        data_len as usize, 10_000);
            let rent = Rent::get()?;
            let lamports = rent.minimum_balance(space);
            let seeds = &[&[nonce][..]];
            let ix =
                anchor_lang::solana_program::system_instruction::create_account_with_seed(from,
                    &to, &base, seed, lamports, space as u64, owner);
            anchor_lang::solana_program::program::invoke_signed(&ix,
                    &[accounts.from.clone(), accounts.to.clone(),
                                accounts.base.clone(),
                                accounts.system_program.to_account_info()], &[seeds])?;
            let mut idl_account =
                {
                    let mut account_data = accounts.to.try_borrow_data()?;
                    let mut account_data_slice: &[u8] = &account_data;
                    IdlAccount::try_deserialize_unchecked(&mut account_data_slice)?
                };
            idl_account.authority = *accounts.from.key;
            let mut data = accounts.to.try_borrow_mut_data()?;
            let dst: &mut [u8] = &mut data;
            let mut cursor = std::io::Cursor::new(dst);
            idl_account.try_serialize(&mut cursor)?;
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_resize_account(program_id: &Pubkey,
            accounts: &mut IdlResizeAccount, data_len: u64)
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlResizeAccount");
            let data_len: usize = data_len as usize;
            if accounts.idl.data_len != 0 {
                return Err(anchor_lang::error::ErrorCode::IdlAccountNotEmpty.into());
            }
            let idl_ref = AsRef::<AccountInfo>::as_ref(&accounts.idl);
            let new_account_space =
                idl_ref.data_len().checked_add(std::cmp::min(data_len.checked_sub(idl_ref.data_len()).expect("data_len should always be >= the current account space"),
                            10_000)).unwrap();
            if new_account_space > idl_ref.data_len() {
                let sysvar_rent = Rent::get()?;
                let new_rent_minimum =
                    sysvar_rent.minimum_balance(new_account_space);
                anchor_lang::system_program::transfer(anchor_lang::context::CpiContext::new(accounts.system_program.to_account_info(),
                            anchor_lang::system_program::Transfer {
                                from: accounts.authority.to_account_info(),
                                to: accounts.idl.to_account_info(),
                            }),
                        new_rent_minimum.checked_sub(idl_ref.lamports()).unwrap())?;
                idl_ref.resize(new_account_space)?;
            }
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_close_account(program_id: &Pubkey,
            accounts: &mut IdlCloseAccount) -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlCloseAccount");
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_create_buffer(program_id: &Pubkey,
            accounts: &mut IdlCreateBuffer) -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlCreateBuffer");
            let mut buffer = &mut accounts.buffer;
            buffer.authority = *accounts.authority.key;
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_write(program_id: &Pubkey, accounts: &mut IdlAccounts,
            idl_data: Vec<u8>) -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlWrite");
            let prev_len: usize =
                ::std::convert::TryInto::<usize>::try_into(accounts.idl.data_len).unwrap();
            let new_len: usize =
                prev_len.checked_add(idl_data.len()).unwrap() as usize;
            accounts.idl.data_len =
                accounts.idl.data_len.checked_add(::std::convert::TryInto::<u32>::try_into(idl_data.len()).unwrap()).unwrap();
            use IdlTrailingData;
            let mut idl_bytes = accounts.idl.trailing_data_mut();
            let idl_expansion = &mut idl_bytes[prev_len..new_len];
            if idl_expansion.len() != idl_data.len() {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                    error_name: anchor_lang::error::ErrorCode::RequireEqViolated.name(),
                                    error_code_number: anchor_lang::error::ErrorCode::RequireEqViolated.into(),
                                    error_msg: anchor_lang::error::ErrorCode::RequireEqViolated.to_string(),
                                    error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                filename: "src/lib.rs",
                                                line: 15u32,
                                            })),
                                    compared_values: None,
                                }).with_values((idl_expansion.len(), idl_data.len())));
            };
            idl_expansion.copy_from_slice(&idl_data[..]);
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_set_authority(program_id: &Pubkey,
            accounts: &mut IdlAccounts, new_authority: Pubkey)
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlSetAuthority");
            accounts.idl.authority = new_authority;
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_set_buffer(program_id: &Pubkey,
            accounts: &mut IdlSetBuffer) -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: IdlSetBuffer");
            accounts.idl.data_len = accounts.buffer.data_len;
            use IdlTrailingData;
            let buffer_len =
                ::std::convert::TryInto::<usize>::try_into(accounts.buffer.data_len).unwrap();
            let mut target = accounts.idl.trailing_data_mut();
            let source = &accounts.buffer.trailing_data()[..buffer_len];
            if target.len() < buffer_len {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                    error_name: anchor_lang::error::ErrorCode::RequireGteViolated.name(),
                                    error_code_number: anchor_lang::error::ErrorCode::RequireGteViolated.into(),
                                    error_msg: anchor_lang::error::ErrorCode::RequireGteViolated.to_string(),
                                    error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                filename: "src/lib.rs",
                                                line: 15u32,
                                            })),
                                    compared_values: None,
                                }).with_values((target.len(), buffer_len)));
            };
            target[..buffer_len].copy_from_slice(source);
            Ok(())
        }
    }
    #[doc =
    r" __global mod defines wrapped handlers for global instructions."]
    pub mod __global {
        use super::*;
        #[inline(never)]
        pub fn initialize<'info>(__program_id: &Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &[u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: Initialize");
            let ix =
                instruction::Initialize::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Initialize = ix;
            let mut __bumps =
                <Initialize as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = std::collections::BTreeSet::new();
            let mut __remaining_accounts: &[AccountInfo] = __accounts;
            let mut __accounts =
                Initialize::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            let result =
                anchor_vault::initialize(anchor_lang::context::Context::new(__program_id,
                            &mut __accounts, __remaining_accounts, __bumps))?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn deposit<'info>(__program_id: &Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &[u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: Deposit");
            let ix =
                instruction::Deposit::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Deposit { amount } = ix;
            let mut __bumps = <Move as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = std::collections::BTreeSet::new();
            let mut __remaining_accounts: &[AccountInfo] = __accounts;
            let mut __accounts =
                Move::try_accounts(__program_id, &mut __remaining_accounts,
                        __ix_data, &mut __bumps, &mut __reallocs)?;
            let result =
                anchor_vault::deposit(anchor_lang::context::Context::new(__program_id,
                            &mut __accounts, __remaining_accounts, __bumps), amount)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn withdraw<'info>(__program_id: &Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &[u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: Withdraw");
            let ix =
                instruction::Withdraw::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Withdraw { amount } = ix;
            let mut __bumps = <Move as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = std::collections::BTreeSet::new();
            let mut __remaining_accounts: &[AccountInfo] = __accounts;
            let mut __accounts =
                Move::try_accounts(__program_id, &mut __remaining_accounts,
                        __ix_data, &mut __bumps, &mut __reallocs)?;
            let result =
                anchor_vault::withdraw(anchor_lang::context::Context::new(__program_id,
                            &mut __accounts, __remaining_accounts, __bumps), amount)?;
            __accounts.exit(__program_id)
        }
    }
}
pub mod anchor_vault {
    use super::*;
    #[doc = " Creates the vault\'s state account and its token account."]
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.owner.key();
        vault.mint = ctx.accounts.mint.key();
        vault.deposited = 0;
        vault.bump = ctx.bumps.vault;
        Ok(())
    }
    #[doc = " Moves tokens from the owner into the vault. The owner signs."]
    pub fn deposit(ctx: Context<Move>, amount: u64) -> Result<()> {
        token::transfer(CpiContext::new(ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.owner_tokens.to_account_info(),
                        to: ctx.accounts.vault_tokens.to_account_info(),
                        authority: ctx.accounts.owner.to_account_info(),
                    }), amount)?;
        let vault = &mut ctx.accounts.vault;
        vault.deposited =
            vault.deposited.checked_add(amount).ok_or(VaultError::Overflow)?;
        {
            anchor_lang::solana_program::log::sol_log_data(&[&anchor_lang::Event::data(&Moved {
                                            vault: vault.key(),
                                            amount,
                                            deposited: vault.deposited,
                                        })]);
        };
        Ok(())
    }
    #[doc =
    " Moves tokens back out. The vault signs, with the seeds of its address."]
    pub fn withdraw(ctx: Context<Move>, amount: u64) -> Result<()> {
        if !(amount <= ctx.accounts.vault.deposited) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                            error_name: VaultError::TooMuch.name(),
                            error_code_number: VaultError::TooMuch.into(),
                            error_msg: VaultError::TooMuch.to_string(),
                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                        filename: "src/lib.rs",
                                        line: 50u32,
                                    })),
                            compared_values: None,
                        }));
        };
        let owner = ctx.accounts.owner.key();
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] =
            &[b"vault", mint.as_ref(), owner.as_ref(),
                        &[ctx.accounts.vault.bump]];
        token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.vault_tokens.to_account_info(),
                        to: ctx.accounts.owner_tokens.to_account_info(),
                        authority: ctx.accounts.vault.to_account_info(),
                    }, &[seeds]), amount)?;
        let vault = &mut ctx.accounts.vault;
        vault.deposited -= amount;
        {
            anchor_lang::solana_program::log::sol_log_data(&[&anchor_lang::Event::data(&Moved {
                                            vault: vault.key(),
                                            amount,
                                            deposited: vault.deposited,
                                        })]);
        };
        Ok(())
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
    pub struct Initialize;
    impl borsh::ser::BorshSerialize for Initialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for Initialize {
        fn deserialize_reader<R: borsh::maybestd::io::Read>(reader: &mut R)
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {})
        }
    }
    impl anchor_lang::Discriminator for Initialize {
        const DISCRIMINATOR: &'static [u8] =
            &[175, 175, 109, 31, 13, 152, 155, 237];
    }
    impl anchor_lang::InstructionData for Initialize {}
    impl anchor_lang::Owner for Initialize {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct Deposit {
        pub amount: u64,
    }
    impl borsh::ser::BorshSerialize for Deposit where
        u64: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.amount, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for Deposit where
        u64: borsh::BorshDeserialize {
        fn deserialize_reader<R: borsh::maybestd::io::Read>(reader: &mut R)
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {
                    amount: borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    impl anchor_lang::Discriminator for Deposit {
        const DISCRIMINATOR: &'static [u8] =
            &[242, 35, 198, 137, 82, 225, 242, 182];
    }
    impl anchor_lang::InstructionData for Deposit {}
    impl anchor_lang::Owner for Deposit {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct Withdraw {
        pub amount: u64,
    }
    impl borsh::ser::BorshSerialize for Withdraw where
        u64: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.amount, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for Withdraw where
        u64: borsh::BorshDeserialize {
        fn deserialize_reader<R: borsh::maybestd::io::Read>(reader: &mut R)
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {
                    amount: borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    impl anchor_lang::Discriminator for Withdraw {
        const DISCRIMINATOR: &'static [u8] =
            &[183, 18, 70, 156, 148, 109, 161, 34];
    }
    impl anchor_lang::InstructionData for Withdraw {}
    impl anchor_lang::Owner for Withdraw {
        fn owner() -> Pubkey { ID }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_move::*;
    pub use crate::__client_accounts_initialize::*;
}
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(init, payer = owner, space = 8 + Vault::INIT_SPACE, seeds =
    [b"vault", mint.key().as_ref(), owner.key().as_ref()], bump)]
    pub vault: Account<'info, Vault>,
    #[account(init, payer = owner, associated_token::mint = mint,
    associated_token::authority = vault)]
    pub vault_tokens: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info, InitializeBumps> for
    Initialize<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut InitializeBumps,
        __reallocs:
            &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let owner: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("owner"))?;
        let mint: anchor_lang::accounts::account::Account<Mint> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("mint"))?;
        if __accounts.is_empty() {
            return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
        }
        let vault = &__accounts[0];
        *__accounts = &__accounts[1..];
        if __accounts.is_empty() {
            return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
        }
        let vault_tokens = &__accounts[0];
        *__accounts = &__accounts[1..];
        let token_program: anchor_lang::accounts::program::Program<Token> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("token_program"))?;
        let associated_token_program:
                anchor_lang::accounts::program::Program<AssociatedToken> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("associated_token_program"))?;
        let system_program: anchor_lang::accounts::program::Program<System> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("system_program"))?;
        let __anchor_rent = Rent::get()?;
        let (__pda_address, __bump) =
            Pubkey::find_program_address(&[b"vault", mint.key().as_ref(),
                            owner.key().as_ref()], __program_id);
        __bumps.vault = __bump;
        if vault.key() != __pda_address {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("vault").with_pubkeys((vault.key(),
                            __pda_address)));
        }
        let vault =
            ({

                            #[inline(never)]
                            ||
                                {
                                    let actual_field = AsRef::<AccountInfo>::as_ref(&vault);
                                    let actual_owner = actual_field.owner;
                                    let space = 8 + Vault::INIT_SPACE;
                                    let pa: anchor_lang::accounts::account::Account<Vault> =
                                        if !false ||
                                                actual_owner ==
                                                    &anchor_lang::solana_program::system_program::ID {
                                            let __current_lamports = vault.lamports();
                                            if __current_lamports == 0 {
                                                let space = space;
                                                let lamports = __anchor_rent.minimum_balance(space);
                                                let cpi_accounts =
                                                    anchor_lang::system_program::CreateAccount {
                                                        from: owner.to_account_info(),
                                                        to: vault.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.to_account_info(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::create_account(cpi_context.with_signer(&[&[b"vault",
                                                                                        mint.key().as_ref(), owner.key().as_ref(),
                                                                                        &[__bump][..]][..]]), lamports, space as u64,
                                                        __program_id)?;
                                            } else {
                                                if owner.key() == vault.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                        error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                        error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                        error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                        error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                    filename: "src/lib.rs",
                                                                                    line: 73u32,
                                                                                })),
                                                                        compared_values: None,
                                                                    }).with_pubkeys((owner.key(), vault.key())));
                                                };
                                                let required_lamports =
                                                    __anchor_rent.minimum_balance(space).max(1).saturating_sub(__current_lamports);
                                                if required_lamports > 0 {
                                                    let cpi_accounts =
                                                        anchor_lang::system_program::Transfer {
                                                            from: owner.to_account_info(),
                                                            to: vault.to_account_info(),
                                                        };
                                                    let cpi_context =
                                                        anchor_lang::context::CpiContext::new(system_program.to_account_info(),
                                                            cpi_accounts);
                                                    anchor_lang::system_program::transfer(cpi_context,
                                                            required_lamports)?;
                                                }
                                                let cpi_accounts =
                                                    anchor_lang::system_program::Allocate {
                                                        account_to_allocate: vault.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.to_account_info(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::allocate(cpi_context.with_signer(&[&[b"vault",
                                                                                        mint.key().as_ref(), owner.key().as_ref(),
                                                                                        &[__bump][..]][..]]), space as u64)?;
                                                let cpi_accounts =
                                                    anchor_lang::system_program::Assign {
                                                        account_to_assign: vault.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.to_account_info(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::assign(cpi_context.with_signer(&[&[b"vault",
                                                                                        mint.key().as_ref(), owner.key().as_ref(),
                                                                                        &[__bump][..]][..]]), __program_id)?;
                                            }
                                            match anchor_lang::accounts::account::Account::try_from_unchecked(&vault)
                                                {
                                                Ok(val) => val,
                                                Err(e) => return Err(e.with_account_name("vault")),
                                            }
                                        } else {
                                            match anchor_lang::accounts::account::Account::try_from(&vault)
                                                {
                                                Ok(val) => val,
                                                Err(e) => return Err(e.with_account_name("vault")),
                                            }
                                        };
                                    if false {
                                        if space != actual_field.data_len() {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSpace).with_account_name("vault").with_values((space,
                                                            actual_field.data_len())));
                                        }
                                        if actual_owner != __program_id {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintOwner).with_account_name("vault").with_pubkeys((*actual_owner,
                                                            *__program_id)));
                                        }
                                        {
                                            let required_lamports =
                                                __anchor_rent.minimum_balance(space);
                                            if pa.to_account_info().lamports() < required_lamports {
                                                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("vault"));
                                            }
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
        let __anchor_rent = Rent::get()?;
        let vault_tokens:
                anchor_lang::accounts::account::Account<TokenAccount> =
            ({

                            #[inline(never)]
                            ||
                                {
                                    let owner_program =
                                        AsRef::<AccountInfo>::as_ref(&vault_tokens).owner;
                                    if !false ||
                                            owner_program ==
                                                &anchor_lang::solana_program::system_program::ID {
                                        ::anchor_spl::associated_token::create(anchor_lang::context::CpiContext::new(associated_token_program.to_account_info(),
                                                    ::anchor_spl::associated_token::Create {
                                                        payer: owner.to_account_info(),
                                                        associated_token: vault_tokens.to_account_info(),
                                                        authority: vault.to_account_info(),
                                                        mint: mint.to_account_info(),
                                                        system_program: system_program.to_account_info(),
                                                        token_program: token_program.to_account_info(),
                                                    }))?;
                                    }
                                    let pa:
                                            anchor_lang::accounts::account::Account<TokenAccount> =
                                        match anchor_lang::accounts::account::Account::try_from_unchecked(&vault_tokens)
                                            {
                                            Ok(val) => val,
                                            Err(e) => return Err(e.with_account_name("vault_tokens")),
                                        };
                                    if false {
                                        if pa.mint != mint.key() {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenMint).with_account_name("vault_tokens").with_pubkeys((pa.mint,
                                                            mint.key())));
                                        }
                                        if pa.owner != vault.key() {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintTokenOwner).with_account_name("vault_tokens").with_pubkeys((pa.owner,
                                                            vault.key())));
                                        }
                                        if owner_program != &token_program.key() {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintAssociatedTokenTokenProgram).with_account_name("vault_tokens").with_pubkeys((*owner_program,
                                                            token_program.key())));
                                        }
                                        if pa.key() !=
                                                ::anchor_spl::associated_token::get_associated_token_address_with_program_id(&vault.key(),
                                                    &mint.key(), &token_program.key()) {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountNotAssociatedTokenAccount).with_account_name("vault_tokens"));
                                        }
                                    }
                                    Ok(pa)
                                }
                        })()?;
        if !AsRef::<AccountInfo>::as_ref(&vault_tokens).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("vault_tokens"));
        }
        if !__anchor_rent.is_exempt(vault_tokens.to_account_info().lamports(),
                    vault_tokens.to_account_info().try_data_len()?) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("vault_tokens"));
        }
        if !AsRef::<AccountInfo>::as_ref(&owner).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("owner"));
        }
        Ok(Initialize {
                owner,
                mint,
                vault,
                vault_tokens,
                token_program,
                associated_token_program,
                system_program,
            })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for Initialize<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.owner.to_account_infos());
        account_infos.extend(self.mint.to_account_infos());
        account_infos.extend(self.vault.to_account_infos());
        account_infos.extend(self.vault_tokens.to_account_infos());
        account_infos.extend(self.token_program.to_account_infos());
        account_infos.extend(self.associated_token_program.to_account_infos());
        account_infos.extend(self.system_program.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for Initialize<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.owner.to_account_metas(None));
        account_metas.extend(self.mint.to_account_metas(None));
        account_metas.extend(self.vault.to_account_metas(None));
        account_metas.extend(self.vault_tokens.to_account_metas(None));
        account_metas.extend(self.token_program.to_account_metas(None));
        account_metas.extend(self.associated_token_program.to_account_metas(None));
        account_metas.extend(self.system_program.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Initialize<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.owner,
                    program_id).map_err(|e| e.with_account_name("owner"))?;
        anchor_lang::AccountsExit::exit(&self.vault,
                    program_id).map_err(|e| e.with_account_name("vault"))?;
        anchor_lang::AccountsExit::exit(&self.vault_tokens,
                    program_id).map_err(|e|
                    e.with_account_name("vault_tokens"))?;
        Ok(())
    }
}
pub struct InitializeBumps {
    pub vault: u8,
}
#[automatically_derived]
impl ::core::fmt::Debug for InitializeBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f,
            "InitializeBumps", "vault", &&self.vault)
    }
}
impl Default for InitializeBumps {
    fn default() -> Self { InitializeBumps { vault: u8::MAX } }
}
impl<'info> anchor_lang::Bumps for Initialize<'info> where 'info: 'info {
    type Bumps = InitializeBumps;
}
#[doc = r" An internal, Anchor generated module. This is used (as an"]
#[doc = r" implementation detail), to generate a struct for a given"]
#[doc =
r" `#[derive(Accounts)]` implementation, where each field is a Pubkey,"]
#[doc = r" instead of an `AccountInfo`. This is useful for clients that want"]
#[doc = r" to generate a list of accounts, without explicitly knowing the"]
#[doc = r" order all the fields should be in."]
#[doc = r""]
#[doc = r" To access the struct in this module, one should use the sibling"]
#[doc = r" `accounts` module (also generated), which re-exports this."]
pub(crate) mod __client_accounts_initialize {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`Initialize`]."]
    pub struct Initialize {
        pub owner: Pubkey,
        pub mint: Pubkey,
        pub vault: Pubkey,
        pub vault_tokens: Pubkey,
        pub token_program: Pubkey,
        pub associated_token_program: Pubkey,
        pub system_program: Pubkey,
    }
    impl borsh::ser::BorshSerialize for Initialize where
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize, Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.owner, writer)?;
            borsh::BorshSerialize::serialize(&self.mint, writer)?;
            borsh::BorshSerialize::serialize(&self.vault, writer)?;
            borsh::BorshSerialize::serialize(&self.vault_tokens, writer)?;
            borsh::BorshSerialize::serialize(&self.token_program, writer)?;
            borsh::BorshSerialize::serialize(&self.associated_token_program,
                    writer)?;
            borsh::BorshSerialize::serialize(&self.system_program, writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for Initialize {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.owner,
                    true));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault_tokens,
                    false));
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
#[doc = r" implementation detail), to generate a CPI struct for a given"]
#[doc = r" `#[derive(Accounts)]` implementation, where each field is an"]
#[doc = r" AccountInfo."]
#[doc = r""]
#[doc = r" To access the struct in this module, one should use the sibling"]
#[doc = r" [`cpi::accounts`] module (also generated), which re-exports this."]
pub(crate) mod __cpi_client_accounts_initialize {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`Initialize`]."]
    pub struct Initialize<'info> {
        pub owner: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub mint: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub vault: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub vault_tokens: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub associated_token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for Initialize<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.owner),
                    true));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault_tokens),
                    false));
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
    impl<'info> anchor_lang::ToAccountInfos<'info> for Initialize<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.owner));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault_tokens));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.associated_token_program));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
            account_infos
        }
    }
}
pub struct Move<'info> {
    pub owner: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(mut, has_one = owner, has_one = mint, seeds =
    [b"vault", mint.key().as_ref(), owner.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut, token::mint = mint, token::authority = vault)]
    pub vault_tokens: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint, token::authority = owner)]
    pub owner_tokens: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info, MoveBumps> for Move<'info> where
    'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut MoveBumps,
        __reallocs:
            &mut std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let owner: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("owner"))?;
        let mint: anchor_lang::accounts::account::Account<Mint> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("mint"))?;
        let vault: anchor_lang::accounts::account::Account<Vault> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("vault"))?;
        let vault_tokens:
                anchor_lang::accounts::account::Account<TokenAccount> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("vault_tokens"))?;
        let owner_tokens:
                anchor_lang::accounts::account::Account<TokenAccount> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("owner_tokens"))?;
        let token_program: anchor_lang::accounts::program::Program<Token> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("token_program"))?;
        let __pda_address =
            Pubkey::create_program_address(&[b"vault", mint.key().as_ref(),
                                    owner.key().as_ref(), &[vault.bump][..]],
                        &__program_id).map_err(|_|
                        anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("vault"))?;
        if vault.key() != __pda_address {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("vault").with_pubkeys((vault.key(),
                            __pda_address)));
        }
        if !AsRef::<AccountInfo>::as_ref(&vault).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("vault"));
        }
        {
            let my_key = vault.owner;
            let target_key = owner.key();
            if my_key != target_key {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("vault").with_pubkeys((my_key,
                                target_key)));
            }
        }
        {
            let my_key = vault.mint;
            let target_key = mint.key();
            if my_key != target_key {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("vault").with_pubkeys((my_key,
                                target_key)));
            }
        }
        if !AsRef::<AccountInfo>::as_ref(&vault_tokens).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("vault_tokens"));
        }
        {
            if vault_tokens.owner != vault.key() {
                return Err(anchor_lang::error::ErrorCode::ConstraintTokenOwner.into());
            }
            if vault_tokens.mint != mint.key() {
                return Err(anchor_lang::error::ErrorCode::ConstraintTokenMint.into());
            }
        }
        if !AsRef::<AccountInfo>::as_ref(&owner_tokens).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("owner_tokens"));
        }
        {
            if owner_tokens.owner != owner.key() {
                return Err(anchor_lang::error::ErrorCode::ConstraintTokenOwner.into());
            }
            if owner_tokens.mint != mint.key() {
                return Err(anchor_lang::error::ErrorCode::ConstraintTokenMint.into());
            }
        }
        Ok(Move {
                owner,
                mint,
                vault,
                vault_tokens,
                owner_tokens,
                token_program,
            })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for Move<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.owner.to_account_infos());
        account_infos.extend(self.mint.to_account_infos());
        account_infos.extend(self.vault.to_account_infos());
        account_infos.extend(self.vault_tokens.to_account_infos());
        account_infos.extend(self.owner_tokens.to_account_infos());
        account_infos.extend(self.token_program.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for Move<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.owner.to_account_metas(None));
        account_metas.extend(self.mint.to_account_metas(None));
        account_metas.extend(self.vault.to_account_metas(None));
        account_metas.extend(self.vault_tokens.to_account_metas(None));
        account_metas.extend(self.owner_tokens.to_account_metas(None));
        account_metas.extend(self.token_program.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Move<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.vault,
                    program_id).map_err(|e| e.with_account_name("vault"))?;
        anchor_lang::AccountsExit::exit(&self.vault_tokens,
                    program_id).map_err(|e|
                    e.with_account_name("vault_tokens"))?;
        anchor_lang::AccountsExit::exit(&self.owner_tokens,
                    program_id).map_err(|e|
                    e.with_account_name("owner_tokens"))?;
        Ok(())
    }
}
pub struct MoveBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for MoveBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "MoveBumps")
    }
}
impl Default for MoveBumps {
    fn default() -> Self { MoveBumps {} }
}
impl<'info> anchor_lang::Bumps for Move<'info> where 'info: 'info {
    type Bumps = MoveBumps;
}
#[doc = r" An internal, Anchor generated module. This is used (as an"]
#[doc = r" implementation detail), to generate a struct for a given"]
#[doc =
r" `#[derive(Accounts)]` implementation, where each field is a Pubkey,"]
#[doc = r" instead of an `AccountInfo`. This is useful for clients that want"]
#[doc = r" to generate a list of accounts, without explicitly knowing the"]
#[doc = r" order all the fields should be in."]
#[doc = r""]
#[doc = r" To access the struct in this module, one should use the sibling"]
#[doc = r" `accounts` module (also generated), which re-exports this."]
pub(crate) mod __client_accounts_move {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`Move`]."]
    pub struct Move {
        pub owner: Pubkey,
        pub mint: Pubkey,
        pub vault: Pubkey,
        pub vault_tokens: Pubkey,
        pub owner_tokens: Pubkey,
        pub token_program: Pubkey,
    }
    impl borsh::ser::BorshSerialize for Move where
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize,
        Pubkey: borsh::ser::BorshSerialize, Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.owner, writer)?;
            borsh::BorshSerialize::serialize(&self.mint, writer)?;
            borsh::BorshSerialize::serialize(&self.vault, writer)?;
            borsh::BorshSerialize::serialize(&self.vault_tokens, writer)?;
            borsh::BorshSerialize::serialize(&self.owner_tokens, writer)?;
            borsh::BorshSerialize::serialize(&self.token_program, writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for Move {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.owner,
                    true));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.mint,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.vault_tokens,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.owner_tokens,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.token_program,
                    false));
            account_metas
        }
    }
}
#[doc = r" An internal, Anchor generated module. This is used (as an"]
#[doc = r" implementation detail), to generate a CPI struct for a given"]
#[doc = r" `#[derive(Accounts)]` implementation, where each field is an"]
#[doc = r" AccountInfo."]
#[doc = r""]
#[doc = r" To access the struct in this module, one should use the sibling"]
#[doc = r" [`cpi::accounts`] module (also generated), which re-exports this."]
pub(crate) mod __cpi_client_accounts_move {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`Move`]."]
    pub struct Move<'info> {
        pub owner: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub mint: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub vault: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub vault_tokens: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub owner_tokens: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub token_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for Move<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.owner),
                    true));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.mint),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.vault_tokens),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.owner_tokens),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.token_program),
                    false));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for Move<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.owner));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.mint));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.vault_tokens));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.owner_tokens));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.token_program));
            account_infos
        }
    }
}
pub struct Vault {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub deposited: u64,
    pub bump: u8,
}
#[automatically_derived]
impl anchor_lang::Space for Vault {
    const INIT_SPACE: usize = 0 + 32 + 32 + 8 + 1;
}
impl borsh::ser::BorshSerialize for Vault where
    Pubkey: borsh::ser::BorshSerialize, Pubkey: borsh::ser::BorshSerialize,
    u64: borsh::ser::BorshSerialize, u8: borsh::ser::BorshSerialize {
    fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
        -> ::core::result::Result<(), borsh::maybestd::io::Error> {
        borsh::BorshSerialize::serialize(&self.owner, writer)?;
        borsh::BorshSerialize::serialize(&self.mint, writer)?;
        borsh::BorshSerialize::serialize(&self.deposited, writer)?;
        borsh::BorshSerialize::serialize(&self.bump, writer)?;
        Ok(())
    }
}
impl borsh::de::BorshDeserialize for Vault where
    Pubkey: borsh::BorshDeserialize, Pubkey: borsh::BorshDeserialize,
    u64: borsh::BorshDeserialize, u8: borsh::BorshDeserialize {
    fn deserialize_reader<R: borsh::maybestd::io::Read>(reader: &mut R)
        -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
        Ok(Self {
                owner: borsh::BorshDeserialize::deserialize_reader(reader)?,
                mint: borsh::BorshDeserialize::deserialize_reader(reader)?,
                deposited: borsh::BorshDeserialize::deserialize_reader(reader)?,
                bump: borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
#[automatically_derived]
impl ::core::clone::Clone for Vault {
    #[inline]
    fn clone(&self) -> Vault {
        Vault {
            owner: ::core::clone::Clone::clone(&self.owner),
            mint: ::core::clone::Clone::clone(&self.mint),
            deposited: ::core::clone::Clone::clone(&self.deposited),
            bump: ::core::clone::Clone::clone(&self.bump),
        }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Vault {
    fn try_serialize<W: std::io::Write>(&self, writer: &mut W)
        -> anchor_lang::Result<()> {
        if writer.write_all(Vault::DISCRIMINATOR).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        if AnchorSerialize::serialize(self, writer).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Vault {
    fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
        if buf.len() < Vault::DISCRIMINATOR.len() {
            return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..Vault::DISCRIMINATOR.len()];
        if Vault::DISCRIMINATOR != given_disc {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "src/lib.rs",
                                            line: 117u32,
                                        })),
                                compared_values: None,
                            }).with_account_name("Vault"));
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> anchor_lang::Result<Self> {
        let mut data: &[u8] = &buf[Vault::DISCRIMINATOR.len()..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Vault {
    const DISCRIMINATOR: &'static [u8] = &[211, 8, 232, 43, 2, 152, 117, 119];
}
#[automatically_derived]
impl anchor_lang::Owner for Vault {
    fn owner() -> Pubkey { crate::ID }
}
pub struct Moved {
    pub vault: Pubkey,
    pub amount: u64,
    pub deposited: u64,
}
impl borsh::ser::BorshSerialize for Moved where
    Pubkey: borsh::ser::BorshSerialize, u64: borsh::ser::BorshSerialize,
    u64: borsh::ser::BorshSerialize {
    fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
        -> ::core::result::Result<(), borsh::maybestd::io::Error> {
        borsh::BorshSerialize::serialize(&self.vault, writer)?;
        borsh::BorshSerialize::serialize(&self.amount, writer)?;
        borsh::BorshSerialize::serialize(&self.deposited, writer)?;
        Ok(())
    }
}
impl borsh::de::BorshDeserialize for Moved where
    Pubkey: borsh::BorshDeserialize, u64: borsh::BorshDeserialize,
    u64: borsh::BorshDeserialize {
    fn deserialize_reader<R: borsh::maybestd::io::Read>(reader: &mut R)
        -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
        Ok(Self {
                vault: borsh::BorshDeserialize::deserialize_reader(reader)?,
                amount: borsh::BorshDeserialize::deserialize_reader(reader)?,
                deposited: borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
impl anchor_lang::Event for Moved {
    fn data(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(256);
        data.extend_from_slice(Moved::DISCRIMINATOR);
        self.serialize(&mut data).unwrap();
        data
    }
}
impl anchor_lang::Discriminator for Moved {
    const DISCRIMINATOR: &'static [u8] =
        &[114, 50, 71, 164, 81, 115, 48, 128];
}
#[repr(u32)]
pub enum VaultError { Overflow, TooMuch, }
#[automatically_derived]
impl ::core::fmt::Debug for VaultError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f,
            match self {
                VaultError::Overflow => "Overflow",
                VaultError::TooMuch => "TooMuch",
            })
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for VaultError { }
#[automatically_derived]
impl ::core::clone::Clone for VaultError {
    #[inline]
    fn clone(&self) -> VaultError { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for VaultError { }
impl VaultError {
    #[doc = r" Gets the name of this [#enum_name]."]
    pub fn name(&self) -> String {
        match self {
            VaultError::Overflow => "Overflow".to_string(),
            VaultError::TooMuch => "TooMuch".to_string(),
        }
    }
}
impl From<VaultError> for u32 {
    fn from(e: VaultError) -> u32 {
        e as u32 + anchor_lang::error::ERROR_CODE_OFFSET
    }
}
impl From<VaultError> for anchor_lang::error::Error {
    fn from(error_code: VaultError) -> anchor_lang::error::Error {
        anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                error_name: error_code.name(),
                error_code_number: error_code.into(),
                error_msg: error_code.to_string(),
                error_origin: None,
                compared_values: None,
            })
    }
}
impl std::fmt::Display for VaultError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>)
        -> std::result::Result<(), std::fmt::Error> {
        match self {
            VaultError::Overflow =>
                fmt.write_fmt(format_args!("the deposit total would overflow")),
            VaultError::TooMuch =>
                fmt.write_fmt(format_args!("the vault does not hold that much")),
        }
    }
}

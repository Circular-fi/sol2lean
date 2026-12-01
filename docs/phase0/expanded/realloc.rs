#![feature(prelude_import)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;
use anchor_lang::prelude::*;

#[doc = r" The static program ID"]
pub static ID: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("Fod47xKXjdHVQDzkFPBvfdWLm8gEAV4iMSXkfUzCHiSD");
#[doc = r" Const version of `ID`"]
pub const ID_CONST: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("Fod47xKXjdHVQDzkFPBvfdWLm8gEAV4iMSXkfUzCHiSD");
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

use self::anchor_realloc::*;








// 8 byte discriminator
// 4 byte for length of string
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
    pub struct AnchorRealloc;
    #[automatically_derived]
    impl ::core::clone::Clone for AnchorRealloc {
        #[inline]
        fn clone(&self) -> AnchorRealloc { AnchorRealloc }
    }
    impl anchor_lang::Id for AnchorRealloc {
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
    if data.starts_with(instruction::Initialize::DISCRIMINATOR) {
        return __private::__global::initialize(program_id, accounts,
                &data[instruction::Initialize::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::Update::DISCRIMINATOR) {
        return __private::__global::update(program_id, accounts,
                &data[instruction::Update::DISCRIMINATOR.len()..])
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
        pub fn initialize<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: Initialize");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        Initialize::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 1usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `Initialize<\'_>` expects MORE args, the ix `initialize(...)` has only 1 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&String) =
                            Initialize::__anchor_validate_ix_arg_type_0;
                    };
            let ix =
                instruction::Initialize::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Initialize { input } = ix;
            let mut __bumps =
                <Initialize as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                Initialize::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                anchor_realloc::initialize(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                Initialize::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), input)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn update<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: Update");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        Update::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 1usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `Update<\'_>` expects MORE args, the ix `update(...)` has only 1 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&String) =
                            Update::__anchor_validate_ix_arg_type_0;
                    };
            let ix =
                instruction::Update::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Update { input } = ix;
            let mut __bumps =
                <Update as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                Update::try_accounts(__program_id, &mut __remaining_accounts,
                        __ix_data, &mut __bumps, &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                anchor_realloc::update(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                Update::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), input)?;
            __accounts.exit(__program_id)
        }
    }
}
pub mod anchor_realloc {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>, input: String) -> Result<()> {
        ctx.accounts.message_account.message = input;
        Ok(())
    }
    pub fn update(ctx: Context<Update>, input: String) -> Result<()> {
        ctx.accounts.message_account.message = input;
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
    pub struct Initialize {
        pub input: String,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Initialize {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.input,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for Initialize {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    input: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Initialize {
        #[inline]
        fn clone(&self) -> Initialize {
            Initialize { input: ::core::clone::Clone::clone(&self.input) }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Initialize {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f,
                "Initialize", "input", &&self.input)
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
    pub struct Update {
        pub input: String,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Update {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.input,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for Update {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    input: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Update {
        #[inline]
        fn clone(&self) -> Update {
            Update { input: ::core::clone::Clone::clone(&self.input) }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Update {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f, "Update",
                "input", &&self.input)
        }
    }
    impl anchor_lang::Discriminator for Update {
        const DISCRIMINATOR: &'static [u8] =
            &[219, 200, 88, 176, 158, 63, 253, 127];
    }
    impl anchor_lang::InstructionData for Update {}
    impl anchor_lang::Owner for Update {
        fn owner() -> Pubkey { ID }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_initialize::*;
    pub use crate::__client_accounts_update::*;
}
#[instruction(input: String)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space =
    Message::required_space(input.len()),)]
    pub message_account: Account<'info, Message>,
    pub system_program: Program<'info, System>,
}
#[automatically_derived]
impl<'info> Initialize<'info> where 'info: 'info {
    #[doc(hidden)]
    pub const __ANCHOR_IX_PARAM_COUNT: usize = 1usize;
    #[doc(hidden)]
    #[inline(always)]
    pub fn __anchor_validate_ix_arg_type_0(_arg: &String) {}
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
impl<'info> anchor_lang::Accounts<'info, InitializeBumps> for
    Initialize<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut InitializeBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let mut __ix_data = __ix_data;
        let input: String =
            <String as
                            anchor_lang::AnchorDeserialize>::deserialize(&mut __ix_data).map_err(|_|
                        anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
        let payer: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("payer"))?;
        if __accounts.is_empty() {
            return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
        }
        let message_account = &__accounts[0];
        *__accounts = &__accounts[1..];
        let system_program:
                anchor_lang::accounts::program::Program<'info, System> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("system_program"))?;
        let __anchor_rent = Rent::get()?;
        let message_account =
            ({

                            #[inline(never)]
                            ||
                                {
                                    let actual_field =
                                        AsRef::<AccountInfo>::as_ref(&message_account);
                                    let actual_owner = actual_field.owner;
                                    let space = Message::required_space(input.len());
                                    let pa: anchor_lang::accounts::account::Account<Message> =
                                        if !false ||
                                                actual_owner ==
                                                    &anchor_lang::solana_program::system_program::ID {
                                            let __current_lamports = message_account.lamports();
                                            if __current_lamports == 0 {
                                                let space = space;
                                                let lamports = __anchor_rent.minimum_balance(space);
                                                let cpi_accounts =
                                                    anchor_lang::system_program::CreateAccount {
                                                        from: payer.to_account_info(),
                                                        to: message_account.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.key(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::create_account(cpi_context.with_signer(&[]),
                                                        lamports, space as u64, __program_id)?;
                                            } else {
                                                if payer.key() == message_account.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                        error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                        error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                        error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                        error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                    filename: "programs/anchor-realloc/src/lib.rs",
                                                                                    line: 20u32,
                                                                                })),
                                                                        compared_values: None,
                                                                    }).with_pubkeys((payer.key(), message_account.key())));
                                                };
                                                let required_lamports =
                                                    __anchor_rent.minimum_balance(space).max(1).saturating_sub(__current_lamports);
                                                let cpi_accounts =
                                                    anchor_lang::system_program::CreateAccountAllowPrefund {
                                                        from: payer.to_account_info(),
                                                        to: message_account.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.key(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::create_account_allow_prefund(cpi_context.with_signer(&[]),
                                                        required_lamports, space as u64, __program_id)?;
                                            }
                                            match anchor_lang::accounts::account::Account::try_from_unchecked(&message_account)
                                                {
                                                Ok(val) => val,
                                                Err(e) =>
                                                    return Err(e.with_account_name("message_account")),
                                            }
                                        } else {
                                            match anchor_lang::accounts::account::Account::try_from(&message_account)
                                                {
                                                Ok(val) => val,
                                                Err(e) =>
                                                    return Err(e.with_account_name("message_account")),
                                            }
                                        };
                                    if false {
                                        if space != actual_field.data_len() {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSpace).with_account_name("message_account").with_values((space,
                                                            actual_field.data_len())));
                                        }
                                        if actual_owner != __program_id {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintOwner).with_account_name("message_account").with_pubkeys((*actual_owner,
                                                            *__program_id)));
                                        }
                                        {
                                            let required_lamports =
                                                __anchor_rent.minimum_balance(space);
                                            if anchor_lang::Lamports::get_lamports(actual_field) <
                                                    required_lamports {
                                                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("message_account"));
                                            }
                                        }
                                    }
                                    Ok(pa)
                                }
                        })()?;
        if !AsRef::<AccountInfo>::as_ref(&message_account).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("message_account"));
        }
        if !AsRef::<AccountInfo>::as_ref(&message_account).is_signer {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSigner).with_account_name("message_account"));
        }
        if !__anchor_rent.is_exempt(message_account.to_account_info().lamports(),
                    message_account.to_account_info().try_data_len()?) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("message_account"));
        }
        if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
        }
        Ok(Initialize { payer, message_account, system_program })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for Initialize<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.payer.to_account_infos());
        account_infos.extend(self.message_account.to_account_infos());
        account_infos.extend(self.system_program.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for Initialize<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.payer.to_account_metas(None));
        account_metas.extend(self.message_account.to_account_metas(Some(true)));
        account_metas.extend(self.system_program.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Initialize<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.payer,
                    program_id).map_err(|e| e.with_account_name("payer"))?;
        anchor_lang::AccountsExit::exit(&self.message_account,
                    program_id).map_err(|e|
                    e.with_account_name("message_account"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for Initialize<'info>
    where 'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys
    }
}
#[automatically_derived]
impl<'info> Initialize<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut Initialize<'__info>)
        -> &'__a mut Initialize<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct InitializeBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for InitializeBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "InitializeBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for InitializeBumps { }
#[automatically_derived]
impl ::core::clone::Clone for InitializeBumps {
    #[inline]
    fn clone(&self) -> InitializeBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for InitializeBumps { }
impl Default for InitializeBumps {
    fn default() -> Self { InitializeBumps {} }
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
#[doc(hidden)]
pub mod __client_accounts_initialize {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`Initialize`]."]
    pub struct Initialize {
        pub payer: Pubkey,
        pub message_account: Pubkey,
        pub system_program: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Initialize {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.message_account,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Initialize {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "Initialize", "payer", &self.payer, "message_account",
                &self.message_account, "system_program",
                &&self.system_program)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for Initialize {
        #[inline]
        fn default() -> Initialize {
            Initialize {
                payer: ::core::default::Default::default(),
                message_account: ::core::default::Default::default(),
                system_program: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for Initialize { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for Initialize { }
    #[automatically_derived]
    impl ::core::clone::Clone for Initialize {
        #[inline]
        fn clone(&self) -> Initialize {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for Initialize {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                    is_signer.unwrap_or(true)));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.message_account,
                    is_signer.unwrap_or(true)));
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
#[doc(hidden)]
pub mod __cpi_client_accounts_initialize {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`Initialize`]."]
    pub struct Initialize<'info> {
        pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub message_account: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for Initialize<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "Initialize", "payer", &self.payer, "message_account",
                &self.message_account, "system_program",
                &&self.system_program)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for Initialize<'info> {
        #[inline]
        fn clone(&self) -> Initialize<'info> {
            Initialize {
                payer: ::core::clone::Clone::clone(&self.payer),
                message_account: ::core::clone::Clone::clone(&self.message_account),
                system_program: ::core::clone::Clone::clone(&self.system_program),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for Initialize<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                    is_signer.unwrap_or(true)));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.message_account),
                    is_signer.unwrap_or(true)));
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
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.message_account));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
            account_infos
        }
    }
}
#[instruction(input: String)]
pub struct Update<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, realloc = Message::required_space(input.len()),
    realloc::payer = payer, realloc::zero = true,)]
    pub message_account: Account<'info, Message>,
    pub system_program: Program<'info, System>,
}
#[automatically_derived]
impl<'info> Update<'info> where 'info: 'info {
    #[doc(hidden)]
    pub const __ANCHOR_IX_PARAM_COUNT: usize = 1usize;
    #[doc(hidden)]
    #[inline(always)]
    pub fn __anchor_validate_ix_arg_type_0(_arg: &String) {}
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
impl<'info> anchor_lang::Accounts<'info, UpdateBumps> for Update<'info> where
    'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut UpdateBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let mut __ix_data = __ix_data;
        let input: String =
            <String as
                            anchor_lang::AnchorDeserialize>::deserialize(&mut __ix_data).map_err(|_|
                        anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
        let payer: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("payer"))?;
        let message_account:
                anchor_lang::accounts::account::Account<Message> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("message_account"))?;
        let system_program:
                anchor_lang::accounts::program::Program<'info, System> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("system_program"))?;
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(message_account.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("message_account"));
                }
            }
        }
        if !AsRef::<AccountInfo>::as_ref(&payer).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("payer"));
        }
        if __reallocs.contains(&message_account.key()) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountDuplicateReallocs).with_account_name("message_account"));
        }
        let __anchor_rent = anchor_lang::prelude::Rent::get()?;
        let __field_info = message_account.to_account_info();
        let __new_rent_minimum =
            __anchor_rent.minimum_balance(Message::required_space(input.len()));
        let __delta_space =
            (::std::convert::TryInto::<isize>::try_into(Message::required_space(input.len())).unwrap()).checked_sub(::std::convert::TryInto::try_into(__field_info.data_len()).unwrap()).unwrap();
        if __delta_space != 0 {
            if payer.key() == message_account.key() {
                return Err(anchor_lang::error::Error::from(anchor_lang::solana_program::program_error::ProgramError::InvalidArgument).with_account_name("message_account").with_pubkeys((payer.key(),
                                message_account.key())));
            }
            if __delta_space > 0 {
                if ::std::convert::TryInto::<usize>::try_into(__delta_space).unwrap()
                        >
                        anchor_lang::solana_program::entrypoint::MAX_PERMITTED_DATA_INCREASE
                    {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountReallocExceedsLimit).with_account_name("message_account"));
                }
                if __new_rent_minimum > __field_info.lamports() {
                    anchor_lang::system_program::transfer(anchor_lang::context::CpiContext::new(system_program.key(),
                                anchor_lang::system_program::Transfer {
                                    from: payer.to_account_info(),
                                    to: __field_info.clone(),
                                }),
                            __new_rent_minimum.checked_sub(__field_info.lamports()).unwrap())?;
                }
            } else {
                let __lamport_amt =
                    __field_info.lamports().checked_sub(__new_rent_minimum).unwrap();
                anchor_lang::Lamports::add_lamports(AsRef::<AccountInfo>::as_ref(&payer),
                        __lamport_amt)?;
                anchor_lang::Lamports::sub_lamports(&__field_info,
                        __lamport_amt)?;
            }
            __field_info.resize(Message::required_space(input.len()))?;
            __reallocs.insert(message_account.key());
        }
        if !AsRef::<AccountInfo>::as_ref(&message_account).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("message_account"));
        }
        Ok(Update { payer, message_account, system_program })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for Update<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.payer.to_account_infos());
        account_infos.extend(self.message_account.to_account_infos());
        account_infos.extend(self.system_program.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for Update<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.payer.to_account_metas(None));
        account_metas.extend(self.message_account.to_account_metas(None));
        account_metas.extend(self.system_program.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Update<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.payer,
                    program_id).map_err(|e| e.with_account_name("payer"))?;
        anchor_lang::AccountsExit::exit(&self.message_account,
                    program_id).map_err(|e|
                    e.with_account_name("message_account"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for Update<'info> where
    'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.message_account.key());
        keys
    }
}
#[automatically_derived]
impl<'info> Update<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut Update<'__info>)
        -> &'__a mut Update<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct UpdateBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for UpdateBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "UpdateBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for UpdateBumps { }
#[automatically_derived]
impl ::core::clone::Clone for UpdateBumps {
    #[inline]
    fn clone(&self) -> UpdateBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for UpdateBumps { }
impl Default for UpdateBumps {
    fn default() -> Self { UpdateBumps {} }
}
impl<'info> anchor_lang::Bumps for Update<'info> where 'info: 'info {
    type Bumps = UpdateBumps;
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
#[doc(hidden)]
pub mod __client_accounts_update {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`Update`]."]
    pub struct Update {
        pub payer: Pubkey,
        pub message_account: Pubkey,
        pub system_program: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Update {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.payer,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.message_account,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Update {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f, "Update",
                "payer", &self.payer, "message_account",
                &self.message_account, "system_program",
                &&self.system_program)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for Update {
        #[inline]
        fn default() -> Update {
            Update {
                payer: ::core::default::Default::default(),
                message_account: ::core::default::Default::default(),
                system_program: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for Update { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for Update { }
    #[automatically_derived]
    impl ::core::clone::Clone for Update {
        #[inline]
        fn clone(&self) -> Update {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for Update {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.payer,
                    is_signer.unwrap_or(true)));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.message_account,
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
#[doc(hidden)]
pub mod __cpi_client_accounts_update {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`Update`]."]
    pub struct Update<'info> {
        pub payer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub message_account: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for Update<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f, "Update",
                "payer", &self.payer, "message_account",
                &self.message_account, "system_program",
                &&self.system_program)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for Update<'info> {
        #[inline]
        fn clone(&self) -> Update<'info> {
            Update {
                payer: ::core::clone::Clone::clone(&self.payer),
                message_account: ::core::clone::Clone::clone(&self.message_account),
                system_program: ::core::clone::Clone::clone(&self.system_program),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for Update<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.payer),
                    is_signer.unwrap_or(true)));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.message_account),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                    false));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for Update<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.payer));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.message_account));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
            account_infos
        }
    }
}
pub struct Message {
    pub message: String,
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::ser::BorshSerialize for Message {
    fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
        writer: &mut __W)
        ->
            ::core::result::Result<(),
            anchor_lang::prelude::borsh::io::Error> {
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.message,
                writer)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::de::BorshDeserialize for Message {
    fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
            &mut __R)
        ->
            ::core::result::Result<Self,
            anchor_lang::prelude::borsh::io::Error> {
        Ok(Self {
                message: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
#[automatically_derived]
impl ::core::clone::Clone for Message {
    #[inline]
    fn clone(&self) -> Message {
        Message { message: ::core::clone::Clone::clone(&self.message) }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Message {
    fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
        -> anchor_lang::Result<()> {
        if writer.write_all(Message::DISCRIMINATOR).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        if AnchorSerialize::serialize(self, writer).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Message {
    fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
        if buf.len() < Message::DISCRIMINATOR.len() {
            return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..Message::DISCRIMINATOR.len()];
        if Message::DISCRIMINATOR != given_disc {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "programs/anchor-realloc/src/lib.rs",
                                            line: 51u32,
                                        })),
                                compared_values: None,
                            }).with_account_name("Message"));
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> anchor_lang::Result<Self> {
        let mut data: &[u8] = &buf[Message::DISCRIMINATOR.len()..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Message {
    const DISCRIMINATOR: &'static [u8] =
        &[110, 151, 23, 110, 198, 6, 125, 181];
}
#[automatically_derived]
impl anchor_lang::Owner for Message {
    fn owner() -> Pubkey { { crate::ID } }
}
impl Message {
    pub fn required_space(input_len: usize) -> usize { 8 + 4 + input_len }
}

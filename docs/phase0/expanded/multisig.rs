#![feature(prelude_import)]
//! An example of a multisig to execute arbitrary Solana transactions.
//!
//! This program can be used to allow a multisig to govern anything a regular
//! Pubkey can govern. One can use the multisig as a BPF program upgrade
//! authority, a mint authority, etc.
//!
//! To use, one must first create a `Multisig` account, specifying two important
//! parameters:
//!
//! 1. Owners - the set of addresses that sign transactions for the multisig.
//! 2. Threshold - the number of signers required to execute a transaction.
//!
//! Once the `Multisig` account is created, one can create a `Transaction`
//! account, specifying the parameters for a normal solana transaction.
//!
//! To sign, owners should invoke the `approve` instruction, and finally,
//! the `execute_transaction`, once enough (i.e. `threshold`) of the owners have
//! signed.
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;

use anchor_lang::prelude::*;
use anchor_lang::solana_program;
use anchor_lang::solana_program::instruction::Instruction;
use std::convert::Into;

#[doc = r" The static program ID"]
pub static ID: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
#[doc = r" Const version of `ID`"]
pub const ID_CONST: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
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

use self::multisig::*;

// Initializes a new multisig account with a set of owners and a threshold.

// Creates a new transaction account, automatically signed by the creator,
// which must be one of the owners of the multisig.




// Approves a transaction on behalf of an owner of the multisig.



// Sets the owners field on the multisig. The only way this can be invoked
// is via a recursive call from execute_transaction -> set_owners.



// Changes the execution threshold of the multisig. The only way this can be
// invoked is via a recursive call from execute_transaction ->
// change_threshold.

// Executes the given transaction if threshold owners have signed it.
// Has this been executed already?

// Do we have enough signers?

// Execute the transaction signed by the multisig.

// Burn the transaction to ensure one time use.



// One of the owners. Checked in the handler.

// One of the multisig owners. Checked in the handler.




// The multisig account this transaction belongs to.
// Target program to execute against.
// Accounts required for the transaction.
// Instruction data for the transaction.
// signers[index] is true iff multisig.owners[index] signed the transaction.
// Boolean ensuring one time execution.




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
    pub struct Multisig;
    #[automatically_derived]
    impl ::core::clone::Clone for Multisig {
        #[inline]
        fn clone(&self) -> Multisig { Multisig }
    }
    impl anchor_lang::Id for Multisig {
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
    if data.starts_with(instruction::CreateMultisig::DISCRIMINATOR) {
        return __private::__global::create_multisig(program_id, accounts,
                &data[instruction::CreateMultisig::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::CreateTransaction::DISCRIMINATOR) {
        return __private::__global::create_transaction(program_id, accounts,
                &data[instruction::CreateTransaction::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::Approve::DISCRIMINATOR) {
        return __private::__global::approve(program_id, accounts,
                &data[instruction::Approve::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::SetOwners::DISCRIMINATOR) {
        return __private::__global::set_owners(program_id, accounts,
                &data[instruction::SetOwners::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::ChangeThreshold::DISCRIMINATOR) {
        return __private::__global::change_threshold(program_id, accounts,
                &data[instruction::ChangeThreshold::DISCRIMINATOR.len()..])
    }
    if data.starts_with(instruction::ExecuteTransaction::DISCRIMINATOR) {
        return __private::__global::execute_transaction(program_id, accounts,
                &data[instruction::ExecuteTransaction::DISCRIMINATOR.len()..])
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
        pub fn create_multisig<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: CreateMultisig");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        CreateMultisig::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 3usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `CreateMultisig<\'_>` expects MORE args, the ix `create_multisig(...)` has only 3 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&Vec<Pubkey>) =
                            CreateMultisig::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            CreateMultisig::__anchor_validate_ix_arg_type_1;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&u8) =
                            CreateMultisig::__anchor_validate_ix_arg_type_2;
                    };
            let ix =
                instruction::CreateMultisig::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::CreateMultisig { owners, threshold, nonce } = ix;
            let mut __bumps =
                <CreateMultisig as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                CreateMultisig::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                multisig::create_multisig(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                CreateMultisig::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), owners, threshold, nonce)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn create_transaction<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: CreateTransaction");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        CreateTransaction::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 3usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `CreateTransaction<\'_>` expects MORE args, the ix `create_transaction(...)` has only 3 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&Pubkey) =
                            CreateTransaction::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&Vec<TransactionAccount>) =
                            CreateTransaction::__anchor_validate_ix_arg_type_1;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&Vec<u8>) =
                            CreateTransaction::__anchor_validate_ix_arg_type_2;
                    };
            let ix =
                instruction::CreateTransaction::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::CreateTransaction { pid, accs, data } = ix;
            let mut __bumps =
                <CreateTransaction as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                CreateTransaction::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                multisig::create_transaction(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                CreateTransaction::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), pid, accs, data)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn approve<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: Approve");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        Approve::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 0usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `Approve<\'_>` expects MORE args, the ix `approve(...)` has only 0 args."));
                        };
                    }
                };
            let ix =
                instruction::Approve::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Approve = ix;
            let mut __bumps =
                <Approve as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                Approve::try_accounts(__program_id, &mut __remaining_accounts,
                        __ix_data, &mut __bumps, &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                multisig::approve(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                Approve::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps))?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn set_owners<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: SetOwners");
            const _: () =
                {
                    const EXPECTED_COUNT: usize = Auth::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 1usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `Auth<\'_>` expects MORE args, the ix `set_owners(...)` has only 1 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&Vec<Pubkey>) =
                            Auth::__anchor_validate_ix_arg_type_0;
                    };
            let ix =
                instruction::SetOwners::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::SetOwners { owners } = ix;
            let mut __bumps = <Auth as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                Auth::try_accounts(__program_id, &mut __remaining_accounts,
                        __ix_data, &mut __bumps, &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                multisig::set_owners(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                Auth::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), owners)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn change_threshold<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: ChangeThreshold");
            const _: () =
                {
                    const EXPECTED_COUNT: usize = Auth::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 1usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `Auth<\'_>` expects MORE args, the ix `change_threshold(...)` has only 1 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) = Auth::__anchor_validate_ix_arg_type_0;
                    };
            let ix =
                instruction::ChangeThreshold::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::ChangeThreshold { threshold } = ix;
            let mut __bumps = <Auth as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                Auth::try_accounts(__program_id, &mut __remaining_accounts,
                        __ix_data, &mut __bumps, &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                multisig::change_threshold(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                Auth::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), threshold)?;
            __accounts.exit(__program_id)
        }
        #[inline(never)]
        pub fn execute_transaction<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: ExecuteTransaction");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        ExecuteTransaction::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 0usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `ExecuteTransaction<\'_>` expects MORE args, the ix `execute_transaction(...)` has only 0 args."));
                        };
                    }
                };
            let ix =
                instruction::ExecuteTransaction::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::ExecuteTransaction = ix;
            let mut __bumps =
                <ExecuteTransaction as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                ExecuteTransaction::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                multisig::execute_transaction(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                ExecuteTransaction::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps))?;
            __accounts.exit(__program_id)
        }
    }
}
pub mod multisig {
    use super::*;
    pub fn create_multisig(ctx: Context<CreateMultisig>, owners: Vec<Pubkey>,
        threshold: u64, nonce: u8) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        multisig.owners = owners;
        multisig.threshold = threshold;
        multisig.nonce = nonce;
        Ok(())
    }
    pub fn create_transaction(ctx: Context<CreateTransaction>, pid: Pubkey,
        accs: Vec<TransactionAccount>, data: Vec<u8>) -> Result<()> {
        let owner_index =
            ctx.accounts.multisig.owners.iter().position(|a|
                            a ==
                                ctx.accounts.proposer.key).ok_or(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                            error_name: ErrorCode::InvalidOwner.name(),
                            error_code_number: ErrorCode::InvalidOwner.into(),
                            error_msg: ErrorCode::InvalidOwner.to_string(),
                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                        filename: "src/lib.rs",
                                        line: 59u32,
                                    })),
                            compared_values: None,
                        }))?;
        let mut signers = Vec::new();
        signers.resize(ctx.accounts.multisig.owners.len(), false);
        signers[owner_index] = true;
        let tx = &mut ctx.accounts.transaction;
        tx.program_id = pid;
        tx.accounts = accs;
        tx.data = data;
        tx.signers = signers;
        tx.multisig = *ctx.accounts.multisig.to_account_info().key;
        tx.did_execute = false;
        Ok(())
    }
    pub fn approve(ctx: Context<Approve>) -> Result<()> {
        let owner_index =
            ctx.accounts.multisig.owners.iter().position(|a|
                            a ==
                                ctx.accounts.owner.key).ok_or(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                            error_name: ErrorCode::InvalidOwner.name(),
                            error_code_number: ErrorCode::InvalidOwner.into(),
                            error_msg: ErrorCode::InvalidOwner.to_string(),
                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                        filename: "src/lib.rs",
                                        line: 84u32,
                                    })),
                            compared_values: None,
                        }))?;
        ctx.accounts.transaction.signers[owner_index] = true;
        Ok(())
    }
    pub fn set_owners(ctx: Context<Auth>, owners: Vec<Pubkey>) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        if (owners.len() as u64) < multisig.threshold {
            multisig.threshold = owners.len() as u64;
        }
        multisig.owners = owners;
        Ok(())
    }
    pub fn change_threshold(ctx: Context<Auth>, threshold: u64)
        -> Result<()> {
        if threshold > ctx.accounts.multisig.owners.len() as u64 {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                            error_name: ErrorCode::InvalidThreshold.name(),
                            error_code_number: ErrorCode::InvalidThreshold.into(),
                            error_msg: ErrorCode::InvalidThreshold.to_string(),
                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                        filename: "src/lib.rs",
                                        line: 109u32,
                                    })),
                            compared_values: None,
                        }));
        }
        let multisig = &mut ctx.accounts.multisig;
        multisig.threshold = threshold;
        Ok(())
    }
    pub fn execute_transaction(ctx: Context<ExecuteTransaction>)
        -> Result<()> {
        if ctx.accounts.transaction.did_execute {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                            error_name: ErrorCode::AlreadyExecuted.name(),
                            error_code_number: ErrorCode::AlreadyExecuted.into(),
                            error_msg: ErrorCode::AlreadyExecuted.to_string(),
                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                        filename: "src/lib.rs",
                                        line: 120u32,
                                    })),
                            compared_values: None,
                        }));
        }
        let sig_count =
            ctx.accounts.transaction.signers.iter().filter_map(|s|
                                match s {
                                    false => None,
                                    true => Some(true),
                                }).collect::<Vec<_>>().len() as u64;
        if sig_count < ctx.accounts.multisig.threshold {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                            error_name: ErrorCode::NotEnoughSigners.name(),
                            error_code_number: ErrorCode::NotEnoughSigners.into(),
                            error_msg: ErrorCode::NotEnoughSigners.to_string(),
                            error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                        filename: "src/lib.rs",
                                        line: 136u32,
                                    })),
                            compared_values: None,
                        }));
        }
        let mut ix: Instruction = (&*ctx.accounts.transaction).into();
        ix.accounts =
            ix.accounts.iter().map(|acc|
                        {
                            if &acc.pubkey == ctx.accounts.multisig_signer.key {
                                AccountMeta::new_readonly(acc.pubkey, true)
                            } else { acc.clone() }
                        }).collect();
        let seeds =
            &[ctx.accounts.multisig.to_account_info().key.as_ref(),
                        &[ctx.accounts.multisig.nonce]];
        let signer = &[&seeds[..]];
        let accounts = ctx.remaining_accounts;
        solana_program::program::invoke_signed(&ix, &accounts, signer)?;
        ctx.accounts.transaction.did_execute = true;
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
    pub struct CreateMultisig {
        pub owners: Vec<Pubkey>,
        pub threshold: u64,
        pub nonce: u8,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for CreateMultisig {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.owners,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.threshold,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.nonce,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for CreateMultisig
        {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    owners: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    threshold: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    nonce: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for CreateMultisig {
        #[inline]
        fn clone(&self) -> CreateMultisig {
            CreateMultisig {
                owners: ::core::clone::Clone::clone(&self.owners),
                threshold: ::core::clone::Clone::clone(&self.threshold),
                nonce: ::core::clone::Clone::clone(&self.nonce),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for CreateMultisig {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "CreateMultisig", "owners", &self.owners, "threshold",
                &self.threshold, "nonce", &&self.nonce)
        }
    }
    impl anchor_lang::Discriminator for CreateMultisig {
        const DISCRIMINATOR: &'static [u8] =
            &[148, 146, 240, 10, 226, 215, 167, 174];
    }
    impl anchor_lang::InstructionData for CreateMultisig {}
    impl anchor_lang::Owner for CreateMultisig {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct CreateTransaction {
        pub pid: Pubkey,
        pub accs: Vec<TransactionAccount>,
        pub data: Vec<u8>,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for
        CreateTransaction {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pid,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.accs,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.data,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for
        CreateTransaction {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    pid: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    accs: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    data: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    impl anchor_lang::Discriminator for CreateTransaction {
        const DISCRIMINATOR: &'static [u8] =
            &[227, 193, 53, 239, 55, 126, 112, 105];
    }
    impl anchor_lang::InstructionData for CreateTransaction {}
    impl anchor_lang::Owner for CreateTransaction {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct Approve;
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Approve {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for Approve {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {})
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Approve {
        #[inline]
        fn clone(&self) -> Approve { Approve }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Approve {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "Approve")
        }
    }
    impl anchor_lang::Discriminator for Approve {
        const DISCRIMINATOR: &'static [u8] =
            &[69, 74, 217, 36, 115, 117, 97, 76];
    }
    impl anchor_lang::InstructionData for Approve {}
    impl anchor_lang::Owner for Approve {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct SetOwners {
        pub owners: Vec<Pubkey>,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for SetOwners {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.owners,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for SetOwners {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    owners: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for SetOwners {
        #[inline]
        fn clone(&self) -> SetOwners {
            SetOwners { owners: ::core::clone::Clone::clone(&self.owners) }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for SetOwners {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f, "SetOwners",
                "owners", &&self.owners)
        }
    }
    impl anchor_lang::Discriminator for SetOwners {
        const DISCRIMINATOR: &'static [u8] =
            &[134, 145, 42, 122, 94, 64, 76, 218];
    }
    impl anchor_lang::InstructionData for SetOwners {}
    impl anchor_lang::Owner for SetOwners {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct ChangeThreshold {
        pub threshold: u64,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for ChangeThreshold
        {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.threshold,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for ChangeThreshold
        {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    threshold: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for ChangeThreshold {
        #[inline]
        fn clone(&self) -> ChangeThreshold {
            ChangeThreshold {
                threshold: ::core::clone::Clone::clone(&self.threshold),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for ChangeThreshold {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f,
                "ChangeThreshold", "threshold", &&self.threshold)
        }
    }
    impl anchor_lang::Discriminator for ChangeThreshold {
        const DISCRIMINATOR: &'static [u8] =
            &[146, 151, 213, 63, 121, 79, 9, 29];
    }
    impl anchor_lang::InstructionData for ChangeThreshold {}
    impl anchor_lang::Owner for ChangeThreshold {
        fn owner() -> Pubkey { ID }
    }
    #[doc = r" Instruction."]
    pub struct ExecuteTransaction;
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for
        ExecuteTransaction {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for
        ExecuteTransaction {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {})
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for ExecuteTransaction {
        #[inline]
        fn clone(&self) -> ExecuteTransaction { ExecuteTransaction }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for ExecuteTransaction {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "ExecuteTransaction")
        }
    }
    impl anchor_lang::Discriminator for ExecuteTransaction {
        const DISCRIMINATOR: &'static [u8] =
            &[231, 173, 49, 91, 235, 24, 68, 19];
    }
    impl anchor_lang::InstructionData for ExecuteTransaction {}
    impl anchor_lang::Owner for ExecuteTransaction {
        fn owner() -> Pubkey { ID }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_execute_transaction::*;
    pub use crate::__client_accounts_approve::*;
    pub use crate::__client_accounts_create_multisig::*;
    pub use crate::__client_accounts_auth::*;
    pub use crate::__client_accounts_create_transaction::*;
}
pub struct CreateMultisig<'info> {
    #[account(zero)]
    multisig: Account<'info, Multisig>,
}
#[automatically_derived]
impl<'info> CreateMultisig<'info> where 'info: 'info {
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
impl<'info> anchor_lang::Accounts<'info, CreateMultisigBumps> for
    CreateMultisig<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut CreateMultisigBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        if __accounts.is_empty() {
            return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
        }
        let multisig = &__accounts[0];
        *__accounts = &__accounts[1..];
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(multisig.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("multisig"));
                }
            }
        }
        let __anchor_rent = Rent::get()?;
        let multisig: anchor_lang::accounts::account::Account<Multisig> =
            {
                let mut __data: &[u8] = &multisig.try_borrow_data()?;
                if __data.len() < Multisig::DISCRIMINATOR.len() {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountDidNotDeserialize).with_account_name("multisig"));
                }
                let __disc = &__data[..Multisig::DISCRIMINATOR.len()];
                let __has_disc = __disc.iter().any(|b| *b != 0);
                if __has_disc {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintZero).with_account_name("multisig"));
                }
                match anchor_lang::accounts::account::Account::try_from_unchecked(&multisig)
                    {
                    Ok(val) => val,
                    Err(e) => return Err(e.with_account_name("multisig")),
                }
            };
        if !AsRef::<AccountInfo>::as_ref(&multisig).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("multisig"));
        }
        if !__anchor_rent.is_exempt(multisig.to_account_info().lamports(),
                    multisig.to_account_info().try_data_len()?) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("multisig"));
        }
        Ok(CreateMultisig { multisig })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for CreateMultisig<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.multisig.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for CreateMultisig<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.multisig.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for CreateMultisig<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.multisig,
                    program_id).map_err(|e| e.with_account_name("multisig"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for CreateMultisig<'info>
    where 'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.multisig.key());
        keys
    }
}
#[automatically_derived]
impl<'info> CreateMultisig<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut CreateMultisig<'__info>)
        -> &'__a mut CreateMultisig<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct CreateMultisigBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for CreateMultisigBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "CreateMultisigBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for CreateMultisigBumps { }
#[automatically_derived]
impl ::core::clone::Clone for CreateMultisigBumps {
    #[inline]
    fn clone(&self) -> CreateMultisigBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for CreateMultisigBumps { }
impl Default for CreateMultisigBumps {
    fn default() -> Self { CreateMultisigBumps {} }
}
impl<'info> anchor_lang::Bumps for CreateMultisig<'info> where 'info: 'info {
    type Bumps = CreateMultisigBumps;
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
pub mod __client_accounts_create_multisig {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`CreateMultisig`]."]
    pub struct CreateMultisig {
        pub multisig: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for CreateMultisig {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for CreateMultisig {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f,
                "CreateMultisig", "multisig", &&self.multisig)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for CreateMultisig {
        #[inline]
        fn default() -> CreateMultisig {
            CreateMultisig { multisig: ::core::default::Default::default() }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for CreateMultisig { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for CreateMultisig { }
    #[automatically_derived]
    impl ::core::clone::Clone for CreateMultisig {
        #[inline]
        fn clone(&self) -> CreateMultisig {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for CreateMultisig {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.multisig,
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
pub mod __cpi_client_accounts_create_multisig {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`CreateMultisig`]."]
    pub struct CreateMultisig<'info> {
        pub multisig: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for CreateMultisig<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f,
                "CreateMultisig", "multisig", &&self.multisig)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for CreateMultisig<'info> {
        #[inline]
        fn clone(&self) -> CreateMultisig<'info> {
            CreateMultisig {
                multisig: ::core::clone::Clone::clone(&self.multisig),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for CreateMultisig<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.multisig),
                    false));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for CreateMultisig<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig));
            account_infos
        }
    }
}
pub struct CreateTransaction<'info> {
    multisig: Account<'info, Multisig>,
    #[account(zero)]
    transaction: Account<'info, Transaction>,
    proposer: Signer<'info>,
}
#[automatically_derived]
impl<'info> CreateTransaction<'info> where 'info: 'info {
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
impl<'info> anchor_lang::Accounts<'info, CreateTransactionBumps> for
    CreateTransaction<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut CreateTransactionBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let multisig: anchor_lang::accounts::account::Account<Multisig> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("multisig"))?;
        if __accounts.is_empty() {
            return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
        }
        let transaction = &__accounts[0];
        *__accounts = &__accounts[1..];
        let proposer: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("proposer"))?;
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(transaction.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("transaction"));
                }
            }
        }
        let __anchor_rent = Rent::get()?;
        let transaction:
                anchor_lang::accounts::account::Account<Transaction> =
            {
                let mut __data: &[u8] = &transaction.try_borrow_data()?;
                if __data.len() < Transaction::DISCRIMINATOR.len() {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::AccountDidNotDeserialize).with_account_name("transaction"));
                }
                let __disc = &__data[..Transaction::DISCRIMINATOR.len()];
                let __has_disc = __disc.iter().any(|b| *b != 0);
                if __has_disc {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintZero).with_account_name("transaction"));
                }
                match anchor_lang::accounts::account::Account::try_from_unchecked(&transaction)
                    {
                    Ok(val) => val,
                    Err(e) => return Err(e.with_account_name("transaction")),
                }
            };
        if !AsRef::<AccountInfo>::as_ref(&transaction).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("transaction"));
        }
        if !__anchor_rent.is_exempt(transaction.to_account_info().lamports(),
                    transaction.to_account_info().try_data_len()?) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("transaction"));
        }
        Ok(CreateTransaction { multisig, transaction, proposer })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for CreateTransaction<'info>
    where 'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.multisig.to_account_infos());
        account_infos.extend(self.transaction.to_account_infos());
        account_infos.extend(self.proposer.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for CreateTransaction<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.multisig.to_account_metas(None));
        account_metas.extend(self.transaction.to_account_metas(None));
        account_metas.extend(self.proposer.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for CreateTransaction<'info>
    where 'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.transaction,
                    program_id).map_err(|e|
                    e.with_account_name("transaction"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for
    CreateTransaction<'info> where 'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.transaction.key());
        keys
    }
}
#[automatically_derived]
impl<'info> CreateTransaction<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut CreateTransaction<'__info>)
        -> &'__a mut CreateTransaction<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct CreateTransactionBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for CreateTransactionBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "CreateTransactionBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for CreateTransactionBumps { }
#[automatically_derived]
impl ::core::clone::Clone for CreateTransactionBumps {
    #[inline]
    fn clone(&self) -> CreateTransactionBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for CreateTransactionBumps { }
impl Default for CreateTransactionBumps {
    fn default() -> Self { CreateTransactionBumps {} }
}
impl<'info> anchor_lang::Bumps for CreateTransaction<'info> where 'info: 'info
    {
    type Bumps = CreateTransactionBumps;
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
pub mod __client_accounts_create_transaction {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`CreateTransaction`]."]
    pub struct CreateTransaction {
        pub multisig: Pubkey,
        pub transaction: Pubkey,
        pub proposer: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for
        CreateTransaction {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.transaction,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.proposer,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for CreateTransaction {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "CreateTransaction", "multisig", &self.multisig,
                "transaction", &self.transaction, "proposer", &&self.proposer)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for CreateTransaction {
        #[inline]
        fn default() -> CreateTransaction {
            CreateTransaction {
                multisig: ::core::default::Default::default(),
                transaction: ::core::default::Default::default(),
                proposer: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for CreateTransaction { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for CreateTransaction { }
    #[automatically_derived]
    impl ::core::clone::Clone for CreateTransaction {
        #[inline]
        fn clone(&self) -> CreateTransaction {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for CreateTransaction {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.multisig,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.transaction,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.proposer,
                    is_signer.unwrap_or(true)));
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
pub mod __cpi_client_accounts_create_transaction {
    use super::*;
    #[doc =
    " Generated CPI struct of the accounts for [`CreateTransaction`]."]
    pub struct CreateTransaction<'info> {
        pub multisig: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub transaction: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub proposer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for CreateTransaction<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "CreateTransaction", "multisig", &self.multisig,
                "transaction", &self.transaction, "proposer", &&self.proposer)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for CreateTransaction<'info> {
        #[inline]
        fn clone(&self) -> CreateTransaction<'info> {
            CreateTransaction {
                multisig: ::core::clone::Clone::clone(&self.multisig),
                transaction: ::core::clone::Clone::clone(&self.transaction),
                proposer: ::core::clone::Clone::clone(&self.proposer),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for CreateTransaction<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.multisig),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.transaction),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.proposer),
                    is_signer.unwrap_or(true)));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for
        CreateTransaction<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.transaction));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.proposer));
            account_infos
        }
    }
}
pub struct Approve<'info> {
    multisig: Account<'info, Multisig>,
    #[account(mut, has_one = multisig)]
    transaction: Account<'info, Transaction>,
    owner: Signer<'info>,
}
#[automatically_derived]
impl<'info> Approve<'info> where 'info: 'info {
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
impl<'info> anchor_lang::Accounts<'info, ApproveBumps> for Approve<'info>
    where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut ApproveBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let multisig: anchor_lang::accounts::account::Account<Multisig> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("multisig"))?;
        let transaction:
                anchor_lang::accounts::account::Account<Transaction> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("transaction"))?;
        let owner: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("owner"))?;
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(transaction.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("transaction"));
                }
            }
        }
        if !AsRef::<AccountInfo>::as_ref(&transaction).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("transaction"));
        }
        {
            let my_key = transaction.multisig;
            let target_key = multisig.key();
            if my_key != target_key {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("transaction").with_pubkeys((my_key,
                                target_key)));
            }
        }
        Ok(Approve { multisig, transaction, owner })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for Approve<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.multisig.to_account_infos());
        account_infos.extend(self.transaction.to_account_infos());
        account_infos.extend(self.owner.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for Approve<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.multisig.to_account_metas(None));
        account_metas.extend(self.transaction.to_account_metas(None));
        account_metas.extend(self.owner.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Approve<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.transaction,
                    program_id).map_err(|e|
                    e.with_account_name("transaction"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for Approve<'info> where
    'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.transaction.key());
        keys
    }
}
#[automatically_derived]
impl<'info> Approve<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut Approve<'__info>)
        -> &'__a mut Approve<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct ApproveBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for ApproveBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "ApproveBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for ApproveBumps { }
#[automatically_derived]
impl ::core::clone::Clone for ApproveBumps {
    #[inline]
    fn clone(&self) -> ApproveBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for ApproveBumps { }
impl Default for ApproveBumps {
    fn default() -> Self { ApproveBumps {} }
}
impl<'info> anchor_lang::Bumps for Approve<'info> where 'info: 'info {
    type Bumps = ApproveBumps;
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
pub mod __client_accounts_approve {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`Approve`]."]
    pub struct Approve {
        pub multisig: Pubkey,
        pub transaction: Pubkey,
        pub owner: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Approve {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.transaction,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.owner,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Approve {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f, "Approve",
                "multisig", &self.multisig, "transaction", &self.transaction,
                "owner", &&self.owner)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for Approve {
        #[inline]
        fn default() -> Approve {
            Approve {
                multisig: ::core::default::Default::default(),
                transaction: ::core::default::Default::default(),
                owner: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for Approve { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for Approve { }
    #[automatically_derived]
    impl ::core::clone::Clone for Approve {
        #[inline]
        fn clone(&self) -> Approve {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for Approve {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.multisig,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.transaction,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.owner,
                    is_signer.unwrap_or(true)));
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
pub mod __cpi_client_accounts_approve {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`Approve`]."]
    pub struct Approve<'info> {
        pub multisig: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub transaction: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub owner: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for Approve<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f, "Approve",
                "multisig", &self.multisig, "transaction", &self.transaction,
                "owner", &&self.owner)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for Approve<'info> {
        #[inline]
        fn clone(&self) -> Approve<'info> {
            Approve {
                multisig: ::core::clone::Clone::clone(&self.multisig),
                transaction: ::core::clone::Clone::clone(&self.transaction),
                owner: ::core::clone::Clone::clone(&self.owner),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for Approve<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.multisig),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.transaction),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.owner),
                    is_signer.unwrap_or(true)));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for Approve<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.transaction));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.owner));
            account_infos
        }
    }
}
pub struct Auth<'info> {
    #[account(mut)]
    multisig: Account<'info, Multisig>,
    #[account(signer, seeds = [multisig.to_account_info().key.as_ref()], bump
    = multisig.nonce,)]
    multisig_signer: UncheckedAccount<'info>,
}
#[automatically_derived]
impl<'info> Auth<'info> where 'info: 'info {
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
impl<'info> anchor_lang::Accounts<'info, AuthBumps> for Auth<'info> where
    'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut AuthBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let multisig: anchor_lang::accounts::account::Account<Multisig> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("multisig"))?;
        let multisig_signer: UncheckedAccount =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("multisig_signer"))?;
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(multisig.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("multisig"));
                }
            }
        }
        if !AsRef::<AccountInfo>::as_ref(&multisig).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("multisig"));
        }
        let __pda_address =
            Pubkey::create_program_address(&[multisig.to_account_info().key.as_ref(),
                                    &[multisig.nonce][..]],
                        &__program_id).map_err(|_|
                        anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("multisig_signer"))?;
        if multisig_signer.key() != __pda_address {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("multisig_signer").with_pubkeys((multisig_signer.key(),
                            __pda_address)));
        }
        if !AsRef::<AccountInfo>::as_ref(&multisig_signer).is_signer {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSigner).with_account_name("multisig_signer"));
        }
        Ok(Auth { multisig, multisig_signer })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for Auth<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.multisig.to_account_infos());
        account_infos.extend(self.multisig_signer.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for Auth<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.multisig.to_account_metas(None));
        account_metas.extend(self.multisig_signer.to_account_metas(Some(true)));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Auth<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.multisig,
                    program_id).map_err(|e| e.with_account_name("multisig"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for Auth<'info> where
    'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.multisig.key());
        keys
    }
}
#[automatically_derived]
impl<'info> Auth<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut Auth<'__info>)
        -> &'__a mut Auth<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct AuthBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for AuthBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "AuthBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for AuthBumps { }
#[automatically_derived]
impl ::core::clone::Clone for AuthBumps {
    #[inline]
    fn clone(&self) -> AuthBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for AuthBumps { }
impl Default for AuthBumps {
    fn default() -> Self { AuthBumps {} }
}
impl<'info> anchor_lang::Bumps for Auth<'info> where 'info: 'info {
    type Bumps = AuthBumps;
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
pub mod __client_accounts_auth {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`Auth`]."]
    pub struct Auth {
        pub multisig: Pubkey,
        pub multisig_signer: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for Auth {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig_signer,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Auth {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(f, "Auth",
                "multisig", &self.multisig, "multisig_signer",
                &&self.multisig_signer)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for Auth {
        #[inline]
        fn default() -> Auth {
            Auth {
                multisig: ::core::default::Default::default(),
                multisig_signer: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for Auth { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for Auth { }
    #[automatically_derived]
    impl ::core::clone::Clone for Auth {
        #[inline]
        fn clone(&self) -> Auth {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for Auth {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.multisig,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.multisig_signer,
                    is_signer.unwrap_or(true)));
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
pub mod __cpi_client_accounts_auth {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`Auth`]."]
    pub struct Auth<'info> {
        pub multisig: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub multisig_signer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for Auth<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(f, "Auth",
                "multisig", &self.multisig, "multisig_signer",
                &&self.multisig_signer)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for Auth<'info> {
        #[inline]
        fn clone(&self) -> Auth<'info> {
            Auth {
                multisig: ::core::clone::Clone::clone(&self.multisig),
                multisig_signer: ::core::clone::Clone::clone(&self.multisig_signer),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for Auth<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.multisig),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.multisig_signer),
                    is_signer.unwrap_or(true)));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for Auth<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig_signer));
            account_infos
        }
    }
}
pub struct ExecuteTransaction<'info> {
    multisig: Account<'info, Multisig>,
    #[account(seeds = [multisig.to_account_info().key.as_ref()], bump =
    multisig.nonce,)]
    multisig_signer: UncheckedAccount<'info>,
    #[account(mut, has_one = multisig)]
    transaction: Account<'info, Transaction>,
}
#[automatically_derived]
impl<'info> ExecuteTransaction<'info> where 'info: 'info {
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
impl<'info> anchor_lang::Accounts<'info, ExecuteTransactionBumps> for
    ExecuteTransaction<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut ExecuteTransactionBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let multisig: anchor_lang::accounts::account::Account<Multisig> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("multisig"))?;
        let multisig_signer: UncheckedAccount =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("multisig_signer"))?;
        let transaction:
                anchor_lang::accounts::account::Account<Transaction> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("transaction"))?;
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(transaction.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("transaction"));
                }
            }
        }
        let __pda_address =
            Pubkey::create_program_address(&[multisig.to_account_info().key.as_ref(),
                                    &[multisig.nonce][..]],
                        &__program_id).map_err(|_|
                        anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("multisig_signer"))?;
        if multisig_signer.key() != __pda_address {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("multisig_signer").with_pubkeys((multisig_signer.key(),
                            __pda_address)));
        }
        if !AsRef::<AccountInfo>::as_ref(&transaction).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("transaction"));
        }
        {
            let my_key = transaction.multisig;
            let target_key = multisig.key();
            if my_key != target_key {
                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintHasOne).with_account_name("transaction").with_pubkeys((my_key,
                                target_key)));
            }
        }
        Ok(ExecuteTransaction { multisig, multisig_signer, transaction })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for ExecuteTransaction<'info>
    where 'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.multisig.to_account_infos());
        account_infos.extend(self.multisig_signer.to_account_infos());
        account_infos.extend(self.transaction.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for ExecuteTransaction<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.multisig.to_account_metas(None));
        account_metas.extend(self.multisig_signer.to_account_metas(None));
        account_metas.extend(self.transaction.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for ExecuteTransaction<'info>
    where 'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.transaction,
                    program_id).map_err(|e|
                    e.with_account_name("transaction"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for
    ExecuteTransaction<'info> where 'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.transaction.key());
        keys
    }
}
#[automatically_derived]
impl<'info> ExecuteTransaction<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut ExecuteTransaction<'__info>)
        -> &'__a mut ExecuteTransaction<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct ExecuteTransactionBumps {}
#[automatically_derived]
impl ::core::fmt::Debug for ExecuteTransactionBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "ExecuteTransactionBumps")
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for ExecuteTransactionBumps { }
#[automatically_derived]
impl ::core::clone::Clone for ExecuteTransactionBumps {
    #[inline]
    fn clone(&self) -> ExecuteTransactionBumps { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for ExecuteTransactionBumps { }
impl Default for ExecuteTransactionBumps {
    fn default() -> Self { ExecuteTransactionBumps {} }
}
impl<'info> anchor_lang::Bumps for ExecuteTransaction<'info> where
    'info: 'info {
    type Bumps = ExecuteTransactionBumps;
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
pub mod __client_accounts_execute_transaction {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`ExecuteTransaction`]."]
    pub struct ExecuteTransaction {
        pub multisig: Pubkey,
        pub multisig_signer: Pubkey,
        pub transaction: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for
        ExecuteTransaction {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig_signer,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.transaction,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for ExecuteTransaction {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "ExecuteTransaction", "multisig", &self.multisig,
                "multisig_signer", &self.multisig_signer, "transaction",
                &&self.transaction)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for ExecuteTransaction {
        #[inline]
        fn default() -> ExecuteTransaction {
            ExecuteTransaction {
                multisig: ::core::default::Default::default(),
                multisig_signer: ::core::default::Default::default(),
                transaction: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for ExecuteTransaction { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for ExecuteTransaction { }
    #[automatically_derived]
    impl ::core::clone::Clone for ExecuteTransaction {
        #[inline]
        fn clone(&self) -> ExecuteTransaction {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for ExecuteTransaction {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.multisig,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.multisig_signer,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.transaction,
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
pub mod __cpi_client_accounts_execute_transaction {
    use super::*;
    #[doc =
    " Generated CPI struct of the accounts for [`ExecuteTransaction`]."]
    pub struct ExecuteTransaction<'info> {
        pub multisig: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub multisig_signer: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub transaction: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for ExecuteTransaction<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "ExecuteTransaction", "multisig", &self.multisig,
                "multisig_signer", &self.multisig_signer, "transaction",
                &&self.transaction)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for ExecuteTransaction<'info> {
        #[inline]
        fn clone(&self) -> ExecuteTransaction<'info> {
            ExecuteTransaction {
                multisig: ::core::clone::Clone::clone(&self.multisig),
                multisig_signer: ::core::clone::Clone::clone(&self.multisig_signer),
                transaction: ::core::clone::Clone::clone(&self.transaction),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for ExecuteTransaction<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.multisig),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.multisig_signer),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.transaction),
                    false));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for
        ExecuteTransaction<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.multisig_signer));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.transaction));
            account_infos
        }
    }
}
pub struct Multisig {
    owners: Vec<Pubkey>,
    threshold: u64,
    nonce: u8,
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::ser::BorshSerialize for Multisig {
    fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
        writer: &mut __W)
        ->
            ::core::result::Result<(),
            anchor_lang::prelude::borsh::io::Error> {
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.owners,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.threshold,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.nonce,
                writer)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::de::BorshDeserialize for Multisig {
    fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
            &mut __R)
        ->
            ::core::result::Result<Self,
            anchor_lang::prelude::borsh::io::Error> {
        Ok(Self {
                owners: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                threshold: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                nonce: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
#[automatically_derived]
impl ::core::clone::Clone for Multisig {
    #[inline]
    fn clone(&self) -> Multisig {
        Multisig {
            owners: ::core::clone::Clone::clone(&self.owners),
            threshold: ::core::clone::Clone::clone(&self.threshold),
            nonce: ::core::clone::Clone::clone(&self.nonce),
        }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Multisig {
    fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
        -> anchor_lang::Result<()> {
        if writer.write_all(Multisig::DISCRIMINATOR).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        if AnchorSerialize::serialize(self, writer).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Multisig {
    fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
        if buf.len() < Multisig::DISCRIMINATOR.len() {
            return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..Multisig::DISCRIMINATOR.len()];
        if Multisig::DISCRIMINATOR != given_disc {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "src/lib.rs",
                                            line: 215u32,
                                        })),
                                compared_values: None,
                            }).with_account_name("Multisig"));
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> anchor_lang::Result<Self> {
        let mut data: &[u8] = &buf[Multisig::DISCRIMINATOR.len()..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Multisig {
    const DISCRIMINATOR: &'static [u8] =
        &[224, 116, 121, 186, 68, 161, 79, 236];
}
#[automatically_derived]
impl anchor_lang::Owner for Multisig {
    fn owner() -> Pubkey { { crate::ID } }
}
pub struct Transaction {
    multisig: Pubkey,
    program_id: Pubkey,
    accounts: Vec<TransactionAccount>,
    data: Vec<u8>,
    signers: Vec<bool>,
    did_execute: bool,
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::ser::BorshSerialize for Transaction {
    fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
        writer: &mut __W)
        ->
            ::core::result::Result<(),
            anchor_lang::prelude::borsh::io::Error> {
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.multisig,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.program_id,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.accounts,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.data,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.signers,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.did_execute,
                writer)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::de::BorshDeserialize for Transaction {
    fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
            &mut __R)
        ->
            ::core::result::Result<Self,
            anchor_lang::prelude::borsh::io::Error> {
        Ok(Self {
                multisig: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                program_id: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                accounts: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                data: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                signers: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                did_execute: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
#[automatically_derived]
impl ::core::clone::Clone for Transaction {
    #[inline]
    fn clone(&self) -> Transaction {
        Transaction {
            multisig: ::core::clone::Clone::clone(&self.multisig),
            program_id: ::core::clone::Clone::clone(&self.program_id),
            accounts: ::core::clone::Clone::clone(&self.accounts),
            data: ::core::clone::Clone::clone(&self.data),
            signers: ::core::clone::Clone::clone(&self.signers),
            did_execute: ::core::clone::Clone::clone(&self.did_execute),
        }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Transaction {
    fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
        -> anchor_lang::Result<()> {
        if writer.write_all(Transaction::DISCRIMINATOR).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        if AnchorSerialize::serialize(self, writer).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Transaction {
    fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
        if buf.len() < Transaction::DISCRIMINATOR.len() {
            return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..Transaction::DISCRIMINATOR.len()];
        if Transaction::DISCRIMINATOR != given_disc {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "src/lib.rs",
                                            line: 222u32,
                                        })),
                                compared_values: None,
                            }).with_account_name("Transaction"));
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> anchor_lang::Result<Self> {
        let mut data: &[u8] = &buf[Transaction::DISCRIMINATOR.len()..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Transaction {
    const DISCRIMINATOR: &'static [u8] =
        &[11, 24, 174, 129, 203, 117, 242, 23];
}
#[automatically_derived]
impl anchor_lang::Owner for Transaction {
    fn owner() -> Pubkey { { crate::ID } }
}
impl From<&Transaction> for Instruction {
    fn from(tx: &Transaction) -> Instruction {
        Instruction {
            program_id: tx.program_id,
            accounts: tx.accounts.clone().into_iter().map(Into::into).collect(),
            data: tx.data.clone(),
        }
    }
}
pub struct TransactionAccount {
    pubkey: Pubkey,
    is_signer: bool,
    is_writable: bool,
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::ser::BorshSerialize for TransactionAccount {
    fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
        writer: &mut __W)
        ->
            ::core::result::Result<(),
            anchor_lang::prelude::borsh::io::Error> {
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.pubkey,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.is_signer,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.is_writable,
                writer)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::de::BorshDeserialize for TransactionAccount
    {
    fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
            &mut __R)
        ->
            ::core::result::Result<Self,
            anchor_lang::prelude::borsh::io::Error> {
        Ok(Self {
                pubkey: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                is_signer: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                is_writable: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
#[automatically_derived]
impl ::core::clone::Clone for TransactionAccount {
    #[inline]
    fn clone(&self) -> TransactionAccount {
        TransactionAccount {
            pubkey: ::core::clone::Clone::clone(&self.pubkey),
            is_signer: ::core::clone::Clone::clone(&self.is_signer),
            is_writable: ::core::clone::Clone::clone(&self.is_writable),
        }
    }
}
impl From<TransactionAccount> for AccountMeta {
    fn from(account: TransactionAccount) -> AccountMeta {
        match account.is_writable {
            false =>
                AccountMeta::new_readonly(account.pubkey, account.is_signer),
            true => AccountMeta::new(account.pubkey, account.is_signer),
        }
    }
}
#[repr(u32)]
pub enum ErrorCode {
    InvalidOwner,
    NotEnoughSigners,
    TransactionAlreadySigned,
    Overflow,
    UnableToDelete,
    AlreadyExecuted,
    InvalidThreshold,
}
#[automatically_derived]
impl ::core::fmt::Debug for ErrorCode {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f,
            match self {
                ErrorCode::InvalidOwner => "InvalidOwner",
                ErrorCode::NotEnoughSigners => "NotEnoughSigners",
                ErrorCode::TransactionAlreadySigned =>
                    "TransactionAlreadySigned",
                ErrorCode::Overflow => "Overflow",
                ErrorCode::UnableToDelete => "UnableToDelete",
                ErrorCode::AlreadyExecuted => "AlreadyExecuted",
                ErrorCode::InvalidThreshold => "InvalidThreshold",
            })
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
            ErrorCode::InvalidOwner => "InvalidOwner".to_string(),
            ErrorCode::NotEnoughSigners => "NotEnoughSigners".to_string(),
            ErrorCode::TransactionAlreadySigned =>
                "TransactionAlreadySigned".to_string(),
            ErrorCode::Overflow => "Overflow".to_string(),
            ErrorCode::UnableToDelete => "UnableToDelete".to_string(),
            ErrorCode::AlreadyExecuted => "AlreadyExecuted".to_string(),
            ErrorCode::InvalidThreshold => "InvalidThreshold".to_string(),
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
            ErrorCode::InvalidOwner =>
                fmt.write_fmt(format_args!("The given owner is not part of this multisig.")),
            ErrorCode::NotEnoughSigners =>
                fmt.write_fmt(format_args!("Not enough owners signed this transaction.")),
            ErrorCode::TransactionAlreadySigned =>
                fmt.write_fmt(format_args!("Cannot delete a transaction that has been signed by an owner.")),
            ErrorCode::Overflow =>
                fmt.write_fmt(format_args!("Overflow when adding.")),
            ErrorCode::UnableToDelete =>
                fmt.write_fmt(format_args!("Cannot delete a transaction the owner did not create.")),
            ErrorCode::AlreadyExecuted =>
                fmt.write_fmt(format_args!("The given transaction has already been executed.")),
            ErrorCode::InvalidThreshold =>
                fmt.write_fmt(format_args!("Threshold must be less than or equal to the number of owners.")),
        }
    }
}

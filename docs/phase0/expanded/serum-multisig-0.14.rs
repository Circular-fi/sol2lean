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
//! the `execute_transaction`, once enough (i.e. `threhsold`) of the owners have
//! signed.
extern crate std;
#[prelude_import]
use std::prelude::rust_2018::*;

use anchor_lang::prelude::*;
use anchor_lang::solana_program;
use anchor_lang::solana_program::instruction::Instruction;
use std::convert::Into;

use serum_multisig::*;

// Initializes a new multisig account with a set of owners and a threshold.

// Creates a new transaction account, automatically signed by the creator,
// which must be one of the owners of the multisig.




// Approves a transaction on behalf of an owner of the multisig.



// Set owners and threshold at once.

// Sets the owners field on the multisig. The only way this can be invoked
// is via a recursive call from execute_transaction -> set_owners.




// Changes the execution threshold of the multisig. The only way this can be
// invoked is via a recursive call from execute_transaction ->
// change_threshold.

// Executes the given transaction if threshold owners have signed it.
// Has this been executed already?

// Do we have enough signers.

// Execute the transaction signed by the multisig.

// Burn the transaction to ensure one time use.



// One of the owners. Checked in the handler.

// One of the multisig owners. Checked in the handler.




// The multisig account this transaction belongs to.
// Target program to execute against.
// Accounts requried for the transaction.
// Instruction data for the transaction.
// signers[index] is true iff multisig.owners[index] signed the transaction.
// Boolean ensuring one time execution.
// Owner set sequence number.





/// # Safety
#[no_mangle]
pub unsafe extern "C" fn entrypoint(input: *mut u8) -> u64 {
    let (program_id, accounts, instruction_data) =
        unsafe { ::solana_program::entrypoint::deserialize(input) };
    match entry(&program_id, &accounts, &instruction_data) {
        Ok(()) => ::solana_program::entrypoint::SUCCESS,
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
#[doc = r" These methods fall into one of three categories, each of which"]
#[doc = r#" can be considered a different "namespace" of the program."#]
#[doc = r""]
#[doc = r" 1) Global methods - regular methods inside of the `#[program]`."]
#[doc = r" 2) State methods - associated methods inside a `#[state]` struct."]
#[doc = r" 3) Interface methods - methods inside a strait struct's"]
#[doc = r"    implementation of an `#[interface]` trait."]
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
#[doc =
r" * Strip method identifier off the first 8 bytes of the instruction"]
#[doc = r"   data and invoke the identified method. The method identifier"]
#[doc =
r"   is a variant of sighash. See docs.rs for `anchor_lang` for details."]
#[doc = r" * If the method identifier is an IDL identifier, execute the IDL"]
#[doc = r"   instructions, which are a special set of hardcoded instructions"]
#[doc = r"   baked into every Anchor program. Then exit."]
#[doc = r" * Otherwise, the method identifier is for a user defined"]
#[doc = r"   instruction, i.e., one of the methods in the user defined"]
#[doc = r"   `#[program]` module. Perform method dispatch, i.e., execute the"]
#[doc = r"   big match statement mapping method identifier to method handler"]
#[doc = r"   wrapper."]
#[doc = r" * Run the method handler wrapper. This wraps the code the user"]
#[doc = r"   actually wrote, deserializing the accounts, constructing the"]
#[doc = r"   context, invoking the user's code, and finally running the exit"]
#[doc = r"   routine, which typically persists account changes."]
#[doc = r""]
#[doc = r" The `entry` function here, defines the standard entry to a Solana"]
#[doc = r" program, where execution begins."]
pub fn entry(program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8])
    -> ProgramResult {
    if data.len() < 8 {
        return Err(anchor_lang::__private::ErrorCode::InstructionMissing.into());
    }
    dispatch(program_id, accounts,
            data).map_err(|e|
            { ::solana_program::log::sol_log(&e.to_string()); e })
}
#[doc = r" Performs method dispatch."]
#[doc = r""]
#[doc =
r" Each method in an anchor program is uniquely defined by a namespace"]
#[doc = r" and a rust identifier (i.e., the name given to the method). These"]
#[doc = r" two pieces can be combined to creater a method identifier,"]
#[doc = r" specifically, Anchor uses"]
#[doc = r""]
#[doc = r#" Sha256("<namespace>::<rust-identifier>")[..8],"#]
#[doc = r""]
#[doc =
r#" where the namespace can be one of three types. 1) "global" for a"#]
#[doc = r#" regular instruction, 2) "state" for a state struct instruction"#]
#[doc = r" handler and 3) a trait namespace (used in combination with the"]
#[doc =
r" `#[interface]` attribute), which is defined by the trait name, e.."]
#[doc = r" `MyTrait`."]
#[doc = r""]
#[doc = r" With this 8 byte identifier, Anchor performs method dispatch,"]
#[doc = r" matching the given 8 byte identifier to the associated method"]
#[doc =
r" handler, which leads to user defined code being eventually invoked."]
fn dispatch(program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8])
    -> ProgramResult {
    let mut ix_data: &[u8] = data;
    let sighash: [u8; 8] =
        {
            let mut sighash: [u8; 8] = [0; 8];
            sighash.copy_from_slice(&ix_data[..8]);
            ix_data = &ix_data[8..];
            sighash
        };
    if true {
        if sighash == anchor_lang::idl::IDL_IX_TAG.to_le_bytes() {
            return __private::__idl::__idl_dispatch(program_id, accounts,
                    &ix_data);
        }
    }
    match sighash {
        [148, 146, 240, 10, 226, 215, 167, 174] => {
            __private::__global::create_multisig(program_id, accounts,
                ix_data)
        }
        [227, 193, 53, 239, 55, 126, 112, 105] => {
            __private::__global::create_transaction(program_id, accounts,
                ix_data)
        }
        [69, 74, 217, 36, 115, 117, 97, 76] => {
            __private::__global::approve(program_id, accounts, ix_data)
        }
        [55, 144, 74, 245, 249, 230, 14, 53] => {
            __private::__global::set_owners_and_change_threshold(program_id,
                accounts, ix_data)
        }
        [134, 145, 42, 122, 94, 64, 76, 218] => {
            __private::__global::set_owners(program_id, accounts, ix_data)
        }
        [146, 151, 213, 63, 121, 79, 9, 29] => {
            __private::__global::change_threshold(program_id, accounts,
                ix_data)
        }
        [231, 173, 49, 91, 235, 24, 68, 19] => {
            __private::__global::execute_transaction(program_id, accounts,
                ix_data)
        }
        _ => {
            Err(anchor_lang::__private::ErrorCode::InstructionFallbackNotFound.into())
        }
    }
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
        pub fn __idl_dispatch(program_id: &Pubkey, accounts: &[AccountInfo],
            idl_ix_data: &[u8]) -> ProgramResult {
            let mut accounts = accounts;
            let mut data: &[u8] = idl_ix_data;
            let ix =
                anchor_lang::idl::IdlInstruction::deserialize(&mut data).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            match ix {
                anchor_lang::idl::IdlInstruction::Create { data_len } => {
                    let mut accounts =
                        anchor_lang::idl::IdlCreateAccounts::try_accounts(program_id,
                                &mut accounts, &[])?;
                    __idl_create_account(program_id, &mut accounts, data_len)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::CreateBuffer => {
                    let mut accounts =
                        anchor_lang::idl::IdlCreateBuffer::try_accounts(program_id,
                                &mut accounts, &[])?;
                    __idl_create_buffer(program_id, &mut accounts)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::Write { data } => {
                    let mut accounts =
                        anchor_lang::idl::IdlAccounts::try_accounts(program_id,
                                &mut accounts, &[])?;
                    __idl_write(program_id, &mut accounts, data)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::SetAuthority { new_authority
                    } => {
                    let mut accounts =
                        anchor_lang::idl::IdlAccounts::try_accounts(program_id,
                                &mut accounts, &[])?;
                    __idl_set_authority(program_id, &mut accounts,
                            new_authority)?;
                    accounts.exit(program_id)?;
                }
                anchor_lang::idl::IdlInstruction::SetBuffer => {
                    let mut accounts =
                        anchor_lang::idl::IdlSetBuffer::try_accounts(program_id,
                                &mut accounts, &[])?;
                    __idl_set_buffer(program_id, &mut accounts)?;
                    accounts.exit(program_id)?;
                }
            }
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_create_account(program_id: &Pubkey,
            accounts: &mut anchor_lang::idl::IdlCreateAccounts, data_len: u64)
            -> ProgramResult {
            if program_id != accounts.program.key {
                return Err(anchor_lang::__private::ErrorCode::IdlInstructionInvalidProgram.into());
            }
            let from = accounts.from.key;
            let (base, nonce) = Pubkey::find_program_address(&[], program_id);
            let seed = anchor_lang::idl::IdlAccount::seed();
            let owner = accounts.program.key;
            let to = Pubkey::create_with_seed(&base, seed, owner).unwrap();
            let space = 8 + 32 + 4 + data_len as usize;
            let rent = Rent::get()?;
            let lamports = rent.minimum_balance(space);
            let seeds = &[&[nonce][..]];
            let ix =
                anchor_lang::solana_program::system_instruction::create_account_with_seed(from,
                    &to, &base, seed, lamports, space as u64, owner);
            anchor_lang::solana_program::program::invoke_signed(&ix,
                    &[accounts.from.clone(), accounts.to.clone(),
                                accounts.base.clone(), accounts.system_program.clone()],
                    &[seeds])?;
            let mut idl_account =
                {
                    let mut account_data = accounts.to.try_borrow_data()?;
                    let mut account_data_slice: &[u8] = &account_data;
                    anchor_lang::idl::IdlAccount::try_deserialize_unchecked(&mut account_data_slice)?
                };
            idl_account.authority = *accounts.from.key;
            let mut data = accounts.to.try_borrow_mut_data()?;
            let dst: &mut [u8] = &mut data;
            let mut cursor = std::io::Cursor::new(dst);
            idl_account.try_serialize(&mut cursor)?;
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_create_buffer(program_id: &Pubkey,
            accounts: &mut anchor_lang::idl::IdlCreateBuffer)
            -> ProgramResult {
            let mut buffer = &mut accounts.buffer;
            buffer.authority = *accounts.authority.key;
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_write(program_id: &Pubkey,
            accounts: &mut anchor_lang::idl::IdlAccounts, idl_data: Vec<u8>)
            -> ProgramResult {
            let mut idl = &mut accounts.idl;
            idl.data.extend(idl_data);
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_set_authority(program_id: &Pubkey,
            accounts: &mut anchor_lang::idl::IdlAccounts,
            new_authority: Pubkey) -> ProgramResult {
            accounts.idl.authority = new_authority;
            Ok(())
        }
        #[inline(never)]
        pub fn __idl_set_buffer(program_id: &Pubkey,
            accounts: &mut anchor_lang::idl::IdlSetBuffer) -> ProgramResult {
            accounts.idl.data = accounts.buffer.data.clone();
            Ok(())
        }
    }
    #[doc = r" __state mod defines wrapped handlers for state instructions."]
    pub mod __state {
        use super::*;
    }
    #[doc =
    r" __interface mod defines wrapped handlers for `#[interface]` trait"]
    #[doc = r" implementations."]
    pub mod __interface {
        use super::*;
    }
    #[doc =
    r" __global mod defines wrapped handlers for global instructions."]
    pub mod __global {
        use super::*;
        #[inline(never)]
        pub fn create_multisig(program_id: &Pubkey, accounts: &[AccountInfo],
            ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::CreateMultisig::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::CreateMultisig { owners, threshold, nonce } = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                CreateMultisig::try_accounts(program_id,
                        &mut remaining_accounts, ix_data)?;
            serum_multisig::create_multisig(Context::new(program_id,
                        &mut accounts, remaining_accounts), owners, threshold,
                    nonce)?;
            accounts.exit(program_id)
        }
        #[inline(never)]
        pub fn create_transaction(program_id: &Pubkey,
            accounts: &[AccountInfo], ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::CreateTransaction::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::CreateTransaction { pid, accs, data } = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                CreateTransaction::try_accounts(program_id,
                        &mut remaining_accounts, ix_data)?;
            serum_multisig::create_transaction(Context::new(program_id,
                        &mut accounts, remaining_accounts), pid, accs, data)?;
            accounts.exit(program_id)
        }
        #[inline(never)]
        pub fn approve(program_id: &Pubkey, accounts: &[AccountInfo],
            ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::Approve::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::Approve = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                Approve::try_accounts(program_id, &mut remaining_accounts,
                        ix_data)?;
            serum_multisig::approve(Context::new(program_id, &mut accounts,
                        remaining_accounts))?;
            accounts.exit(program_id)
        }
        #[inline(never)]
        pub fn set_owners_and_change_threshold(program_id: &Pubkey,
            accounts: &[AccountInfo], ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::SetOwnersAndChangeThreshold::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::SetOwnersAndChangeThreshold { owners, threshold
                    } = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                Auth::try_accounts(program_id, &mut remaining_accounts,
                        ix_data)?;
            serum_multisig::set_owners_and_change_threshold(Context::new(program_id,
                        &mut accounts, remaining_accounts), owners, threshold)?;
            accounts.exit(program_id)
        }
        #[inline(never)]
        pub fn set_owners(program_id: &Pubkey, accounts: &[AccountInfo],
            ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::SetOwners::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::SetOwners { owners } = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                Auth::try_accounts(program_id, &mut remaining_accounts,
                        ix_data)?;
            serum_multisig::set_owners(Context::new(program_id, &mut accounts,
                        remaining_accounts), owners)?;
            accounts.exit(program_id)
        }
        #[inline(never)]
        pub fn change_threshold(program_id: &Pubkey, accounts: &[AccountInfo],
            ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::ChangeThreshold::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::ChangeThreshold { threshold } = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                Auth::try_accounts(program_id, &mut remaining_accounts,
                        ix_data)?;
            serum_multisig::change_threshold(Context::new(program_id,
                        &mut accounts, remaining_accounts), threshold)?;
            accounts.exit(program_id)
        }
        #[inline(never)]
        pub fn execute_transaction(program_id: &Pubkey,
            accounts: &[AccountInfo], ix_data: &[u8]) -> ProgramResult {
            let ix =
                instruction::ExecuteTransaction::deserialize(&mut &ix_data[..]).map_err(|_|
                            anchor_lang::__private::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::ExecuteTransaction = ix;
            let mut remaining_accounts: &[AccountInfo] = accounts;
            let mut accounts =
                ExecuteTransaction::try_accounts(program_id,
                        &mut remaining_accounts, ix_data)?;
            serum_multisig::execute_transaction(Context::new(program_id,
                        &mut accounts, remaining_accounts))?;
            accounts.exit(program_id)
        }
    }
}
pub mod serum_multisig {
    use super::*;
    pub fn create_multisig(ctx: Context<CreateMultisig>, owners: Vec<Pubkey>,
        threshold: u64, nonce: u8) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        multisig.owners = owners;
        multisig.threshold = threshold;
        multisig.nonce = nonce;
        multisig.owner_set_seqno = 0;
        Ok(())
    }
    pub fn create_transaction(ctx: Context<CreateTransaction>, pid: Pubkey,
        accs: Vec<TransactionAccount>, data: Vec<u8>) -> Result<()> {
        let owner_index =
            ctx.accounts.multisig.owners.iter().position(|a|
                            a ==
                                ctx.accounts.proposer.key).ok_or(ErrorCode::InvalidOwner)?;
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
        tx.owner_set_seqno = ctx.accounts.multisig.owner_set_seqno;
        Ok(())
    }
    pub fn approve(ctx: Context<Approve>) -> Result<()> {
        let owner_index =
            ctx.accounts.multisig.owners.iter().position(|a|
                            a ==
                                ctx.accounts.owner.key).ok_or(ErrorCode::InvalidOwner)?;
        ctx.accounts.transaction.signers[owner_index] = true;
        Ok(())
    }
    pub fn set_owners_and_change_threshold<'info>(ctx:
            Context<'_, '_, '_, 'info, Auth<'info>>, owners: Vec<Pubkey>,
        threshold: u64) -> Result<()> {
        set_owners(Context::new(ctx.program_id, ctx.accounts,
                    ctx.remaining_accounts), owners)?;
        change_threshold(ctx, threshold)
    }
    pub fn set_owners(ctx: Context<Auth>, owners: Vec<Pubkey>) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        if (owners.len() as u64) < multisig.threshold {
            multisig.threshold = owners.len() as u64;
        }
        multisig.owners = owners;
        multisig.owner_set_seqno += 1;
        Ok(())
    }
    pub fn change_threshold(ctx: Context<Auth>, threshold: u64)
        -> Result<()> {
        if threshold > ctx.accounts.multisig.owners.len() as u64 {
            return Err(ErrorCode::InvalidThreshold.into());
        }
        let multisig = &mut ctx.accounts.multisig;
        multisig.threshold = threshold;
        Ok(())
    }
    pub fn execute_transaction(ctx: Context<ExecuteTransaction>)
        -> Result<()> {
        if ctx.accounts.transaction.did_execute {
            return Err(ErrorCode::AlreadyExecuted.into());
        }
        let sig_count =
            ctx.accounts.transaction.signers.iter().filter(|&did_sign|
                            *did_sign).count() as u64;
        if sig_count < ctx.accounts.multisig.threshold {
            return Err(ErrorCode::NotEnoughSigners.into());
        }
        let mut ix: Instruction = (&*ctx.accounts.transaction).into();
        ix.accounts =
            ix.accounts.iter().map(|acc|
                        {
                            let mut acc = acc.clone();
                            if &acc.pubkey == ctx.accounts.multisig_signer.key {
                                acc.is_signer = true;
                            }
                            acc
                        }).collect();
        let seeds =
            &[ctx.accounts.multisig.to_account_info().key.as_ref(),
                        &[ctx.accounts.multisig.nonce]];
        let signer = &[&seeds[..]];
        let accounts = ctx.remaining_accounts;
        solana_program::program::invoke_signed(&ix, accounts, signer)?;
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
#[doc = r" Anchor instruction data, for example, when speciying"]
#[doc = r" instructions on a client."]
pub mod instruction {
    use super::*;
    #[doc = r" Instruction struct definitions for `#[state]` methods."]
    pub mod state {
        use super::*;
    }
    #[doc = r" Instruction."]
    pub struct CreateMultisig {
        pub owners: Vec<Pubkey>,
        pub threshold: u64,
        pub nonce: u8,
    }
    impl borsh::ser::BorshSerialize for CreateMultisig where
        Vec<Pubkey>: borsh::ser::BorshSerialize,
        u64: borsh::ser::BorshSerialize, u8: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.owners, writer)?;
            borsh::BorshSerialize::serialize(&self.threshold, writer)?;
            borsh::BorshSerialize::serialize(&self.nonce, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for CreateMultisig where
        Vec<Pubkey>: borsh::BorshDeserialize, u64: borsh::BorshDeserialize,
        u8: borsh::BorshDeserialize {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {
                    owners: borsh::BorshDeserialize::deserialize(buf)?,
                    threshold: borsh::BorshDeserialize::deserialize(buf)?,
                    nonce: borsh::BorshDeserialize::deserialize(buf)?,
                })
        }
    }
    impl anchor_lang::InstructionData for CreateMultisig {
        fn data(&self) -> Vec<u8> {
            let mut d = [148, 146, 240, 10, 226, 215, 167, 174].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
    #[doc = r" Instruction."]
    pub struct CreateTransaction {
        pub pid: Pubkey,
        pub accs: Vec<TransactionAccount>,
        pub data: Vec<u8>,
    }
    impl borsh::ser::BorshSerialize for CreateTransaction where
        Pubkey: borsh::ser::BorshSerialize,
        Vec<TransactionAccount>: borsh::ser::BorshSerialize,
        Vec<u8>: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.pid, writer)?;
            borsh::BorshSerialize::serialize(&self.accs, writer)?;
            borsh::BorshSerialize::serialize(&self.data, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for CreateTransaction where
        Pubkey: borsh::BorshDeserialize,
        Vec<TransactionAccount>: borsh::BorshDeserialize,
        Vec<u8>: borsh::BorshDeserialize {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {
                    pid: borsh::BorshDeserialize::deserialize(buf)?,
                    accs: borsh::BorshDeserialize::deserialize(buf)?,
                    data: borsh::BorshDeserialize::deserialize(buf)?,
                })
        }
    }
    impl anchor_lang::InstructionData for CreateTransaction {
        fn data(&self) -> Vec<u8> {
            let mut d = [227, 193, 53, 239, 55, 126, 112, 105].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
    #[doc = r" Instruction."]
    pub struct Approve;
    impl borsh::ser::BorshSerialize for Approve {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for Approve {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {})
        }
    }
    impl anchor_lang::InstructionData for Approve {
        fn data(&self) -> Vec<u8> {
            let mut d = [69, 74, 217, 36, 115, 117, 97, 76].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
    #[doc = r" Instruction."]
    pub struct SetOwnersAndChangeThreshold {
        pub owners: Vec<Pubkey>,
        pub threshold: u64,
    }
    impl borsh::ser::BorshSerialize for SetOwnersAndChangeThreshold where
        Vec<Pubkey>: borsh::ser::BorshSerialize,
        u64: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.owners, writer)?;
            borsh::BorshSerialize::serialize(&self.threshold, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for SetOwnersAndChangeThreshold where
        Vec<Pubkey>: borsh::BorshDeserialize, u64: borsh::BorshDeserialize {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {
                    owners: borsh::BorshDeserialize::deserialize(buf)?,
                    threshold: borsh::BorshDeserialize::deserialize(buf)?,
                })
        }
    }
    impl anchor_lang::InstructionData for SetOwnersAndChangeThreshold {
        fn data(&self) -> Vec<u8> {
            let mut d = [55, 144, 74, 245, 249, 230, 14, 53].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
    #[doc = r" Instruction."]
    pub struct SetOwners {
        pub owners: Vec<Pubkey>,
    }
    impl borsh::ser::BorshSerialize for SetOwners where
        Vec<Pubkey>: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.owners, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for SetOwners where
        Vec<Pubkey>: borsh::BorshDeserialize {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self { owners: borsh::BorshDeserialize::deserialize(buf)? })
        }
    }
    impl anchor_lang::InstructionData for SetOwners {
        fn data(&self) -> Vec<u8> {
            let mut d = [134, 145, 42, 122, 94, 64, 76, 218].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
    #[doc = r" Instruction."]
    pub struct ChangeThreshold {
        pub threshold: u64,
    }
    impl borsh::ser::BorshSerialize for ChangeThreshold where
        u64: borsh::ser::BorshSerialize {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.threshold, writer)?;
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for ChangeThreshold where
        u64: borsh::BorshDeserialize {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self { threshold: borsh::BorshDeserialize::deserialize(buf)? })
        }
    }
    impl anchor_lang::InstructionData for ChangeThreshold {
        fn data(&self) -> Vec<u8> {
            let mut d = [146, 151, 213, 63, 121, 79, 9, 29].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
    #[doc = r" Instruction."]
    pub struct ExecuteTransaction;
    impl borsh::ser::BorshSerialize for ExecuteTransaction {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            Ok(())
        }
    }
    impl borsh::de::BorshDeserialize for ExecuteTransaction {
        fn deserialize(buf: &mut &[u8])
            -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
            Ok(Self {})
        }
    }
    impl anchor_lang::InstructionData for ExecuteTransaction {
        fn data(&self) -> Vec<u8> {
            let mut d = [231, 173, 49, 91, 235, 24, 68, 19].to_vec();
            d.append(&mut self.try_to_vec().expect("Should always serialize"));
            d
        }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_create_multisig::*;
    pub use crate::__client_accounts_approve::*;
    pub use crate::__client_accounts_create_transaction::*;
    pub use crate::__client_accounts_auth::*;
    pub use crate::__client_accounts_execute_transaction::*;
}
pub struct CreateMultisig<'info> {
    #[account(zero)]
    multisig: ProgramAccount<'info, Multisig>,
    rent: Sysvar<'info, Rent>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info> for CreateMultisig<'info> where
    'info: 'info {
    #[inline(never)]
    fn try_accounts(program_id: &anchor_lang::solana_program::pubkey::Pubkey,
        accounts:
            &mut &[anchor_lang::solana_program::account_info::AccountInfo<'info>],
        ix_data: &[u8])
        ->
            std::result::Result<Self,
            anchor_lang::solana_program::program_error::ProgramError> {
        let multisig = &accounts[0];
        *accounts = &accounts[1..];
        let rent: Sysvar<Rent> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let __anchor_rent = Rent::get()?;
        let multisig: anchor_lang::ProgramAccount<Multisig> =
            {
                let mut __data: &[u8] = &multisig.try_borrow_data()?;
                let mut __disc_bytes = [0u8; 8];
                __disc_bytes.copy_from_slice(&__data[..8]);
                let __discriminator = u64::from_le_bytes(__disc_bytes);
                if __discriminator != 0 {
                    return Err(anchor_lang::__private::ErrorCode::ConstraintZero.into());
                }
                anchor_lang::ProgramAccount::try_from_unchecked(program_id,
                        &multisig)?
            };
        if !multisig.to_account_info().is_writable {
            return Err(anchor_lang::__private::ErrorCode::ConstraintMut.into());
        }
        if !__anchor_rent.is_exempt(multisig.to_account_info().lamports(),
                    multisig.to_account_info().try_data_len()?) {
            return Err(anchor_lang::__private::ErrorCode::ConstraintRentExempt.into());
        }
        Ok(CreateMultisig { multisig, rent })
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
        account_infos.extend(self.rent.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for CreateMultisig<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.multisig.to_account_metas(None));
        account_metas.extend(self.rent.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for CreateMultisig<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::solana_program::entrypoint::ProgramResult {
        anchor_lang::AccountsExit::exit(&self.multisig, program_id)?;
        Ok(())
    }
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
pub(crate) mod __client_accounts_create_multisig {
    use super::*;
    use anchor_lang::prelude::borsh;
    pub struct CreateMultisig {
        pub multisig: anchor_lang::solana_program::pubkey::Pubkey,
        pub rent: anchor_lang::solana_program::pubkey::Pubkey,
    }
    impl borsh::ser::BorshSerialize for CreateMultisig where
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.multisig, writer)?;
            borsh::BorshSerialize::serialize(&self.rent, writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for CreateMultisig {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.multisig,
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.rent,
                    false));
            account_metas
        }
    }
}
pub struct CreateTransaction<'info> {
    multisig: ProgramAccount<'info, Multisig>,
    #[account(zero)]
    transaction: ProgramAccount<'info, Transaction>,
    #[account(signer)]
    proposer: AccountInfo<'info>,
    rent: Sysvar<'info, Rent>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info> for CreateTransaction<'info> where
    'info: 'info {
    #[inline(never)]
    fn try_accounts(program_id: &anchor_lang::solana_program::pubkey::Pubkey,
        accounts:
            &mut &[anchor_lang::solana_program::account_info::AccountInfo<'info>],
        ix_data: &[u8])
        ->
            std::result::Result<Self,
            anchor_lang::solana_program::program_error::ProgramError> {
        let multisig: ProgramAccount<Multisig> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let transaction = &accounts[0];
        *accounts = &accounts[1..];
        let proposer: AccountInfo =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let rent: Sysvar<Rent> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let __anchor_rent = Rent::get()?;
        let transaction: anchor_lang::ProgramAccount<Transaction> =
            {
                let mut __data: &[u8] = &transaction.try_borrow_data()?;
                let mut __disc_bytes = [0u8; 8];
                __disc_bytes.copy_from_slice(&__data[..8]);
                let __discriminator = u64::from_le_bytes(__disc_bytes);
                if __discriminator != 0 {
                    return Err(anchor_lang::__private::ErrorCode::ConstraintZero.into());
                }
                anchor_lang::ProgramAccount::try_from_unchecked(program_id,
                        &transaction)?
            };
        if !transaction.to_account_info().is_writable {
            return Err(anchor_lang::__private::ErrorCode::ConstraintMut.into());
        }
        if !__anchor_rent.is_exempt(transaction.to_account_info().lamports(),
                    transaction.to_account_info().try_data_len()?) {
            return Err(anchor_lang::__private::ErrorCode::ConstraintRentExempt.into());
        }
        if true {
            if !proposer.to_account_info().is_signer {
                return Err(anchor_lang::__private::ErrorCode::ConstraintSigner.into());
            }
        }
        Ok(CreateTransaction { multisig, transaction, proposer, rent })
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
        account_infos.extend(self.rent.to_account_infos());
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
        account_metas.extend(self.proposer.to_account_metas(Some(true)));
        account_metas.extend(self.rent.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for CreateTransaction<'info>
    where 'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::solana_program::entrypoint::ProgramResult {
        anchor_lang::AccountsExit::exit(&self.transaction, program_id)?;
        Ok(())
    }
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
pub(crate) mod __client_accounts_create_transaction {
    use super::*;
    use anchor_lang::prelude::borsh;
    pub struct CreateTransaction {
        pub multisig: anchor_lang::solana_program::pubkey::Pubkey,
        pub transaction: anchor_lang::solana_program::pubkey::Pubkey,
        pub proposer: anchor_lang::solana_program::pubkey::Pubkey,
        pub rent: anchor_lang::solana_program::pubkey::Pubkey,
    }
    impl borsh::ser::BorshSerialize for CreateTransaction where
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.multisig, writer)?;
            borsh::BorshSerialize::serialize(&self.transaction, writer)?;
            borsh::BorshSerialize::serialize(&self.proposer, writer)?;
            borsh::BorshSerialize::serialize(&self.rent, writer)?;
            Ok(())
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
                    true));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(self.rent,
                    false));
            account_metas
        }
    }
}
pub struct Approve<'info> {
    #[account(constraint = multisig.owner_set_seqno ==
    transaction.owner_set_seqno)]
    multisig: ProgramAccount<'info, Multisig>,
    #[account(mut, has_one = multisig)]
    transaction: ProgramAccount<'info, Transaction>,
    #[account(signer)]
    owner: AccountInfo<'info>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info> for Approve<'info> where 'info: 'info
    {
    #[inline(never)]
    fn try_accounts(program_id: &anchor_lang::solana_program::pubkey::Pubkey,
        accounts:
            &mut &[anchor_lang::solana_program::account_info::AccountInfo<'info>],
        ix_data: &[u8])
        ->
            std::result::Result<Self,
            anchor_lang::solana_program::program_error::ProgramError> {
        let multisig: ProgramAccount<Multisig> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let transaction: ProgramAccount<Transaction> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let owner: AccountInfo =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        if !(multisig.owner_set_seqno == transaction.owner_set_seqno) {
            return Err(anchor_lang::__private::ErrorCode::ConstraintRaw.into());
        }
        if !transaction.to_account_info().is_writable {
            return Err(anchor_lang::__private::ErrorCode::ConstraintMut.into());
        }
        if &transaction.multisig != multisig.to_account_info().key {
            return Err(anchor_lang::__private::ErrorCode::ConstraintHasOne.into());
        }
        if true {
            if !owner.to_account_info().is_signer {
                return Err(anchor_lang::__private::ErrorCode::ConstraintSigner.into());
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
        account_metas.extend(self.owner.to_account_metas(Some(true)));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for Approve<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::solana_program::entrypoint::ProgramResult {
        anchor_lang::AccountsExit::exit(&self.transaction, program_id)?;
        Ok(())
    }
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
pub(crate) mod __client_accounts_approve {
    use super::*;
    use anchor_lang::prelude::borsh;
    pub struct Approve {
        pub multisig: anchor_lang::solana_program::pubkey::Pubkey,
        pub transaction: anchor_lang::solana_program::pubkey::Pubkey,
        pub owner: anchor_lang::solana_program::pubkey::Pubkey,
    }
    impl borsh::ser::BorshSerialize for Approve where
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.multisig, writer)?;
            borsh::BorshSerialize::serialize(&self.transaction, writer)?;
            borsh::BorshSerialize::serialize(&self.owner, writer)?;
            Ok(())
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
                    true));
            account_metas
        }
    }
}
pub struct Auth<'info> {
    #[account(mut)]
    multisig: ProgramAccount<'info, Multisig>,
    #[account(signer, seeds = [multisig.to_account_info().key.as_ref()], bump
    = multisig.nonce,)]
    multisig_signer: AccountInfo<'info>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info> for Auth<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(program_id: &anchor_lang::solana_program::pubkey::Pubkey,
        accounts:
            &mut &[anchor_lang::solana_program::account_info::AccountInfo<'info>],
        ix_data: &[u8])
        ->
            std::result::Result<Self,
            anchor_lang::solana_program::program_error::ProgramError> {
        let multisig: ProgramAccount<Multisig> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let multisig_signer: AccountInfo =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        if !multisig.to_account_info().is_writable {
            return Err(anchor_lang::__private::ErrorCode::ConstraintMut.into());
        }
        let __program_signer =
            Pubkey::create_program_address(&[multisig.to_account_info().key.as_ref(),
                                        &[multisig.nonce]][..],
                        program_id).map_err(|_|
                        anchor_lang::__private::ErrorCode::ConstraintSeeds)?;
        if multisig_signer.to_account_info().key != &__program_signer {
            return Err(anchor_lang::__private::ErrorCode::ConstraintSeeds.into());
        }
        if true {
            if !multisig_signer.to_account_info().is_signer {
                return Err(anchor_lang::__private::ErrorCode::ConstraintSigner.into());
            }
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
        -> anchor_lang::solana_program::entrypoint::ProgramResult {
        anchor_lang::AccountsExit::exit(&self.multisig, program_id)?;
        Ok(())
    }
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
pub(crate) mod __client_accounts_auth {
    use super::*;
    use anchor_lang::prelude::borsh;
    pub struct Auth {
        pub multisig: anchor_lang::solana_program::pubkey::Pubkey,
        pub multisig_signer: anchor_lang::solana_program::pubkey::Pubkey,
    }
    impl borsh::ser::BorshSerialize for Auth where
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.multisig, writer)?;
            borsh::BorshSerialize::serialize(&self.multisig_signer, writer)?;
            Ok(())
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
                    true));
            account_metas
        }
    }
}
pub struct ExecuteTransaction<'info> {
    #[account(constraint = multisig.owner_set_seqno ==
    transaction.owner_set_seqno)]
    multisig: ProgramAccount<'info, Multisig>,
    #[account(seeds = [multisig.to_account_info().key.as_ref()], bump =
    multisig.nonce,)]
    multisig_signer: AccountInfo<'info>,
    #[account(mut, has_one = multisig)]
    transaction: ProgramAccount<'info, Transaction>,
}
#[automatically_derived]
impl<'info> anchor_lang::Accounts<'info> for ExecuteTransaction<'info> where
    'info: 'info {
    #[inline(never)]
    fn try_accounts(program_id: &anchor_lang::solana_program::pubkey::Pubkey,
        accounts:
            &mut &[anchor_lang::solana_program::account_info::AccountInfo<'info>],
        ix_data: &[u8])
        ->
            std::result::Result<Self,
            anchor_lang::solana_program::program_error::ProgramError> {
        let multisig: ProgramAccount<Multisig> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let multisig_signer: AccountInfo =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        let transaction: ProgramAccount<Transaction> =
            anchor_lang::Accounts::try_accounts(program_id, accounts,
                    ix_data)?;
        if !(multisig.owner_set_seqno == transaction.owner_set_seqno) {
            return Err(anchor_lang::__private::ErrorCode::ConstraintRaw.into());
        }
        let __program_signer =
            Pubkey::create_program_address(&[multisig.to_account_info().key.as_ref(),
                                        &[multisig.nonce]][..],
                        program_id).map_err(|_|
                        anchor_lang::__private::ErrorCode::ConstraintSeeds)?;
        if multisig_signer.to_account_info().key != &__program_signer {
            return Err(anchor_lang::__private::ErrorCode::ConstraintSeeds.into());
        }
        if !transaction.to_account_info().is_writable {
            return Err(anchor_lang::__private::ErrorCode::ConstraintMut.into());
        }
        if &transaction.multisig != multisig.to_account_info().key {
            return Err(anchor_lang::__private::ErrorCode::ConstraintHasOne.into());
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
        -> anchor_lang::solana_program::entrypoint::ProgramResult {
        anchor_lang::AccountsExit::exit(&self.transaction, program_id)?;
        Ok(())
    }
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
pub(crate) mod __client_accounts_execute_transaction {
    use super::*;
    use anchor_lang::prelude::borsh;
    pub struct ExecuteTransaction {
        pub multisig: anchor_lang::solana_program::pubkey::Pubkey,
        pub multisig_signer: anchor_lang::solana_program::pubkey::Pubkey,
        pub transaction: anchor_lang::solana_program::pubkey::Pubkey,
    }
    impl borsh::ser::BorshSerialize for ExecuteTransaction where
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize,
        anchor_lang::solana_program::pubkey::Pubkey: borsh::ser::BorshSerialize
        {
        fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
            -> ::core::result::Result<(), borsh::maybestd::io::Error> {
            borsh::BorshSerialize::serialize(&self.multisig, writer)?;
            borsh::BorshSerialize::serialize(&self.multisig_signer, writer)?;
            borsh::BorshSerialize::serialize(&self.transaction, writer)?;
            Ok(())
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
pub struct Multisig {
    pub owners: Vec<Pubkey>,
    pub threshold: u64,
    pub nonce: u8,
    pub owner_set_seqno: u32,
}
impl borsh::ser::BorshSerialize for Multisig where
    Vec<Pubkey>: borsh::ser::BorshSerialize, u64: borsh::ser::BorshSerialize,
    u8: borsh::ser::BorshSerialize, u32: borsh::ser::BorshSerialize {
    fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
        -> ::core::result::Result<(), borsh::maybestd::io::Error> {
        borsh::BorshSerialize::serialize(&self.owners, writer)?;
        borsh::BorshSerialize::serialize(&self.threshold, writer)?;
        borsh::BorshSerialize::serialize(&self.nonce, writer)?;
        borsh::BorshSerialize::serialize(&self.owner_set_seqno, writer)?;
        Ok(())
    }
}
impl borsh::de::BorshDeserialize for Multisig where
    Vec<Pubkey>: borsh::BorshDeserialize, u64: borsh::BorshDeserialize,
    u8: borsh::BorshDeserialize, u32: borsh::BorshDeserialize {
    fn deserialize(buf: &mut &[u8])
        -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
        Ok(Self {
                owners: borsh::BorshDeserialize::deserialize(buf)?,
                threshold: borsh::BorshDeserialize::deserialize(buf)?,
                nonce: borsh::BorshDeserialize::deserialize(buf)?,
                owner_set_seqno: borsh::BorshDeserialize::deserialize(buf)?,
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
            owner_set_seqno: ::core::clone::Clone::clone(&self.owner_set_seqno),
        }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Multisig {
    fn try_serialize<W: std::io::Write>(&self, writer: &mut W)
        -> std::result::Result<(), ProgramError> {
        writer.write_all(&[224, 116, 121, 186, 68, 161, 79,
                                236]).map_err(|_|
                    anchor_lang::__private::ErrorCode::AccountDidNotSerialize)?;
        AnchorSerialize::serialize(self,
                    writer).map_err(|_|
                    anchor_lang::__private::ErrorCode::AccountDidNotSerialize)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Multisig {
    fn try_deserialize(buf: &mut &[u8])
        -> std::result::Result<Self, ProgramError> {
        if buf.len() < [224, 116, 121, 186, 68, 161, 79, 236].len() {
            return Err(anchor_lang::__private::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..8];
        if &[224, 116, 121, 186, 68, 161, 79, 236] != given_disc {
            return Err(anchor_lang::__private::ErrorCode::AccountDiscriminatorMismatch.into());
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> std::result::Result<Self, ProgramError> {
        let mut data: &[u8] = &buf[8..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::__private::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Multisig {
    fn discriminator() -> [u8; 8] { [224, 116, 121, 186, 68, 161, 79, 236] }
}
pub struct Transaction {
    pub multisig: Pubkey,
    pub program_id: Pubkey,
    pub accounts: Vec<TransactionAccount>,
    pub data: Vec<u8>,
    pub signers: Vec<bool>,
    pub did_execute: bool,
    pub owner_set_seqno: u32,
}
impl borsh::ser::BorshSerialize for Transaction where
    Pubkey: borsh::ser::BorshSerialize, Pubkey: borsh::ser::BorshSerialize,
    Vec<TransactionAccount>: borsh::ser::BorshSerialize,
    Vec<u8>: borsh::ser::BorshSerialize,
    Vec<bool>: borsh::ser::BorshSerialize, bool: borsh::ser::BorshSerialize,
    u32: borsh::ser::BorshSerialize {
    fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
        -> ::core::result::Result<(), borsh::maybestd::io::Error> {
        borsh::BorshSerialize::serialize(&self.multisig, writer)?;
        borsh::BorshSerialize::serialize(&self.program_id, writer)?;
        borsh::BorshSerialize::serialize(&self.accounts, writer)?;
        borsh::BorshSerialize::serialize(&self.data, writer)?;
        borsh::BorshSerialize::serialize(&self.signers, writer)?;
        borsh::BorshSerialize::serialize(&self.did_execute, writer)?;
        borsh::BorshSerialize::serialize(&self.owner_set_seqno, writer)?;
        Ok(())
    }
}
impl borsh::de::BorshDeserialize for Transaction where
    Pubkey: borsh::BorshDeserialize, Pubkey: borsh::BorshDeserialize,
    Vec<TransactionAccount>: borsh::BorshDeserialize,
    Vec<u8>: borsh::BorshDeserialize, Vec<bool>: borsh::BorshDeserialize,
    bool: borsh::BorshDeserialize, u32: borsh::BorshDeserialize {
    fn deserialize(buf: &mut &[u8])
        -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
        Ok(Self {
                multisig: borsh::BorshDeserialize::deserialize(buf)?,
                program_id: borsh::BorshDeserialize::deserialize(buf)?,
                accounts: borsh::BorshDeserialize::deserialize(buf)?,
                data: borsh::BorshDeserialize::deserialize(buf)?,
                signers: borsh::BorshDeserialize::deserialize(buf)?,
                did_execute: borsh::BorshDeserialize::deserialize(buf)?,
                owner_set_seqno: borsh::BorshDeserialize::deserialize(buf)?,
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
            owner_set_seqno: ::core::clone::Clone::clone(&self.owner_set_seqno),
        }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Transaction {
    fn try_serialize<W: std::io::Write>(&self, writer: &mut W)
        -> std::result::Result<(), ProgramError> {
        writer.write_all(&[11, 24, 174, 129, 203, 117, 242,
                                23]).map_err(|_|
                    anchor_lang::__private::ErrorCode::AccountDidNotSerialize)?;
        AnchorSerialize::serialize(self,
                    writer).map_err(|_|
                    anchor_lang::__private::ErrorCode::AccountDidNotSerialize)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Transaction {
    fn try_deserialize(buf: &mut &[u8])
        -> std::result::Result<Self, ProgramError> {
        if buf.len() < [11, 24, 174, 129, 203, 117, 242, 23].len() {
            return Err(anchor_lang::__private::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..8];
        if &[11, 24, 174, 129, 203, 117, 242, 23] != given_disc {
            return Err(anchor_lang::__private::ErrorCode::AccountDiscriminatorMismatch.into());
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> std::result::Result<Self, ProgramError> {
        let mut data: &[u8] = &buf[8..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::__private::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Transaction {
    fn discriminator() -> [u8; 8] { [11, 24, 174, 129, 203, 117, 242, 23] }
}
impl From<&Transaction> for Instruction {
    fn from(tx: &Transaction) -> Instruction {
        Instruction {
            program_id: tx.program_id,
            accounts: tx.accounts.iter().map(AccountMeta::from).collect(),
            data: tx.data.clone(),
        }
    }
}
pub struct TransactionAccount {
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}
impl borsh::ser::BorshSerialize for TransactionAccount where
    Pubkey: borsh::ser::BorshSerialize, bool: borsh::ser::BorshSerialize,
    bool: borsh::ser::BorshSerialize {
    fn serialize<W: borsh::maybestd::io::Write>(&self, writer: &mut W)
        -> ::core::result::Result<(), borsh::maybestd::io::Error> {
        borsh::BorshSerialize::serialize(&self.pubkey, writer)?;
        borsh::BorshSerialize::serialize(&self.is_signer, writer)?;
        borsh::BorshSerialize::serialize(&self.is_writable, writer)?;
        Ok(())
    }
}
impl borsh::de::BorshDeserialize for TransactionAccount where
    Pubkey: borsh::BorshDeserialize, bool: borsh::BorshDeserialize,
    bool: borsh::BorshDeserialize {
    fn deserialize(buf: &mut &[u8])
        -> ::core::result::Result<Self, borsh::maybestd::io::Error> {
        Ok(Self {
                pubkey: borsh::BorshDeserialize::deserialize(buf)?,
                is_signer: borsh::BorshDeserialize::deserialize(buf)?,
                is_writable: borsh::BorshDeserialize::deserialize(buf)?,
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
impl From<&TransactionAccount> for AccountMeta {
    fn from(account: &TransactionAccount) -> AccountMeta {
        match account.is_writable {
            false =>
                AccountMeta::new_readonly(account.pubkey, account.is_signer),
            true => AccountMeta::new(account.pubkey, account.is_signer),
        }
    }
}
impl From<&AccountMeta> for TransactionAccount {
    fn from(account_meta: &AccountMeta) -> TransactionAccount {
        TransactionAccount {
            pubkey: account_meta.pubkey,
            is_signer: account_meta.is_signer,
            is_writable: account_meta.is_writable,
        }
    }
}
#[doc = r" Anchor generated Result to be used as the return type for the"]
#[doc = r" program."]
pub type Result<T> = std::result::Result<T, Error>;
#[doc = r" Anchor generated error allowing one to easily return a"]
#[doc = r" `ProgramError` or a custom, user defined error code by utilizing"]
#[doc = r" its `From` implementation."]
#[doc(hidden)]
pub enum Error {

    #[error(transparent)]
    ProgramError(
        #[from]
        anchor_lang::solana_program::program_error::ProgramError),

    #[error(transparent)]
    ErrorCode(
        #[from]
        ErrorCode),
}
#[allow(unused_qualifications)]
impl std::error::Error for Error {
    fn source(&self)
        -> std::option::Option<&(dyn std::error::Error + 'static)> {
        use thiserror::private::AsDynError;

        #[allow(deprecated)]
        match self {
            Error::ProgramError { 0: transparent } =>
                std::error::Error::source(transparent.as_dyn_error()),
            Error::ErrorCode { 0: transparent } =>
                std::error::Error::source(transparent.as_dyn_error()),
        }
    }
}
#[allow(unused_qualifications)]
impl std::fmt::Display for Error {
    fn fmt(&self, __formatter: &mut std::fmt::Formatter) -> std::fmt::Result {

        #[allow(unused_variables, deprecated, clippy ::
        used_underscore_binding)]
        match self {
            Error::ProgramError(_0) =>
                std::fmt::Display::fmt(_0, __formatter),
            Error::ErrorCode(_0) => std::fmt::Display::fmt(_0, __formatter),
        }
    }
}
#[allow(unused_qualifications)]
impl std::convert::From<anchor_lang::solana_program::program_error::ProgramError>
    for Error {
    #[allow(deprecated)]
    fn from(source: anchor_lang::solana_program::program_error::ProgramError)
        -> Self {
        Error::ProgramError { 0: source }
    }
}
#[allow(unused_qualifications)]
impl std::convert::From<ErrorCode> for Error {
    #[allow(deprecated)]
    fn from(source: ErrorCode) -> Self { Error::ErrorCode { 0: source } }
}
#[automatically_derived]
impl ::core::fmt::Debug for Error {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match self {
            Error::ProgramError(__self_0) =>
                ::core::fmt::Formatter::debug_tuple_field1_finish(f,
                    "ProgramError", &__self_0),
            Error::ErrorCode(__self_0) =>
                ::core::fmt::Formatter::debug_tuple_field1_finish(f,
                    "ErrorCode", &__self_0),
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
impl std::fmt::Display for ErrorCode {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>)
        -> std::result::Result<(), std::fmt::Error> {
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
impl std::error::Error for ErrorCode {}
impl std::convert::From<Error> for
    anchor_lang::solana_program::program_error::ProgramError {
    fn from(e: Error)
        -> anchor_lang::solana_program::program_error::ProgramError {
        match e {
            Error::ProgramError(e) => e,
            Error::ErrorCode(c) =>
                anchor_lang::solana_program::program_error::ProgramError::Custom(c
                            as u32 + anchor_lang::__private::ERROR_CODE_OFFSET),
        }
    }
}
impl std::convert::From<ErrorCode> for
    anchor_lang::solana_program::program_error::ProgramError {
    fn from(e: ErrorCode)
        -> anchor_lang::solana_program::program_error::ProgramError {
        let err: Error = e.into();
        err.into()
    }
}

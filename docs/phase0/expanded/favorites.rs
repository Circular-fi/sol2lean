#![feature(prelude_import)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;
use anchor_lang::prelude::*;
// Our program's address!
// This matches the key in the target/deploy directory
#[doc = r" The static program ID"]
pub static ID: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("ww9C83noARSQVBnqmCUmaVdbJjmiwcV9j2LkXYMoUCV");
#[doc = r" Const version of `ID`"]
pub const ID_CONST: anchor_lang::solana_program::pubkey::Pubkey =
    anchor_lang::solana_program::pubkey::Pubkey::from_str_const("ww9C83noARSQVBnqmCUmaVdbJjmiwcV9j2LkXYMoUCV");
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

// Anchor programs always use 8 bytes for the discriminator
pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

// Our Solana program!
use self::favorites::*;

// Our instruction handler! It sets the user's favorite number and color


// We can also add a get_favorites instruction handler to return the user's favorite number and color

// What we will put inside the Favorites PDA


// When people call the set_favorites instruction, they will need to provide the accounts that will be modifed. This keeps Solana fast!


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
    pub struct Favorites;
    #[automatically_derived]
    impl ::core::clone::Clone for Favorites {
        #[inline]
        fn clone(&self) -> Favorites { Favorites }
    }
    impl anchor_lang::Id for Favorites {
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
    if data.starts_with(instruction::SetFavorites::DISCRIMINATOR) {
        return __private::__global::set_favorites(program_id, accounts,
                &data[instruction::SetFavorites::DISCRIMINATOR.len()..])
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
        pub fn set_favorites<'info>(__program_id: &'info Pubkey,
            __accounts: &'info [AccountInfo<'info>], __ix_data: &'info [u8])
            -> anchor_lang::Result<()> {
            ::solana_msg::sol_log("Instruction: SetFavorites");
            const _: () =
                {
                    const EXPECTED_COUNT: usize =
                        SetFavorites::__ANCHOR_IX_PARAM_COUNT;
                    const HANDLER_PARAM_COUNT: usize = 3usize;
                    if EXPECTED_COUNT > HANDLER_PARAM_COUNT {
                        {
                            ::core::panicking::panic_fmt(format_args!("#[instruction(...)] on Account `SetFavorites<\'_>` expects MORE args, the ix `set_favorites(...)` has only 3 args."));
                        };
                    }
                };
            const _: fn() =
                ||
                    {
                        let _: fn(&u64) =
                            SetFavorites::__anchor_validate_ix_arg_type_0;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&String) =
                            SetFavorites::__anchor_validate_ix_arg_type_1;
                    };
            const _: fn() =
                ||
                    {
                        let _: fn(&Vec<String>) =
                            SetFavorites::__anchor_validate_ix_arg_type_2;
                    };
            let ix =
                instruction::SetFavorites::deserialize(&mut &__ix_data[..]).map_err(|_|
                            anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)?;
            let instruction::SetFavorites { number, color, hobbies } = ix;
            let mut __bumps =
                <SetFavorites as anchor_lang::Bumps>::Bumps::default();
            let mut __reallocs = ::std::collections::BTreeSet::new();
            let mut __remaining_accounts = __accounts;
            let mut __accounts =
                SetFavorites::try_accounts(__program_id,
                        &mut __remaining_accounts, __ix_data, &mut __bumps,
                        &mut __reallocs)?;
            #[inline(always)]
            unsafe fn __shorten_invariant_lifetime_remaining_accounts<'a,
                'info: 'a>(value: &'a [AccountInfo<'info>])
                -> &'a [AccountInfo<'a>] {
                unsafe { ::core::mem::transmute(value) }
            }
            let result =
                favorites::set_favorites(anchor_lang::context::Context::new(__program_id,
                            unsafe {
                                SetFavorites::__shorten_invariant_lifetime(&mut __accounts)
                            },
                            unsafe {
                                __shorten_invariant_lifetime_remaining_accounts(__remaining_accounts)
                            }, __bumps), number, color, hobbies)?;
            __accounts.exit(__program_id)
        }
    }
}
pub mod favorites {
    use super::*;
    pub fn set_favorites(context: Context<SetFavorites>, number: u64,
        color: String, hobbies: Vec<String>) -> Result<()> {
        ::solana_msg::sol_log(&::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("Greetings from {0}",
                                context.program_id))
                    }));
        let user_public_key = context.accounts.user.key();
        ::solana_msg::sol_log(&::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("User {0}\'s favorite number is {1}, favorite color is: {2}, and their hobbies are {3:?}",
                                user_public_key, number, color, hobbies))
                    }));
        context.accounts.favorites.set_inner(Favorites {
                number,
                color,
                hobbies,
            });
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
    pub struct SetFavorites {
        pub number: u64,
        pub color: String,
        pub hobbies: Vec<String>,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for SetFavorites {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.number,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.color,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.hobbies,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::de::BorshDeserialize for SetFavorites {
        fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
                &mut __R)
            ->
                ::core::result::Result<Self,
                anchor_lang::prelude::borsh::io::Error> {
            Ok(Self {
                    number: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    color: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                    hobbies: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                })
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for SetFavorites {
        #[inline]
        fn clone(&self) -> SetFavorites {
            SetFavorites {
                number: ::core::clone::Clone::clone(&self.number),
                color: ::core::clone::Clone::clone(&self.color),
                hobbies: ::core::clone::Clone::clone(&self.hobbies),
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for SetFavorites {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "SetFavorites", "number", &self.number, "color", &self.color,
                "hobbies", &&self.hobbies)
        }
    }
    impl anchor_lang::Discriminator for SetFavorites {
        const DISCRIMINATOR: &'static [u8] =
            &[211, 137, 87, 135, 161, 224, 187, 120];
    }
    impl anchor_lang::InstructionData for SetFavorites {}
    impl anchor_lang::Owner for SetFavorites {
        fn owner() -> Pubkey { ID }
    }
}
#[doc = r" An Anchor generated module, providing a set of structs"]
#[doc = r" mirroring the structs deriving `Accounts`, where each field is"]
#[doc = r" a `Pubkey`. This is useful for specifying accounts for a client."]
pub mod accounts {
    pub use crate::__client_accounts_set_favorites::*;
}
pub struct Favorites {
    pub number: u64,
    #[max_len(50)]
    pub color: String,
    #[max_len(5, 50)]
    pub hobbies: Vec<String>,
}
#[automatically_derived]
impl anchor_lang::Space for Favorites {
    const INIT_SPACE: usize =
        0 + 8 + (4 + 50 as usize) + (4 + (4 + 50 as usize) * 5 as usize);
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::ser::BorshSerialize for Favorites {
    fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
        writer: &mut __W)
        ->
            ::core::result::Result<(),
            anchor_lang::prelude::borsh::io::Error> {
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.number,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.color,
                writer)?;
        anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.hobbies,
                writer)?;
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::prelude::borsh::de::BorshDeserialize for Favorites {
    fn deserialize_reader<__R: anchor_lang::prelude::borsh::io::Read>(reader:
            &mut __R)
        ->
            ::core::result::Result<Self,
            anchor_lang::prelude::borsh::io::Error> {
        Ok(Self {
                number: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                color: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
                hobbies: anchor_lang::prelude::borsh::BorshDeserialize::deserialize_reader(reader)?,
            })
    }
}
#[automatically_derived]
impl ::core::clone::Clone for Favorites {
    #[inline]
    fn clone(&self) -> Favorites {
        Favorites {
            number: ::core::clone::Clone::clone(&self.number),
            color: ::core::clone::Clone::clone(&self.color),
            hobbies: ::core::clone::Clone::clone(&self.hobbies),
        }
    }
}
#[automatically_derived]
impl anchor_lang::AccountSerialize for Favorites {
    fn try_serialize<W: ::std::io::Write>(&self, writer: &mut W)
        -> anchor_lang::Result<()> {
        if writer.write_all(Favorites::DISCRIMINATOR).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        if AnchorSerialize::serialize(self, writer).is_err() {
            return Err(anchor_lang::error::ErrorCode::AccountDidNotSerialize.into());
        }
        Ok(())
    }
}
#[automatically_derived]
impl anchor_lang::AccountDeserialize for Favorites {
    fn try_deserialize(buf: &mut &[u8]) -> anchor_lang::Result<Self> {
        if buf.len() < Favorites::DISCRIMINATOR.len() {
            return Err(anchor_lang::error::ErrorCode::AccountDiscriminatorNotFound.into());
        }
        let given_disc = &buf[..Favorites::DISCRIMINATOR.len()];
        if Favorites::DISCRIMINATOR != given_disc {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                error_name: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.name(),
                                error_code_number: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.into(),
                                error_msg: anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch.to_string(),
                                error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                            filename: "programs/favorites/src/lib.rs",
                                            line: 35u32,
                                        })),
                                compared_values: None,
                            }).with_account_name("Favorites"));
        }
        Self::try_deserialize_unchecked(buf)
    }
    fn try_deserialize_unchecked(buf: &mut &[u8])
        -> anchor_lang::Result<Self> {
        let mut data: &[u8] = &buf[Favorites::DISCRIMINATOR.len()..];
        AnchorDeserialize::deserialize(&mut data).map_err(|_|
                anchor_lang::error::ErrorCode::AccountDidNotDeserialize.into())
    }
}
#[automatically_derived]
impl anchor_lang::Discriminator for Favorites {
    const DISCRIMINATOR: &'static [u8] = &[44, 205, 48, 25, 172, 96, 48, 27];
}
#[automatically_derived]
impl anchor_lang::Owner for Favorites {
    fn owner() -> Pubkey { { crate::ID } }
}
pub struct SetFavorites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(init_if_needed, payer = user, space = ANCHOR_DISCRIMINATOR_SIZE
    + Favorites::INIT_SPACE, seeds=[b"favorites", user.key().as_ref()], bump)]
    pub favorites: Account<'info, Favorites>,
    pub system_program: Program<'info, System>,
}
#[automatically_derived]
impl<'info> SetFavorites<'info> where 'info: 'info {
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
impl<'info> anchor_lang::Accounts<'info, SetFavoritesBumps> for
    SetFavorites<'info> where 'info: 'info {
    #[inline(never)]
    fn try_accounts(__program_id:
            &anchor_lang::solana_program::pubkey::Pubkey,
        __accounts:
            &mut &'info [anchor_lang::solana_program::account_info::AccountInfo<'info>],
        __ix_data: &[u8], __bumps: &mut SetFavoritesBumps,
        __reallocs:
            &mut ::std::collections::BTreeSet<anchor_lang::solana_program::pubkey::Pubkey>)
        -> anchor_lang::Result<Self> {
        let user: Signer =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e| e.with_account_name("user"))?;
        if __accounts.is_empty() {
            return Err(anchor_lang::error::ErrorCode::AccountNotEnoughKeys.into());
        }
        let favorites = &__accounts[0];
        *__accounts = &__accounts[1..];
        let system_program:
                anchor_lang::accounts::program::Program<'info, System> =
            anchor_lang::Accounts::try_accounts(__program_id, __accounts,
                        __ix_data, __bumps,
                        __reallocs).map_err(|e|
                        e.with_account_name("system_program"))?;
        let __anchor_rent = Rent::get()?;
        let (__pda_address, __bump) =
            Pubkey::find_program_address(&[b"favorites", user.key().as_ref()],
                __program_id);
        __bumps.favorites = __bump;
        if favorites.key() != __pda_address {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSeeds).with_account_name("favorites").with_pubkeys((favorites.key(),
                            __pda_address)));
        }
        let favorites =
            ({

                            #[inline(never)]
                            ||
                                {
                                    let actual_field = AsRef::<AccountInfo>::as_ref(&favorites);
                                    let actual_owner = actual_field.owner;
                                    let space =
                                        ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE;
                                    let pa: anchor_lang::accounts::account::Account<Favorites> =
                                        if !true ||
                                                actual_owner ==
                                                    &anchor_lang::solana_program::system_program::ID {
                                            let __current_lamports = favorites.lamports();
                                            if __current_lamports == 0 {
                                                let space = space;
                                                let lamports = __anchor_rent.minimum_balance(space);
                                                let cpi_accounts =
                                                    anchor_lang::system_program::CreateAccount {
                                                        from: user.to_account_info(),
                                                        to: favorites.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.key(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::create_account(cpi_context.with_signer(&[&[b"favorites",
                                                                                        user.key().as_ref(), &[__bump][..]][..]]), lamports,
                                                        space as u64, __program_id)?;
                                            } else {
                                                if user.key() == favorites.key() {
                                                    return Err(anchor_lang::error::Error::from(anchor_lang::error::AnchorError {
                                                                        error_name: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.name(),
                                                                        error_code_number: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.into(),
                                                                        error_msg: anchor_lang::error::ErrorCode::TryingToInitPayerAsProgramAccount.to_string(),
                                                                        error_origin: Some(anchor_lang::error::ErrorOrigin::Source(anchor_lang::error::Source {
                                                                                    filename: "programs/favorites/src/lib.rs",
                                                                                    line: 47u32,
                                                                                })),
                                                                        compared_values: None,
                                                                    }).with_pubkeys((user.key(), favorites.key())));
                                                };
                                                let required_lamports =
                                                    __anchor_rent.minimum_balance(space).max(1).saturating_sub(__current_lamports);
                                                let cpi_accounts =
                                                    anchor_lang::system_program::CreateAccountAllowPrefund {
                                                        from: user.to_account_info(),
                                                        to: favorites.to_account_info(),
                                                    };
                                                let cpi_context =
                                                    anchor_lang::context::CpiContext::new(system_program.key(),
                                                        cpi_accounts);
                                                anchor_lang::system_program::create_account_allow_prefund(cpi_context.with_signer(&[&[b"favorites",
                                                                                        user.key().as_ref(), &[__bump][..]][..]]),
                                                        required_lamports, space as u64, __program_id)?;
                                            }
                                            match anchor_lang::accounts::account::Account::try_from_unchecked(&favorites)
                                                {
                                                Ok(val) => val,
                                                Err(e) => return Err(e.with_account_name("favorites")),
                                            }
                                        } else {
                                            match anchor_lang::accounts::account::Account::try_from(&favorites)
                                                {
                                                Ok(val) => val,
                                                Err(e) => return Err(e.with_account_name("favorites")),
                                            }
                                        };
                                    if true {
                                        if space != actual_field.data_len() {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintSpace).with_account_name("favorites").with_values((space,
                                                            actual_field.data_len())));
                                        }
                                        if actual_owner != __program_id {
                                            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintOwner).with_account_name("favorites").with_pubkeys((*actual_owner,
                                                            *__program_id)));
                                        }
                                        {
                                            let required_lamports =
                                                __anchor_rent.minimum_balance(space);
                                            if anchor_lang::Lamports::get_lamports(actual_field) <
                                                    required_lamports {
                                                return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("favorites"));
                                            }
                                        }
                                    }
                                    Ok(pa)
                                }
                        })()?;
        if !AsRef::<AccountInfo>::as_ref(&favorites).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("favorites"));
        }
        if !__anchor_rent.is_exempt(favorites.to_account_info().lamports(),
                    favorites.to_account_info().try_data_len()?) {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintRentExempt).with_account_name("favorites"));
        }
        {
            let mut __mutable_accounts = ::std::collections::HashSet::new();
            if let Some(key) = Some(favorites.key()) {
                if !__mutable_accounts.insert(key) {
                    return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount).with_account_name("favorites"));
                }
            }
        }
        if !AsRef::<AccountInfo>::as_ref(&user).is_writable {
            return Err(anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::ConstraintMut).with_account_name("user"));
        }
        Ok(SetFavorites { user, favorites, system_program })
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountInfos<'info> for SetFavorites<'info> where
    'info: 'info {
    fn to_account_infos(&self)
        ->
            Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
        let mut account_infos = ::alloc::vec::Vec::new();
        account_infos.extend(self.user.to_account_infos());
        account_infos.extend(self.favorites.to_account_infos());
        account_infos.extend(self.system_program.to_account_infos());
        account_infos
    }
}
#[automatically_derived]
impl<'info> anchor_lang::ToAccountMetas for SetFavorites<'info> {
    fn to_account_metas(&self, is_signer: Option<bool>)
        -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let mut account_metas = ::alloc::vec::Vec::new();
        account_metas.extend(self.user.to_account_metas(None));
        account_metas.extend(self.favorites.to_account_metas(None));
        account_metas.extend(self.system_program.to_account_metas(None));
        account_metas
    }
}
#[automatically_derived]
impl<'info> anchor_lang::AccountsExit<'info> for SetFavorites<'info> where
    'info: 'info {
    fn exit(&self, program_id: &anchor_lang::solana_program::pubkey::Pubkey)
        -> anchor_lang::Result<()> {
        anchor_lang::AccountsExit::exit(&self.user,
                    program_id).map_err(|e| e.with_account_name("user"))?;
        anchor_lang::AccountsExit::exit(&self.favorites,
                    program_id).map_err(|e| e.with_account_name("favorites"))?;
        Ok(())
    }
}
#[automatically_derived]
impl<'info> anchor_lang::DuplicateMutableAccountKeys for SetFavorites<'info>
    where 'info: 'info {
    fn duplicate_mutable_account_keys(&self)
        -> Vec<anchor_lang::solana_program::pubkey::Pubkey> {
        let mut keys = Vec::new();
        keys.push(self.favorites.key());
        keys
    }
}
#[automatically_derived]
impl<'info> SetFavorites<'info> where 'info: 'info {
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn __shorten_invariant_lifetime<'__a,
        '__info: '__a>(value: &'__a mut SetFavorites<'__info>)
        -> &'__a mut SetFavorites<'__a> {
        unsafe { ::core::mem::transmute(value) }
    }
}
pub struct SetFavoritesBumps {
    pub favorites: u8,
}
#[automatically_derived]
impl ::core::fmt::Debug for SetFavoritesBumps {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f,
            "SetFavoritesBumps", "favorites", &&self.favorites)
    }
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for SetFavoritesBumps { }
#[automatically_derived]
impl ::core::clone::Clone for SetFavoritesBumps {
    #[inline]
    fn clone(&self) -> SetFavoritesBumps {
        let _: ::core::clone::AssertParamIsClone<u8>;
        *self
    }
}
#[automatically_derived]
impl ::core::marker::Copy for SetFavoritesBumps { }
impl Default for SetFavoritesBumps {
    fn default() -> Self { SetFavoritesBumps { favorites: u8::MAX } }
}
impl<'info> anchor_lang::Bumps for SetFavorites<'info> where 'info: 'info {
    type Bumps = SetFavoritesBumps;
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
pub mod __client_accounts_set_favorites {
    use super::*;
    use anchor_lang::prelude::borsh;
    #[doc = " Generated client accounts for [`SetFavorites`]."]
    pub struct SetFavorites {
        pub user: Pubkey,
        pub favorites: Pubkey,
        pub system_program: Pubkey,
    }
    #[automatically_derived]
    impl anchor_lang::prelude::borsh::ser::BorshSerialize for SetFavorites {
        fn serialize<__W: anchor_lang::prelude::borsh::io::Write>(&self,
            writer: &mut __W)
            ->
                ::core::result::Result<(),
                anchor_lang::prelude::borsh::io::Error> {
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.user,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.favorites,
                    writer)?;
            anchor_lang::prelude::borsh::BorshSerialize::serialize(&self.system_program,
                    writer)?;
            Ok(())
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for SetFavorites {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "SetFavorites", "user", &self.user, "favorites",
                &self.favorites, "system_program", &&self.system_program)
        }
    }
    #[automatically_derived]
    impl ::core::default::Default for SetFavorites {
        #[inline]
        fn default() -> SetFavorites {
            SetFavorites {
                user: ::core::default::Default::default(),
                favorites: ::core::default::Default::default(),
                system_program: ::core::default::Default::default(),
            }
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for SetFavorites { }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for SetFavorites { }
    #[automatically_derived]
    impl ::core::clone::Clone for SetFavorites {
        #[inline]
        fn clone(&self) -> SetFavorites {
            let _: ::core::clone::AssertParamIsClone<Pubkey>;
            *self
        }
    }
    #[automatically_derived]
    impl anchor_lang::ToAccountMetas for SetFavorites {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.user,
                    is_signer.unwrap_or(true)));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(self.favorites,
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
pub mod __cpi_client_accounts_set_favorites {
    use super::*;
    #[doc = " Generated CPI struct of the accounts for [`SetFavorites`]."]
    pub struct SetFavorites<'info> {
        pub user: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub favorites: anchor_lang::solana_program::account_info::AccountInfo<'info>,
        pub system_program: anchor_lang::solana_program::account_info::AccountInfo<'info>,
    }
    #[automatically_derived]
    impl<'info> ::core::fmt::Debug for SetFavorites<'info> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(f,
                "SetFavorites", "user", &self.user, "favorites",
                &self.favorites, "system_program", &&self.system_program)
        }
    }
    #[automatically_derived]
    impl<'info> ::core::clone::Clone for SetFavorites<'info> {
        #[inline]
        fn clone(&self) -> SetFavorites<'info> {
            SetFavorites {
                user: ::core::clone::Clone::clone(&self.user),
                favorites: ::core::clone::Clone::clone(&self.favorites),
                system_program: ::core::clone::Clone::clone(&self.system_program),
            }
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountMetas for SetFavorites<'info> {
        fn to_account_metas(&self, is_signer: Option<bool>)
            -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
            let mut account_metas = ::alloc::vec::Vec::new();
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.user),
                    is_signer.unwrap_or(true)));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(anchor_lang::Key::key(&self.favorites),
                    false));
            account_metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(anchor_lang::Key::key(&self.system_program),
                    false));
            account_metas
        }
    }
    #[automatically_derived]
    impl<'info> anchor_lang::ToAccountInfos<'info> for SetFavorites<'info> {
        fn to_account_infos(&self)
            ->
                Vec<anchor_lang::solana_program::account_info::AccountInfo<'info>> {
            let mut account_infos = ::alloc::vec::Vec::new();
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.user));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.favorites));
            account_infos.extend(anchor_lang::ToAccountInfos::to_account_infos(&self.system_program));
            account_infos
        }
    }
}

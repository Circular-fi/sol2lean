//! The model `s2l-model` writes: everything the Lean emitter needs, independent of the Anchor
//! version that parsed it. Rust expressions and types are kept as token strings.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Default)]
pub struct Model {
    /// Anchor version the program's `Cargo.toml` asks for (its `anchor-lang` dependency).
    pub anchor: String,
    /// The `anchor-lang` version its `Cargo.lock` pins, when the crate's workspace has one: the
    /// version that was compiled, which selects the codegen profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_lock: Option<String>,
    /// The version of `anchor-syn` in that lock, which writes the program's code, when it is another.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_syn: Option<String>,
    /// The Token-2022 crate anchor-spl uses in that lock and its version, when an `init` creates a
    /// token account: its extensions decide the account's size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_2022: Option<String>,
    /// Whether `+ - *` panic on overflow in the release build (`overflow-checks` of the workspace's
    /// profile; they wrap otherwise). `None`: set in a way the model builder does not read.
    pub overflow_checks: Option<bool>,
    /// The features of the build the model describes: what they leave out is not in it.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub features: BTreeSet<String>,
    /// Whether the build turns on anchor-lang's `event-cpi` (left out when it does not). `None`: a
    /// dependency may ask for it.
    #[serde(skip_serializing_if = "is_off")]
    pub event_cpi: Option<bool>,
    /// Whether it turns on `allow-missing-optionals` (left out when it does not, or when no account is
    /// optional). `None`: a dependency may ask for it.
    #[serde(skip_serializing_if = "is_off")]
    pub missing_optionals: Option<bool>,
    /// Parser used (`anchor-syn` version).
    pub parser: String,
    pub name: String,
    pub program_id: String,
    pub instructions: Vec<Instruction>,
    /// The program's fallback function: `(&Pubkey, &[AccountInfo], &[u8])`, called with what no
    /// instruction takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    pub accounts: BTreeMap<String, AccountsStruct>,
    /// Borsh structs and enums of the crate (`#[account]`, `#[event]`, argument types), in source order.
    pub types: Vec<TypeDef>,
    /// the other enums without values: `Kind::A as u8` in a constraint or a seed
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub enums: BTreeMap<String, TypeDef>,
    pub errors: Option<Errors>,
    /// the crate's other `#[error_code]` enums
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub more_errors: Vec<Errors>,
    /// `const NAME: T = expr;` at module level and in `impl` blocks (`Type::NAME`).
    pub consts: BTreeMap<String, Const>,
    /// functions whose body is a single expression (`Type::name` for `impl` methods)
    pub fns: BTreeMap<String, Fn>,
    /// names of `consts` and `fns` whose value the model cannot tell (declared under a `cfg`, or
    /// several times with different values), and why: what uses one is refused
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ambiguous: BTreeMap<String, String>,
    /// the crate's modules: `a::FEE` is a constant of the crate only when `a` is one of them
    pub modules: BTreeSet<String>,
    /// the types with an `Id` the sources give, for `Program<'info, T>`: the expression of the id
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub programs: BTreeMap<String, String>,
    /// the source files where an error may be made (`require!`, `err!`, `error!`)
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub files: BTreeSet<String>,
    /// `#[program]`, whose line the errors of the IDL instructions give
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_origin: Option<Origin>,
    /// the format strings of the crate's `msg!` calls, in source order (comments skipped)
    #[serde(default)]
    pub logs: Vec<String>,
}

/// What `file!()` and `line!()` are there: the path is from the workspace's directory.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Origin {
    pub file: String,
    pub line: usize,
}

fn is_off(x: &Option<bool>) -> bool {
    *x == Some(false)
}

#[derive(Serialize, PartialEq)]
pub struct Fn {
    pub params: Vec<String>,
    pub types: Vec<String>,
    pub ret: String,
    pub body: String,
    /// where its `require!`, `err!` and `error!` are, in the order of `body`
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub throws: Vec<Origin>,
}

#[derive(Serialize)]
pub struct Instruction {
    pub name: String,
    /// `#[instruction(discriminator = ..)]`, as an expression of type `&[u8]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discriminator: Option<String>,
    pub args: Vec<Arg>,
    pub accounts: String,
    /// `T` of a handler that returns `Result<T>` (left out for `()`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns: Option<String>,
}

#[derive(Serialize, Clone, PartialEq)]
pub struct Arg {
    pub name: String,
    pub ty: String,
    /// `#[max_len(..)]` (InitSpace)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_len: Option<Vec<u64>>,
    /// `#[max_len(..)]` entries that are not integer literals (constants), resolved against the
    /// crate's constants once they are known; never serialized
    #[serde(skip)]
    pub max_len_src: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct AccountsStruct {
    /// `#[instruction(...)]` arguments, deserialized again by `try_accounts`.
    pub ix_args: Option<Vec<Arg>>,
    /// its `#[derive(Accounts)]`, whose line the errors of its `init` give
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    pub fields: Vec<Field>,
}

#[derive(Serialize)]
pub struct Field {
    pub name: String,
    /// `Signer`, `Account`, `Program`, `Interface`, `InterfaceAccount`, `SystemAccount`,
    /// `UncheckedAccount`, `AccountInfo`, `Sysvar`, `AccountLoader`, `ProgramAccount` (0.14),
    /// `CpiAccount` (0.14), `Composite`.
    pub kind: String,
    /// account / program / sysvar type (`Multisig`, `Token`, `Rent`, …)
    pub inner: Option<String>,
    pub boxed: bool,
    pub optional: bool,
    /// Constraints in the order the version's codegen checks them (`linearize`).
    pub constraints: Vec<Constraint>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Constraint {
    Zeroed,
    Init {
        if_needed: bool,
        payer: Option<String>,
        space: Option<String>,
        seeds: Option<Seeds>,
        /// `program` (owner expr), `token`, `associated_token`, `mint`, `interface`
        init_kind: String,
        args: BTreeMap<String, String>,
    },
    Realloc { space: String, payer: String, zero: String },
    Seeds(Seeds),
    AssociatedToken { wallet: String, mint: String, token_program: Option<String> },
    Mut { error: Option<String> },
    Dup,
    Signer { error: Option<String> },
    HasOne { target: String, error: Option<String> },
    Literal { lit: String },
    Raw { expr: String, error: Option<String> },
    Owner { owner: String, error: Option<String> },
    RentExempt { enforce: bool },
    Executable,
    Close { sol_dest: String },
    Address { address: String, error: Option<String> },
    TokenAccount { mint: Option<String>, authority: Option<String>, token_program: Option<String> },
    Mint { args: BTreeMap<String, String> },
    State { program: String },
}

#[derive(Serialize, Clone)]
pub struct Seeds {
    /// literal list (`[a, b]`): one string per seed; an expression producing the seeds otherwise
    pub list: Option<Vec<String>>,
    pub expr: Option<String>,
    /// `bump = expr`; `None` with `bump` alone (find_program_address); 0.14: no bump at all
    pub bump: Option<String>,
    pub has_bump: bool,
    pub program: Option<String>,
}

#[derive(Serialize, PartialEq)]
pub struct TypeDef {
    pub name: String,
    /// a type of another crate of the build
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<Elsewhere>,
    /// `#[derive(InitSpace)]`
    pub init_space: bool,
    /// `#[account]`, `#[event]`, or a plain Borsh type
    pub attr: Option<String>,
    /// `#[account("ns")]`: the discriminator is `sha256("ns:Name")` instead of `"account:Name"`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// `#[account(discriminator = ..)]`, `#[event(discriminator = ..)]`: an expression of type `&[u8]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discriminator: Option<String>,
    /// what lays it out in memory: `#[repr(C,packed)]`, else `#[zero_copy]` or `#[zero_copy(unsafe)]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repr: Option<String>,
    /// `#[account(zero_copy)]`, `#[zero_copy]`: read in place, in Rust's memory layout
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub zero_copy: bool,
    /// struct fields, in order (empty for an enum)
    pub fields: Vec<Arg>,
    /// enum variants: name and fields (unit variants: empty)
    pub variants: Option<Vec<(String, Vec<Arg>)>>,
    /// the `= 5` of each variant, when one has any: they change the values the enum leaves free
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discriminants: Option<Vec<Option<String>>>,
    /// it does not derive `PartialEq`: a `==` of its values is not known
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub own_eq: bool,
    /// it derives `PartialOrd`
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ordered: bool,
}

#[derive(Serialize, PartialEq)]
pub struct Elsewhere {
    #[serde(rename = "crate")]
    pub krate: String,
    /// its name there, which its discriminator is made of
    pub name: String,
    /// `Owner::owner` of an `#[account]`, a constant: that crate's `ID` (`None`: not known)
    pub owner: Option<String>,
}

#[derive(Serialize)]
pub struct Errors {
    pub name: String,
    pub offset: u32,
    pub codes: Vec<ErrorCode>,
}

#[derive(Serialize)]
pub struct ErrorCode {
    pub name: String,
    pub code: u32,
    pub msg: Option<String>,
}

#[derive(Serialize, Clone, PartialEq)]
pub struct Const {
    pub ty: String,
    pub expr: String,
}

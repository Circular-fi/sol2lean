//! What the adapters understand. Anything else on an item the model describes is refused: a
//! construct the model does not carry must never disappear without a word.

use {
    crate::model::Model,
    std::collections::BTreeMap,
};

/// Attributes that change nothing the model describes.
const INERT: &[&str] = &["doc", "allow", "expect", "warn", "deny", "deprecated", "must_use", "non_exhaustive", "automatically_derived", "rustfmt", "serde"];
pub const TYPE: &[&str] = &["derive", "account", "event", "zero_copy", "repr"];
pub const FIELD: &[&str] = &["max_len", "index"];
pub const VARIANT: &[&str] = &["default"];
pub const ERROR_ENUM: &[&str] = &["derive", "error_code", "error", "repr"];
pub const ACCOUNTS: &[&str] = &["derive", "instruction"];
pub const ACCOUNTS_FIELD: &[&str] = &["account"];
/// `access_control` runs after the validation, before the body: it belongs to the handler, which
/// is written from the Rust source.
pub const HANDLER: &[&str] = &["instruction", "inline", "cold", "track_caller", "access_control"];

pub fn attr(what: &str, name: &str, text: &str, known: &[&str]) -> anyhow::Result<()> {
    if name == "cfg" {
        anyhow::bail!("{what} is declared under #[{text}]: the model does not know the build's features");
    }
    if !INERT.contains(&name) && !known.contains(&name) {
        anyhow::bail!("{what}: attribute #[{text}] is not supported");
    }
    Ok(())
}

/// Add a constant or a function under its name. A name whose value depends on the build, or that
/// two modules give to different values, goes to `ambiguous` instead: the generator refuses what
/// uses it.
pub fn put<T: PartialEq>(map: &mut BTreeMap<String, T>, ambiguous: &mut BTreeMap<String, String>, key: String, value: T, cfg: Option<String>) {
    let why = match (cfg, map.get(&key)) {
        (Some(c), _) if c.replace(' ', "") == "cfg(test)" => return,
        (Some(c), _) => format!("declared under #[{c}]"),
        (None, Some(old)) if *old != value => "declared several times with different values".into(),
        _ if ambiguous.contains_key(&key) => return,
        _ => {
            map.insert(key, value);
            return;
        }
    };
    map.remove(&key);
    ambiguous.insert(key, why);
}

/// Types and accounts structs are keyed by their last path segment.
pub fn unique_names(m: &Model) -> anyhow::Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    for t in &m.types {
        if !seen.insert(&t.name) {
            anyhow::bail!("type `{}` is declared several times", t.name);
        }
    }
    Ok(())
}

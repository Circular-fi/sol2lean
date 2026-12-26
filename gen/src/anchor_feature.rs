//! Whether the build turns on a feature of anchor-lang, whichever crate asked for it: with
//! `event-cpi` the program answers its own event CPI, with `allow-missing-optionals` the optional
//! accounts at the end may be left out.

use std::collections::{BTreeMap, BTreeSet};

/// The dependencies of `[table]` and of the `[table.<name>]`s: their names and what is said of them.
pub fn dependencies(manifest: &str, table: &str) -> Vec<(String, String)> {
    let (mut section, mut depth, mut out) = (String::new(), 0, Vec::<(String, String)>::new());
    let unquoted = |x: &str| x.trim().trim_matches(['"', '\'']).to_string();
    for l in manifest.lines().map(|l| l.split('#').next().unwrap_or("").trim()) {
        if depth == 0 && l.starts_with('[') {
            section = l.trim_matches(['[', ']', ' ']).into();
            out.extend(section.strip_prefix(table).and_then(|x| x.strip_prefix('.')).map(|name| (unquoted(name), String::new())));
        } else if section == table || section.starts_with(&format!("{table}.")) {
            if section == table && depth == 0 && !l.is_empty() {
                out.push((unquoted(l.split(['=', '.']).next().unwrap_or("")), String::new()));
            }
            if let Some((_, text)) = out.last_mut() {
                *text += l;
            }
            depth += l.matches(['[', '{']).count() as i32 - l.matches([']', '}']).count() as i32;
        }
    }
    out
}

/// A crate whose manifest is there: the program, first, or one given by a path.
pub struct User {
    pub name: String,
    pub manifest: String,
    /// its workspace's
    pub root: String,
    /// the features its own turn on in its dependencies; and those they may (`None`: not readable)
    pub passed: BTreeSet<String>,
    pub maybe: Option<BTreeSet<String>>,
    /// its dependencies that are not such a crate
    pub others: BTreeSet<String>,
    /// part of every build
    pub always: bool,
}

/// Whether a crate that is not in `users`, nor Anchor's own, depends on anchor-lang; `None` when the
/// program is not in the lock.
fn others_use_anchor(lock: &str, users: &[User]) -> Option<bool> {
    let mut needs = BTreeMap::<&str, BTreeSet<&str>>::new();
    for p in lock.split("[[package]]").skip(1) {
        let of = p.lines().find_map(|l| l.strip_prefix("name = ")).unwrap_or("").trim_matches('"');
        let list = p.split_once("dependencies = [").and_then(|(_, x)| x.split_once(']')).map_or("", |(x, _)| x);
        needs.entry(of).or_default().extend(list.lines().filter_map(|l| l.trim().trim_matches(['"', ',']).split(' ').next()).filter(|x| !x.is_empty()));
    }
    let (mut todo, mut seen) = (vec![*needs.get_key_value(users[0].name.as_str())?.0], BTreeSet::new());
    while let Some(p) = todo.pop() {
        if seen.insert(p) {
            todo.extend(needs.get(p).into_iter().flatten());
        }
    }
    Some(seen.iter().any(|p| users.iter().all(|u| u.name != *p) && !p.starts_with("anchor-") && needs.get(p).is_some_and(|x| x.contains("anchor-lang"))))
}

impl User {
    fn asks(&self, feature: &str) -> Option<bool> {
        let asks = |x: &str| x.split(['"', '\'']).any(|x| x == feature);
        let is_anchor = |(n, text): &(String, String)| n == "anchor-lang" || text.contains("\"anchor-lang\"");
        let (own, shared) = (dependencies(&self.manifest, "dependencies"), dependencies(&self.root, "workspace.dependencies"));
        let anchor: Vec<_> = own.iter().filter(|d| is_anchor(d)).collect();
        let inherited = anchor.iter().any(|(_, text)| text.contains("workspace"));
        if self.passed.iter().any(|f| f.replace('?', "") == format!("anchor-lang/{feature}"))
            || anchor.iter().any(|(_, text)| asks(text))
            || inherited && shared.iter().any(|d| is_anchor(d) && asks(&d.1))
        {
            return self.always.then_some(true);
        }
        // asked for elsewhere: of another dependency, for another target
        let elsewhere = asks(&self.manifest) || self.passed.iter().chain(self.maybe.as_ref()?).any(|f| f.ends_with(&format!("/{feature}")));
        (!elsewhere).then_some(false)
    }
}

/// `users`: the program, then the crates given by a path. `None`: another crate may ask for it.
pub fn is_on(feature: &str, users: &[User], lock: Option<&str>) -> Option<bool> {
    let asked: Vec<_> = users.iter().map(|u| u.asks(feature)).collect();
    if asked.contains(&Some(true)) {
        return Some(true);
    }
    let others = match lock {
        Some(lock) => others_use_anchor(lock, users)?,
        None => users.iter().any(|u| {
            let unread = |n: &str| !n.starts_with("anchor-") && !n.starts_with("solana-") && u.others.contains(&n.replace('-', "_"));
            dependencies(&u.manifest, "dependencies").iter().any(|(n, _)| unread(n))
        }),
    };
    (!others && !asked.contains(&None)).then_some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_asks_for_event_cpi() {
        let user = |name: &str, manifest: &str, root: &str, passed: &[&str]| User {
            name: name.into(),
            manifest: manifest.into(),
            root: root.into(),
            passed: passed.iter().map(|x| x.to_string()).collect(),
            maybe: Some(BTreeSet::new()),
            others: dependencies(manifest, "dependencies").into_iter().map(|(n, _)| n.replace('-', "_")).filter(|n| n != "given").collect(),
            always: true,
        };
        let of = |manifest: &str, root: &str, lock: Option<&str>, passed: &[&str]| is_on("event-cpi", &[user("p", manifest, root, passed)], lock);
        assert_eq!(is_on("allow-missing-optionals", &[user("p", "[dependencies]\nanchor-lang = { version = \"1\", features = [\"allow-missing-optionals\"] }\n", "", &[])], None), Some(true));
        let plain = "[package]\nname = \"p\"\n[dependencies]\nanchor-lang = \"1.2.2\"\n";
        assert_eq!(of(plain, "", None, &[]), Some(false));
        assert_eq!(of(plain, "", None, &["anchor-lang/event-cpi"]), Some(true));
        assert_eq!(of(plain, "", None, &["other/event-cpi"]), None);
        for (dependency, expected) in [
            ("[dependencies]\nanchor-lang = { version = \"1\", features = [\"event-cpi\"] }\n", Some(true)),
            ("[dependencies]\nanchor-lang = { version = \"1\", features = [\n  \"init-if-needed\",\n  \"event-cpi\", # logs\n] }\nx = \"1\"\n", Some(true)),
            ("[dependencies.anchor-lang]\nversion = \"1\"\nfeatures = ['event-cpi']\n", Some(true)),
            ("[dependencies]\nlang = { package = \"anchor-lang\", version = \"1\", features = [\"event-cpi\"] }\n", Some(true)),
            ("[dependencies]\nanchor-lang = { version = \"1\", features = [\"init-if-needed\"] }\nanchor-spl = \"1\"\n", Some(false)),
            ("[dependencies]\nanchor-lang = \"1\"\nother = { path = \"../other\", features = [\"cpi\"] }\n", None),
            ("[dependencies]\nanchor-lang = \"1\"\n[dev-dependencies]\nanchor-lang = { version = \"1\", features = [\"event-cpi\"] }\n", None),
        ] {
            assert_eq!(of(dependency, "", None, &[]), expected, "{dependency}");
        }
        let inherits = "[dependencies]\nanchor-lang.workspace = true\n";
        assert_eq!(of(inherits, "[workspace.dependencies]\nanchor-lang = { version = \"1\", features = [\"event-cpi\"] }\n", None, &[]), Some(true));
        assert_eq!(of(inherits, "[workspace.dependencies]\nanchor-lang = \"1\"\n", None, &[]), Some(false));
        assert_eq!(of(plain, "[workspace.dependencies]\nanchor-lang = { version = \"1\", features = [\"event-cpi\"] }\n", None, &[]), Some(false));
        // the lock tells which crates use anchor-lang, not the features they ask for
        let lock = |other: &str| {
            format!("[[package]]\nname = \"p\"\nversion = \"0.1.0\"\ndependencies = [\n \"anchor-lang\",\n \"x\",\n]\n\n[[package]]\nname = \"x\"\nversion = \"1.0.0\"\ndependencies = [\n \"y 2.0.0\",\n]\n\n[[package]]\nname = \"y\"\nversion = \"2.0.0\"\n{other}")
        };
        assert_eq!(of(plain, "", Some(&lock("")), &[]), Some(false));
        assert_eq!(of(plain, "", Some(&lock("dependencies = [\n \"anchor-lang 0.29.0\",\n]\n")), &[]), None);
        assert_eq!(of(plain, "", Some(&lock("\n[[package]]\nname = \"apart\"\ndependencies = [\n \"anchor-lang\",\n]\n")), &[]), Some(false));
        assert_eq!(of(plain, "", Some("[[package]]\nname = \"q\"\n"), &[]), None);
        // a crate given by a path says what it asks for
        let program = "[dependencies]\nanchor-lang = \"1\"\ngiven = { path = \"../given\" }\n";
        let with = |given: User, lock: Option<&str>| is_on("event-cpi", &[user("p", program, "", &[]), given], lock);
        let asking = "[dependencies]\nanchor-lang = { version = \"1\", features = [\"event-cpi\"] }\n";
        let locked = lock("dependencies = [\n \"anchor-lang\",\n]\n");
        assert_eq!(with(user("given", plain, "", &[]), None), Some(false));
        assert_eq!(with(user("given", asking, "", &[]), None), Some(true));
        assert_eq!(with(user("given", plain, "", &["anchor-lang/event-cpi"]), None), Some(true));
        assert_eq!(with(User { always: false, ..user("given", asking, "", &[]) }, None), None);
        assert_eq!(with(User { maybe: Some(["anchor-lang/event-cpi".to_string()].into()), ..user("given", plain, "", &[]) }, None), None);
        assert_eq!(with(User { maybe: None, ..user("given", plain, "", &[]) }, None), None);
        assert_eq!(with(user("given", "[dependencies]\nanchor-lang = \"1\"\nx = \"1\"\n", "", &[]), None), None);
        assert_eq!(with(user("y", plain, "", &[]), Some(&locked)), Some(false));
        assert_eq!(with(user("given", plain, "", &[]), Some(&locked)), None);
    }
}

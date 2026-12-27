//! What a program logs of its own failure (anchor-lang `error.rs`, `Error::log`), which clients read
//! the error's name and number from:
//!
//! ```text
//! Program log: AnchorError caused by account: vault. Error Code: ConstraintSeeds. Error Number: 2006. Error Message: …
//! Program log: Left:
//! Program log: <key>
//! Program log: Right:
//! Program log: <key>
//! ```
//!
//! `--errors exact` compares these lines; `--errors text`, only the code, the number and the message:
//! a port whose handlers do not say which line of the source fails (the blind trials' ports).

use crate::{replay::Skeleton, AccountDiff};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ErrorLines {
    /// not compared
    #[default]
    Ignore,
    Text,
    Exact,
}

impl ErrorLines {
    /// `--errors exact|text`
    pub fn from_args(args: &[String]) -> Self {
        match args.windows(2).find(|w| w[0] == "--errors").map(|w| w[1].as_str()) {
            None => ErrorLines::Ignore,
            Some("exact") => ErrorLines::Exact,
            Some("text") => ErrorLines::Text,
            Some(x) => panic!("--errors {x}: exact or text"),
        }
    }

    /// The difference between the lines that the two sides logged of the same failure.
    pub fn diff(self, ra: &str, rb: &str, la: &[String], lb: &[String]) -> Option<AccountDiff> {
        // a panic logs its own line, which the ports do not write
        if self == ErrorLines::Ignore || ra != rb || ra.ends_with(", ProgramFailedToComplete)") {
            return None;
        }
        let (x, y) = (self.shown(la), self.shown(lb));
        (x != y).then(|| AccountDiff { key: "<error>".into(), field: "logged error".into(), a: format!("{x:?}"), b: format!("{y:?}") })
    }

    fn shown(self, logs: &[String]) -> Vec<String> {
        let lines = error_lines(logs);
        match lines.first().and_then(|l| l.split_once("Error Code: ")) {
            Some((_, text)) if self == ErrorLines::Text => vec![text.to_string()],
            _ => lines.into_iter().map(String::from).collect(),
        }
    }
}

/// How the two sides are compared: B a whole port or a skeleton, and what it logs of its errors.
#[derive(Clone, Copy, Default)]
pub struct Judge<'a> {
    pub skeleton: Option<&'a Skeleton>,
    pub errors: ErrorLines,
}

/// The lines of the error a program returned: the last `Program log:` lines before `Program … failed`,
/// from `AnchorError` or `ProgramError` on; without these words (Anchor 0.14 logs the message alone), the
/// last line. None when a CPI failed: the callee's lines come before the program's.
pub fn error_lines(logs: &[String]) -> Vec<&str> {
    let Some(failed) = logs.iter().rposition(|l| l.starts_with("Program ") && l.contains(" failed: ")) else { return vec![] };
    let end = logs[..failed].iter().rposition(|l| !l.contains(" consumed ")).map_or(0, |i| i + 1);
    let start = logs[..end].iter().rposition(|l| !l.starts_with("Program log: ")).map_or(0, |i| i + 1);
    let own: Vec<&str> = logs[start..end].iter().map(|l| &l["Program log: ".len()..]).collect();
    let first = own.iter().rposition(|l| ["AnchorError ", "ProgramError "].iter().any(|w| l.starts_with(w)));
    own[first.unwrap_or(own.len().saturating_sub(1))..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn logs(own: &[&str]) -> Vec<String> {
        let mut v = vec!["Program P invoke [1]".to_string(), "Program log: Instruction: Deposit".into(), "Program T consumed 9 of 99 compute units".into(), "Program T success".into()];
        v.extend(own.iter().map(|l| format!("Program log: {l}")));
        v.extend(["Program P consumed 1 of 9 compute units".to_string(), "Program P failed: custom program error: 0x7d6".into()]);
        v
    }

    #[test]
    fn lines_of_an_error() {
        let e = "AnchorError caused by account: vault. Error Code: ConstraintSeeds. Error Number: 2006. Error Message: A seeds constraint was violated.";
        assert_eq!(error_lines(&logs(&["a message", e, "Left:", "K1", "Right:", "K2"])), [e, "Left:", "K1", "Right:", "K2"]);
        // Anchor 0.14
        assert_eq!(error_lines(&logs(&["a message", "The given nonce is invalid"])), ["The given nonce is invalid"]);
        assert!(error_lines(&logs(&[])).is_empty());
        let ok = ["Program log: AnchorError".to_string(), "Program P success".into()];
        assert!(error_lines(&ok).is_empty());
    }

    #[test]
    fn compared() {
        let line = |o: &str, n: u32| logs(&[&format!("AnchorError {o}. Error Code: TooMuch. Error Number: {n}. Error Message: no.")]);
        let (a, b, c) = (line("thrown in src/lib.rs:50", 6001), line("occurred", 6001), line("occurred", 6002));
        let r = "InstructionError(0, Custom(6001))";
        assert!(ErrorLines::Exact.diff(r, r, &a, &a).is_none());
        assert!(ErrorLines::Exact.diff(r, r, &a, &b).is_some());
        assert!(ErrorLines::Text.diff(r, r, &a, &b).is_none());
        assert!(ErrorLines::Text.diff(r, r, &a, &c).is_some());
        assert!(ErrorLines::Text.diff(r, r, &a, &logs(&[])).is_some());
        assert!(ErrorLines::Ignore.diff(r, r, &a, &c).is_none());
        // results that differ are a divergence by themselves; a panic's line is not compared
        assert!(ErrorLines::Exact.diff(r, "ok", &a, &b).is_none());
        let p = "InstructionError(0, ProgramFailedToComplete)";
        assert!(ErrorLines::Exact.diff(p, p, &logs(&["panicked at src/lib.rs"]), &logs(&[])).is_none());
    }
}

//! Why a text is no shortcut.
//!
//! Pattern: Value Object - a closed list of faults, each with the offending word where there is one.

use std::fmt;

/// Why a text is no shortcut.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutError {
    /// Nothing there.
    Empty,
    /// A modifier name twice (`Control+Control+S`).
    DuplicateModifier(String),
    /// Only modifiers, no key (`Control+Shift`).
    NoKey,
    /// More than one key (`Control+S+T`).
    TwoKeys(String),
    /// A modifier after the key (`S+Ctrl`): modifiers come first, in the spelling the standard writes them.
    ModifierAfterKey(String),
    /// `Primary` together with the modifier it is on one platform (`Primary+Control+S` on Linux and Windows, `Primary+Meta+S` on
    /// macOS): the text names one key twice there, so it is refused everywhere.
    PrimaryAndItsKey(String),
    /// More shortcuts in a list than [`crate::LIST_MAX`].
    TooMany,
    /// A word that is neither a modifier nor a key name.
    UnknownKey(String),
}

impl fmt::Display for ShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty shortcut"),
            Self::DuplicateModifier(m) => write!(f, "modifier {m:?} twice"),
            Self::NoKey => write!(f, "shortcut without a key"),
            Self::ModifierAfterKey(m) => write!(f, "modifier {m:?} after the key"),
            Self::PrimaryAndItsKey(m) => write!(f, "modifier {m:?} together with Primary"),
            Self::TooMany => write!(f, "more than the allowed number of shortcuts in a list"),
            Self::TwoKeys(k) => write!(f, "second key {k:?}"),
            Self::UnknownKey(k) => write!(f, "unknown key {k:?}"),
        }
    }
}

impl std::error::Error for ShortcutError {}

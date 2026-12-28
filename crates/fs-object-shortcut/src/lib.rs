//! The shortcut notation: `aria-keyshortcuts` text plus `Primary`, read into one checked value and written back.
//!
//! Pattern: Value Object with a parser; the text grammar is this crate's alone, so every reader of a shortcut (compositor, engine,
//! descriptions) reads the same words.

mod error;
mod keys;
mod modifier_slot;
mod modifiers;
mod platform;
mod shortcut;

pub use error::ShortcutError;
pub use modifiers::Modifiers;
pub use platform::Platform;
pub use shortcut::{LIST_MAX, Shortcut};

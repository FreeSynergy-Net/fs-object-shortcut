//! The modifier keys of a shortcut.
//!
//! Pattern: Value Object - five independent flags; `resolved` replaces `Primary` by what it is on a platform.

use crate::Platform;

/// The modifier keys of a shortcut: five independent keys, so five flags are the plain shape.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    /// Ctrl, or Cmd on macOS (not part of `aria-keyshortcuts`).
    pub primary: bool,
    /// The Control key itself.
    pub control: bool,
    /// Alt (Option on macOS).
    pub alt: bool,
    /// Shift.
    pub shift: bool,
    /// Meta (Super, Windows key, Cmd on macOS).
    pub meta: bool,
}

impl Modifiers {
    /// `Primary` replaced by what it is on `platform`; two shortcuts that differ only in the spelling of it are equal then.
    #[must_use]
    pub fn resolved(self, platform: Platform) -> Self {
        let mut out = Self {
            primary: false,
            ..self
        };
        if self.primary {
            if platform == Platform::Apple {
                out.meta = true;
            } else {
                out.control = true;
            }
        }
        out
    }
}

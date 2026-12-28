//! The platform a shortcut is resolved or shown for.
//!
//! Pattern: Value Object - a closed set the host picks from; `Primary` depends on it.

/// The platform a shortcut is shown for.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// Linux and the BSDs.
    Linux,
    /// Windows.
    Windows,
    /// Apple systems (macOS).
    Apple,
}

impl Platform {
    /// The platform a word names: exactly `linux`, `windows` or `apple` (the words of the path formats; the one family word set) (lower case, no folding, no spaces); anything else is `None`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "linux" => Some(Self::Linux),
            "windows" => Some(Self::Windows),
            "apple" => Some(Self::Apple),
            _ => None,
        }
    }

    /// The word of the platform, the inverse of [`Platform::parse`].
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Apple => "apple",
        }
    }

    /// The platform this program was built for.
    #[must_use]
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Apple
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

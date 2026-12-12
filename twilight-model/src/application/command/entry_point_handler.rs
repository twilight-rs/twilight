use serde::{Deserialize, Serialize};

/// Handler type for an entry point command.
///
/// Determines how Discord handles the interaction when the entry point command is invoked.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(from = "u8", into = "u8")]
pub enum EntryPointHandler {
    /// The application handles the interaction itself.
    App,
    /// Discord automatically launches the Activity.
    DiscordLaunchActivity,
    /// Value not known to the library
    Unknown(u8),
}

impl EntryPointHandler {
    pub const fn kind(self) -> &'static str {
        match self {
            Self::App => "App",
            Self::DiscordLaunchActivity => "DiscordLaunchActivity",
            Self::Unknown(_) => "Unknown",
        }
    }
}

impl From<u8> for EntryPointHandler {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::App,
            2 => Self::DiscordLaunchActivity,
            other => Self::Unknown(other),
        }
    }
}

impl From<EntryPointHandler> for u8 {
    fn from(value: EntryPointHandler) -> Self {
        match value {
            EntryPointHandler::App => 1,
            EntryPointHandler::DiscordLaunchActivity => 2,
            EntryPointHandler::Unknown(other) => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EntryPointHandler;
    use serde::{Deserialize, Serialize};
    use serde_test::Token;
    use static_assertions::assert_impl_all;
    use std::{fmt::Debug, hash::Hash};
    assert_impl_all!(
        EntryPointHandler: Clone,
        Copy,
        Debug,
        Deserialize<'static>,
        Eq,
        Hash,
        PartialEq,
        Serialize,
        Send,
        Sync
    );

    #[test]
    fn variants() {
        serde_test::assert_tokens(&EntryPointHandler::App, &[Token::U8(1)]);
        serde_test::assert_tokens(&EntryPointHandler::DiscordLaunchActivity, &[Token::U8(2)]);
    }

    #[test]
    fn kinds() {
        assert_eq!("App", EntryPointHandler::App.kind());
        assert_eq!(
            "DiscordLaunchActivity",
            EntryPointHandler::DiscordLaunchActivity.kind()
        );
    }
}

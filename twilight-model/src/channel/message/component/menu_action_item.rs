use super::EmojiReactionType;
use crate::util::is_false;
use serde::{Deserialize, Serialize};

/// Clickable item within an [`OverflowMenuGroup`].
///
/// [`OverflowMenuGroup`]: super::OverflowMenuGroup
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct MenuActionItem {
    /// User defined identifier for the menu action item.
    ///
    /// This field is required when using the following [`MenuActionItemStyle`]s:
    ///
    /// - [`MenuActionItemStyle::Default`]
    /// - [`MenuActionItemStyle::Danger`]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// Whether the menu action item is disabled.
    ///
    /// Defaults to `false`.
    #[serde(skip_serializing_if = "is_false", default)]
    pub disabled: bool,
    /// Optional description for the menu action item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Emoji display with the menu action item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<EmojiReactionType>,
    /// Identifier for the menu action item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Text label for the menu action item.
    pub label: String,
    /// Style of the menu action item.
    pub style: MenuActionItemStyle,
    /// URL for menu action items of a [`MenuActionItemStyle::Link`] style.
    ///
    /// This field is required when using the [`MenuActionItemStyle::Link`] style.
    /// This field is not supported for any other style
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Style of a [`MenuActionItem`].
// Keep in sync with `twilight-validate::component`!
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(from = "u8", into = "u8")]
pub enum MenuActionItemStyle {
    /// Default style for menu action items.
    ///
    /// Selecting this style requires specifying the [`MenuActionItem::custom_id`]
    /// field.
    Default,
    /// Danger style for destructive menu action items.
    ///
    /// Selecting this style requires specifying the [`MenuActionItem::custom_id`]
    /// field.
    Danger,
    /// Link style for menu action items that open a URL.
    ///
    /// Selecting this style requires specifying the [`MenuActionItem::url`]
    /// field.
    Link,
    /// Variant value is unknown to the library.
    Unknown(u8),
}

impl From<u8> for MenuActionItemStyle {
    fn from(value: u8) -> Self {
        match value {
            1 => MenuActionItemStyle::Default,
            2 => MenuActionItemStyle::Danger,
            3 => MenuActionItemStyle::Link,
            unknown => MenuActionItemStyle::Unknown(unknown),
        }
    }
}

impl From<MenuActionItemStyle> for u8 {
    fn from(value: MenuActionItemStyle) -> Self {
        match value {
            MenuActionItemStyle::Default => 1,
            MenuActionItemStyle::Danger => 2,
            MenuActionItemStyle::Link => 3,
            MenuActionItemStyle::Unknown(unknown) => unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::Token;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(MenuActionItem: custom_id, disabled, description, emoji, id, label, style, url);
    assert_impl_all!(MenuActionItem: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_impl_all!(
        MenuActionItemStyle: Clone,
        Copy,
        Debug,
        Deserialize<'static>,
        Eq,
        Hash,
        PartialEq,
        Send,
        Serialize,
        Sync
    );

    #[test]
    fn menu_action_item_style() {
        serde_test::assert_tokens(&MenuActionItemStyle::Default, &[Token::U8(1)]);
        serde_test::assert_tokens(&MenuActionItemStyle::Danger, &[Token::U8(2)]);
        serde_test::assert_tokens(&MenuActionItemStyle::Link, &[Token::U8(3)]);
        serde_test::assert_tokens(&MenuActionItemStyle::Unknown(99), &[Token::U8(99)]);
    }
}

use twilight_model::channel::message::{
    EmojiReactionType,
    component::{MenuActionItem, MenuActionItemStyle},
};
use twilight_validate::component::{ComponentValidationError, menu_action_item};

/// Create a menu action item from a builder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into a menu action item"]
pub struct MenuActionItemBuilder(MenuActionItem);

impl MenuActionItemBuilder {
    /// Create a new menu action item builder with a label and style.
    pub fn new(label: impl Into<String>, style: MenuActionItemStyle) -> Self {
        Self(MenuActionItem {
            custom_id: None,
            disabled: false,
            description: None,
            emoji: None,
            id: None,
            label: label.into(),
            style,
            url: None,
        })
    }

    /// Set the custom identifier for this menu action item.
    ///
    /// Required for [`MenuActionItemStyle::Default`] and
    /// [`MenuActionItemStyle::Danger`] styles.
    pub fn custom_id(mut self, custom_id: impl Into<String>) -> Self {
        self.0.custom_id.replace(custom_id.into());

        self
    }

    /// Specify whether this menu action item is disabled.
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;

        self
    }

    /// Set the description of this menu action item.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.0.description.replace(description.into());

        self
    }

    /// Add an emoji to this menu action item.
    pub fn emoji(mut self, emoji: EmojiReactionType) -> Self {
        self.0.emoji.replace(emoji);

        self
    }

    /// Set the identifier of this menu action item.
    pub const fn id(mut self, id: i32) -> Self {
        self.0.id.replace(id);

        self
    }

    /// Set the URL for this menu action item.
    ///
    /// Required for [`MenuActionItemStyle::Link`] style.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.0.url.replace(url.into());

        self
    }

    /// Validate the fields in this builder.
    ///
    /// # Errors
    ///
    /// Returns an error if the menu action item does not have the required fields
    /// based on its style, if both a custom ID and URL are set, or if the label
    /// or description are too long.
    pub fn validate(self) -> Result<Self, ComponentValidationError> {
        menu_action_item(&self.0)?;

        Ok(self)
    }

    /// Build into a menu action item.
    pub fn build(self) -> MenuActionItem {
        self.0
    }
}

impl From<MenuActionItemBuilder> for MenuActionItem {
    fn from(builder: MenuActionItemBuilder) -> Self {
        builder.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::assert_impl_all;
    use std::fmt::Debug;

    assert_impl_all!(MenuActionItemBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);
    assert_impl_all!(MenuActionItem: From<MenuActionItemBuilder>);

    #[test]
    fn builder() {
        let expected = MenuActionItem {
            custom_id: None,
            disabled: false,
            description: None,
            emoji: None,
            id: None,
            label: "Test".to_owned(),
            style: MenuActionItemStyle::Default,
            url: None,
        };

        let actual = MenuActionItemBuilder::new("Test", MenuActionItemStyle::Default).build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn builder_with_all_fields() {
        let expected = MenuActionItem {
            custom_id: Some("action-id".to_owned()),
            disabled: true,
            description: Some("Description".to_owned()),
            emoji: None,
            id: Some(42),
            label: "Test Action".to_owned(),
            style: MenuActionItemStyle::Danger,
            url: None,
        };

        let actual = MenuActionItemBuilder::new("Test Action", MenuActionItemStyle::Danger)
            .custom_id("action-id")
            .disabled(true)
            .description("Description")
            .id(42)
            .build();

        assert_eq!(actual, expected);
    }
}

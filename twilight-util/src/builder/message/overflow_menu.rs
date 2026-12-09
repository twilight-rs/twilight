use twilight_model::channel::message::component::{
    MenuActionItem, OverflowMenu, OverflowMenuGroup,
};
use twilight_validate::component::{ComponentValidationError, overflow_menu};

/// Create an overflow menu from a builder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into an overflow menu"]
pub struct OverflowMenuBuilder(OverflowMenu);

impl OverflowMenuBuilder {
    /// Create a new overflow menu builder.
    pub fn new() -> Self {
        Self(OverflowMenu {
            id: None,
            groups: vec![],
        })
    }

    /// Set the identifier of this overflow menu.
    pub const fn id(mut self, id: i32) -> Self {
        self.0.id.replace(id);

        self
    }

    /// Add a group to this overflow menu.
    pub fn group(mut self, group: impl Into<OverflowMenuGroup>) -> Self {
        self.0.groups.push(group.into());

        self
    }

    /// Validate the fields in this builder.
    ///
    /// # Errors
    ///
    /// Returns an error if the overflow menu has too many groups, a group has too
    /// many menu action items, or a menu action item is invalid.
    pub fn validate(self) -> Result<Self, ComponentValidationError> {
        overflow_menu(&self.0)?;

        Ok(self)
    }

    /// Build into an overflow menu.
    pub fn build(self) -> OverflowMenu {
        self.0
    }
}

impl Default for OverflowMenuBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl From<OverflowMenuBuilder> for OverflowMenu {
    fn from(builder: OverflowMenuBuilder) -> Self {
        builder.build()
    }
}

/// Create an overflow menu group from a builder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into an overflow menu group"]
pub struct OverflowMenuGroupBuilder(OverflowMenuGroup);

impl OverflowMenuGroupBuilder {
    /// Create a new overflow menu group builder with an optional label.
    pub fn new(label: impl Into<String>) -> Self {
        Self(OverflowMenuGroup {
            label: Some(label.into()),
            components: vec![],
        })
    }

    /// Create a new overflow menu group builder without a label.
    pub fn empty() -> Self {
        Self(OverflowMenuGroup {
            label: None,
            components: vec![],
        })
    }

    /// Add a menu action item to this group.
    pub fn item(mut self, item: impl Into<MenuActionItem>) -> Self {
        self.0.components.push(item.into());

        self
    }

    /// Build into an overflow menu group.
    pub fn build(self) -> OverflowMenuGroup {
        self.0
    }
}

impl From<OverflowMenuGroupBuilder> for OverflowMenuGroup {
    fn from(builder: OverflowMenuGroupBuilder) -> Self {
        builder.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::assert_impl_all;
    use std::fmt::Debug;

    assert_impl_all!(OverflowMenuBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);
    assert_impl_all!(OverflowMenu: From<OverflowMenuBuilder>);
    assert_impl_all!(OverflowMenuGroupBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);
    assert_impl_all!(OverflowMenuGroup: From<OverflowMenuGroupBuilder>);

    #[test]
    fn builder() {
        let expected = OverflowMenu {
            id: None,
            groups: vec![],
        };

        let actual = OverflowMenuBuilder::new().build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn group_builder() {
        let expected = OverflowMenuGroup {
            label: Some("Group".to_owned()),
            components: vec![],
        };

        let actual = OverflowMenuGroupBuilder::new("Group").build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn group_builder_empty() {
        let expected = OverflowMenuGroup {
            label: None,
            components: vec![],
        };

        let actual = OverflowMenuGroupBuilder::empty().build();

        assert_eq!(actual, expected);
    }
}

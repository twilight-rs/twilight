use super::MenuActionItem;
use serde::{Deserialize, Serialize};

/// A component representing an overflow menu containing groups of menu action items.
///
/// This component can be used as a child of an [`ActionRow`] or as an accessory
/// of a [`Section`] component.
///
/// [`ActionRow`]: super::ActionRow
/// [`Section`]: super::Section
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct OverflowMenu {
    /// Optional identifier for the overflow menu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Groups of menu action items displayed in the overflow menu.
    pub groups: Vec<OverflowMenuGroup>,
}

/// A group of menu action items within an [`OverflowMenu`].
///
/// [`OverflowMenu`]: super::OverflowMenu
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct OverflowMenuGroup {
    /// Optional label for the group of menu action items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Menu action items in this group.1
    pub components: Vec<MenuActionItem>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(OverflowMenu: id, groups);
    assert_impl_all!(OverflowMenu: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_fields!(OverflowMenuGroup: label, components);
    assert_impl_all!(OverflowMenuGroup: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);
}

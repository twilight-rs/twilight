use twilight_model::channel::message::component::{
    Collapsible, CollapsibleItem, CollapsibleItemComponent,
};
use twilight_validate::component::{ComponentValidationError, collapsible};

/// Create a collapsible from a builder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into a collapsible"]
pub struct CollapsibleBuilder(Collapsible);

impl CollapsibleBuilder {
    /// Create a new collapsible builder.
    pub fn new() -> Self {
        Self(Collapsible {
            id: None,
            items: Vec::new(),
        })
    }

    /// Set the identifier of this collapsible.
    pub const fn id(mut self, id: i32) -> Self {
        self.0.id.replace(id);

        self
    }

    /// Add an item to this collapsible.
    pub fn item(mut self, item: impl Into<CollapsibleItem>) -> Self {
        self.0.items.push(item.into());

        self
    }

    /// Validate the fields in this builder.
    ///
    /// # Errors
    ///
    /// Returns an error if the collapsible has fewer than 1 items, an item has
    /// a label that is too long, an item has fewer than 1 components or too many
    /// components, or an item contains disallowed component types.
    pub fn validate(self) -> Result<Self, ComponentValidationError> {
        collapsible(&self.0)?;

        Ok(self)
    }

    /// Build into a collapsible.
    pub fn build(self) -> Collapsible {
        self.0
    }
}

impl Default for CollapsibleBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl From<CollapsibleBuilder> for Collapsible {
    fn from(builder: CollapsibleBuilder) -> Self {
        builder.build()
    }
}

/// Create a collapsible item from a builder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into a collapsible item"]
pub struct CollapsibleItemBuilder(CollapsibleItem);

impl CollapsibleItemBuilder {
    /// Create a new collapsible item builder with the given label.
    pub fn new(label: impl Into<String>) -> Self {
        Self(CollapsibleItem {
            label: label.into(),
            description: None,
            components: Vec::new(),
            expanded: None,
        })
    }

    /// Set the label of this collapsible item.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.0.label = label.into();

        self
    }

    /// Set the description of this collapsible item.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.0.description.replace(description.into());

        self
    }

    /// Add a component to this collapsible item.
    pub fn component(mut self, component: impl Into<CollapsibleItemComponent>) -> Self {
        self.0.components.push(component.into());

        self
    }

    /// Set whether this collapsible item is expanded by default.
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.0.expanded.replace(expanded);

        self
    }

    /// Build into a collapsible item.
    pub fn build(self) -> CollapsibleItem {
        self.0
    }
}

impl From<CollapsibleItemBuilder> for CollapsibleItem {
    fn from(builder: CollapsibleItemBuilder) -> Self {
        builder.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::message::{SeparatorBuilder, TextDisplayBuilder};
    use static_assertions::assert_impl_all;
    use std::fmt::Debug;
    use twilight_model::channel::message::component::{Separator, TextDisplay};
    use twilight_validate::component::ComponentValidationErrorType;

    assert_impl_all!(CollapsibleBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);
    assert_impl_all!(Collapsible: From<CollapsibleBuilder>);
    assert_impl_all!(CollapsibleItemBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);
    assert_impl_all!(CollapsibleItem: From<CollapsibleItemBuilder>);

    #[test]
    fn builder() {
        let expected = Collapsible {
            id: None,
            items: Vec::new(),
        };

        let actual = CollapsibleBuilder::new().build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn builder_with_id() {
        let expected = Collapsible {
            id: Some(42),
            items: Vec::new(),
        };

        let actual = CollapsibleBuilder::new().id(42).build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn item_builder() {
        let expected = CollapsibleItem {
            label: "Item".to_owned(),
            description: None,
            components: Vec::new(),
            expanded: None,
        };

        let actual = CollapsibleItemBuilder::new("Item").build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn item_builder_full() {
        let text_display = TextDisplayBuilder::new("Content").build();
        let separator = SeparatorBuilder::new().build();

        let expected = CollapsibleItem {
            label: "Item".to_owned(),
            description: Some("Description".to_owned()),
            components: vec![
                CollapsibleItemComponent::TextDisplay(text_display),
                CollapsibleItemComponent::Separator(separator),
            ],
            expanded: Some(true),
        };

        let actual = CollapsibleItemBuilder::new("Item")
            .description("Description")
            .component(TextDisplay::from(TextDisplayBuilder::new("Content")))
            .component(Separator::from(SeparatorBuilder::new()))
            .expanded(true)
            .build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn builder_with_item() {
        let expected = Collapsible {
            id: Some(1),
            items: vec![CollapsibleItem {
                label: "Item".to_owned(),
                description: None,
                components: Vec::new(),
                expanded: None,
            }],
        };

        let actual = CollapsibleBuilder::new()
            .id(1)
            .item(CollapsibleItemBuilder::new("Item"))
            .build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn builder_multiple_items() {
        let expected = Collapsible {
            id: None,
            items: vec![
                CollapsibleItem {
                    label: "Item 1".to_owned(),
                    description: None,
                    components: Vec::new(),
                    expanded: None,
                },
                CollapsibleItem {
                    label: "Item 2".to_owned(),
                    description: None,
                    components: Vec::new(),
                    expanded: None,
                },
            ],
        };

        let actual = CollapsibleBuilder::new()
            .item(CollapsibleItemBuilder::new("Item 1"))
            .item(CollapsibleItemBuilder::new("Item 2"))
            .build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn from_builder() {
        let collapsible: Collapsible = CollapsibleBuilder::new().id(1).into();
        assert_eq!(collapsible.id, Some(1));

        let item: CollapsibleItem = CollapsibleItemBuilder::new("Label").into();
        assert_eq!(item.label, "Label");
    }

    #[test]
    fn validate_no_items() {
        let result = CollapsibleBuilder::new().validate();

        assert!(matches!(
            result.unwrap_err().kind(),
            ComponentValidationErrorType::CollapsibleItemsCount { count: 0 }
        ));
    }

    #[test]
    fn validate_item_no_components() {
        let result = CollapsibleBuilder::new()
            .item(CollapsibleItemBuilder::new("Item"))
            .validate();

        assert!(matches!(
            result.unwrap_err().kind(),
            ComponentValidationErrorType::CollapsibleItemComponentsCount { count: 0 }
        ));
    }

    #[test]
    fn validate_valid() {
        let result = CollapsibleBuilder::new()
            .item(
                CollapsibleItemBuilder::new("Item")
                    .component(TextDisplay::from(TextDisplayBuilder::new("Content"))),
            )
            .validate();

        assert!(result.is_ok());
    }
}

use super::{ActionRow, FileDisplay, MediaGallery, Section, Separator, TextDisplay};
use crate::channel::message::component::ComponentType;
use serde::{Deserialize, Serialize, de::Error as DeError};

/// A component representing a collapsible section that users can toggle to show/hide
/// nested components.
///
/// This is a V2 root component and cannot be nested inside other components.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct Collapsible {
    /// Optional identifier for the collapsible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Collapsible items displayed in the collapsible section.
    pub items: Vec<CollapsibleItem>,
}

/// A single item within a [`Collapsible`] component.
///
/// Each item has a label, optional description, and contains child components
/// that are shown when the item is expanded.
///
/// [`Collapsible`]: super::Collapsible
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct CollapsibleItem {
    /// Label for the collapsible item.
    pub label: String,
    /// Optional description for the collapsible item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Components displayed when the item is expanded.
    ///
    /// Only certain component types are allowed as children:
    /// [`ActionRow`], [`TextDisplay`], [`Section`], [`MediaGallery`],
    /// [`Separator`], and [`FileDisplay`].
    pub components: Vec<CollapsibleItemComponent>,
    /// Whether the item is expanded (open with child components visible) by default or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
}

/// A component that can be used as a child of a [`CollapsibleItem`].
///
/// Only the following component types are allowed:
/// - [`ActionRow`]
/// - [`TextDisplay`]
/// - [`Section`]
/// - [`MediaGallery`]
/// - [`Separator`]
/// - [`FileDisplay`]
///
/// [`CollapsibleItem`]: super::CollapsibleItem
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CollapsibleItemComponent {
    /// An action row component.
    ActionRow(ActionRow),
    /// A text display component.
    TextDisplay(TextDisplay),
    /// A section component.
    Section(Section),
    /// A media gallery component.
    MediaGallery(MediaGallery),
    /// A separator component.
    Separator(Separator),
    /// A file display component.
    File(FileDisplay),
}

impl CollapsibleItemComponent {
    /// Type of component that this is.
    pub const fn kind(&self) -> ComponentType {
        match self {
            Self::ActionRow(_) => ComponentType::ActionRow,
            Self::TextDisplay(_) => ComponentType::TextDisplay,
            Self::Section(_) => ComponentType::Section,
            Self::MediaGallery(_) => ComponentType::MediaGallery,
            Self::Separator(_) => ComponentType::Separator,
            Self::File(_) => ComponentType::File,
        }
    }
}

impl Serialize for CollapsibleItemComponent {
    #[allow(clippy::too_many_lines)]
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;

        let len = match self {
            Self::ActionRow(row) => 2 + usize::from(row.id.is_some()),
            Self::TextDisplay(text) => 2 + usize::from(text.id.is_some()),
            Self::Section(section) => 3 + usize::from(section.id.is_some()),
            Self::MediaGallery(gallery) => 2 + usize::from(gallery.id.is_some()),
            Self::Separator(sep) => {
                1 + usize::from(sep.divider.is_some())
                    + usize::from(sep.spacing.is_some())
                    + usize::from(sep.id.is_some())
            }
            // FileDisplay: type + file + optional spoiler + optional id
            Self::File(file) => {
                2 + usize::from(file.spoiler.is_some()) + usize::from(file.id.is_some())
            }
        };

        let mut state = serializer.serialize_struct("Component", len)?;
        state.serialize_field("type", &self.kind())?;

        match self {
            Self::ActionRow(row) => {
                if let Some(id) = row.id {
                    state.serialize_field("id", &id)?;
                }
                state.serialize_field("components", &row.components)?;
            }
            Self::TextDisplay(text) => {
                if let Some(id) = text.id {
                    state.serialize_field("id", &id)?;
                }
                state.serialize_field("content", &text.content)?;
            }
            Self::Section(section) => {
                if let Some(id) = section.id {
                    state.serialize_field("id", &id)?;
                }
                state.serialize_field("components", &section.components)?;
                state.serialize_field("accessory", &section.accessory)?;
            }
            Self::MediaGallery(gallery) => {
                if let Some(id) = gallery.id {
                    state.serialize_field("id", &id)?;
                }
                state.serialize_field("items", &gallery.items)?;
            }
            Self::Separator(sep) => {
                if let Some(id) = sep.id {
                    state.serialize_field("id", &id)?;
                }
                if sep.divider.is_some() {
                    state.serialize_field("divider", &sep.divider)?;
                }
                if sep.spacing.is_some() {
                    state.serialize_field("spacing", &sep.spacing)?;
                }
            }
            Self::File(file) => {
                if let Some(id) = file.id {
                    state.serialize_field("id", &id)?;
                }
                state.serialize_field("file", &file.file)?;
                if file.spoiler.is_some() {
                    state.serialize_field("spoiler", &file.spoiler)?;
                }
            }
        }

        state.end()
    }
}

impl<'de> Deserialize<'de> for CollapsibleItemComponent {
    #[allow(clippy::too_many_lines)]
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{MapAccess, Visitor};
        use std::fmt::{Formatter, Result as FmtResult};

        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field {
            Type,
            Id,
            Components,
            Content,
            Accessory,
            Items,
            Divider,
            Spacing,
            File,
            Spoiler,
        }

        struct CollapsibleItemComponentVisitor;

        impl<'de> Visitor<'de> for CollapsibleItemComponentVisitor {
            type Value = CollapsibleItemComponent;

            fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
                f.write_str("struct CollapsibleItemComponent")
            }

            #[allow(clippy::too_many_lines)]
            fn visit_map<V: MapAccess<'de>>(self, mut map: V) -> Result<Self::Value, V::Error> {
                use serde_value::DeserializerError;

                let mut kind: Option<ComponentType> = None;
                let mut id: Option<i32> = None;
                let mut components: Option<serde_value::Value> = None;
                let mut content: Option<String> = None;
                let mut accessory: Option<super::Component> = None;
                let mut items: Option<serde_value::Value> = None;
                let mut divider: Option<bool> = None;
                let mut spacing: Option<super::SeparatorSpacingSize> = None;
                let mut file: Option<super::UnfurledMediaItem> = None;
                let mut spoiler: Option<bool> = None;

                loop {
                    let key = match map.next_key() {
                        Ok(Some(key)) => key,
                        Ok(None) => break,
                        Err(_) => {
                            map.next_value::<serde::de::IgnoredAny>()?;
                            continue;
                        }
                    };

                    match key {
                        Field::Type => {
                            if kind.is_some() {
                                return Err(DeError::duplicate_field("type"));
                            }
                            kind = Some(map.next_value()?);
                        }
                        Field::Id => {
                            if id.is_some() {
                                return Err(DeError::duplicate_field("id"));
                            }
                            id = Some(map.next_value()?);
                        }
                        Field::Components => {
                            if components.is_some() {
                                return Err(DeError::duplicate_field("components"));
                            }
                            components = Some(map.next_value()?);
                        }
                        Field::Content => {
                            if content.is_some() {
                                return Err(DeError::duplicate_field("content"));
                            }
                            content = Some(map.next_value()?);
                        }
                        Field::Accessory => {
                            if accessory.is_some() {
                                return Err(DeError::duplicate_field("accessory"));
                            }
                            accessory = Some(map.next_value()?);
                        }
                        Field::Items => {
                            if items.is_some() {
                                return Err(DeError::duplicate_field("items"));
                            }
                            items = Some(map.next_value()?);
                        }
                        Field::Divider => {
                            if divider.is_some() {
                                return Err(DeError::duplicate_field("divider"));
                            }
                            divider = Some(map.next_value()?);
                        }
                        Field::Spacing => {
                            if spacing.is_some() {
                                return Err(DeError::duplicate_field("spacing"));
                            }
                            spacing = Some(map.next_value()?);
                        }
                        Field::File => {
                            if file.is_some() {
                                return Err(DeError::duplicate_field("file"));
                            }
                            file = Some(map.next_value()?);
                        }
                        Field::Spoiler => {
                            if spoiler.is_some() {
                                return Err(DeError::duplicate_field("spoiler"));
                            }
                            spoiler = Some(map.next_value()?);
                        }
                    }
                }

                let kind = kind.ok_or_else(|| DeError::missing_field("type"))?;

                Ok(match kind {
                    ComponentType::ActionRow => {
                        let components = components
                            .ok_or_else(|| DeError::missing_field("components"))?
                            .deserialize_into()
                            .map_err(DeserializerError::into_error)?;
                        CollapsibleItemComponent::ActionRow(ActionRow { components, id })
                    }
                    ComponentType::TextDisplay => {
                        let content = content.ok_or_else(|| DeError::missing_field("content"))?;
                        CollapsibleItemComponent::TextDisplay(TextDisplay { content, id })
                    }
                    ComponentType::Section => {
                        let components = components
                            .ok_or_else(|| DeError::missing_field("components"))?
                            .deserialize_into()
                            .map_err(DeserializerError::into_error)?;
                        let accessory =
                            accessory.ok_or_else(|| DeError::missing_field("accessory"))?;
                        CollapsibleItemComponent::Section(Section {
                            id,
                            components,
                            accessory: Box::new(accessory),
                        })
                    }
                    ComponentType::MediaGallery => {
                        let items = items
                            .ok_or_else(|| DeError::missing_field("items"))?
                            .deserialize_into()
                            .map_err(DeserializerError::into_error)?;
                        CollapsibleItemComponent::MediaGallery(MediaGallery { id, items })
                    }
                    ComponentType::Separator => CollapsibleItemComponent::Separator(Separator {
                        divider,
                        id,
                        spacing,
                    }),
                    ComponentType::File => {
                        let file = file.ok_or_else(|| DeError::missing_field("file"))?;
                        CollapsibleItemComponent::File(FileDisplay { file, id, spoiler })
                    }
                    _ => {
                        return Err(DeError::unknown_variant(
                            kind.name(),
                            &[
                                "ActionRow",
                                "TextDisplay",
                                "Section",
                                "MediaGallery",
                                "Separator",
                                "File",
                            ],
                        ));
                    }
                })
            }
        }

        deserializer.deserialize_map(CollapsibleItemComponentVisitor)
    }
}

impl From<ActionRow> for CollapsibleItemComponent {
    fn from(component: ActionRow) -> Self {
        Self::ActionRow(component)
    }
}

impl From<TextDisplay> for CollapsibleItemComponent {
    fn from(component: TextDisplay) -> Self {
        Self::TextDisplay(component)
    }
}

impl From<Section> for CollapsibleItemComponent {
    fn from(component: Section) -> Self {
        Self::Section(component)
    }
}

impl From<MediaGallery> for CollapsibleItemComponent {
    fn from(component: MediaGallery) -> Self {
        Self::MediaGallery(component)
    }
}

impl From<Separator> for CollapsibleItemComponent {
    fn from(component: Separator) -> Self {
        Self::Separator(component)
    }
}

impl From<FileDisplay> for CollapsibleItemComponent {
    fn from(component: FileDisplay) -> Self {
        Self::File(component)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(Collapsible: id, items);
    assert_impl_all!(Collapsible: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_fields!(CollapsibleItem: label, description, components, expanded);
    assert_impl_all!(CollapsibleItem: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_impl_all!(
        CollapsibleItemComponent: Clone, Debug, Eq, Hash, PartialEq, Send, Sync
    );
}

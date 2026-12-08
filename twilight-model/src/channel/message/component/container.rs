use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize};

use super::{Component, ComponentType};

/// A Container is a top-level layout component that holds up to 10
/// [`Component`]s. Containers are visually distinct from surrounding
/// [`Component`]s and have an optional customizable color bar.
///
/// Containers are only available in messages.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize)]
pub struct Container {
    /// Color for the accent on the container as RGB from `0x000000` to `0xFFFFFF`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<Option<u32>>,
    /// Up to 10 components of the type action row, text display,
    /// section, media gallery, separator, or file.
    pub components: Vec<Component>,
    /// Optional identifier for the container.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Whether the container should be a spoiler (or blurred out). Defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spoiler: Option<bool>,
}

impl Serialize for Container {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let len = 2
            + usize::from(self.accent_color.is_some())
            + usize::from(self.spoiler.is_some())
            + usize::from(self.id.is_some());
        let mut state = serializer.serialize_map(Some(len))?;
        state.serialize_entry("type", &ComponentType::Container)?;
        if let Some(id) = self.id {
            state.serialize_entry("id", &id)?;
        }
        if let Some(accent_color) = self.accent_color {
            state.serialize_entry("accent_color", &accent_color)?;
        }
        if let Some(spoiler) = self.spoiler {
            state.serialize_entry("spoiler", &spoiler)?;
        }
        state.serialize_entry("components", &self.components)?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::Container;

    #[test]
    fn serializes_type_field() {
        let container = Container {
            accent_color: None,
            components: Vec::new(),
            id: None,
            spoiler: None,
        };

        assert_eq!(
            serde_json::to_string(&container).unwrap(),
            "{\"type\":17,\"components\":[]}"
        );
    }
}

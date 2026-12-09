use twilight_model::channel::message::component::ColorPicker;

/// Create a color picker from a builder.
///
/// Color pickers are modal components that must be placed inside a [`Label`]
/// component. This builder provides an ergonomic way to construct a
/// [`ColorPicker`] with all its fields.
///
/// See [Discord Docs/Color Picker Component] for more details.
///
/// # Example
///
/// Creating a color picker and nesting it inside a label for use in a modal:
///
/// ```
/// use twilight_model::channel::message::Component;
/// use twilight_util::builder::message::{ColorPickerBuilder, LabelBuilder};
///
/// // Build a color picker with a default red color
/// let color_picker = Component::ColorPicker(
///     ColorPickerBuilder::new("favorite_color")
///         .default(0xFF0000) // Red
///         .required(true)
///         .id(1)
///         .build(),
/// );
///
/// // Nest the color picker inside a label (required by Discord)
/// let label = LabelBuilder::new("Choose your color", color_picker)
///     .description("Pick a color from the palette")
///     .build();
///
/// // The label can then be used in a modal's components array
/// ```
///
/// [`Label`]: twilight_model::channel::message::component::Label
/// [Discord Docs/Color Picker Component]: https://discord.com/developers/docs/interactions/message-components#color-picker-components
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into a color picker"]
pub struct ColorPickerBuilder(ColorPicker);

impl ColorPickerBuilder {
    /// Create a new color picker builder.
    ///
    /// # Arguments
    ///
    /// * `custom_id` - Developer defined identifier (1-100 characters) used to
    ///   identify this component in interaction responses.
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self(ColorPicker {
            custom_id: custom_id.into(),
            default: None,
            required: None,
            id: None,
        })
    }

    /// Set the default color value to select.
    ///
    /// A 24-bit RGB integer (e.g., 0xRRGGBB).
    pub const fn default(mut self, default: u32) -> Self {
        self.0.default.replace(default);

        self
    }

    /// Set whether the color picker must be filled in before the modal can be submitted.
    pub const fn required(mut self, required: bool) -> Self {
        self.0.required.replace(required);

        self
    }

    /// Set the identifier of this color picker.
    pub const fn id(mut self, id: i32) -> Self {
        self.0.id.replace(id);

        self
    }

    /// Build into a color picker
    pub fn build(self) -> ColorPicker {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_minimal() {
        let picker = ColorPickerBuilder::new("color").build();

        assert_eq!("color", picker.custom_id);
        assert_eq!(None, picker.default);
        assert_eq!(None, picker.required);
        assert_eq!(None, picker.id);
    }

    #[test]
    fn all_fields() {
        let picker = ColorPickerBuilder::new("color")
            .default(0x00FF_0000)
            .required(true)
            .id(42)
            .build();

        assert_eq!("color", picker.custom_id);
        assert_eq!(Some(0x00FF_0000), picker.default);
        assert_eq!(Some(true), picker.required);
        assert_eq!(Some(42), picker.id);
    }

    #[test]
    fn default_black() {
        let picker = ColorPickerBuilder::new("color").default(0).build();

        assert_eq!(Some(0), picker.default);
    }
}

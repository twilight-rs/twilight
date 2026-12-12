use serde::{Deserialize, Serialize};

/// A component allowing a color picker in a modal.
///
/// Color pickers are only available in modals and must be placed inside a [`Label`]
/// component. When a user submits the modal, the selected color is returned as a
/// 24-bit RGB integer in the interaction response.
///
/// See [Discord Docs/Color Picker Component] for more details.
///
/// # Example
///
/// Creating a color picker inside a label:
///
/// ```
/// # use twilight_model::channel::message::Component;
/// # use twilight_model::channel::message::component::{ColorPicker, Label};
/// let color_picker = Component::ColorPicker(ColorPicker {
///     custom_id: "favorite_color".to_string(),
///     default: Some(0xFF0000), // Red
///     required: None,
///     id: None,
/// });
///
/// let label = Label {
///     id: None,
///     label: "Choose your color".to_string(),
///     description: Some("Pick a color from the palette".to_string()),
///     component: Box::new(color_picker),
/// };
/// ```
///
/// [`Label`]: super::Label
/// [Discord Docs/Color Picker Component]: https://discord.com/developers/docs/interactions/message-components#color-picker-components
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct ColorPicker {
    /// Developer defined identifier.
    ///
    /// Must be between 1-100 characters. Used to identify this component in
    /// interaction responses.
    pub custom_id: String,
    /// The default color value to select.
    ///
    /// A 24-bit RGB integer (e.g., `0xFF0000` for red). If set, the color picker
    /// will preselect this color when the modal is opened.
    /// Set to `None` if no default is given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<u32>,
    /// Whether the color picker must be filled in before the modal can be submitted.
    ///
    /// If `None`, Discord defaults to `true` (required). Set to `Some(false)` to
    /// make the color picker optional.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Optional identifier for the component.
    ///
    /// Assigned by Discord when the component is sent. Useful for identifying the
    /// component in interaction responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}

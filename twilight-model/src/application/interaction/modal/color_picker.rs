/// User filled in [`ColorPicker`].
///
/// This is the response structure returned when a user submits a modal containing
/// a color picker component. It contains the custom ID of the component and the
/// color value the user selected.
///
/// See [Discord Docs/Color Picker Interaction Response Structure] for more details.
/// [`ColorPicker`]: `crate::channel::message::component::ColorPicker`
/// [Discord Docs/Color Picker Interaction Response Structure]: <https://discord.com/developers/docs/components/reference#color-picker-color-picker-interaction-response-structure>
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModalInteractionColorPicker {
    /// [Discord Docs/Custom ID]: https://discord.com/developers/docs/components/reference#anatomy-of-a-component-custom-id
    ///
    /// Developer defined identifier used to identify this component in the
    /// interaction response.
    pub custom_id: String,
    /// Unique identifier for the component.
    ///
    /// Assigned by Discord when the component is sent. Useful for correlating
    /// the response with the specific component instance.
    pub id: i32,
    /// Value submitted by the user.
    ///
    /// A 24-bit RGB integer (e.g., `0xFF0000` for red).
    /// - `None` if the user did not pick a color
    /// - `Some(0)` represents black
    pub value: Option<u32>,
}

impl ModalInteractionColorPicker {
    /// Helper method to extract the RGB value as a tuple of `(red, green, blue)`, if a color was selected.
    pub fn rgb(&self) -> Option<(u32, u32, u32)> {
        self.value.map(|color| {
            let r = (color >> 16) & 0xFF;
            let g = (color >> 8) & 0xFF;
            let b = color & 0xFF;
            (r, g, b)
        })
    }
}

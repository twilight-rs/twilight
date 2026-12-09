use twilight_model::channel::message::component::{RadioGroup, RadioGroupOption};

/// Create a radio group from a builder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into a radio group"]
pub struct RadioGroupBuilder(RadioGroup);

impl RadioGroupBuilder {
    /// Create a new radio group builder
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self(RadioGroup {
            id: None,
            custom_id: custom_id.into(),
            options: vec![],
            required: None,
        })
    }

    /// Set the identifier of this radio group.
    pub const fn id(mut self, id: i32) -> Self {
        self.0.id.replace(id);

        self
    }

    /// Add an option to this radio group
    pub fn option(mut self, option: impl Into<RadioGroupOption>) -> Self {
        self.0.options.push(option.into());

        self
    }

    /// Set if this radio group is required or not
    pub const fn required(mut self, required: bool) -> Self {
        self.0.required.replace(required);

        self
    }

    /// Build into a radio group
    pub fn build(self) -> RadioGroup {
        self.0
    }
}

/// Create a radio group option with a builder
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use = "must be built into a radio group option"]
pub struct RadioGroupOptionBuilder(RadioGroupOption);

impl RadioGroupOptionBuilder {
    /// Create a new radio group option builder
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self(RadioGroupOption {
            value: value.into(),
            label: label.into(),
            description: None,
            default: None,
        })
    }

    /// Set if this option is selected by default
    pub const fn default(mut self, default: bool) -> Self {
        self.0.default.replace(default);

        self
    }

    /// Set the description of this option
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.0.description.replace(description.into());

        self
    }

    /// Build into a radio group option
    pub fn build(self) -> RadioGroupOption {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::assert_impl_all;
    use std::fmt::Debug;

    assert_impl_all!(RadioGroupBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);
    assert_impl_all!(RadioGroupOptionBuilder: Clone, Debug, Eq, PartialEq, Send, Sync);

    #[test]
    fn builder() {
        let expected_option = RadioGroupOption {
            value: "opt1".to_owned(),
            label: "Option 1".to_owned(),
            description: Some("Description for option 1".to_owned()),
            default: Some(true),
        };

        let expected = RadioGroup {
            custom_id: "radio".to_owned(),
            id: Some(42),
            options: vec![expected_option],
            required: Some(true),
        };

        let actual = RadioGroupBuilder::new("radio")
            .id(42)
            .option(
                RadioGroupOptionBuilder::new("opt1", "Option 1")
                    .description("Description for option 1")
                    .default(true)
                    .build(),
            )
            .required(true)
            .build();

        assert_eq!(actual, expected);
    }

    #[test]
    fn option_builder() {
        let expected = RadioGroupOption {
            value: "val".to_owned(),
            label: "Label".to_owned(),
            description: Some("Some description".to_owned()),
            default: Some(false),
        };

        let actual = RadioGroupOptionBuilder::new("val", "Label")
            .description("Some description")
            .default(false)
            .build();

        assert_eq!(actual, expected);
    }
}

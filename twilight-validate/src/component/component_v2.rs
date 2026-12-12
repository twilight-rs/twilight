//! Validates components V2.

use super::{
    ComponentValidationError, ComponentValidationErrorType, MENU_ACTION_ITEM_COUNT,
    MENU_ACTION_ITEM_DESCRIPTION_LENGTH, OVERFLOW_MENU_GROUP_COUNT, action_row, button,
    component_button_label, component_custom_id, select_menu, text_input,
};
use twilight_model::channel::message::Component;
use twilight_model::channel::message::component::{
    Checkbox, CheckboxGroup, Collapsible, CollapsibleItem, CollapsibleItemComponent, ColorPicker,
    ComponentType, Container, FileUpload, Label, MediaGallery, MediaGalleryItem, MenuActionItem,
    MenuActionItemStyle, OverflowMenu, RadioGroup, Section, TextDisplay, Thumbnail,
};

/// Maximum number of [`CheckboxGroupOption`]s in a [`CheckboxGroup`].
///
/// This is defined in Discord's documentation, per
/// [Discord Docs/Checkbox Group][1].
///
/// [1]: https://docs.discord.com/developers/components/reference#checkbox-group
pub const CHECKBOXGROUP_OPTION_COUNT: usize = 10;

/// Maximum number of [`CheckboxGroupOption`]s that can be chosen in a
/// [`CheckboxGroup`].
///
/// This is defined in Dicsord's documentation, per
/// [Discord Docs/Checkbox Group][1].
///
/// [1]: https://docs.discord.com/developers/components/reference#checkbox-group
pub const CHECKBOXGROUP_MAXIMUM_VALUES_LIMIT: usize = 10;

/// Minimum number of [`CheckboxGroupOption`]s that can be chosen in a
/// [`CheckboxGroup`].
///
/// This is defined in Dicsord's documentation, per
/// [Discord Docs/Checkbox Group][1].
///
/// [1]: https://docs.discord.com/developers/components/reference#checkbox-group
pub const CHECKBOXGROUP_MAXIMUM_VALUES_REQUIREMENT: usize = 1;

/// Maximum number of [`CheckboxGroupOption`]s that must be chosen in a
/// [`CheckboxGroup`].
///
/// This is defined in Dicsord's documentation, per
/// [Discord Docs/Checkbox Group][1].
///
/// [1]: https://docs.discord.com/developers/components/reference#checkbox-group
pub const CHECKBOXGROUP_MINIMUM_VALUES_LIMIT: usize = 10;

/// Maximum number of [`RadioGroupOption`]s in a [`RadioGroup`].
///
/// This is defined in Discord's documentation, per
/// [Discord Docs/Radio Group][1].
///
/// [1]: https://docs.discord.com/developers/components/reference#radio-group
pub const RADIOGROUP_OPTION_COUNT: usize = 10;

/// Minimum number of [`RadioGroupOption`]s in a [`RadioGroup`].
///
/// This is defined in Discord's documentation, per
/// [Discord Docs/Radio Group][1].
///
/// [1]: https://docs.discord.com/developers/components/reference#radio-group
pub const RADIOGROUP_OPTION_MIN: usize = 2;

/// Maximum length of text display content.
pub const TEXT_DISPLAY_CONTENT_LENGTH_MAX: usize = 2000;

/// Minimum amount of items in a media gallery.
pub const MEDIA_GALLERY_ITEMS_MIN: usize = 1;

/// Maximum amount of items in a media gallery.
pub const MEDIA_GALLERY_ITEMS_MAX: usize = 10;

/// Maximum length of a description of a media gallery item.
pub const MEDIA_GALLERY_ITEM_DESCRIPTION_LENGTH_MAX: usize = 1024;

/// Minimum amount of components in a section.
pub const SECTION_COMPONENTS_MIN: usize = 1;

/// Maximum amount of components in a section.
pub const SECTION_COMPONENTS_MAX: usize = 3;

/// Maximum length of a thumbnail description.
pub const THUMBNAIL_DESCRIPTION_LENGTH_MAX: usize = 1024;

/// Maximum length of the label text of a label component.
pub const LABEL_LABEL_LENGTH_MAX: usize = 45;

/// Maximum length of a label description.
pub const LABEL_DESCRIPTION_LENGTH_MAX: usize = 100;

/// Maximum value of [`FileUpload::max_values`].
///
/// [`FileUpload::max_values`]: FileUpload::max_values
pub const FILE_UPLOAD_MAXIMUM_VALUES_LIMIT: u8 = 10;

/// Maximum value of [`FileUpload::min_values`].
///
/// [`FileUpload::min_values`]: FileUpload::min_values
pub const FILE_UPLOAD_MINIMUM_VALUES_LIMIT: u8 = 10;

/// Maximum number of file types that can be provided.
///
/// This is defined in Discord's documentation, per
/// [Discord Docs/File Type Filtering][1].
///
/// [1]: https://discord.com/developers/docs/reference#file-type-filtering
pub const FILE_UPLOAD_FILE_TYPES_LIMIT: usize = 10;

/// Minimum number of items in a collapsible component.
pub const COLLAPSIBLE_ITEMS_MIN: usize = 1;

/// Maximum number of items in a collapsible component.
pub const COLLAPSIBLE_ITEMS_MAX: usize = 5;

/// Maximum length of a collapsible item's label.
pub const COLLAPSIBLE_ITEM_LABEL_LENGTH_MAX: usize = 45;

/// Maximum length of a collapsible item's description.
pub const COLLAPSIBLE_ITEM_DESCRIPTION_LENGTH_MAX: usize = 100;

/// Minimum number of components in a collapsible item.
pub const COLLAPSIBLE_ITEM_COMPONENTS_MIN: usize = 1;

/// Maximum number of components in a collapsible item.
pub const COLLAPSIBLE_ITEM_COMPONENTS_MAX: usize = 40;

/// Ensure that a top-level request component is correct in V2.
///
/// Intended to ensure that a fully formed top-level component for requests
/// is an action row.
///
/// Refer to other validators like [`button`] if you need to validate other
/// components.
///
/// # Errors
///
/// Returns an error of type [`InvalidRootComponent`] if the component cannot be a root
/// component in both modals and messages.
///
/// For other errors refer to the errors of the following functions:
/// - [`action_row`]
/// - [`label`]
/// - [`button`]
/// - [`container`]
/// - [`media_gallery`]
/// - [`section`]
/// - [`select_menu`]
/// - [`text_display`]
/// - [`text_input`]
/// - [`thumbnail`]
///
/// [`InvalidRootComponent`]: ComponentValidationErrorType::InvalidRootComponent
pub fn component_v2(component: &Component) -> Result<(), ComponentValidationError> {
    match component {
        Component::ActionRow(ar) => action_row(ar, true)?,
        Component::Label(l) => label(l)?,
        Component::Button(b) => button(b)?,
        Component::Container(c) => container(c)?,
        Component::MediaGallery(mg) => media_gallery(mg)?,
        Component::Section(s) => section(s)?,
        Component::SelectMenu(sm) => select_menu(sm, true)?,
        Component::TextDisplay(td) => text_display(td)?,
        Component::OverflowMenu(om) => overflow_menu(om)?,
        Component::TextInput(_)
        | Component::FileUpload(_)
        | Component::Checkbox(_)
        | Component::CheckboxGroup(_)
        | Component::ColorPicker(_)
        | Component::RadioGroup(_)
        | Component::MenuActionItem(_) => {
            return Err(ComponentValidationError {
                kind: ComponentValidationErrorType::InvalidRootComponent {
                    kind: ComponentType::TextInput,
                },
            });
        }
        Component::Thumbnail(t) => thumbnail(t)?,
        Component::Collapsible(c) => collapsible(c)?,
        Component::Separator(_) | Component::File(_) | Component::Unknown(_) => (),
    }

    Ok(())
}

/// Ensure that a label is correct.
///
/// # Errors
///
/// Returns an error of type [`InvalidChildComponent`] if the provided nested
/// component is an [`ActionRow`] or a [`Label`]. Labels cannot contain other top-level
/// components.
///
/// Returns an error of type [`DisallowedChildren`] if the label contains components
/// that are disallowed in labels.
///
/// Refer to [`select_menu`] for potential errors when validating a select menu in the label.
///
/// Refer to [`text_input`] for potential errors when validating a text input in the label.
///
/// Refer to [`text_display`] for potential errors when validating a text display in the label.
///
/// [`InvalidChildComponent`]: ComponentValidationErrorType::InvalidChildComponent
/// [`DisallowedChildren`]: ComponentValidationErrorType::DisallowedChildren
/// [`ActionRow`]: twilight_model::channel::message::component::ActionRow
pub fn label(label: &Label) -> Result<(), ComponentValidationError> {
    self::label_label(&label.label)?;

    if let Some(description) = &label.description {
        self::label_description(description)?;
    }

    match &*label.component {
        Component::ActionRow(_) | Component::Label(_) => Err(ComponentValidationError {
            kind: ComponentValidationErrorType::InvalidChildComponent {
                kind: label.component.kind(),
            },
        }),
        Component::SelectMenu(select_menu) => self::select_menu(select_menu, false),
        Component::TextInput(text_input) => self::text_input(text_input, false),
        Component::FileUpload(file_upload) => self::file_upload(file_upload),
        Component::CheckboxGroup(cg) => self::checkbox_group(cg),
        Component::RadioGroup(rg) => self::radio_group(rg),
        Component::Checkbox(c) => self::checkbox(c),
        Component::ColorPicker(c) => self::color_picker(c),
        Component::Unknown(unknown) => Err(ComponentValidationError {
            kind: ComponentValidationErrorType::InvalidChildComponent {
                kind: ComponentType::Unknown(*unknown),
            },
        }),

        Component::Button(_)
        | Component::TextDisplay(_)
        | Component::MediaGallery(_)
        | Component::Separator(_)
        | Component::File(_)
        | Component::Section(_)
        | Component::Container(_)
        | Component::Thumbnail(_)
        | Component::OverflowMenu(_)
        | Component::Collapsible(_)
        | Component::MenuActionItem(_) => Err(ComponentValidationError {
            kind: ComponentValidationErrorType::DisallowedChildren,
        }),
    }
}

/// Validates a text display component.
///
/// # Errors
///
/// This will error with [`TextDisplayContentTooLong`] if the content is longer
/// than [`TEXT_DISPLAY_CONTENT_LENGTH_MAX`].
///
/// [`TextDisplayContentTooLong`]: ComponentValidationErrorType::TextDisplayContentTooLong
pub fn text_display(text_display: &TextDisplay) -> Result<(), ComponentValidationError> {
    let content_len = text_display.content.chars().count();
    if content_len > TEXT_DISPLAY_CONTENT_LENGTH_MAX {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::TextDisplayContentTooLong { len: content_len },
        });
    }

    Ok(())
}

/// Validates a media gallery component.
///
/// # Errors
///
/// This will error with [`MediaGalleryItemCountOutOfRange`] if the amount of
/// media items is less than [`MEDIA_GALLERY_ITEMS_MIN`] or greater than
/// [`MEDIA_GALLERY_ITEMS_MAX`].
///
/// For errors for validation of induvidual items see the documentation for [`media_gallery_item`].
///
/// [`MediaGalleryItemCountOutOfRange`]: ComponentValidationErrorType::MediaGalleryItemCountOutOfRange
pub fn media_gallery(media_gallery: &MediaGallery) -> Result<(), ComponentValidationError> {
    let items = media_gallery.items.len();
    if !(MEDIA_GALLERY_ITEMS_MIN..=MEDIA_GALLERY_ITEMS_MAX).contains(&items) {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::MediaGalleryItemCountOutOfRange { count: items },
        });
    }

    for item in &media_gallery.items {
        media_gallery_item(item)?;
    }

    Ok(())
}

/// Validates a section component.
///
/// # Errors
///
/// This will error with [`SectionComponentCountOutOfRange`] if the amount of
/// section components is less than [`SECTION_COMPONENTS_MIN`] or greater than
/// [`SECTION_COMPONENTS_MAX`].
///
/// For validation of specific components see:
/// - [`button`]
/// - [`text_display`]
/// - [`thumbnail`]
///
/// [`SectionComponentCountOutOfRange`]: ComponentValidationErrorType::SectionComponentCountOutOfRange
pub fn section(section: &Section) -> Result<(), ComponentValidationError> {
    let components = section.components.len();
    if !(SECTION_COMPONENTS_MIN..=SECTION_COMPONENTS_MAX).contains(&components) {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::SectionComponentCountOutOfRange {
                count: components,
            },
        });
    }

    for component in &section.components {
        match component {
            Component::TextDisplay(td) => text_display(td)?,
            _ => {
                return Err(ComponentValidationError {
                    kind: ComponentValidationErrorType::DisallowedChildren,
                });
            }
        }
    }

    match section.accessory.as_ref() {
        Component::Button(b) => button(b)?,
        Component::Thumbnail(t) => thumbnail(t)?,
        Component::OverflowMenu(om) => overflow_menu(om)?,
        _ => {
            return Err(ComponentValidationError {
                kind: ComponentValidationErrorType::DisallowedChildren,
            });
        }
    }

    Ok(())
}

/// Validates a container component.
///
/// The only allowed components that are allowed are: `action_row`, `file`,
/// `media_gallery`, `section`, `separator` and `text_display`.
///
/// # Errors
///
/// For errors for specific components refer to the errors of the following functions:
/// - [`action_row`]
/// - [`media_gallery`]
/// - [`text_display`]
/// - [`section`]
///
/// If any except the allowed components are used if will fail with [`DisallowedChildren`].
///
/// [`DisallowedChildren`]: ComponentValidationErrorType::DisallowedChildren
pub fn container(container: &Container) -> Result<(), ComponentValidationError> {
    for component in &container.components {
        match component {
            Component::ActionRow(ar) => action_row(ar, true)?,
            Component::TextDisplay(td) => text_display(td)?,
            Component::Section(s) => section(s)?,
            Component::MediaGallery(mg) => media_gallery(mg)?,
            Component::Collapsible(c) => collapsible(c)?,
            Component::Separator(_) | Component::File(_) => (),
            _ => {
                return Err(ComponentValidationError {
                    kind: ComponentValidationErrorType::DisallowedChildren,
                });
            }
        }
    }

    Ok(())
}

/// Validates a thumbnail component.
///
/// # Errors
///
/// This will error with [`ThumbnailDescriptionTooLong`] if the description is longer
/// than [`THUMBNAIL_DESCRIPTION_LENGTH_MAX`].
///
/// [`ThumbnailDescriptionTooLong`]: ComponentValidationErrorType::ThumbnailDescriptionTooLong
pub fn thumbnail(thumbnail: &Thumbnail) -> Result<(), ComponentValidationError> {
    let Some(Some(desc)) = thumbnail.description.as_ref() else {
        return Ok(());
    };

    let len = desc.chars().count();
    if len > THUMBNAIL_DESCRIPTION_LENGTH_MAX {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::ThumbnailDescriptionTooLong { len },
        });
    }

    Ok(())
}

/// Validates a file upload component.
///
/// # Errors
///
/// Returns an error of type [`ComponentCustomIdLength`] if the provided custom
/// ID is too long.
///
/// Returns an error of type [`FileUploadMaximumValuesCount`] if the provided number
/// of files that can be uploaded is larger than the maximum.
///
/// Returns an error of type [`FileUploadMinimumValuesCount`] if the provided number
/// of files that must be uploaded is larger than the maximum.
///
/// Returns an error of type [`FileUploadFileTypesCount`] if the provided number
/// of file type filters is larger than the maximum.
///
/// [`ComponentCustomIdLength`]: ComponentValidationErrorType::ComponentCustomIdLength
/// [`FileUploadMaximumValuesCount`]: ComponentValidationErrorType::FileUploadMaximumValuesCount
/// [`FileUploadMinimumValuesCount`]: ComponentValidationErrorType::FileUploadMaximumValuesCount
/// [`FileUploadFileTypesCount`]: ComponentValidationErrorType::FileUploadFileTypesCount
pub fn file_upload(file_upload: &FileUpload) -> Result<(), ComponentValidationError> {
    component_custom_id(&file_upload.custom_id)?;

    if let Some(min_values) = file_upload.min_values {
        component_file_upload_min_values(min_values)?;
    }

    if let Some(max_value) = file_upload.max_values {
        component_file_upload_max_values(max_value)?;
    }

    if let Some(file_types) = &file_upload.file_types {
        component_file_upload_file_types(file_types.len())?;
    }

    Ok(())
}

/// Validates a menu action item.
///
/// # Errors
///
/// Returns an error of type [`MenuActionItemConflict`] if both a custom ID and
/// URL are set.
///
/// Returns an error of type [`MenuActionItemStyle`] if the menu action item does
/// not have the required field based on its style. A menu action item with a
/// style of [`MenuActionItemStyle::Link`] must have a URL set, while menu action
/// items of other styles must have a custom ID set.
///
/// Returns an error of type [`ComponentCustomIdLength`] if the provided custom ID
/// is too long.
///
/// Returns an error of type [`MenuActionItemLabelLength`] if the provided label
/// is too long.
///
/// Returns an error of type [`MenuActionItemDescriptionLength`] if the provided
/// description is too long.
///
/// [`MenuActionItemConflict`]: ComponentValidationErrorType::MenuActionItemConflict
/// [`MenuActionItemStyle`]: ComponentValidationErrorType::MenuActionItemStyle
/// [`ComponentCustomIdLength`]: ComponentValidationErrorType::ComponentCustomIdLength
/// [`MenuActionItemLabelLength`]: ComponentValidationErrorType::MenuActionItemLabelLength
/// [`MenuActionItemDescriptionLength`]: ComponentValidationErrorType::MenuActionItemDescriptionLength
pub fn menu_action_item(menu_action_item: &MenuActionItem) -> Result<(), ComponentValidationError> {
    let has_custom_id = menu_action_item.custom_id.is_some();
    let has_url = menu_action_item.url.is_some();

    // First check if a custom ID and URL are both set, as they are mutually exclusive
    if has_custom_id && has_url {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::MenuActionItemConflict,
        });
    }

    // Then, we check if the menu action item is a link and a URL is not set.
    //
    // Lastly, we check if the menu action item is not a link and a custom ID is
    // not set.
    let is_link = menu_action_item.style == MenuActionItemStyle::Link;

    if (is_link && !has_url) || (!is_link && !has_custom_id) {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::MenuActionItemStyle {
                style: menu_action_item.style,
            },
        });
    }

    if let Some(custom_id) = menu_action_item.custom_id.as_ref() {
        component_custom_id(custom_id)?;
    }

    component_button_label(&menu_action_item.label)?;

    if let Some(description) = menu_action_item.description.as_ref()
        && description.chars().count() > MENU_ACTION_ITEM_DESCRIPTION_LENGTH
    {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::MenuActionItemDescriptionLength {
                chars: description.chars().count(),
            },
        });
    }

    Ok(())
}

/// Validates an overflow menu.
///
/// # Errors
///
/// Returns an error of type [`OverflowMenuGroupCount`] if the number of groups
/// is greater than [`OVERFLOW_MENU_GROUP_COUNT`].
///
/// Returns an error of type [`MenuActionItemGroupCount`] if a group has more
/// items than [`MENU_ACTION_ITEM_COUNT`].
///
/// Returns errors for each menu action item based on the validation in
/// [`menu_action_item`].
///
/// [`OverflowMenuGroupCount`]: ComponentValidationErrorType::OverflowMenuGroupCount
/// [`MenuActionItemGroupCount`]: ComponentValidationErrorType::MenuActionItemGroupCount
pub fn overflow_menu(overflow_menu: &OverflowMenu) -> Result<(), ComponentValidationError> {
    if overflow_menu.groups.len() > OVERFLOW_MENU_GROUP_COUNT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::OverflowMenuGroupCount {
                count: overflow_menu.groups.len(),
            },
        });
    }

    for group in &overflow_menu.groups {
        if group.components.len() > MENU_ACTION_ITEM_COUNT {
            return Err(ComponentValidationError {
                kind: ComponentValidationErrorType::MenuActionItemGroupCount {
                    count: group.components.len(),
                },
            });
        }

        for item in &group.components {
            menu_action_item(item)?;
        }
    }

    Ok(())
}

/// Validates a collapsible component.
///
/// # Errors
///
/// Returns an error of type [`CollapsibleItemsCount`] if the number of items
/// is outside the range of [`COLLAPSIBLE_ITEMS_MIN`] to [`COLLAPSIBLE_ITEMS_MAX`].
///
/// For validation of individual items see [`collapsible_item`].
///
/// [`CollapsibleItemsCount`]: ComponentValidationErrorType::CollapsibleItemsCount
pub fn collapsible(collapsible: &Collapsible) -> Result<(), ComponentValidationError> {
    let item_count = collapsible.items.len();
    if !(COLLAPSIBLE_ITEMS_MIN..=COLLAPSIBLE_ITEMS_MAX).contains(&item_count) {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CollapsibleItemsCount { count: item_count },
        });
    }

    for item in &collapsible.items {
        collapsible_item(item)?;
    }

    Ok(())
}

/// Validates a single collapsible item.
///
/// # Errors
///
/// Returns an error of type [`CollapsibleItemLabelLength`] if the label is
/// longer than [`COLLAPSIBLE_ITEM_LABEL_LENGTH_MAX`].
///
/// Returns an error of type [`CollapsibleItemDescriptionLength`] if the
/// description is longer than [`COLLAPSIBLE_ITEM_DESCRIPTION_LENGTH_MAX`].
///
/// Returns an error of type [`CollapsibleItemComponentsCount`] if the number
/// of components is outside the range of [`COLLAPSIBLE_ITEM_COMPONENTS_MIN`] to
/// [`COLLAPSIBLE_ITEM_COMPONENTS_MAX`].
///
/// Returns an error of type [`DisallowedChildren`] if the item contains
/// component types that are not allowed in collapsible items.
///
/// [`CollapsibleItemLabelLength`]: ComponentValidationErrorType::CollapsibleItemLabelLength
/// [`CollapsibleItemDescriptionLength`]: ComponentValidationErrorType::CollapsibleItemDescriptionLength
/// [`CollapsibleItemComponentsCount`]: ComponentValidationErrorType::CollapsibleItemComponentsCount
/// [`DisallowedChildren`]: ComponentValidationErrorType::DisallowedChildren
pub fn collapsible_item(item: &CollapsibleItem) -> Result<(), ComponentValidationError> {
    let label_len = item.label.chars().count();
    if label_len > COLLAPSIBLE_ITEM_LABEL_LENGTH_MAX {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CollapsibleItemLabelLength { len: label_len },
        });
    }

    if let Some(description) = &item.description {
        let desc_len = description.chars().count();
        if desc_len > COLLAPSIBLE_ITEM_DESCRIPTION_LENGTH_MAX {
            return Err(ComponentValidationError {
                kind: ComponentValidationErrorType::CollapsibleItemDescriptionLength {
                    len: desc_len,
                },
            });
        }
    }

    let item_count = item.components.len();
    if !(COLLAPSIBLE_ITEM_COMPONENTS_MIN..=COLLAPSIBLE_ITEM_COMPONENTS_MAX).contains(&item_count) {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CollapsibleItemComponentsCount {
                count: item_count,
            },
        });
    }

    for component in &item.components {
        match component {
            CollapsibleItemComponent::ActionRow(ar) => action_row(ar, true)?,
            CollapsibleItemComponent::TextDisplay(td) => text_display(td)?,
            CollapsibleItemComponent::Section(s) => section(s)?,
            CollapsibleItemComponent::MediaGallery(mg) => media_gallery(mg)?,
            CollapsibleItemComponent::Separator(_) | CollapsibleItemComponent::File(_) => {}
        }
    }

    Ok(())
}

/// Validates a checkbox group item
///
/// # Errors
///
/// Returns an error of type [`ComponentCustomIdLength`] if the provided custom
/// ID is too long.
///
/// Returns an error of type [`CheckboxGroupOptionsMissing`] if the provided
/// options vector is empty
///
/// Returns an error of type [`CheckboxGroupMaximumValuesCount`] if the set maximum value
/// is greater than [`CHECKBOXGROUP_MAXIMUM_VALUES_LIMIT`] or less than [`CHECKBOXGROUP_MAXIMUM_VALUES_REQUIREMENT`]
///
/// Returns an error of type [`CheckboxGroupMinimumValuesCount`] if the set minimum value is greater than
/// [`CHECKBOXGROUP_MINIMUM_VALUES_LIMIT`]
///
/// Returns an error of type [`CheckboxGroupRequiredWithNoMin`] if the set minimum is 0 but required is set to true
///
/// [`ComponentCustomIdLength`]: ComponentValidationErrorType::ComponentCustomIdLength
/// [`CheckboxGroupOptionsMissing`]: ComponentValidationErrorType::CheckboxGroupOptionsMissing
/// [`CheckboxGroupMaximumValuesCount`]: ComponentValidationErrorType::CheckboxGroupMaximumValuesCount
/// [`CheckboxGroupMinimumValuesCount`]: ComponentValidationErrorType::CheckboxGroupMinimumValuesCount
/// [`CheckboxGroupRequiredWithNoMin`]: ComponentValidationErrorType::CheckboxGroupRequiredWithNoMin
pub fn checkbox_group(checkbox_group: &CheckboxGroup) -> Result<(), ComponentValidationError> {
    // custom_id length must be valid
    component_custom_id(&checkbox_group.custom_id)?;

    // must have at least one option
    if checkbox_group.options.is_empty() {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CheckboxGroupOptionsMissing,
        });
    }

    if let Some(max_values) = checkbox_group.max_values {
        self::component_checkbox_group_max_values(usize::from(max_values))?;
    }

    if let Some(min_values) = checkbox_group.min_values {
        self::component_checkbox_group_min_values(usize::from(min_values))?;
        let required = checkbox_group.required.unwrap_or(true); //If required isn't provided discord sets required to true
        component_checkbox_group_required(required, usize::from(min_values))?;
    }

    Ok(())
}

/// Validates a radio group component.
///
/// # Errors
///
/// Returns an error of type [`ComponentCustomIdLength`] if the provided custom
/// ID is too long.
///
/// Returns an error of type [`RadioGroupOptionsMissing`] if no options are
/// provided.
///
/// Returns an error of type [`RadioGroupOptionCount`] if the number of options
/// is outside the range of [`RADIOGROUP_OPTION_MIN`] to [`RADIOGROUP_OPTION_COUNT`].
///
/// [`ComponentCustomIdLength`]: ComponentValidationErrorType::ComponentCustomIdLength
/// [`RadioGroupOptionsMissing`]: ComponentValidationErrorType::RadioGroupOptionsMissing
/// [`RadioGroupOptionCount`]: ComponentValidationErrorType::RadioGroupOptionCount
pub fn radio_group(radio_group: &RadioGroup) -> Result<(), ComponentValidationError> {
    // custom_id length must be valid
    component_custom_id(&radio_group.custom_id)?;

    let option_count = radio_group.options.len();

    // must have at least two options
    if option_count < RADIOGROUP_OPTION_MIN {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::RadioGroupOptionsMissing,
        });
    }

    // must not exceed max options
    if option_count > RADIOGROUP_OPTION_COUNT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::RadioGroupOptionCount {
                count: option_count,
            },
        });
    }

    Ok(())
}

/// Validates a checkbox component.
///
/// # Errors
///
/// Returns an error of type [`ComponentCustomIdLength`] if the provided custom
/// ID is too long.
///
/// [`ComponentCustomIdLength`]: ComponentValidationErrorType::ComponentCustomIdLength
pub fn checkbox(checkbox: &Checkbox) -> Result<(), ComponentValidationError> {
    // custom_id length must be valid
    component_custom_id(&checkbox.custom_id)?;
    Ok(())
}

/// Validates a color picker component.
///
/// # Errors
///
/// Returns an error of type [`ComponentCustomIdLength`] if the provided custom
/// ID is too long.
///
/// [`ComponentCustomIdLength`]: ComponentValidationErrorType::ComponentCustomIdLength
pub fn color_picker(color_picker: &ColorPicker) -> Result<(), ComponentValidationError> {
    // custom_id length must be valid
    component_custom_id(&color_picker.custom_id)?;
    Ok(())
}

/// Validates a media gallery item
///
/// # Errors
///
/// This will error with [`MediaGalleryItemDescriptionTooLong`] if the description is longer
/// than [`MEDIA_GALLERY_ITEM_DESCRIPTION_LENGTH_MAX`].
///
/// [`MediaGalleryItemDescriptionTooLong`]: ComponentValidationErrorType::MediaGalleryItemDescriptionTooLong
pub fn media_gallery_item(item: &MediaGalleryItem) -> Result<(), ComponentValidationError> {
    let Some(desc) = item.description.as_ref() else {
        return Ok(());
    };

    let len = desc.chars().count();
    if len > MEDIA_GALLERY_ITEM_DESCRIPTION_LENGTH_MAX {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::MediaGalleryItemDescriptionTooLong { len },
        });
    }

    Ok(())
}

/// Ensure a [`Label::label`]'s length is correct.
///
/// # Errors
///
/// Returns an error of type [`LabelLabelTooLong`] if the length is invalid.
///
/// [`Label::label`]: twilight_model::channel::message::component::Label::label
/// [`LabelLabelTooLong`]: ComponentValidationErrorType::LabelLabelTooLong
fn label_label(value: impl AsRef<str>) -> Result<(), ComponentValidationError> {
    let chars = value.as_ref().chars().count();

    if chars <= LABEL_LABEL_LENGTH_MAX {
        Ok(())
    } else {
        Err(ComponentValidationError {
            kind: ComponentValidationErrorType::LabelLabelTooLong { len: chars },
        })
    }
}

/// Ensure a [`Label::description`]'s length is correct.
///
/// # Errors
///
/// Returns an error of type [`LabelDescriptionTooLong`] if the length is invalid.
///
/// [`Label::label`]: twilight_model::channel::message::component::Label::description
/// [`LabelDescriptionTooLong`]: ComponentValidationErrorType::LabelDescriptionTooLong
fn label_description(value: impl AsRef<str>) -> Result<(), ComponentValidationError> {
    let chars = value.as_ref().chars().count();

    if chars <= LABEL_DESCRIPTION_LENGTH_MAX {
        Ok(())
    } else {
        Err(ComponentValidationError {
            kind: ComponentValidationErrorType::LabelDescriptionTooLong { len: chars },
        })
    }
}

/// Validate a [`FileUpload::max_values`] amount.
///
/// # Errors
///
/// Returns an error of type [`FileUploadMaximumValuesCount`] if the provided number
/// of files that can be uploaded is larger than
/// [the maximum][`FILE_UPLOAD_MAXIMUM_VALUES_LIMIT`].
///
/// [`FileUpload::max_values`]: twilight_model::channel::message::component::FileUpload::max_values
/// [`FileUploadMaximumValuesCount`]: ComponentValidationErrorType::FileUploadMaximumValuesCount
const fn component_file_upload_max_values(count: u8) -> Result<(), ComponentValidationError> {
    if count > FILE_UPLOAD_MAXIMUM_VALUES_LIMIT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::FileUploadMaximumValuesCount { count },
        });
    }

    Ok(())
}

/// Validate a [`FileUpload::min_values`] amount.
///
/// # Errors
///
/// Returns an error of type [`FileUploadMinimumValuesCount`] if the provided number
/// of files that must be uploaded is larger than
/// [the maximum][`FILE_UPLOAD_MINIMUM_VALUES_LIMIT`].
///
/// [`FileUpload::min_values`]: twilight_model::channel::message::component::FileUpload::min_values
/// [`FileUploadMinimumValuesCount`]: ComponentValidationErrorType::FileUploadMinimumValuesCount
const fn component_file_upload_min_values(count: u8) -> Result<(), ComponentValidationError> {
    if count > FILE_UPLOAD_MINIMUM_VALUES_LIMIT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::FileUploadMinimumValuesCount { count },
        });
    }

    Ok(())
}

/// Validate a [`FileUpload::file_types`] amount.
///
/// # Errors
///
/// Returns an error of type [`FileUploadFileTypesCount`] if the provided number
/// of file types is larger than [the maximum][`FILE_UPLOAD_FILE_TYPES_LIMIT`].
///
/// [`FileUpload::file_types`]: twilight_model::channel::message::component::FileUpload::file_types
/// [`FileUploadFileTypesCount`]: ComponentValidationErrorType::FileUploadFileTypesCount
const fn component_file_upload_file_types(count: usize) -> Result<(), ComponentValidationError> {
    if count > FILE_UPLOAD_FILE_TYPES_LIMIT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::FileUploadFileTypesCount { count },
        });
    }

    Ok(())
}

/// Validate a [`CheckboxGroup::max_values`] amount.
///
/// # Errors
///
/// Returns an error of type [`CheckboxGroupMaximumValuesCount`] if the provided maximum value
/// number is greater than [`CHECKBOXGROUP_MAXIMUM_VALUES_LIMIT`] or less than [`CHECKBOXGROUP_MAXIMUM_VALUES_REQUIREMENT`]
///
/// [the maximum][`CHECKBOXGROUP_MAXIMUM_VALUES_LIMIT`].
/// [the minimum][`CHECKBOXGROUP_MAXIMUM_VALUES_REQUIREMENT`]
///
/// [`CheckboxGroupMaximumValuesCount`]: ComponentValidationErrorType::CheckboxGroupMaximumValuesCount
const fn component_checkbox_group_max_values(count: usize) -> Result<(), ComponentValidationError> {
    if count > CHECKBOXGROUP_MAXIMUM_VALUES_LIMIT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CheckboxGroupMaximumValuesCount { count },
        });
    }

    if count < CHECKBOXGROUP_MAXIMUM_VALUES_REQUIREMENT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CheckboxGroupMaximumValuesCount { count },
        });
    }

    Ok(())
}

/// Validate a [`CheckboxGroup::min_values`] amount.
///
/// # Errors
///
/// Returns an error of type [`CheckboxGroupMinimumValuesCount`] if the provided minimum
/// selected value count is greater than
/// [the maximum][`CHECKBOXGROUP_MINIMUM_VALUES_LIMIT`].
///
/// [`CheckboxGroupMinimumValuesCount`]: ComponentValidationErrorType::CheckboxGroupMinimumValuesCount
const fn component_checkbox_group_min_values(count: usize) -> Result<(), ComponentValidationError> {
    if count > CHECKBOXGROUP_MINIMUM_VALUES_LIMIT {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CheckboxGroupMinimumValuesCount { count },
        });
    }

    Ok(())
}

/// Validate a [`CheckboxGroup::required`] boolean.
///
/// # Errors
///
/// Returns an error of type [`CheckboxGroupRequiredWithNoMin`] if the provided minimum
/// selected values is 0 while required is set to true
///
/// [`CheckboxGroupRequiredWithNoMin`]: ComponentValidationErrorType::CheckboxGroupRequiredWithNoMin
const fn component_checkbox_group_required(
    required: bool,
    min_values: usize,
) -> Result<(), ComponentValidationError> {
    if required && min_values == 0 {
        return Err(ComponentValidationError {
            kind: ComponentValidationErrorType::CheckboxGroupRequiredWithNoMin,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::iter;
    use twilight_model::channel::message::Component;
    use twilight_model::channel::message::component::{
        ActionRow, Button, ButtonStyle, FileDisplay, Label, MenuActionItem, MenuActionItemStyle,
        OverflowMenu, OverflowMenuGroup, RadioGroupOption, SelectMenu, SelectMenuType, Separator,
        TextInput, TextInputStyle, UnfurledMediaItem,
    };

    fn wrap_in_label(component: Component) -> Component {
        Component::Label(Label {
            id: None,
            label: "label".to_owned(),
            description: None,
            component: Box::new(component),
        })
    }

    #[test]
    fn component_label() {
        let button = Component::Button(Button {
            custom_id: None,
            disabled: false,
            emoji: None,
            label: Some("Press me".to_owned()),
            style: ButtonStyle::Danger,
            url: None,
            sku_id: None,
            id: None,
        });

        let text_display = Component::TextDisplay(TextDisplay {
            id: None,
            content: "Text display".to_owned(),
        });

        let valid_select_menu = SelectMenu {
            channel_types: None,
            custom_id: "my_select".to_owned(),
            default_values: None,
            disabled: false,
            kind: SelectMenuType::User,
            max_values: None,
            min_values: None,
            options: None,
            placeholder: None,
            id: None,
            required: None,
        };

        let disabled_select_menu = SelectMenu {
            disabled: true,
            ..valid_select_menu.clone()
        };

        let valid_label = Label {
            id: None,
            label: "Label".to_owned(),
            description: Some("This is a description".to_owned()),
            component: Box::new(Component::SelectMenu(valid_select_menu)),
        };

        let label_invalid_child_button = Label {
            component: Box::new(button),
            ..valid_label.clone()
        };

        let label_invalid_child_text_display = Label {
            id: None,
            label: "Another label".to_owned(),
            description: None,
            component: Box::new(text_display),
        };

        let label_invalid_child_disabled_select = Label {
            component: Box::new(Component::SelectMenu(disabled_select_menu)),
            ..valid_label.clone()
        };

        let label_too_long_description = Label {
            description: Some(iter::repeat_n('a', 101).collect()),
            ..valid_label.clone()
        };

        let label_too_long_label = Label {
            label: iter::repeat_n('a', 46).collect(),
            ..valid_label.clone()
        };

        assert!(label(&valid_label).is_ok());
        assert!(component_v2(&Component::Label(valid_label)).is_ok());
        assert!(label(&label_invalid_child_button).is_err());
        assert!(component_v2(&Component::Label(label_invalid_child_button)).is_err());
        assert!(label(&label_invalid_child_text_display).is_err());
        assert!(component_v2(&Component::Label(label_invalid_child_text_display)).is_err());
        assert!(label(&label_invalid_child_disabled_select).is_err());
        assert!(component_v2(&Component::Label(label_invalid_child_disabled_select)).is_err());
        assert!(label(&label_too_long_description).is_err());
        assert!(component_v2(&Component::Label(label_too_long_description)).is_err());
        assert!(label(&label_too_long_label).is_err());
        assert!(component_v2(&Component::Label(label_too_long_label)).is_err());
    }

    #[test]
    fn no_text_input_label_in_label_component() {
        #[allow(deprecated)]
        let text_input_with_label = Component::TextInput(TextInput {
            id: None,
            custom_id: "The custom id".to_owned(),
            label: Some("The text input label".to_owned()),
            max_length: None,
            min_length: None,
            placeholder: None,
            required: None,
            style: TextInputStyle::Short,
            value: None,
        });

        let invalid_label_component = Label {
            id: None,
            label: "Label".to_owned(),
            description: None,
            component: Box::new(text_input_with_label),
        };

        assert!(label(&invalid_label_component).is_err());
        assert!(component_v2(&Component::Label(invalid_label_component)).is_err());
    }

    #[test]
    fn component_radio_group() {
        let valid = RadioGroup {
            id: Some(42),
            custom_id: "custom_id".to_owned(),
            options: vec![
                RadioGroupOption {
                    default: Some(true),
                    description: Some("Option 1".to_owned()),
                    label: "Option 1".to_owned(),
                    value: "option1".to_owned(),
                },
                RadioGroupOption {
                    default: Some(false),
                    description: Some("Option 2".to_owned()),
                    label: "Option 2".to_owned(),
                    value: "option2".to_owned(),
                },
            ],
            required: Some(true),
        };

        assert!(radio_group(&valid).is_ok());
        assert!(component_v2(&wrap_in_label(Component::RadioGroup(valid.clone()))).is_ok());

        let invalid_custom_id = RadioGroup {
            custom_id: iter::repeat_n('a', 101).collect(),
            ..valid.clone()
        };

        assert!(radio_group(&invalid_custom_id).is_err());
        assert!(component_v2(&wrap_in_label(Component::RadioGroup(invalid_custom_id))).is_err());

        let invalid_options_missing = RadioGroup {
            options: vec![],
            ..valid.clone()
        };

        assert!(radio_group(&invalid_options_missing).is_err());
        assert!(
            component_v2(&wrap_in_label(Component::RadioGroup(
                invalid_options_missing
            )))
            .is_err()
        );

        let invalid_options_too_few = RadioGroup {
            options: vec![valid.options[0].clone()],
            ..valid.clone()
        };

        assert!(radio_group(&invalid_options_too_few).is_err());
        assert!(
            component_v2(&wrap_in_label(Component::RadioGroup(
                invalid_options_too_few
            )))
            .is_err()
        );

        let invalid_options_too_many = RadioGroup {
            options: iter::repeat_n(valid.options[0].clone(), 11).collect(),
            ..valid
        };

        assert!(radio_group(&invalid_options_too_many).is_err());
        assert!(
            component_v2(&wrap_in_label(Component::RadioGroup(
                invalid_options_too_many
            )))
            .is_err()
        );
    }

    #[test]
    fn component_file_upload() {
        let valid = FileUpload {
            id: Some(42),
            custom_id: "custom_id".to_owned(),
            max_values: Some(10),
            min_values: Some(10),
            file_types: None,
            required: None,
        };

        assert!(file_upload(&valid).is_ok());
        assert!(component_v2(&wrap_in_label(Component::FileUpload(valid.clone()))).is_ok());

        let invalid_custom_id = FileUpload {
            custom_id: iter::repeat_n('a', 101).collect(),
            ..valid.clone()
        };

        assert!(file_upload(&invalid_custom_id).is_err());
        assert!(component_v2(&wrap_in_label(Component::FileUpload(invalid_custom_id))).is_err());

        let invalid_min_values = FileUpload {
            min_values: Some(11),
            ..valid.clone()
        };

        assert!(file_upload(&invalid_min_values).is_err());
        assert!(component_v2(&wrap_in_label(Component::FileUpload(invalid_min_values))).is_err());

        let invalid_max_values_too_high = FileUpload {
            max_values: Some(11),
            ..valid.clone()
        };

        assert!(file_upload(&invalid_max_values_too_high).is_err());
        assert!(
            component_v2(&wrap_in_label(Component::FileUpload(
                invalid_max_values_too_high
            )))
            .is_err()
        );

        let invalid_file_types = FileUpload {
            file_types: Some(iter::repeat_n("image/png".to_owned(), 11).collect()),
            ..valid
        };

        assert!(file_upload(&invalid_file_types).is_err());
        assert!(component_v2(&wrap_in_label(Component::FileUpload(invalid_file_types))).is_err());
    }

    #[test]
    fn component_menu_action_item() {
        let valid = MenuActionItem {
            id: None,
            custom_id: Some("custom_id".to_owned()),
            label: "Label".to_owned(),
            style: MenuActionItemStyle::Default,
            description: None,
            url: None,
            emoji: None,
            disabled: false,
        };

        assert!(menu_action_item(&valid).is_ok());

        // Link style requires url
        let link_valid = MenuActionItem {
            id: None,
            custom_id: None,
            label: "Label".to_owned(),
            style: MenuActionItemStyle::Link,
            description: None,
            url: Some("https://example.com".to_owned()),
            emoji: None,
            disabled: false,
        };
        assert!(menu_action_item(&link_valid).is_ok());

        // Both custom_id and url set
        let conflict = MenuActionItem {
            custom_id: Some("custom_id".to_owned()),
            url: Some("https://example.com".to_owned()),
            ..valid.clone()
        };
        assert!(menu_action_item(&conflict).is_err());

        // Link style without url
        let link_no_url = MenuActionItem {
            custom_id: Some("custom_id".to_owned()),
            style: MenuActionItemStyle::Link,
            url: None,
            ..valid.clone()
        };
        assert!(menu_action_item(&link_no_url).is_err());

        // Default style without custom_id
        let default_no_custom_id = MenuActionItem {
            custom_id: None,
            ..valid.clone()
        };
        assert!(menu_action_item(&default_no_custom_id).is_err());

        // Label too long
        let invalid_label = MenuActionItem {
            label: "a".repeat(81),
            ..valid.clone()
        };
        assert!(menu_action_item(&invalid_label).is_err());

        // Custom ID too long
        let invalid_custom_id = MenuActionItem {
            custom_id: Some(iter::repeat_n('a', 101).collect()),
            ..valid.clone()
        };
        assert!(menu_action_item(&invalid_custom_id).is_err());

        // Description too long
        let invalid_description = MenuActionItem {
            description: Some("a".repeat(101)),
            ..valid
        };
        assert!(menu_action_item(&invalid_description).is_err());
    }

    #[test]
    fn component_overflow_menu() {
        let valid_item = MenuActionItem {
            id: None,
            custom_id: Some("custom_id".to_owned()),
            label: "Label".to_owned(),
            style: MenuActionItemStyle::Default,
            description: None,
            url: None,
            emoji: None,
            disabled: false,
        };

        let valid_group = OverflowMenuGroup {
            label: None,
            components: vec![valid_item.clone()],
        };

        let valid = OverflowMenu {
            id: None,
            groups: vec![valid_group.clone()],
        };

        assert!(overflow_menu(&valid).is_ok());
        assert!(component_v2(&Component::OverflowMenu(valid.clone())).is_ok());

        // Too many groups
        let too_many_groups = OverflowMenu {
            groups: iter::repeat_n(valid_group.clone(), OVERFLOW_MENU_GROUP_COUNT + 1).collect(),
            ..valid.clone()
        };
        assert!(overflow_menu(&too_many_groups).is_err());

        // Too many items in a group
        let too_many_items = OverflowMenu {
            groups: vec![OverflowMenuGroup {
                components: iter::repeat_n(valid_item.clone(), 11).collect(),
                ..valid_group.clone()
            }],
            ..valid.clone()
        };
        assert!(overflow_menu(&too_many_items).is_err());

        // Invalid item in group (link style without url)
        let invalid_item = MenuActionItem {
            custom_id: Some("custom_id".to_owned()),
            style: MenuActionItemStyle::Link,
            url: None,
            ..valid_item.clone()
        };
        let invalid_group = OverflowMenuGroup {
            components: vec![invalid_item],
            ..valid_group
        };
        let invalid_overflow = OverflowMenu {
            groups: vec![invalid_group],
            ..valid
        };
        assert!(overflow_menu(&invalid_overflow).is_err());
    }

    #[test]
    fn collapsible_valid() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Valid label".to_owned(),
            description: Some("Valid description".to_owned()),
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: Some(true),
        };

        let component = Collapsible {
            id: Some(1),
            items: vec![item],
        };

        assert!(collapsible(&component).is_ok());
        assert!(component_v2(&Component::Collapsible(component)).is_ok());
    }

    #[test]
    fn collapsible_no_items() {
        let component = Collapsible {
            id: None,
            items: vec![],
        };

        let err = collapsible(&component).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemsCount { count } => {
                assert_eq!(count, 0);
            }
            _ => panic!("expected CollapsibleItemsCount, got {:?}", err.kind),
        }
        assert!(component_v2(&Component::Collapsible(component)).is_err());
    }

    #[test]
    fn collapsible_too_many_items() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        let component = Collapsible {
            id: None,
            items: vec![item; COLLAPSIBLE_ITEMS_MAX + 1],
        };

        let err = collapsible(&component).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemsCount { count } => {
                assert_eq!(count, COLLAPSIBLE_ITEMS_MAX + 1);
            }
            _ => panic!("expected CollapsibleItemsCount, got {:?}", err.kind),
        }
        assert!(component_v2(&Component::Collapsible(component)).is_err());
    }

    #[test]
    fn collapsible_max_items_valid() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        let component = Collapsible {
            id: None,
            items: vec![item; COLLAPSIBLE_ITEMS_MAX],
        };

        assert!(collapsible(&component).is_ok());
        assert!(component_v2(&Component::Collapsible(component)).is_ok());
    }

    #[test]
    fn collapsible_item_label_too_long() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "a".repeat(COLLAPSIBLE_ITEM_LABEL_LENGTH_MAX + 1),
            description: None,
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        let err = collapsible_item(&item).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemLabelLength { len } => {
                assert_eq!(len, COLLAPSIBLE_ITEM_LABEL_LENGTH_MAX + 1);
            }
            _ => panic!("expected CollapsibleItemLabelLength, got {:?}", err.kind),
        }
    }

    #[test]
    fn collapsible_item_label_max_length_valid() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "a".repeat(COLLAPSIBLE_ITEM_LABEL_LENGTH_MAX),
            description: None,
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_item_description_too_long() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: Some("a".repeat(COLLAPSIBLE_ITEM_DESCRIPTION_LENGTH_MAX + 1)),
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        let err = collapsible_item(&item).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemDescriptionLength { len } => {
                assert_eq!(len, COLLAPSIBLE_ITEM_DESCRIPTION_LENGTH_MAX + 1);
            }
            _ => panic!(
                "expected CollapsibleItemDescriptionLength, got {:?}",
                err.kind
            ),
        }
    }

    #[test]
    fn collapsible_item_description_max_length_valid() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: Some("a".repeat(COLLAPSIBLE_ITEM_DESCRIPTION_LENGTH_MAX)),
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_item_with_valid_components() {
        let text_display = TextDisplay {
            id: None,
            content: "Hello world".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_item_with_action_row() {
        let button = Button {
            custom_id: Some("button_id".to_owned()),
            disabled: false,
            emoji: None,
            label: Some("Click".to_owned()),
            style: ButtonStyle::Primary,
            url: None,
            sku_id: None,
            id: None,
        };

        let action_row = ActionRow {
            id: None,
            components: vec![Component::Button(button)],
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![CollapsibleItemComponent::ActionRow(action_row)],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_item_with_separator_and_file() {
        let separator = Separator {
            id: None,
            divider: None,
            spacing: None,
        };

        let file = FileDisplay {
            id: None,
            file: UnfurledMediaItem {
                content_scan_metadata: None,
                content_type: None,
                height: None,
                proxy_url: None,
                url: "attachment://test.txt".to_owned(),
                width: None,
            },
            spoiler: None,
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![
                CollapsibleItemComponent::Separator(separator),
                CollapsibleItemComponent::File(file),
            ],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_item_with_invalid_component_in_action_row() {
        // Action row with too many buttons (6 > max 5)
        let button = Button {
            custom_id: Some("button_id".to_owned()),
            disabled: false,
            emoji: None,
            label: Some("Click".to_owned()),
            style: ButtonStyle::Primary,
            url: None,
            sku_id: None,
            id: None,
        };

        let action_row = ActionRow {
            id: None,
            components: vec![Component::Button(button); 6],
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![CollapsibleItemComponent::ActionRow(action_row)],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_err());
    }

    #[test]
    fn collapsible_item_no_components() {
        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![],
            expanded: None,
        };

        let err = collapsible_item(&item).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemComponentsCount { count } => {
                assert_eq!(count, 0);
            }
            _ => panic!(
                "expected CollapsibleItemComponentsCount, got {:?}",
                err.kind
            ),
        }
    }

    #[test]
    fn collapsible_item_too_many_components() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![
                CollapsibleItemComponent::TextDisplay(text_display);
                COLLAPSIBLE_ITEM_COMPONENTS_MAX + 1
            ],
            expanded: None,
        };

        let err = collapsible_item(&item).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemComponentsCount { count } => {
                assert_eq!(count, COLLAPSIBLE_ITEM_COMPONENTS_MAX + 1);
            }
            _ => panic!(
                "expected CollapsibleItemComponentsCount, got {:?}",
                err.kind
            ),
        }
    }

    #[test]
    fn collapsible_item_max_components_valid() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![
                CollapsibleItemComponent::TextDisplay(text_display);
                COLLAPSIBLE_ITEM_COMPONENTS_MAX
            ],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_item_min_components_valid() {
        let text_display = TextDisplay {
            id: None,
            content: "Content".to_owned(),
        };

        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![CollapsibleItemComponent::TextDisplay(text_display)],
            expanded: None,
        };

        assert!(collapsible_item(&item).is_ok());
    }

    #[test]
    fn collapsible_with_item_no_components() {
        let item = CollapsibleItem {
            label: "Label".to_owned(),
            description: None,
            components: vec![],
            expanded: None,
        };

        let component = Collapsible {
            id: None,
            items: vec![item],
        };

        let err = collapsible(&component).unwrap_err();
        match err.kind {
            ComponentValidationErrorType::CollapsibleItemComponentsCount { count } => {
                assert_eq!(count, 0);
            }
            _ => panic!(
                "expected CollapsibleItemComponentsCount, got {:?}",
                err.kind
            ),
        }
    }
}

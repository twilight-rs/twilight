use serde::{Deserialize, Serialize};

use super::UnfurledMediaItem;

/// Thumbnail containing a small image. Only usable as a accessory in a [section].
///
/// [section]: super::Section
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct Thumbnail {
    /// Alt text for the media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    /// Optional identifier for component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// A unfurled media item containing either a url or attachment.
    pub media: UnfurledMediaItem,
    /// Whether the thumbnail should be a spoiler (or blurred
    /// out). Defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spoiler: Option<bool>,
    /// Size of the thumbnail. Defaults to `LargeResponsive`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<ThumbnailSize>,
}

/// Display size of a thumbnail.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
#[serde(from = "u8", into = "u8")]
pub enum ThumbnailSize {
    /// Default, large on larger screens, medium on small screens.
    LargeResponsive,
    /// Large (85).
    Large,
    /// Medium on larger screens, small on small screens.
    MediumResponsive,
    /// Medium (60).
    Medium,
    /// Small (40).
    Small,
    /// Unknown size.
    Unknown(u8),
}

impl From<u8> for ThumbnailSize {
    fn from(value: u8) -> Self {
        match value {
            0 => ThumbnailSize::LargeResponsive,
            1 => ThumbnailSize::Large,
            2 => ThumbnailSize::MediumResponsive,
            3 => ThumbnailSize::Medium,
            4 => ThumbnailSize::Small,
            other => ThumbnailSize::Unknown(other),
        }
    }
}

impl From<ThumbnailSize> for u8 {
    fn from(value: ThumbnailSize) -> Self {
        match value {
            ThumbnailSize::LargeResponsive => 0,
            ThumbnailSize::Large => 1,
            ThumbnailSize::MediumResponsive => 2,
            ThumbnailSize::Medium => 3,
            ThumbnailSize::Small => 4,
            ThumbnailSize::Unknown(other) => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::Token;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(Thumbnail: description, id, media, spoiler, size);
    assert_impl_all!(Thumbnail: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_impl_all!(
        ThumbnailSize: Clone,
        Copy,
        Debug,
        Deserialize<'static>,
        Eq,
        Hash,
        PartialEq,
        Send,
        Serialize,
        Sync
    );

    #[test]
    fn thumbnail_size_serde() {
        serde_test::assert_tokens(&ThumbnailSize::LargeResponsive, &[Token::U8(0)]);
        serde_test::assert_tokens(&ThumbnailSize::Large, &[Token::U8(1)]);
        serde_test::assert_tokens(&ThumbnailSize::MediumResponsive, &[Token::U8(2)]);
        serde_test::assert_tokens(&ThumbnailSize::Medium, &[Token::U8(3)]);
        serde_test::assert_tokens(&ThumbnailSize::Small, &[Token::U8(4)]);
        serde_test::assert_tokens(&ThumbnailSize::Unknown(42), &[Token::U8(42)]);
    }

    #[test]
    fn thumbnail_without_size() {
        let thumbnail = Thumbnail {
            description: None,
            id: None,
            media: UnfurledMediaItem {
                content_scan_metadata: None,
                content_type: None,
                height: None,
                proxy_url: None,
                url: "https://example.com/image.png".to_string(),
                width: None,
            },
            spoiler: None,
            size: None,
        };

        serde_test::assert_tokens(
            &thumbnail,
            &[
                Token::Struct {
                    name: "Thumbnail",
                    len: 1,
                },
                Token::Str("media"),
                Token::Struct {
                    name: "UnfurledMediaItem",
                    len: 1,
                },
                Token::Str("url"),
                Token::Str("https://example.com/image.png"),
                Token::StructEnd,
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn thumbnail_with_size() {
        let thumbnail = Thumbnail {
            description: None,
            id: None,
            media: UnfurledMediaItem {
                content_scan_metadata: None,
                content_type: None,
                height: None,
                proxy_url: None,
                url: "https://example.com/image.png".to_string(),
                width: None,
            },
            spoiler: None,
            size: Some(ThumbnailSize::Small),
        };

        serde_test::assert_tokens(
            &thumbnail,
            &[
                Token::Struct {
                    name: "Thumbnail",
                    len: 2,
                },
                Token::Str("media"),
                Token::Struct {
                    name: "UnfurledMediaItem",
                    len: 1,
                },
                Token::Str("url"),
                Token::Str("https://example.com/image.png"),
                Token::StructEnd,
                Token::Str("size"),
                Token::Some,
                Token::U8(4),
                Token::StructEnd,
            ],
        );
    }
}

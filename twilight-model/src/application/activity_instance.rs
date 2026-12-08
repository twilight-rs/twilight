use serde::{Deserialize, Serialize};

use crate::id::{
    Id,
    marker::{ApplicationMarker, ChannelMarker, GenericMarker, GuildMarker, UserMarker},
};

/// An activity instance returned for an application.
///
/// [Discord docs](https://discord.com/developers/docs/resources/application#get-application-activity-instance-activity-instance-object).
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct ActivityInstance {
    /// ID of the application.
    pub application_id: Id<ApplicationMarker>,
    /// Activity instance ID.
    pub instance_id: String,
    /// Unique identifier for the launch.
    pub launch_id: Id<GenericMarker>,
    /// Location the instance is running in.
    pub location: ActivityLocation,
    /// IDs of the users currently connected to the instance.
    pub users: Vec<Id<UserMarker>>,
}

/// Location an activity instance is running in.
///
/// [Discord docs](https://discord.com/developers/docs/resources/application#get-application-activity-instance-activity-location-object).
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct ActivityLocation {
    /// Unique identifier for the location.
    pub id: String,
    /// Kind of location.
    pub kind: ActivityLocationKind,
    /// ID of the channel.
    pub channel_id: Id<ChannelMarker>,
    /// ID of the guild, if the location is in a guild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<Id<GuildMarker>>,
}

/// Kind of activity location.
///
/// [Discord docs](https://discord.com/developers/docs/resources/application#get-application-activity-instance-activity-location-kind-enum).
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[non_exhaustive]
pub enum ActivityLocationKind {
    /// Location is a guild channel.
    #[serde(rename = "gc")]
    GuildChannel,
    /// Location is a private channel, such as a DM or group DM.
    #[serde(rename = "pc")]
    PrivateChannel,
}

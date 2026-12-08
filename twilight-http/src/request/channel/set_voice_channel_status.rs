use crate::{
    client::Client,
    error::Error,
    request::{self, AuditLogReason, Request, TryIntoRequest},
    response::{marker::EmptyBody, Response, ResponseFuture},
    routing::Route,
};
use serde::Serialize;
use std::future::IntoFuture;
use twilight_model::id::{marker::ChannelMarker, Id};
use twilight_validate::{
    channel::voice_status as validate_voice_status,
    request::{audit_reason as validate_audit_reason, ValidationError},
};

#[derive(Serialize)]
struct SetVoiceChannelStatusFields<'a> {
    status: Option<&'a str>,
}

/// Set a voice channel's status.
///
/// Pass `None` as the status to clear it.
///
/// # Examples:
///
/// ```no_run
/// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # use twilight_http::Client;
/// # let client = Client::new("my token".to_owned());
/// #
/// use twilight_model::id::Id;
///
/// let channel_id = Id::new(123);
///
/// client
///     .set_voice_channel_status(channel_id, Some("now playing"))
///     .await?;
/// # Ok(()) }
/// ```
#[must_use = "requests must be configured and executed"]
pub struct SetVoiceChannelStatus<'a> {
    channel_id: Id<ChannelMarker>,
    fields: SetVoiceChannelStatusFields<'a>,
    http: &'a Client,
    reason: Result<Option<&'a str>, ValidationError>,
}

impl<'a> SetVoiceChannelStatus<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        channel_id: Id<ChannelMarker>,
        status: Option<&'a str>,
    ) -> Self {
        Self {
            channel_id,
            fields: SetVoiceChannelStatusFields { status },
            http,
            reason: Ok(None),
        }
    }
}

impl<'a> AuditLogReason<'a> for SetVoiceChannelStatus<'a> {
    fn reason(mut self, reason: &'a str) -> Self {
        self.reason = validate_audit_reason(reason).and(Ok(Some(reason)));

        self
    }
}

impl IntoFuture for SetVoiceChannelStatus<'_> {
    type Output = Result<Response<EmptyBody>, Error>;

    type IntoFuture = ResponseFuture<EmptyBody>;

    fn into_future(self) -> Self::IntoFuture {
        let http = self.http;

        match self.try_into_request() {
            Ok(request) => http.request(request),
            Err(source) => ResponseFuture::error(source),
        }
    }
}

impl TryIntoRequest for SetVoiceChannelStatus<'_> {
    fn try_into_request(self) -> Result<Request, Error> {
        if let Some(status) = self.fields.status {
            validate_voice_status(status).map_err(Error::validation)?;
        }

        let mut request = Request::builder(&Route::SetVoiceChannelStatus {
            channel_id: self.channel_id.get(),
        })
        .json(&self.fields);

        if let Some(reason) = self.reason.map_err(Error::validation)? {
            request = request.headers(request::audit_header(reason)?);
        }

        request.build()
    }
}

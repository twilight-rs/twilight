use crate::{
    client::Client,
    error::Error,
    request::{Request, TryIntoRequest},
    response::{Response, ResponseFuture, marker::EmptyBody},
    routing::Route,
};
use serde::Serialize;
use std::future::IntoFuture;
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, UserMarker},
};

#[derive(Serialize)]
struct AddGroupDmRecipientFields<'a> {
    access_token: &'a str,
    nick: &'a str,
}

/// Add a recipient to a group DM using their access token.
#[must_use = "requests must be configured and executed"]
pub struct AddGroupDmRecipient<'a> {
    channel_id: Id<ChannelMarker>,
    fields: AddGroupDmRecipientFields<'a>,
    http: &'a Client,
    user_id: Id<UserMarker>,
}

impl<'a> AddGroupDmRecipient<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        channel_id: Id<ChannelMarker>,
        user_id: Id<UserMarker>,
        access_token: &'a str,
        nick: &'a str,
    ) -> Self {
        Self {
            channel_id,
            fields: AddGroupDmRecipientFields { access_token, nick },
            http,
            user_id,
        }
    }
}

impl IntoFuture for AddGroupDmRecipient<'_> {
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

impl TryIntoRequest for AddGroupDmRecipient<'_> {
    fn try_into_request(self) -> Result<Request, Error> {
        Ok(Request::builder(&Route::AddGroupDmRecipient {
            channel_id: self.channel_id.get(),
            user_id: self.user_id.get(),
        })
        .json(&self.fields)
        .build())
    }
}

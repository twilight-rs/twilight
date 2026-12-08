use crate::{
    client::Client,
    error::Error,
    request::{Request, TryIntoRequest},
    response::{Response, ResponseFuture},
    routing::Route,
};
use std::future::IntoFuture;
use twilight_model::{
    application::ActivityInstance,
    id::{Id, marker::ApplicationMarker},
};

/// Get an application activity instance by its ID.
///
/// # Examples:
///
/// Get the activity instance `instance-1` of application `100`:
///
/// ```no_run
/// use twilight_http::Client;
/// use twilight_model::id::Id;
///
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let client = Client::new("my token".to_owned());
///
/// let application_id = Id::new(100);
///
/// let instance = client
///     .application_activity_instance(application_id, "instance-1")
///     .await?;
/// # Ok(()) }
/// ```
#[must_use = "requests must be configured and executed"]
pub struct GetApplicationActivityInstance<'a> {
    application_id: Id<ApplicationMarker>,
    http: &'a Client,
    instance_id: &'a str,
}

impl<'a> GetApplicationActivityInstance<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        application_id: Id<ApplicationMarker>,
        instance_id: &'a str,
    ) -> Self {
        Self {
            application_id,
            http,
            instance_id,
        }
    }
}

impl IntoFuture for GetApplicationActivityInstance<'_> {
    type Output = Result<Response<ActivityInstance>, Error>;

    type IntoFuture = ResponseFuture<ActivityInstance>;

    fn into_future(self) -> Self::IntoFuture {
        let http = self.http;

        match self.try_into_request() {
            Ok(request) => http.request(request),
            Err(source) => ResponseFuture::error(source),
        }
    }
}

impl TryIntoRequest for GetApplicationActivityInstance<'_> {
    fn try_into_request(self) -> Result<Request, Error> {
        Ok(Request::from_route(
            &Route::GetApplicationActivityInstance {
                application_id: self.application_id.get(),
                instance_id: self.instance_id,
            },
        ))
    }
}

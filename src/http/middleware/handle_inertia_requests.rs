use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::branding::Branding;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            subtitle => laravel::config().section::<Branding>().subtitle.clone(),
            "app_version" => crate::support::version::app_version(),
            "auth.user" => user,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

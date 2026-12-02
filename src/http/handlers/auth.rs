use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::notification;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::url;

use crate::http::handlers::dashboard;
use crate::models::User;
use crate::notifications::LoginLink;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginLinkRequest {
    #[validate(
        required.message("L':attribute est obligatoire."),
        email.message("L':attribute doit être une adresse e-mail valide."),
        label = "adresse e-mail"
    )]
    pub email: String,
}

pub async fn send_login_link(Valid(form): Valid<LoginLinkRequest>) -> laravel::Result<Redirect> {
    if let Some(user) = User::first_where(User::email.eq(&form.email)).await? {
        let url = url::temporary_signed_route(magic_login, 30.minutes(), &user)?;

        notification::to(&user).send(LoginLink { url }).await?;
    }

    // Toujours le même message, pour ne pas révéler quelles adresses sont membres.
    inertia::flash("link_sent", true)?;

    Ok(redirect!(show_login))
}

pub async fn magic_login(auth: Auth<User>, user: User) -> laravel::Result<Redirect> {
    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(show_login))
}

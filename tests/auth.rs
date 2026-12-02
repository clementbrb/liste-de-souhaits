use app::http::handlers::auth;
use app::models::User;
use app::notifications::LoginLink;
use laravel::notification;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::url;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn a_login_link_is_emailed_to_a_known_email(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/login");

    notifications.assert_sent_to::<LoginLink>(&user);

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_but_no_email(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();

    app.post("/login")
        .form([("email", "inconnu@famille.local")])
        .await
        .assert_redirect_to("/login");

    notifications.assert_sent_times::<LoginLink>(0);

    Ok(())
}

#[laravel::test]
async fn the_login_form_requires_a_valid_email(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", "pas-un-email")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "adresse e-mail valide")]);
}

#[laravel::test]
async fn a_valid_magic_link_logs_the_user_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let signed = url::temporary_signed_route(auth::magic_login, 30.minutes(), &user)?;

    let response = app.get(&signed).await;

    response.assert_redirect().assert_authenticated_as(&user);

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn an_invalid_magic_link_signature_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(format!("/login/magic/{}?signature=invalide", user.id))
        .await
        .assert_status(403)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logout_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/logout").acting_as(&user).await;
    response.assert_guest();

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

use app::models::User;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_mark_the_tutorial_as_seen(app: Application) {
    app.post("/tutorial/seen").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_user_can_mark_the_tutorial_as_seen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assert!(!user.has_seen_tutorial);

    app.post("/tutorial/seen").acting_as(&user).await.assert_redirect();

    assert!(User::find(user.id).await?.unwrap().has_seen_tutorial);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_shares_the_tutorial_flag_in_auth_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .satisfies("auth.user.has_seen_tutorial", |seen: bool| !seen);

    Ok(())
}

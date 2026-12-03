use app::models::User;
use laravel::prelude::*;
use laravel::testing::prelude::*;

fn app_with_subtitle() -> Application {
    app::testing::configure()
        .with_env("APP_SUBTITLE", "Famille Test")
        .create()
}

fn app_without_subtitle() -> Application {
    app::testing::configure()
        .with_env("APP_SUBTITLE", "")
        .create()
}

#[laravel::test(app = app_with_subtitle)]
async fn the_configured_app_subtitle_is_shared_with_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("subtitle", "Famille Test");

    Ok(())
}

#[laravel::test(app = app_without_subtitle)]
async fn the_app_subtitle_is_optional(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("subtitle", serde_json::Value::Null);

    Ok(())
}

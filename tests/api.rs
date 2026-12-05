use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_api_reports_the_app_build_version(app: Application) {
    app.get("/api/app-version")
        .await
        .assert_ok()
        .assert_json(json!({ "app": app::support::version::app_version() }));
}

#[laravel::test]
async fn the_app_build_version_is_shared_with_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("app_version", app::support::version::app_version());

    Ok(())
}

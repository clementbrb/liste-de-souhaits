use app::models::User;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn non_admins_cannot_reach_the_admin_pages(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/admin/members").acting_as(&member).await.assert_status(403);

    app.post("/admin/members")
        .acting_as(&member)
        .form([("name", "Nouveau"), ("email", "nouveau@famille.local")])
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_reach_the_admin_pages(app: Application) {
    app.get("/admin/members").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn an_admin_can_add_a_member_with_a_unique_email(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/admin/members")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Members")
        .has("members");

    app.post("/admin/members")
        .acting_as(&admin)
        .form([("name", "Tata"), ("email", "TATA@famille.local"), ("is_admin", "false")])
        .await
        .assert_redirect_to("/admin/members");

    let added = User::first_where(User::email.eq("tata@famille.local")).await?;
    let added = added.expect("member created with lowercased email");
    assert!(!added.is_admin);

    // Un e-mail déjà pris est refusé.
    app.post("/admin/members")
        .acting_as(&admin)
        .from("/admin/members")
        .form([("name", "Clone"), ("email", "tata@famille.local")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "déjà utilisée")]);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_toggle_roles_but_not_their_own(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.post(format!("/admin/members/{}/role", member.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/members");

    let member = member.fresh().await?.expect("member still exists");
    assert!(member.is_admin);

    app.post(format!("/admin/members/{}/role", admin.id))
        .acting_as(&admin)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_delete_a_member_but_not_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.delete(format!("/admin/members/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_status(403);

    app.delete(format!("/admin/members/{}", member.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/members");

    assert!(User::find(member.id).await?.is_none());

    Ok(())
}

use app::models::{Gift, Status, User};
use app::notifications::GiftRemovedByOwner;
use laravel::notification;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_lists_other_members_gifts(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &other).create().await?;

    // Les listes sont des props différées : absentes de la réponse initiale, chargées à part.
    let response = app.get("/").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.component("Dashboard")
        .has("days_until_christmas")
        .deferred("default", &["members", "my_gifts"]);

    page.load_deferred_props()
        .await
        .has("members")
        .has("my_gifts")
        .satisfies("members.0.gifts.0.id", |id: i64| id == gift.id);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_lists_my_own_gifts_but_not_received_ones(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let mine = Gift::factory().for_(Gift::owner, &me).create().await?;
    Gift::factory().for_(Gift::owner, &me).received().create().await?;

    let response = app.get("/").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.component("Dashboard")
        .deferred("default", &["members", "my_gifts"]);

    page.load_deferred_props()
        .await
        .has_count("my_gifts", 1)
        .satisfies("my_gifts.0.id", |id: i64| id == mine.id);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_never_reveals_who_purchased_my_own_gifts(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    Gift::factory()
        .for_(Gift::owner, &me)
        .purchased_by(&buyer)
        .create()
        .await?;

    let response = app.get("/").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.component("Dashboard")
        .deferred("default", &["members", "my_gifts"]);

    page.load_deferred_props()
        .await
        .has_count("my_gifts", 1)
        .satisfies("my_gifts.0.purchased_by", |purchased_by: serde_json::Value| {
            purchased_by.is_null()
        })
        .satisfies("my_gifts.0.purchased_at", |purchased_at: serde_json::Value| {
            purchased_at.is_null()
        })
        .missing("my_gifts.0.purchaser");

    Ok(())
}

#[laravel::test]
async fn received_gifts_are_hidden_from_the_dashboard(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    Gift::factory().for_(Gift::owner, &other).received().create().await?;

    let response = app.get("/").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.deferred("default", &["members", "my_gifts"]);

    page.load_deferred_props()
        .await
        .satisfies("members.0.gifts", |gifts: Vec<serde_json::Value>| gifts.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_mark_their_own_gift_as_purchased(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &me).create().await?;

    app.post(format!("/gifts/{}/purchased", gift.id))
        .acting_as(&me)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn a_member_can_mark_and_unmark_another_members_gift(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &other).create().await?;

    app.post(format!("/gifts/{}/purchased", gift.id))
        .acting_as(&me)
        .await
        .assert_redirect();

    let gift = gift.fresh().await?.expect("gift still exists");
    assert_eq!(gift.status, Status::Purchased);
    assert_eq!(gift.purchased_by, Some(me.id));

    // Le propriétaire ne peut pas annuler l'achat de quelqu'un d'autre.
    app.post(format!("/gifts/{}/unpurchased", gift.id))
        .acting_as(&other)
        .await
        .assert_status(404);

    app.post(format!("/gifts/{}/unpurchased", gift.id))
        .acting_as(&me)
        .await
        .assert_redirect();

    let gift = gift.fresh().await?.expect("gift still exists");
    assert_eq!(gift.status, Status::Available);
    assert_eq!(gift.purchased_by, None);

    Ok(())
}

#[laravel::test]
async fn a_gift_cannot_be_marked_purchased_twice(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let third = User::factory().create().await?;
    let gift = Gift::factory()
        .for_(Gift::owner, &other)
        .purchased_by(&me)
        .create()
        .await?;

    app.post(format!("/gifts/{}/purchased", gift.id))
        .acting_as(&third)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_member_can_add_a_gift_to_their_list(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/gifts")
        .acting_as(&me)
        .form([
            ("name", "Vélo VTT rouge"),
            ("description", "Taille L"),
            ("url", "https://example.com/vtt"),
            ("condition", "neuf"),
            ("price", "400-500 €"),
            ("desire_level", "5"),
        ])
        .await
        .assert_redirect_to("/my-gifts");

    let gift = Gift::first_where(Gift::name.eq("Vélo VTT rouge")).await?;
    let gift = gift.expect("gift created");
    assert_eq!(gift.user_id, me.id);
    assert_eq!(gift.status, Status::Available);
    assert_eq!(gift.desire_level, 5);

    Ok(())
}

#[laravel::test]
async fn a_gift_name_is_required_and_urls_must_be_valid(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/gifts")
        .acting_as(&me)
        .from("/my-gifts")
        .form([("name", ""), ("url", "pas-une-url"), ("desire_level", "9")])
        .await
        .assert_redirect_back_with_errors(&["name", "url", "desire_level"])
        .assert_invalid_messages(&[
            ("name", "obligatoire"),
            ("url", "URL valide"),
            ("desire_level", "au plus"),
        ]);

    Ok(())
}

#[laravel::test]
async fn a_member_can_update_and_delete_only_their_own_gifts(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mine = Gift::factory().for_(Gift::owner, &me).create().await?;
    let theirs = Gift::factory().for_(Gift::owner, &other).create().await?;

    app.put(format!("/gifts/{}", mine.id))
        .acting_as(&me)
        .form([("name", "Nouveau nom"), ("desire_level", "2")])
        .await
        .assert_redirect_to("/my-gifts");

    let mine = mine.fresh().await?.expect("gift still exists");
    assert_eq!(mine.name, "Nouveau nom");
    assert_eq!(mine.desire_level, 2);

    app.put(format!("/gifts/{}", theirs.id))
        .acting_as(&me)
        .form([("name", "Piraté"), ("desire_level", "1")])
        .await
        .assert_status(404);

    app.delete(format!("/gifts/{}", theirs.id))
        .acting_as(&me)
        .await
        .assert_status(404);

    app.delete(format!("/gifts/{}", mine.id))
        .acting_as(&me)
        .await
        .assert_redirect_to("/my-gifts");

    assert!(Gift::find(mine.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn my_page_never_reveals_that_a_wish_was_purchased(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    Gift::factory().for_(Gift::owner, &me).create().await?;
    Gift::factory()
        .for_(Gift::owner, &me)
        .purchased_by(&buyer)
        .create()
        .await?;

    let response = app.get("/my-gifts").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.component("MyGifts")
        .deferred("default", &["gifts", "received_gifts"]);

    page.load_deferred_props()
        .await
        .has_count("gifts", 2)
        .missing("purchased_gifts")
        .satisfies("gifts.0.purchased_by", |v: serde_json::Value| v.is_null())
        .satisfies("gifts.0.purchased_at", |v: serde_json::Value| v.is_null())
        .missing("gifts.0.purchaser")
        .satisfies("gifts.1.purchased_by", |v: serde_json::Value| v.is_null())
        .satisfies("gifts.1.purchased_at", |v: serde_json::Value| v.is_null())
        .missing("gifts.1.purchaser");

    Ok(())
}

#[laravel::test]
async fn marking_a_gift_received_moves_it_to_the_received_accordion(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &me).create().await?;

    let response = app.get("/my-gifts").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.component("MyGifts")
        .deferred("default", &["gifts", "received_gifts"]);

    page.load_deferred_props()
        .await
        .has_count("gifts", 1)
        .has_count("received_gifts", 0);

    app.post(format!("/gifts/{}/received", gift.id))
        .acting_as(&me)
        .await
        .assert_redirect_to("/my-gifts");

    let gift = gift.fresh().await?.expect("gift still exists");
    assert_eq!(gift.status, Status::Received);
    assert!(gift.received_at.is_some());

    let response = app.get("/my-gifts").acting_as(&me).await;
    response.assert_ok();
    response
        .assert_inertia()
        .load_deferred_props()
        .await
        .has_count("gifts", 0)
        .has_count("received_gifts", 1)
        .satisfies("received_gifts.0.id", |id: i64| id == gift.id);

    Ok(())
}

#[laravel::test]
async fn deleting_a_purchased_gift_notifies_the_purchaser(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let me = User::factory().create().await?;
    let purchaser = User::factory().create().await?;
    let gift = Gift::factory()
        .for_(Gift::owner, &me)
        .purchased_by(&purchaser)
        .create()
        .await?;

    app.delete(format!("/gifts/{}", gift.id))
        .acting_as(&me)
        .await
        .assert_redirect_to("/my-gifts");

    notifications.assert_sent_to::<GiftRemovedByOwner>(&purchaser);

    Ok(())
}

#[laravel::test]
async fn the_member_page_forbids_your_own_list(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get(format!("/members/{}", me.id))
        .acting_as(&me)
        .await
        .assert_status(403);

    app.get(format!("/members/{}", other.id))
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .component("MemberGifts")
        .equals("member.id", other.id);

    Ok(())
}

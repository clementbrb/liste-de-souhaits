use app::actions::chat::send_unread_messages_recap;
use app::jobs::NotifyUnreadMessage;
use app::models::{Conversation, Gift, Message, User};
use app::notifications::{NewChatMessage, UnreadMessagesRecap};
use laravel::notification;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn chat_setup() -> laravel::Result<(User, User, Gift, Conversation)> {
    let me = User::factory().create().await?;
    let owner = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &owner).create().await?;
    let conversation = Conversation::factory()
        .for_(Conversation::gift, &gift)
        .initiated_by(&me)
        .create()
        .await?;

    Ok((me, owner, gift, conversation))
}

#[laravel::test]
async fn a_member_can_start_one_anonymous_chat_per_gift(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let owner = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &owner).create().await?;

    app.post(format!("/gifts/{}/chat", gift.id))
        .acting_as(&me)
        .await
        .assert_redirect();

    let conversation = Conversation::first_where(Conversation::gift_id.eq(gift.id))
        .await?
        .expect("conversation created");
    assert_eq!(conversation.initiator_id, me.id);

    // Un second lancement réutilise la même conversation.
    app.post(format!("/gifts/{}/chat", gift.id))
        .acting_as(&me)
        .await
        .assert_redirect();

    assert_eq!(
        Conversation::query()
            .filter(Conversation::gift_id.eq(gift.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_start_a_chat_about_their_own_gift(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let gift = Gift::factory().for_(Gift::owner, &me).create().await?;

    app.post(format!("/gifts/{}/chat", gift.id))
        .acting_as(&me)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn only_the_two_participants_can_open_a_conversation(app: Application) -> laravel::Result<()> {
    let (me, owner, _gift, conversation) = chat_setup().await?;
    let third = User::factory().create().await?;

    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&third)
        .await
        .assert_status(404);

    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Conversation");

    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Conversation");

    Ok(())
}

#[laravel::test]
async fn viewing_a_conversation_marks_incoming_messages_as_read(app: Application) -> laravel::Result<()> {
    let (me, owner, _gift, conversation) = chat_setup().await?;

    app.post(format!("/conversations/{}/messages", conversation.id))
        .acting_as(&me)
        .form([("body", "C'est quelle taille exactement ?")])
        .await
        .assert_redirect();

    let message = Message::first_where(Message::conversation_id.eq(conversation.id))
        .await?
        .expect("message created");
    assert!(!message.is_read());

    // Le propriétaire ouvre la conversation : le message passe à « lu »
    // et l'auteur lui apparaît comme « Anonyme ».
    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("messages.0.sender_name", |name: String| name == "Anonyme")
        .satisfies("messages.0.status", |status: String| status == "read");

    let message = message.fresh().await?.expect("message still exists");
    assert!(message.is_read());

    // L'auteur revoit son message marqué « lu ».
    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("messages.0.from_me", |from_me: bool| from_me)
        .satisfies("messages.0.status", |status: String| status == "read");

    Ok(())
}

#[laravel::test]
async fn a_started_chat_is_visible_on_the_wish_lists(app: Application) -> laravel::Result<()> {
    let (me, owner, _gift, conversation) = chat_setup().await?;

    let response = app.get("/").acting_as(&me).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.deferred("default", &["members", "my_gifts"]);

    page.load_deferred_props()
        .await
        .satisfies("members.0.gifts.0.conversation.id", |id: i64| id == conversation.id);

    let response = app.get(format!("/members/{}", owner.id)).acting_as(&me).await;
    response.assert_ok();
    response
        .assert_inertia()
        .deferred("default", &["gifts"])
        .load_deferred_props()
        .await
        .satisfies("gifts.0.conversation.id", |id: i64| id == conversation.id);

    Ok(())
}

#[laravel::test]
async fn no_chat_info_is_shown_when_no_conversation_exists(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let owner = User::factory().create().await?;
    Gift::factory().for_(Gift::owner, &owner).create().await?;

    let response = app.get("/").acting_as(&me).await;
    response.assert_ok();
    response
        .assert_inertia()
        .deferred("default", &["members", "my_gifts"])
        .load_deferred_props()
        .await
        .satisfies("members.0.gifts.0.conversation", |conversation: serde_json::Value| {
            conversation.is_null()
        });

    Ok(())
}

#[laravel::test]
async fn the_initiator_sees_the_contacted_member_name_but_the_owner_does_not(app: Application) -> laravel::Result<()> {
    let (me, owner, _gift, conversation) = chat_setup().await?;

    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("contact_name", |name: String| name == owner.name);

    app.get(format!("/conversations/{}", conversation.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("contact_name", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_third_member_cannot_post_in_a_conversation(app: Application) -> laravel::Result<()> {
    let (_me, _owner, _gift, conversation) = chat_setup().await?;
    let third = User::factory().create().await?;

    app.post(format!("/conversations/{}/messages", conversation.id))
        .acting_as(&third)
        .form([("body", "Je m'incruste")])
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn posting_a_message_schedules_a_notification_one_hour_later(app: Application) -> laravel::Result<()> {
    let queue = laravel::queue::fake();
    let (me, _owner, _gift, conversation) = chat_setup().await?;

    app.post(format!("/conversations/{}/messages", conversation.id))
        .acting_as(&me)
        .form([("body", "Un détail sur ce souhait ?")])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<NotifyUnreadMessage>(|job| job.delay() == 1.hours());

    Ok(())
}

#[laravel::test]
async fn an_unread_message_notifies_the_recipient(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let (me, owner, _gift, conversation) = chat_setup().await?;
    let message = Message::factory()
        .for_(Message::conversation, &conversation)
        .for_(Message::sender, &me)
        .create()
        .await?;

    app.job(NotifyUnreadMessage { message_id: message.id })
        .await
        .assert_succeeded();

    notifications.assert_sent_to::<NewChatMessage>(&owner);

    Ok(())
}

#[laravel::test]
async fn a_read_message_does_not_notify(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let (me, owner, _gift, conversation) = chat_setup().await?;
    let message = Message::factory()
        .for_(Message::conversation, &conversation)
        .for_(Message::sender, &me)
        .read()
        .create()
        .await?;

    app.job(NotifyUnreadMessage { message_id: message.id })
        .await
        .assert_succeeded();

    notifications.assert_not_sent_to::<NewChatMessage>(&owner);

    Ok(())
}

#[laravel::test]
async fn the_daily_recap_lists_unread_messages(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let (me, owner, _gift, conversation) = chat_setup().await?;
    Message::factory()
        .for_(Message::conversation, &conversation)
        .for_(Message::sender, &me)
        .create()
        .await?;

    send_unread_messages_recap().await?;

    notifications.assert_sent_to::<UnreadMessagesRecap>(&owner);

    Ok(())
}

#[laravel::test]
async fn the_daily_recap_sends_nothing_when_everything_is_read(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let (me, _owner, _gift, conversation) = chat_setup().await?;
    Message::factory()
        .for_(Message::conversation, &conversation)
        .for_(Message::sender, &me)
        .read()
        .create()
        .await?;

    send_unread_messages_recap().await?;

    notifications.assert_nothing_sent();

    Ok(())
}

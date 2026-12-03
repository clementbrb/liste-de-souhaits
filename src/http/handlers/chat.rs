use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde::Serialize;

use crate::jobs::NotifyUnreadMessage;
use crate::models::{Conversation, Gift, Message, User};

#[laravel::input]
#[validate(authenticated)]
pub struct MessageForm {
    #[validate(
        required.message("Le :attribute est obligatoire."),
        max_length(2000).message("Le :attribute ne doit pas dépasser :max caractères."),
        label = "message"
    )]
    pub body: String,
}

#[derive(Serialize)]
pub struct MessageView {
    pub id: i64,
    pub body: String,
    pub from_me: bool,
    pub sender_name: String,
    pub status: &'static str,
    pub created_at: laravel::time::Timestamp,
}

pub async fn start(user: Authenticated<User>, gift: Gift) -> laravel::Result<Redirect> {
    // On ne contacte pas anonymement l'auteur de son propre souhait.
    laravel::abort_if(gift.user_id == user.id, 403)?;

    let conversation = match Conversation::query()
        .filter(Conversation::gift_id.eq(gift.id))
        .first()
        .await?
    {
        // Une seule conversation par souhait.
        Some(conversation) => conversation,
        None => {
            create!(Conversation {
                gift: &gift,
                initiator: &*user,
            })
            .await?
        }
    };

    Ok(redirect!(show, conversation.id))
}

pub async fn show(user: Authenticated<User>, conversation: Conversation) -> laravel::Result<Page> {
    let conversation = Conversation::query()
        .filter(Conversation::id.eq(conversation.id))
        .with(Conversation::gift)
        .first_or_fail()
        .await?;

    let is_initiator = conversation.initiator_id == user.id;
    let is_owner = conversation.gift.user_id == user.id;
    laravel::abort_unless(is_initiator || is_owner, 404)?;

    // Celui qui lance le chat voit le nom du membre contacté ;
    // le propriétaire du souhait garde l'expéditeur anonyme.
    let contact_name = if is_initiator {
        Some(User::find_or_fail(conversation.gift.user_id).await?.name)
    } else {
        None
    };

    // Ouvrir la conversation marque comme lus les messages reçus.
    update!(Message::query().filter(
        Message::conversation_id.eq(conversation.id)
            & Message::sender_id.ne(user.id)
            & Message::read_at.is_null(),
    ) {
        read_at: laravel::now(),
    })
    .await?;

    let messages = Message::query()
        .filter(Message::conversation_id.eq(conversation.id))
        .with(Message::sender)
        .order_by(Message::created_at.asc())
        .get()
        .await?;

    let views = messages
        .iter()
        .map(|message| {
            let from_me = message.sender_id == user.id;
            // Le propriétaire du souhait ne doit pas savoir qui lui écrit.
            let sender_name = if is_owner && !from_me {
                "Anonyme".to_owned()
            } else {
                message.sender.name.clone()
            };

            MessageView {
                id: message.id,
                body: message.body.clone(),
                from_me,
                sender_name,
                status: if message.is_read() { "read" } else { "sent" },
                created_at: message.created_at,
            }
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Conversation",
        props! {
            conversation_id => conversation.id,
            gift => &*conversation.gift,
            messages => views,
            is_initiator,
            contact_name,
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    conversation: Conversation,
    Valid(form): Valid<MessageForm>,
) -> laravel::Result<Redirect> {
    let conversation = Conversation::query()
        .filter(Conversation::id.eq(conversation.id))
        .with(Conversation::gift)
        .first_or_fail()
        .await?;

    let is_initiator = conversation.initiator_id == user.id;
    let is_owner = conversation.gift.user_id == user.id;
    laravel::abort_unless(is_initiator || is_owner, 404)?;

    let message = create!(conversation.messages() {
        sender: &*user,
        body: &form.body,
        read_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    // Mail au destinataire après 1h si le message n'a pas été lu.
    NotifyUnreadMessage { message_id: message.id }
        .dispatch()
        .delay(1.hours())
        .await?;

    Ok(redirect!(show, conversation.id))
}

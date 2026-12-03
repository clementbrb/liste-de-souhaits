use std::collections::HashMap;

use laravel::notification;
use laravel::prelude::*;

use crate::models::{Conversation, Message, User};
use crate::notifications::{RecapItem, UnreadMessagesRecap};

/// Envoie à chaque membre un récapitulatif de ses messages non lus.
/// Aucun mail si personne n'a de message en attente.
pub async fn send_unread_messages_recap() -> laravel::Result<()> {
    let unread = Message::query()
        .filter(Message::read_at.is_null())
        .order_by(Message::created_at.asc())
        .get()
        .await?;

    if unread.is_empty() {
        return Ok(());
    }

    let conversation_ids = unread
        .iter()
        .map(|message| message.conversation_id)
        .collect::<Vec<_>>();

    let conversations = Conversation::query()
        .filter(Conversation::id.is_in(&conversation_ids))
        .with(Conversation::gift)
        .get()
        .await?;

    let mut by_recipient: HashMap<i64, Vec<RecapItem>> = HashMap::new();

    for message in &unread {
        let Some(conversation) = conversations
            .iter()
            .find(|conversation| conversation.id == message.conversation_id)
        else {
            continue;
        };

        by_recipient
            .entry(conversation.recipient_id(message.sender_id))
            .or_default()
            .push(RecapItem {
                gift_name: conversation.gift.name.clone(),
                url: route!(crate::http::handlers::chat::show, conversation.id)?,
            });
    }

    for (recipient_id, items) in by_recipient {
        let recipient = User::find_or_fail(recipient_id).await?;

        notification::to(&recipient)
            .send(UnreadMessagesRecap { items })
            .await?;
    }

    Ok(())
}

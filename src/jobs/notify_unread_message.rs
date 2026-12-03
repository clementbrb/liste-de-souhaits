use laravel::notification;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::models::{Conversation, Message, User};
use crate::notifications::NewChatMessage;

#[derive(Queueable)]
pub struct NotifyUnreadMessage {
    pub message_id: i64,
}

#[job]
impl NotifyUnreadMessage {
    async fn handle(self) -> laravel::Result<()> {
        let Some(message) = Message::find(self.message_id).await? else {
            return Ok(());
        };

        // Le message a été lu entre-temps : pas de mail.
        if message.is_read() {
            return Ok(());
        }

        let conversation = Conversation::query()
            .filter(Conversation::id.eq(message.conversation_id))
            .with(Conversation::gift)
            .first_or_fail()
            .await?;

        let recipient = User::find_or_fail(conversation.recipient_id(message.sender_id)).await?;
        let url = route!(crate::http::handlers::chat::show, conversation.id)?;

        notification::to(&recipient)
            .send(NewChatMessage {
                gift_name: conversation.gift.name.clone(),
                url,
            })
            .await?;

        Ok(())
    }
}

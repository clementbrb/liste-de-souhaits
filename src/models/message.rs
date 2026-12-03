use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Conversation, User};

#[model]
pub struct Message {
    pub id: i64,
    pub conversation_id: i64,
    pub sender_id: i64,
    pub body: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "conversation_id")]
    pub conversation: BelongsTo<Conversation>,
    #[belongs_to(foreign_key = "sender_id")]
    pub sender: BelongsTo<User>,
}

impl Message {
    pub fn is_read(&self) -> bool {
        self.read_at.is_some()
    }
}

#[factory(Message)]
pub struct MessageFactory;

impl MessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Message> {
        create!(Message {
            conversation: Conversation::factory(),
            sender: User::factory(),
            body: fake.sentence(),
            read_at: None,
        })
    }

    pub fn read(self) -> Self {
        self.state(|message, fake| message.read_at(fake.past(1.hour())))
    }
}

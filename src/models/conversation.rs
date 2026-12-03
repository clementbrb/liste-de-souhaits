use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Gift, Message, User};

#[model]
pub struct Conversation {
    pub id: i64,
    pub gift_id: i64,
    pub initiator_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "gift_id")]
    pub gift: BelongsTo<Gift>,
    #[belongs_to(foreign_key = "initiator_id")]
    pub initiator: BelongsTo<User>,
    #[has_many]
    pub messages: HasMany<Message>,
}

impl Conversation {
    /// The participant who receives a message: the gift owner, unless they sent it.
    pub fn recipient_id(&self, sender_id: i64) -> i64 {
        if sender_id == self.gift.user_id {
            self.initiator_id
        } else {
            self.gift.user_id
        }
    }
}

#[factory(Conversation)]
pub struct ConversationFactory;

impl ConversationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Conversation> {
        create!(Conversation {
            gift: Gift::factory(),
            initiator: User::factory(),
        })
    }

    pub fn initiated_by(self, user: &User) -> Self {
        let initiator_id = user.id;

        self.state(move |conversation, _| conversation.initiator_id(initiator_id))
    }
}

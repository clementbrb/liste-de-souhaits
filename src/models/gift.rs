use laravel::model::{BelongsTo, Faker, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Conversation, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Available,
    Purchased,
    Received,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Neuf,
    Occasion,
}

#[model]
pub struct Gift {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub condition: Option<Condition>,
    pub price: Option<String>,
    pub desire_level: i16,
    pub status: Status,
    pub purchased_by: Option<i64>,
    pub purchased_at: Option<Timestamp>,
    pub received_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub owner: BelongsTo<User>,
    #[belongs_to(foreign_key = "purchased_by")]
    pub purchaser: BelongsTo<Option<User>>,
    #[has_one]
    pub conversation: HasOne<Option<Conversation>>,
}

impl Gift {
    pub fn is_available(&self) -> bool {
        self.status == Status::Available
    }

    pub fn is_purchased(&self) -> bool {
        self.status == Status::Purchased
    }

    pub fn is_received(&self) -> bool {
        self.status == Status::Received
    }
}

#[factory(Gift)]
pub struct GiftFactory;

impl GiftFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Gift> {
        let description = fake.boolean(70).then(|| fake.sentence());
        let url = fake.boolean(50).then(|| fake.url());
        let condition = fake
            .boolean(80)
            .then(|| *fake.pick(&[Condition::Neuf, Condition::Occasion]));
        let price = fake
            .boolean(60)
            .then(|| fake.pick(&["15 €", "20-30 €", "45 €", "100-150 €"]).to_owned());

        create!(Gift {
            owner: User::factory(),
            name: fake.words(3),
            description,
            url,
            condition,
            price,
            desire_level: fake.number(1..=5),
            status: Status::Available,
        })
    }

    pub fn purchased_by(self, user: &User) -> Self {
        let purchaser_id = user.id;

        self.state(move |gift, fake| {
            gift.status(Status::Purchased)
                .purchased_by(purchaser_id)
                .purchased_at(fake.past(2.weeks()))
        })
    }

    pub fn received(self) -> Self {
        self.state(|gift, fake| gift.status(Status::Received).received_at(fake.past(1.week())))
    }
}

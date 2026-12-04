use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::notification::ReceivesMail;
use laravel::time::Timestamp;

use crate::models::Gift;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub has_seen_tutorial: bool,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub gifts: HasMany<Gift>,
    #[has_many(foreign_key = "purchased_by")]
    pub purchased_gifts: HasMany<Gift>,
}

impl ReceivesMail for User {
    fn mail_address(&self) -> Option<Address> {
        Some(Address::new(&self.email).with_name(&self.name))
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            is_admin: false,
            has_seen_tutorial: false,
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }
}

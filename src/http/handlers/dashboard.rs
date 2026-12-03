use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Gift, Status, User};
use crate::support::christmas;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let mut members = User::query()
        .filter(User::id.ne(user.id))
        .with(User::gifts.query(|gifts| {
            gifts
                .filter(Gift::status.ne(Status::Received))
                .with(Gift::purchaser)
                .order_by(Gift::desire_level.desc())
                .order_by(Gift::created_at.desc())
        }))
        .get()
        .await?;

    members.sort_by(|a, b| a.name.cmp(&b.name));

    let my_gifts = user
        .gifts()
        .filter(Gift::status.ne(Status::Received))
        .with(Gift::purchaser)
        .order_by(Gift::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            members,
            my_gifts,
            days_until_christmas => christmas::days_until_next_christmas(),
        },
    ))
}

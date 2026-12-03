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
                .with(Gift::conversation)
                .order_by(Gift::desire_level.desc())
                .order_by(Gift::created_at.desc())
        }))
        .get()
        .await?;

    members.sort_by(|a, b| a.name.cmp(&b.name));

    // On ne divulgue aucun achat sur ses propres souhaits.
    let mut my_gifts = user
        .gifts()
        .filter(Gift::status.ne(Status::Received))
        .order_by(Gift::created_at.desc())
        .get()
        .await?;

    for gift in &mut my_gifts {
        gift.purchased_by = None;
        gift.purchased_at = None;
    }

    Ok(inertia::render(
        "Dashboard",
        props! {
            members,
            my_gifts,
            days_until_christmas => christmas::days_until_next_christmas(),
        },
    ))
}

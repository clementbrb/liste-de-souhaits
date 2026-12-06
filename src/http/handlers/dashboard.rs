use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Gift, Status, User};
use crate::support::christmas;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id;

    Ok(inertia::render(
        "Dashboard",
        props! {
            // Listes chargées à part : le front affiche un skeleton entre-temps.
            members => inertia::defer(async move || -> laravel::Result<Vec<User>> {
                let mut members = User::query()
                    .filter(User::id.ne(user_id))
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

                Ok(members)
            }),
            my_gifts => inertia::defer(async move || -> laravel::Result<Vec<Gift>> {
                // On ne divulgue aucun achat sur ses propres souhaits.
                let mut my_gifts = Gift::query()
                    .filter(Gift::user_id.eq(user_id))
                    .filter(Gift::status.ne(Status::Received))
                    .order_by(Gift::created_at.desc())
                    .get()
                    .await?;

                for gift in &mut my_gifts {
                    gift.purchased_by = None;
                    gift.purchased_at = None;
                }

                Ok(my_gifts)
            }),
            days_until_christmas => christmas::days_until_next_christmas(),
        },
    ))
}

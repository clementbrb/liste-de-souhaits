use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Gift, Status, User};

pub async fn show(Authenticated(me): Authenticated<User>, user: User) -> laravel::Result<Page> {
    if user.id == me.id {
        laravel::abort!(403, "Ceci est ta propre liste.");
    }

    let user_id = user.id;

    Ok(inertia::render(
        "MemberGifts",
        props! {
            member => user,
            // Liste chargée à part : le front affiche un skeleton entre-temps.
            gifts => inertia::defer(async move || {
                Gift::query()
                    .filter(Gift::user_id.eq(user_id))
                    .filter(Gift::status.ne(Status::Received))
                    .with(Gift::purchaser)
                    .with(Gift::conversation)
                    .order_by(Gift::desire_level.desc())
                    .order_by(Gift::created_at.desc())
                    .get()
                    .await
            }),
        },
    ))
}

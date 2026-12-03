use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Gift, Status, User};

pub async fn show(Authenticated(me): Authenticated<User>, user: User) -> laravel::Result<Page> {
    if user.id == me.id {
        laravel::abort!(403, "Ceci est ta propre liste.");
    }

    let gifts = user
        .gifts()
        .filter(Gift::status.ne(Status::Received))
        .with(Gift::purchaser)
        .with(Gift::conversation)
        .order_by(Gift::desire_level.desc())
        .order_by(Gift::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("MemberGifts", props! { member => user, gifts }))
}

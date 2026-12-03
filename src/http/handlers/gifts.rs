use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Gift, Status, User};

pub async fn mark_purchased(user: Authenticated<User>, gift: Gift) -> laravel::Result<Redirect> {
    // On ne peut pas acheter son propre souhait.
    laravel::abort_if(gift.user_id == user.id, 403)?;

    let mut gift = Gift::query()
        .filter(Gift::id.eq(gift.id) & Gift::status.eq(Status::Available))
        .first_or_fail()
        .await?;

    update!(gift {
        status: Status::Purchased,
        purchased_by: user.id,
        purchased_at: laravel::now(),
    })
    .await?;

    inertia::flash("message", "Souhait noté comme acheté.")?;

    Ok(Redirect::back())
}

pub async fn unmark_purchased(user: Authenticated<User>, gift: Gift) -> laravel::Result<Redirect> {
    let mut gift = Gift::query()
        .filter(Gift::id.eq(gift.id) & Gift::status.eq(Status::Purchased) & Gift::purchased_by.eq(user.id))
        .first_or_fail()
        .await?;

    update!(gift {
        status: Status::Available,
        purchased_by: None::<i64>,
        purchased_at: None::<Timestamp>,
    })
    .await?;

    inertia::flash("message", "Souhait remis comme disponible.")?;

    Ok(Redirect::back())
}

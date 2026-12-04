use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

pub async fn mark_seen(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let mut user = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;

    update!(user {
        has_seen_tutorial: true,
    })
    .await?;

    Ok(Redirect::back())
}

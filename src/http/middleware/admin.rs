use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;

#[middleware]
pub async fn ensure_user_is_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let is_admin = auth.user().await?.is_some_and(|user| user.is_admin);

    if !is_admin {
        laravel::abort!(403, "Réservé à l'administrateur.");
    }

    Ok(next.run(request).await)
}

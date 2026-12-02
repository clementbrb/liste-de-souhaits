use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, gifts};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::send_login_link);
        route
            .get("/login/magic/{user}", auth::magic_login)
            .middleware(ValidateSignature);
    });

    route.post("/logout", auth::logout).middleware(Authenticate);

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);

        route.post("/cadeaux/{gift}/achete", gifts::mark_purchased);
        route.post("/cadeaux/{gift}/non-achete", gifts::unmark_purchased);
    });

    route.fallback(async || laravel::abort(404));
}

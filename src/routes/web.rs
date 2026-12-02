use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, dashboard, gifts, member_gifts, my_gifts};
use crate::http::middleware::ensure_user_is_admin;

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
        route.get("/ma-liste", my_gifts::show);
        route.get("/membre/{user}", member_gifts::show);

        route.post("/cadeaux", my_gifts::store);
        route.put("/cadeaux/{gift}", my_gifts::update);
        route.delete("/cadeaux/{gift}", my_gifts::destroy);
        route.post("/cadeaux/{gift}/recu", my_gifts::mark_received);
        route.post("/cadeaux/{gift}/achete", gifts::mark_purchased);
        route.post("/cadeaux/{gift}/non-achete", gifts::unmark_purchased);

        route.prefix("/admin").middleware(ensure_user_is_admin).group(|route| {
            route.get("/membres", admin::show);
            route.post("/membres", admin::store);
            route.post("/membres/{user}/role", admin::toggle_admin);
            route.delete("/membres/{user}", admin::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}

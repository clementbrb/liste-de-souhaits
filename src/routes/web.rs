use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, chat, dashboard, gifts, member_gifts, my_gifts, tutorial};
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
        route.get("/my-gifts", my_gifts::show);
        route.get("/members/{user}", member_gifts::show);

        route.post("/gifts", my_gifts::store);
        route.put("/gifts/{gift}", my_gifts::update);
        route.delete("/gifts/{gift}", my_gifts::destroy);
        route.post("/gifts/{gift}/received", my_gifts::mark_received);
        route.post("/gifts/{gift}/purchased", gifts::mark_purchased);
        route.post("/gifts/{gift}/unpurchased", gifts::unmark_purchased);
        route.post("/gifts/{gift}/chat", chat::start);

        route.post("/tutorial/seen", tutorial::mark_seen);

        route.get("/conversations/{conversation}", chat::show);
        route.post("/conversations/{conversation}/messages", chat::store);

        route.prefix("/admin").middleware(ensure_user_is_admin).group(|route| {
            route.get("/members", admin::show);
            route.post("/members", admin::store);
            route.post("/members/{user}/role", admin::toggle_admin);
            route.delete("/members/{user}", admin::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}

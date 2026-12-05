use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/app-version", async || {
        Json(json!({ "app": crate::support::version::app_version() }))
    });
}

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{applications, auth, countries, dashboard, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    /*
     * authentication
     */
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);

        /*
         * countires
         */
        route.prefix("/countries").group(|route| {
            route.get("/", countries::index);
            route.post("/", countries::store);
        });

        /*
         * applications
         */
        route.prefix("/applications").group(|route| {
            route.get("/", applications::index);
            route.post("/", applications::store);
            route.put("/{application}", applications::update);
            route.put("/{application}/process", applications::process);
            route.put("/{application}/approve", applications::approve);
            route.put("/{application}/reject", applications::reject);
        });

        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}

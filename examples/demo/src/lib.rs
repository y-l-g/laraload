//! A Laravel for Rust application that mounts Laraload at `/admin`.

use laraload::Laraload;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub mod testing;

/// The demo, as `main` serves it and its tests start from.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_providers(|providers| {
            providers.add(Laraload::new());
        })
        .with_routing(|routing, _| {
            routing
                .web(|route| {
                    route.redirect("/", "/admin");
                })
                .health("/up");
        })
}

/// A new instance of the demo.
#[must_use]
pub fn create() -> Application {
    configure().create()
}

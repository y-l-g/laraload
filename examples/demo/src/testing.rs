//! The demo as its tests run it.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// A fresh demo for one test, on its own copy of the database.
#[must_use]
pub fn create() -> Application {
    configure().create()
}

/// The demo with test settings, reading `.env.testing` or `.env` first.
pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
}

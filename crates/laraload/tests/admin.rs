//! The admin's routes and assets, through a minimal application.

use laraload::Laraload;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;

fn configure(provider: Laraload) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("SESSION_DRIVER", "memory")])
        .with_providers(move |providers| {
            providers.add(provider);
        })
}

fn create() -> Application {
    configure(Laraload::new()).create()
}

#[laravel::test(app = create)]
async fn the_dashboard_renders_in_the_admin_root_view(app: Application) {
    let response = app.get("/admin").await;

    response.assert_ok().assert_see("/vendor/laraload/app.js");
    response
        .assert_inertia()
        .component("Dashboard")
        .equals("laraload.version", env!("CARGO_PKG_VERSION"));
}

#[laravel::test(app = create)]
async fn a_browser_holding_another_bundle_reloads_in_full(app: Application) {
    app.get("/admin")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", "another-bundle")
        .await
        .assert_status(409);
}

#[laravel::test(app = create)]
async fn the_admin_bundle_is_served(app: Application) {
    app.get("/vendor/laraload/app.js").await.assert_ok();
    app.get("/vendor/laraload/app.css").await.assert_ok();
}

#[laravel::test]
async fn the_admin_path_can_change() {
    let app = configure(Laraload::new().path("/cms")).create();

    app.get("/cms").await.assert_ok();
    app.get("/admin").await.assert_not_found();
}

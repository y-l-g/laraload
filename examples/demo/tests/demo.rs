//! The demo boots against PostgreSQL and serves the admin.

use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::create)]
async fn the_home_page_redirects_to_the_admin(app: Application) {
    app.get("/").await.assert_redirect_to("/admin");
}

#[laravel::test(app = app::testing::create)]
async fn the_admin_renders(app: Application) {
    app.get("/admin")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");
}

#[laravel::test(app = app::testing::create)]
async fn the_health_check_answers(app: Application) {
    app.get("/up").await.assert_ok();
}

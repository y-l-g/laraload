//! The admin's HTTP layer: its middleware, its root view and its pages.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use laravel::cookie::EncryptCookies;
use laravel::embed::Embedded;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{MiddlewareGroup, Request};
use laravel::inertia::{self, Page, Props, RootPage, props};
use laravel::session::StartSession;
use laravel::view::Html;

/// The namespace the admin bundle is served under, at `/vendor/laraload/`.
pub(crate) const ASSETS: &str = "laraload";

const SCRIPT: &str = "app.js";
const STYLESHEET: &str = "app.css";

/// The admin bundle that `packages/admin` builds into `dist/`.
pub(crate) fn bundle() -> Embedded {
    laravel::embed!("dist")
}

/// The asset version Inertia compares on each visit: a hash of the bundle, so a browser holding
/// an older admin reloads it in full.
static VERSION: LazyLock<String> = LazyLock::new(|| {
    let bundle = bundle();
    let mut hasher = DefaultHasher::new();
    for file in [SCRIPT, STYLESHEET] {
        bundle.get(file).hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
});

/// The admin's middleware: those of Laravel's `web` group, then its own Inertia middleware.
pub(crate) fn middleware() -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(EncryptCookies::default())
        .with(StartSession)
        .with(PreventRequestForgery::new())
        .with(inertia::middleware(AdminInertia))
}

struct AdminInertia;

impl inertia::Middleware for AdminInertia {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        let script = laravel::url::vendor_asset(ASSETS, SCRIPT);
        let stylesheet = laravel::url::vendor_asset(ASSETS, STYLESHEET);

        Ok(Html::raw(format!(
            r#"<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <link rel="stylesheet" href="{stylesheet}">
        <script type="module" src="{script}"></script>
        {head}
    </head>
    <body>
        {body}
    </body>
</html>"#,
            stylesheet = escape_attribute(&stylesheet),
            script = escape_attribute(&script),
            head = page.head().as_str(),
            body = page.body().as_str(),
        )))
    }

    fn version(&self) -> Option<String> {
        Some(VERSION.clone())
    }

    fn share(&self, _request: &Request) -> impl Future<Output = laravel::Result<Props>> + Send {
        let props = props! {
            laraload => props! { version => env!("CARGO_PKG_VERSION") },
        };
        async { Ok(props) }
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// `GET /admin`: the dashboard.
pub(crate) async fn dashboard() -> Page {
    inertia::render("Dashboard", ())
}

fn escape_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

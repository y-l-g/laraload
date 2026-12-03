use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::admin;

/// The service provider that mounts Laraload in an application.
#[derive(Debug, Clone)]
pub struct Laraload {
    path: String,
}

impl Laraload {
    /// A provider that serves the admin at `/admin`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            path: "/admin".to_owned(),
        }
    }

    /// Serve the admin under another path, such as `/cms`.
    #[must_use]
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }
}

impl Default for Laraload {
    fn default() -> Self {
        Self::new()
    }
}

impl ServiceProvider for Laraload {
    fn register(&self, app: &mut Registrar) {
        let path = self.path.clone();

        app.routing().assets(admin::ASSETS, admin::bundle());
        // Outside the `web` group: the admin brings its own Inertia middleware and root view,
        // so the application's Inertia middleware and frontend bundle never see its pages.
        app.routing().routes(move |route| {
            route.prefix(&path).middleware(admin::middleware()).group(|route| {
                route.get("/", admin::dashboard);
            });
        });
    }
}

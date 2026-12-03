//! Laraload: a Payload-inspired content and application platform for Laravel for Rust.
//!
//! Register [`Laraload`] as a service provider, and the application serves the admin at `/admin`:
//!
//! ```no_run
//! use laravel::Application;
//! use laraload::Laraload;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(Laraload::new());
//! });
//! ```

mod admin;
mod provider;

pub use provider::Laraload;

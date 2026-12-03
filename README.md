# Laraload

**A content and application platform for [Laravel for Rust](https://github.com/laravel/rust),
inspired by [Payload](https://payloadcms.com).**

Define your content once, in Rust. Laraload turns that definition into database tables, typed
models, a REST API, TypeScript types and a polished editorial admin built on Inertia and React.

> **Status:** early design. Nothing here is usable yet, and the APIs below are plans that will
> change. Laraload is not affiliated with Laravel or Payload.

## Why

Laravel for Rust gives you a fast, typed, single-binary backend with Inertia and React out of the
box. What it lacks is a content layer: structured content, an editorial workflow, drafts and
versions, localization, and an admin that editors enjoy using.

Laraload fills that gap. It complements back-office panels rather than competing with them: use a
panel for operations, and Laraload for content and structured data.

## A taste

```rust
use laraload::prelude::*;

#[collection(slug = "posts", drafts, versions)]
pub struct Post {
    #[field(required)]
    pub title: Text,
    #[field(unique, from = "title")]
    pub slug: Slug,
    #[field(relation = Author)]
    pub author: Relationship<Author>,
    #[field(blocks(Hero, Content, Gallery))]
    pub layout: Blocks,
    #[field(localized)]
    pub excerpt: Option<Textarea>,
}

impl Access for Post {
    fn read(ctx: &Ctx) -> Access {
        if ctx.user().is_some() {
            Access::Allow
        } else {
            Access::Where(Post::status().eq(Status::Published))
        }
    }
}
```

Register it in your application:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(Laraload::new().collection::<Post>().global::<SiteSettings>());
    })
```

You get `/admin`, `/api/posts`, a migration, a `Post` model you query with the usual ORM, and a
`Post` TypeScript type.

## Features

**Planned for 1.0**

- **Collections and globals.** Repeatable documents and single documents, including auth
  collections backed by Laravel's authentication.
- **Fields.** `text`, `textarea`, `number`, `email`, `checkbox`, `select`, `radio`, `date`, `slug`,
  `json`, `code`, `relationship` (including polymorphic), `upload`, `rich_text`, `group`, `array`,
  `blocks`, `tabs`, `row`, `collapsible`.
- **Access control.** Per operation and per field, returning allow, deny or a query that narrows
  the results.
- **Hooks.** At collection and field level, before and after validate, change, read and delete.
- **Versions and drafts.** Autosave, publish, restore, side-by-side comparison and scheduled
  publishing.
- **Localization.** Translations per field, with fallback locales.
- **Uploads.** Stored on Laravel filesystems, with image sizes and focal points.
- **Admin.** A list view with a column picker, a filter builder, saved views and bulk edit; a
  document editor with nested, reorderable blocks; live preview.
- **APIs.** A REST API with `?where[...]` queries, and a typed Local API in Rust. Both run the same
  access checks and hooks.
- **Generated TypeScript types** for the frontend.

## Architecture

```
┌──────────────────────── your Laravel for Rust app ────────────────────────┐
│                                                                           │
│  #[collection] structs ──► Laraload registry (runtime metadata)            │
│                                │                                          │
│        ┌───────────────┬──────┴──────────┬──────────────────┐             │
│        ▼               ▼                 ▼                  ▼             │
│   migrations +     Local API +       REST API          client config      │
│   ORM models       access/hooks     (/api/...)        + TS types          │
│                                                            │              │
│                                         Inertia ───────────┘              │
│                                            ▼                              │
│                               React admin (@laraload/admin)               │
└───────────────────────────────────────────────────────────────────────────┘
```

**Two packages**

- `laraload` (crate): a Laravel for Rust package registered through a `ServiceProvider`. It
  provides routes, migrations, console commands, policies and the Local API.
- `@laraload/admin` (npm): the React admin. The crate embeds a prebuilt bundle, so an app with no
  custom components needs no Node build.

**One source of truth.** A `#[collection]` derive generates the code that has to exist at compile
time: the ORM model and typed column accessors. Everything else (field definitions, access, hooks,
admin options) lives in runtime metadata. This keeps macros thin and compile times reasonable.

**Storage, Postgres first.** Scalar and `group` fields become columns. `array`, `blocks` and
localized values go in JSONB. Relationships use foreign keys or join tables. Versions are JSON
snapshots in `_<collection>_versions`. `laravel laraload:migrate` diffs your collections against
the schema and writes ordinary Laravel migrations.

**Bridging Rust and React.** The admin can't run Rust closures, so anything it needs in the browser
must be serializable:

- **Conditions** use a declarative format (for example `when("kind").eq("video")`) that the
  browser evaluates.
- **Validation** runs on the server through Laravel's validation, at save and autosave. Simple
  rules are mirrored on the client for instant feedback.
- **The client config** is a serialized, versioned description of collections and fields, sent once
  as Inertia shared data.

**Customization.** Custom React components (fields, list cells, views, dashboard widgets) are
referenced by path string and resolved by a Vite plugin that generates a component registry from
your `resources/js/laraload/` directory. You never fork the admin.

## Roadmap

| Phase | Goal | Done when |
|---|---|---|
| **0. Spike** | Prove the four hard parts | `#[collection]` with `group`, `array` and `blocks` round-trips through a migration, the model and TS types; the block editor autosaves with nested validation errors; drafts and versions work inside a transaction; an app registers a custom field component |
| **0.1 Foundations** | Collections, core fields, list and edit views | CRUD for scalar fields, relationships and uploads, with access control and hooks |
| **0.2 Content** | Structured content | `blocks`, `array`, `tabs`, rich text (Lexical), conditions |
| **0.3 Editorial** | Workflow | Drafts, versions, autosave, comparison, scheduled publishing, localization |
| **0.4 Delivery** | Frontend integration | REST API, generated TS types, live preview, a typed frontend client |
| **0.5 Polish** | Admin quality | Filter builder, saved views, bulk edit, global search, dashboard, theming |
| **1.0** | Stable | Stable API, documentation site, starter templates (blog, marketing site, docs) |
| **Later** | Ecosystem | GraphQL, plugins (SEO, redirects, search, form builder, multi-tenant), MySQL and SQLite parity |

## Requirements (planned)

- Rust 1.99+
- Laravel for Rust 0.1+
- PostgreSQL 15+
- Node 22+, only when you add custom admin components

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) covers the repository layout, running the demo and the checks.

## License

MIT, see [LICENSE](LICENSE).

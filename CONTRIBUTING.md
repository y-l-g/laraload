# Contributing

## Layout

| Path | What it holds |
| --- | --- |
| `crates/laraload` | The Laravel for Rust package: its service provider, routes and the embedded admin bundle in `dist/`. |
| `packages/admin` | The React admin (`@laraload/admin`). Its build writes `crates/laraload/dist`. |
| `examples/demo` | A Laravel for Rust application that mounts Laraload, for development and the end-to-end tests. |

## Requirements

- Rust 1.99 (`rust-toolchain.toml` pins it)
- Node 22.18+ or 24.11+
- Docker, for PostgreSQL

## Setup

```shell
npm install
docker compose up -d
cd examples/demo
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
```

The demo reads `.env` from the directory it runs in, so run its commands from `examples/demo`.

## Running the demo

Run each in its own terminal:

```shell
npm run dev
```

```shell
cd examples/demo && cargo run
```

Then open <http://localhost:8000/admin>. `npm run dev` rebuilds the bundle when a file in
`packages/admin` changes; restart the server to pick it up.

## Checks

CI runs these, and every pull request must pass them:

```shell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run check
npm run build
```

`cargo test --workspace` needs PostgreSQL running: the demo's tests each borrow a copy of its
database.

## The admin bundle

The crate embeds `crates/laraload/dist`, so applications that install Laraload need no Node
toolchain. The bundle is committed: run `npm run build` and commit `dist/` with any change to
`packages/admin`. CI fails when the committed bundle doesn't match the source.

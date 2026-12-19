<div align="center" style="margin: 24px 0 72px; padding: 0 0 40px;">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/logo-dark.svg">
    <img alt="Avnora" src=".github/assets/logo-light.svg" height="56">
  </picture>
</div>

<h2>About AvnoraRust</h2>

> **Note:** This repository contains the core code of the AvnoraRust framework. If you want to build an application using AvnoraRust, start with the [Quick Start](#quick-start).

**AvnoraRust is a full-stack Rust framework for building ambitious web applications.**

Zero-dependency pure `std` Rust framework following the **AvnoraPHP** architecture pattern: core capabilities live in `src/core/`, models in `src/models.rs`, and migrations in `migrations/`.

---

## Quick Start

```sh
cargo test
cargo run -- about
cargo run -- features:list
```

## Core Capabilities

- **Router & Middleware:** Named and dynamic routes, groups, global middleware, route middleware, and typed request/response contexts.
- **Models:** Standard `User`, `EmailLog`, and `SystemSetting` structs.
- **Migrations:** SQL migrations with `Migrator`, including the standard users, email logs, and settings tables.
- **Auth & Security:** Auth, CORS, CSRF, idempotency, rate-limit, and role middleware.
- **Application Tooling:** Cache, events, platform services, feature catalog, and CLI commands.

## Project Structure

```text
app/
  models/            Model re-exports
  middlewares/       Middleware re-exports
core/                Framework kernel and services
migrations/          Versioned SQL migrations
src/
  core/              Router, middleware, cache, migrator, platform
  models.rs          User, EmailLog, SystemSetting
  main.rs            CLI entrypoint
```

## Models & Migrations

The initial migration creates the standard `users`, `email_logs`, and `system_settings` tables.

## License

MIT ? see [LICENSE](LICENSE).

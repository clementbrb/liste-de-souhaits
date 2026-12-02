---
name: inertia-svelte
description: Builds Inertia v3 + Svelte frontend pages in this Laravel for Rust application. Use when creating pages, forms, links, shared props, or wiring Inertia responses with the Svelte adapter. Getting-started guide: https://inertiajs.com/docs/v3/getting-started/index
---

# Inertia v3 + Svelte

This project renders pages server-side from Laravel for Rust and hydrates them with **Inertia v3 + Svelte** (`@inertiajs/svelte`).

## Docs

- Getting started (v3): https://inertiajs.com/docs/v3/getting-started/index — server adapters, client adapters, routing, pages. Note: server-side examples there are Laravel PHP; for the Rust API always check the installed framework docs `<docs>/inertia.md` (see `writing-laravel-rust-apps/scripts/docs-path.sh`) and the existing `inertia-frontend` skill for the server-side contract.
- Svelte adapter specifics (createInertiaApp, Link, useForm, router): https://inertiajs.com/docs/v3/svelte (client API is adapter-specific).

## Layout in this repo

- `resources/js/app.ts` — Inertia client entry point (`createInertiaApp` from `@inertiajs/svelte`).
- `resources/js/pages/` — Page components: `inertia::render("MyGifts", ...)` → `resources/js/pages/MyGifts.svelte`.
- `resources/js/pages/Error.svelte` — Custom Inertia error page.
- `resources/views/app.html` — Root HTML template (`{{ vite(...) }}` with `.svelte` page suffix, `{{ inertia_head }}`, `{{ inertia }}`).
- `resources/css/app.css` — Tailwind CSS v4 entry point.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props, root view, error page, asset versioning.

## Conventions

- Render pages from `web` routes with `inertia::render("Page/Name", props! { ... })`; Inertia routes must run `HandleInertiaRequests` (registered on the `web` middleware group in `src/app.rs`).
- Pass only the props the page needs — never dump sensitive columns into serialized props.
- Share common props (auth user, app name, flash messages) via `HandleInertiaRequests::share`; read them in Svelte with `usePage()` / `$page.props`.
- One-time flash messages: call `inertia::flash` before redirecting, read via `usePage().flash`.
- After `POST`/`PUT`/`PATCH`/`DELETE` handlers, return `redirect!(...)` / `Redirect::to(...)` so Inertia follows cleanly. Validation errors redirect back automatically with errors on the form.
- Use `<Link href="...">` from `@inertiajs/svelte` for internal links; use `useForm` (or `router.post`) for submissions; `router.reload()` on the `laravel:restarted` event during dev.

## Verification

```sh
npm run check     # Vite Plus lint/format check
npm run build     # Production frontend build
```

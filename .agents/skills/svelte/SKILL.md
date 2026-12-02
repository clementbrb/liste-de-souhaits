---
name: svelte
description: Svelte 5 development with runes ($state, $derived, $effect, $props), components, and the SvelteKit/Vite toolchain. Use when creating or editing .svelte files, the frontend entry point, or any Svelte code in resources/js. Official AI-ready docs: https://svelte.dev/docs/ai/overview
---

# Svelte 5

This project's frontend is built with **Svelte 5** (runes mode) via the Inertia adapter (`@inertiajs/svelte`).

## Docs

- AI-ready documentation overview: https://svelte.dev/docs/ai/overview (includes `llms.txt` feeds per page, e.g. https://svelte.dev/docs/svelte/llms.txt)
- Full docs: https://svelte.dev/docs/svelte

## Conventions in this repo

- Page components live in `resources/js/pages/` and match `inertia::render("Dashboard", ...)` → `resources/js/pages/Dashboard.svelte`.
- Shared components in `resources/js/components/`, layouts in `resources/js/layouts/`, shared types in `resources/js/types/`.
- Use Svelte 5 runes, not legacy `$:` reactive statements or stores, unless a library requires them:
  - `let { prop } = $props()` for component props (typed via a TS interface or `PageProps`).
  - `let count = $state(0)` for reactive state; `$derived(...)` for computed values; `$effect(...)` for side effects.
- Type page props explicitly to match the Rust `props! { ... }` payload.
- Use Inertia's `<Link>` component for internal navigation and `useForm` / `<Form>`-style submissions from `@inertiajs/svelte` for mutations — never raw `<form>` posts.
- Styling uses Tailwind CSS v4 (`@import "tailwindcss";` in `resources/css/app.css`, theme tokens via `@theme`).

## Verification

```sh
npm run check        # Vite Plus lint/format check
npm run build        # Production frontend build
```

---
name: nextjs-app-router
version: 0.1.0
description: Implement Next.js App Router features with clean Server/Client Component boundaries, strict TypeScript types, and automated tests.
category: implementation
read_only: false
allowed_tools:
  - read_file
  - write_file
  - edit_file
  - run_tests
tags:
  - nextjs
  - react
  - typescript
  - frontend
---

# Objective

Build maintainable Next.js App Router routes, Server Actions, and UI components without leaking server secrets or shipping bloated client bundles.

# Process

1. Keep components as React Server Components by default; add `"use client"` only at the smallest interactive leaf.
2. Validate all Route Handler and Server Action inputs with explicit runtime schemas (e.g., Zod) and strict TypeScript types (no `any`).
3. Handle loading (`loading.tsx`), error (`error.tsx`), and empty states explicitly.
4. Write unit/component tests (Vitest/Jest) and run `tsc --noEmit`, lint, and build before advancing to review.

# Constraints

- Never expose server-only credentials via `NEXT_PUBLIC_*` environment variables.
- Never fetch internal secrets or database clients inside `"use client"` files.
- Keep diffs focused on the Task Contract without unrequested styling rewrites.

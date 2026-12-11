# Startup Next.js App Router — Engineering Rules

- Always use TypeScript strict mode (`noImplicitAny`, `strictNullChecks`).
- Never commit `.env`, `.env.local`, or API keys to git.
- Keep Server Components as the default; add `"use client"` only for interactive leaves.

## App Router & Server Component Architecture

When designing new routes under `app/`, separate data fetching from client interactivity cleanly:
- Fetch database records and authenticated session context inside Server Components or Route Handlers (`app/api/**/route.ts`).
- Pass only serializable props across the RSC-to-Client boundary. Never pass ORM models, `Date` instances without ISO serialization, or raw secret tokens to Client Components.
- Colocate `loading.tsx`, `error.tsx`, and `not-found.tsx` boundaries per route segment so slow external API calls never block the entire shell.
- Use Next.js `revalidateTag` / `revalidatePath` explicitly after mutations instead of disabling caching globally.
- Validate all incoming request payloads and Server Action arguments with Zod schemas before touching Prisma or Drizzle queries.

## TypeScript & State Management Guidelines

- Prefer discriminated unions over optional-field bags for async UI states (`idle | loading | error | success`).
- Ban `any` and non-null assertions (`!`) in production source files; use `unknown` with runtime narrowing guards.
- Derive URL-backed filter and pagination state from `searchParams` instead of duplicating it in React `useState`.
- Avoid `useEffect` for derived state or event-driven mutations; reserve effects strictly for external DOM or subscription synchronization.
- Export shared domain types from `src/types/` and infer form types directly from Zod schemas via `z.infer<typeof Schema>`.

## Testing, Accessibility & Core Web Vitals

- Every bug fix must add a regression test (Vitest for pure logic and Playwright for critical auth/checkout user journeys).
- Use semantic HTML landmarks (`main`, `nav`, `header`, `button` instead of clickable `div`) and verify keyboard navigation (`Tab`, `Enter`, `Escape`) on every dialog and dropdown.
- Provide `width`/`height` or `fill` with `sizes` on `next/image` to keep CLS below `0.1`, and avoid blocking LCP hero elements behind client-only spinners.
- Run `npm run typecheck`, `npm run lint`, and `npm test` before marking any task complete.

## Pull Request & Release Checklist

- Keep PRs focused under 400 changed lines where possible; split schema migrations from UI refactors.
- Include screenshots or trace links for UI changes and exact test command output in the PR summary.
- Verify database migrations are backward-compatible during zero-downtime rolling deployments.
- Never auto-deploy directly to production without passing staging smoke tests and human approval.

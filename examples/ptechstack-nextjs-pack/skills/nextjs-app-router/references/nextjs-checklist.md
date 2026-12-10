# Next.js App Router Implementation Checklist

- [ ] Server Components used by default; `"use client"` pushed to leaf components
- [ ] All Server Action & API route inputs validated at runtime
- [ ] Zero `any` casts or suppressed TypeScript errors (`@ts-ignore`)
- [ ] No private keys/tokens prefixed with `NEXT_PUBLIC_`
- [ ] `tsc --noEmit`, ESLint, and automated tests exited with code 0

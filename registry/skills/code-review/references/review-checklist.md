# Code Review Checklist

- [ ] Correctness: Logic matches acceptance criteria and handles edge cases
- [ ] Tests: Meaningful assertions cover new behavior and failure modes
- [ ] Security: No hardcoded secrets, unsafe shell interpolation, or missing permission checks
- [ ] Reliability: Errors are propagated or handled explicitly (no silent failures)
- [ ] Scope: Diff is clean and free of unrelated edits

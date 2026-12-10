# Security Review Checklist

- [ ] Credentials and API keys are never stored in repo files or logs
- [ ] External inputs are validated against strict schemas/bounds
- [ ] Read-only roles cannot invoke write/mutation tools
- [ ] Destructive shell/DB operations require explicit policy approval
- [ ] Third-party skills/plugins are validated before installation

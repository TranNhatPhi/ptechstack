# Claude Code Subagent Review Checklist

Use this checklist when executing `claude-subagent-review` inside an isolated read-only subagent:

- [ ] Diff reviewed strictly against the Task Contract acceptance criteria
- [ ] Zero direct file edits performed by the reviewer subagent
- [ ] Every blocking defect cites exact `file:line` and concrete reproduction/fix
- [ ] Edge cases, error propagation, and regression paths checked
- [ ] Verdict emitted explicitly: `approved` | `needs_revision` | `blocked`

# Ptechstack — Community Pack Template

Fork this directory into a standalone GitHub repository (or run `ptechstack new-pack <my-pack>`) to publish your own reusable AI engineering library!

## Install into any project

```bash
ptechstack install github:<your-username>/<your-pack-repo>
ptechstack sync
```

## Pack Structure

```text
my-pack/
├── ptechstack-pack.yaml        # Pack metadata & index
├── skills/<name>/SKILL.md  # Reusable skills (Agent Skills standard)
├── workflows/*.yaml        # Multi-step workflows with completion gates
└── policies/*.yaml         # Enforced safety guardrails
```

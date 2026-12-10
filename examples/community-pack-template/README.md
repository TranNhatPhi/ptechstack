# Universal Pstack — Community Pack Template

Fork this directory into a standalone GitHub repository (or run `pstack new-pack <my-pack>`) to publish your own reusable AI engineering library!

## Install into any project

```bash
pstack install github:<your-username>/<your-pack-repo>
pstack sync
```

## Pack Structure

```text
my-pack/
├── pstack-pack.yaml        # Pack metadata & index
├── skills/<name>/SKILL.md  # Reusable skills (Agent Skills standard)
├── workflows/*.yaml        # Multi-step workflows with completion gates
└── policies/*.yaml         # Enforced safety guardrails
```

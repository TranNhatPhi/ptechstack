# Python AI & LLM Pipeline Checklist

- [ ] Inputs/outputs validated with strict Pydantic schemas
- [ ] Every LLM call specifies `timeout`, `max_tokens`, and bounded retries
- [ ] Agent/tool loops enforce explicit `max_steps` and token budget ceilings
- [ ] Unit tests mock network calls and pass offline via `pytest`
- [ ] Zero API keys or raw PII written to logs, fixtures, or repo files

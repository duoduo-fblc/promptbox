# Domain Docs

How the engineering skills should consume this repo's domain documentation when exploring the codebase.

## Before Exploring, Read These

- `CONTEXT.md` at the repo root.
- `docs/adr/` for architectural decision records that touch the area being changed.

If any of these files do not exist, proceed silently. Do not flag their absence or suggest creating them upfront. Producer skills can create them later when terms or decisions are resolved.

## File Structure

This is a single-context repo:

```text
/
  CONTEXT.md
  docs/
    adr/
      0001-example-decision.md
  src/
```

## Use The Glossary's Vocabulary

When output names a domain concept in an issue title, refactor proposal, hypothesis, or test name, use the term as defined in `CONTEXT.md`. Avoid drifting to synonyms the glossary explicitly avoids.

If the concept is not in the glossary yet, either reconsider whether the term belongs in this project or note the gap for a future documentation pass.

## Flag ADR Conflicts

If output contradicts an existing ADR, surface it explicitly rather than silently overriding the decision.

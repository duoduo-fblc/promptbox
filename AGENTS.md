<!-- CODEGRAPH_START -->
## CodeGraph

In repositories indexed by CodeGraph (a `.codegraph/` directory exists at the repo root), reach for it before grep/find or reading files when you need to understand or locate code:

- **MCP tools** (when available): `codegraph_explore` answers most code questions in one call: the relevant symbols' verbatim source plus the call paths between them. `codegraph_node` returns one symbol's source plus callers, or reads a whole file with line numbers. If the tools are listed but deferred, load them by name via tool search.
- **Shell** (always works): `codegraph explore "<symbol names or question>"` and `codegraph node <symbol-or-file>` print the same output.

If there is no `.codegraph/` directory, skip CodeGraph entirely. Indexing is the user's decision.
<!-- CODEGRAPH_END -->

## Agent skills

### Issue tracker

Issues and PRDs are tracked in GitHub Issues for `duoduo-fblc/promptbox`. See `docs/agents/issue-tracker.md`.

### Triage labels

This repo uses the default five-label triage vocabulary. See `docs/agents/triage-labels.md`.

### Domain docs

This repo uses a single-context domain documentation layout. See `docs/agents/domain.md`.

## Implementation File Placement

Use the current layout in `CONTEXT.md` as the default file placement guide.

Rules:

- Before implementing an issue, identify which existing feature directory should own the change.
- Prefer adding code to an existing feature directory over creating new top-level folders.
- Do not create broad `utils`, `services`, or `components` folders unless repeated cross-feature usage is proven.
- Keep prompt domain logic outside React components when practical.
- Keep Rust thin: desktop capabilities, persistence, tray behavior, shortcuts, clipboard, and filesystem access.
- Tests should live near the behavior they verify.
- If an issue needs a different structure, explain why, make the smallest structural change, and update `CONTEXT.md` in the same change.

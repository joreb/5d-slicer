# Wiki Log

> Chronological record of all wiki actions. Append-only.
> Format: `## [YYYY-MM-DD] action | subject`
> Actions: ingest, update, query, lint, create, archive, delete
> Body: list only files actually created or updated. Skip files that were
> inspected, considered, or deliberately left unchanged, and do not narrate
> decisions about what not to do. Aim for roughly 20 lines per entry.
> When this file exceeds 500 entries, rotate: rename to log-YYYY.md, start fresh.

## [2026-12-01] create | Wiki initialized

- Domain: [to be configured in SCHEMA.md]
- Structure created with SCHEMA.md, index.md, log.md, raw/, entities/, concepts/, comparisons/, queries/, summaries/, procedures/

## [2026-12-01] ingest | Claude Code hand-off + repo snapshot

- Created raw/notes/claude-handoff-2026-12-01.md, raw/notes/repo-snapshot-2026-12-01.md
- Created summaries/project-status.md
- Created concepts/crate-architecture.md, concepts/five-axis-settings-model.md, concepts/licensing-constraints.md
- Created entities/slicer-backend.md, entities/slicerx.md, entities/solidcraft.md
- Created procedures/build-solidcraft-plugins.md
- Updated index.md, SCHEMA.md (tag taxonomy reformatted for the linter)

# 1. Decisions live in ADRs, not code comments

Status: accepted, 2026-12-02

## Context
Comments in this workspace had drifted into four kinds: tautologies that repeat the code, excuses
that let a shortcut stand ("the names are a handful of literals"), stale references to UI that no
longer exists, and real decision records. Only the last kind was worth keeping. Next to the code,
those got lost among the rest.

## Decision
- Code carries no comments. A decision worth keeping goes in `docs/adr/NNNN-*.md`.
- A shortcut becomes a GitHub issue, not a comment.
- Three markers stay allowed: `SPDX-License-Identifier:` (licensing), `SAFETY:` (the reason for an
  `unsafe` block, read at the block), and `ponytail:` (a marked deliberate shortcut with its limit).
- `scripts/lint_comments.py` enforces this in CI against `.comment-baseline`, a per-file count that
  may only go down. The vendored `crates/*/wit/plugin.wit` (a copy of SolidCraft's
  `craft-plugin/wit/plugin.wit`) and `wiki/` are out of scope.
- `.claude/skills/delete-comment` repeats the triage.

## Consequences
Rustdoc for the public API is empty; names and types have to carry the meaning. A new comment fails
CI. Removing one means running `scripts/lint_comments.py --update` and committing the lower baseline.

---
name: delete-comment
description: Triage and remove code comments in this workspace. Sort each comment into tautology, excuse, stale or decision record; delete it, file an issue, or move it into docs/adr/; then lower the comment ratchet. Use for /delete-comment, "clean up comments", or when scripts/lint_comments.py fails in CI.
---

# /delete-comment

Comments are banned here (ADR 0001). `scripts/lint_comments.py` freezes the per-file count in
`.comment-baseline`, and CI fails if a file goes above it. This skill brings the count down.

Argument: a path or folder. With no argument, cover every file the checker counts.

## 1. List
```
python3 scripts/lint_comments.py --list
```
This prints each counted comment line as `path:line: text`. Allowed and not counted:
`SPDX-License-Identifier:`, `SAFETY:` (the reason for an `unsafe` block), `ponytail:` (a marked
deliberate shortcut), shebangs. Out of scope: `crates/*/wit/plugin.wit` (vendored from SolidCraft,
re-copied on sync) and `wiki/`.

## 2. Read the code around each comment, then sort it
| Category | Test | Action |
|---|---|---|
| Tautology | The name, type or code already says it | Delete |
| Stale | It names code, UI, versions or behavior that no longer match (check the code, `plugins/*/plugin.json`, README) | Delete. If the claim also lives in docs, fix the docs |
| Excuse | It justifies a shortcut: values listed instead of an enum, a hand-synced duplicate, a catch broader than the comment says, an untyped schema, a speculative abstraction | Delete, and file one issue per shortcut |
| Decision record | A non-obvious why: a constraint, an ordering, a trade-off, a licensing rule | Delete, and move the content into an ADR |

When a comment is both, the stronger action wins: excuse beats decision record, which beats
tautology. Judge what the code does now, not what the comment claims.

## 3. Act
- **ADR**: add to an existing `docs/adr/NNNN-*.md` when the decision fits one. Otherwise create the
  next number with `Status`, `Context` (only if needed), `Decision` and `Consequences`. Write facts
  from the code; do not copy a comment's claim you have not checked.
- **Issue**: first search the repository's open issues for a duplicate. Then file one with the
  file:line, the removed comment text, what the shortcut is, and the fix. Use the GitHub MCP tools,
  or `gh issue create` if they are missing.
- **Delete**: remove whole-line comments and cut trailing ones. Do not leave double blank lines.

## 4. Lower the ratchet and verify
```
python3 scripts/lint_comments.py --update   # refuses if any file went up
python3 scripts/lint_comments.py
cargo test -p slicer-backend
./scripts/build-plugins.sh
```
Commit `.comment-baseline` with the deletions. Report what was removed and the net line count
(`git diff --stat`), with the ADRs and issues listed.

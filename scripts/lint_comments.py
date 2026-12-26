#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Comment ratchet. Comments are banned; existing ones are frozen per file in
.comment-baseline and may only go down. Decisions go to docs/adr/ instead.

  python3 scripts/lint_comments.py           check (CI)
  python3 scripts/lint_comments.py --update  lower the baseline after deleting comments
  python3 scripts/lint_comments.py --list    print every counted comment line
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / ".comment-baseline"
ALLOWED = ("SPDX-License-Identifier:", "SAFETY:", "ponytail:")
EXCLUDED_DIRS = ("wiki/",)
EXCLUDED_PARTS = ("/wit/",)


def rust_comment_lines(text):
    lines, i, n, line = set(), 0, len(text), 1
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
        elif text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end < 0 else end
            if not any(a in text[i:end] for a in ALLOWED):
                lines.add(line)
            i = end
        elif text.startswith("/*", i):
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            body = text[i:end]
            if not any(a in body for a in ALLOWED):
                lines.update(range(line, line + body.count("\n") + 1))
            line += body.count("\n")
            i = end
        elif c == "r" and text.startswith(('r"', "r#"), i) and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            j = i + 1
            while j < n and text[j] == "#":
                j += 1
            if j >= n or text[j] != '"':
                i += 1
                continue
            close = '"' + "#" * (j - i - 1)
            end = text.find(close, j + 1)
            end = n if end < 0 else end + len(close)
            line += text.count("\n", i, end)
            i = end
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            line += text.count("\n", i, j)
            i = j + 1
        elif c == "'":
            if text.startswith("'\\", i):
                end = text.find("'", i + 2)
                i = (end + 1) if end > 0 else i + 1
            elif i + 2 < n and text[i + 2] == "'":
                i += 3
            else:
                i += 1
        else:
            i += 1
    return lines


def hash_comment_lines(text, trailing):
    lines = set()
    for no, raw in enumerate(text.splitlines(), 1):
        s = raw.lstrip()
        if no == 1 and s.startswith("#!"):
            continue
        if s.startswith("#"):
            hit = s
        elif trailing:
            stripped, quote = [], None
            for ch in raw:
                if quote:
                    quote = None if ch == quote else quote
                elif ch in "\"'":
                    quote = ch
                else:
                    stripped.append(ch)
            code = "".join(stripped)
            k = code.find(" #")
            hit = code[k:] if k >= 0 else ""
        else:
            hit = ""
        if hit and not any(a in hit for a in ALLOWED):
            lines.add(no)
    return lines


def comment_lines(path):
    text = (ROOT / path).read_text(encoding="utf-8", errors="replace")
    if path.endswith(".rs"):
        return rust_comment_lines(text)
    if path.endswith(".toml"):
        return hash_comment_lines(text, trailing=True)
    return hash_comment_lines(text, trailing=False)


def tracked_files():
    out = subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    for p in sorted(set(out.split())):
        if p.startswith(EXCLUDED_DIRS) or any(x in "/" + p for x in EXCLUDED_PARTS):
            continue
        if p.endswith((".rs", ".toml", ".sh", ".py")) or p.endswith(".gitignore"):
            if (ROOT / p).is_file():
                yield p


def main():
    counts = {p: comment_lines(p) for p in tracked_files()}
    if "--list" in sys.argv:
        for p, ls in counts.items():
            body = (ROOT / p).read_text(encoding="utf-8", errors="replace").splitlines()
            for no in sorted(ls):
                print(f"{p}:{no}: {body[no - 1].strip()}")
        print(f"total: {sum(len(v) for v in counts.values())} comment lines")
        return 0
    base = {}
    if BASELINE.exists():
        for row in BASELINE.read_text().splitlines():
            if row.strip():
                n, p = row.split(maxsplit=1)
                base[p] = int(n)
    first_run = "--update" in sys.argv and not BASELINE.exists()
    grew = [] if first_run else [(p, len(v), base.get(p, 0)) for p, v in counts.items() if len(v) > base.get(p, 0)]
    for p, now, was in grew:
        print(f"{p}: {now} comment lines, baseline {was}. Comments are banned: delete them, or record the decision in docs/adr/.")
    if grew:
        return 1
    shrunk = [p for p, v in counts.items() if len(v) < base.get(p, 0)] + [p for p in base if p not in counts]
    if "--update" in sys.argv:
        BASELINE.write_text("".join(f"{len(v)} {p}\n" for p, v in counts.items() if v))
        print(f"baseline: {sum(len(v) for v in counts.values())} comment lines")
        return 0
    if shrunk:
        for p in shrunk:
            print(f"{p}: fewer comments than the baseline. Run scripts/lint_comments.py --update and commit .comment-baseline.")
        return 1
    print(f"ok: {sum(len(v) for v in counts.values())} comment lines, none new")
    return 0


if __name__ == "__main__":
    sys.exit(main())

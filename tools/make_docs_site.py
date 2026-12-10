#!/usr/bin/env python3
"""Generate the WPX documentation site into docs/site/ (stdlib only).

Converts a fixed page list with a deliberately small Markdown subset:
headings, paragraphs, lists, fenced code, inline code/bold/italic,
links, blockquotes, rules, and pipe tables. Internal .md links are
rewritten to .html where the target page is in the site; everything
else passes through. Re-run after editing any included page.
"""

import html
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "docs", "site")

# (source path relative to repo root, output path relative to site root)
PAGES = [
    ("README.md", "index.html"),
    ("docs/guide.md", "guide.html"),
    ("docs/performance.md", "performance.html"),
    ("docs/benchmarks.md", "benchmarks.html"),
    ("docs/language-spec/README.md", "language-spec/index.html"),
    ("docs/language-spec/01-formal-grammar.md", "language-spec/01-formal-grammar.html"),
    ("docs/language-spec/02-semantics.md", "language-spec/02-semantics.html"),
    ("docs/language-spec/03-type-rules.md", "language-spec/03-type-rules.html"),
    ("docs/language-spec/04-security-semantics.md", "language-spec/04-security-semantics.html"),
    ("docs/language-spec/05-compilation-rules.md", "language-spec/05-compilation-rules.html"),
    ("docs/language-spec/06-compatibility.md", "language-spec/06-compatibility.html"),
    ("docs/language-spec/07-phase6-addendum.md", "language-spec/07-phase6-addendum.html"),
    ("docs/language-spec/08-phase8-addendum.md", "language-spec/08-phase8-addendum.html"),
    ("editors/vscode/README.md", "vscode.html"),
]

SRC_TO_OUT = {src: out for src, out in PAGES}


def rel_href(from_out: str, to_out: str) -> str:
    from_dir = os.path.dirname(from_out)
    rel = os.path.relpath(to_out, from_dir if from_dir else ".")
    return rel.replace(os.sep, "/")


def inline(text: str, current_out: str, current_src_dir: str) -> str:
    # Extract code spans first so their contents stay literal.
    codes: list[str] = []

    def stash(m: re.Match) -> str:
        codes.append(html.escape(m.group(1)))
        return f"\x00{len(codes) - 1}\x00"

    text = re.sub(r"`([^`]+)`", stash, text)
    text = html.escape(text)

    def link_repl(m: re.Match) -> str:
        label, target = m.group(1), m.group(2)
        if target.startswith(("http://", "https://", "mailto:", "#")):
            return f'<a href="{target}">{label}</a>'
        path, _, anchor = target.partition("#")
        # Resolve repo-relative .md target to a site page when included.
        cand = os.path.normpath(os.path.join(current_src_dir, path)) if path else ""
        cand = cand.replace(os.sep, "/")
        if cand in SRC_TO_OUT:
            href = rel_href(current_out, SRC_TO_OUT[cand])
            if anchor:
                href += "#" + anchor
            return f'<a href="{href}">{label}</a>'
        if path.endswith(".md"):
            # Not in this site build: link to the repo file on GitHub-less
            # relative basis is useless; render label only.
            return label
        return f'<a href="{target}">{label}</a>'

    text = re.sub(r"!\[([^\]]*)\]\([^)]+\)", r"\1", text)
    text = re.sub(r"\[([^\]]+)\]\(([^)\s]+)\)", link_repl, text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"(?<!\*)\*([^*\n]+)\*(?!\*)", r"<em>\1</em>", text)

    def unstash(m: re.Match) -> str:
        return f"<code>{codes[int(m.group(1))]}</code>"

    return re.sub(r"\x00(\d+)\x00", unstash, text)


def convert(md: str, current_out: str, current_src_dir: str) -> str:
    lines = md.split("\n")
    out: list[str] = []
    i = 0
    n = len(lines)

    def is_table_sep(line: str) -> bool:
        s = line.strip()
        if "|" not in s:
            return False
        cells = [c.strip() for c in s.strip("|").split("|")]
        return bool(cells) and all(re.fullmatch(r":?-{1,}:?", c) for c in cells)

    while i < n:
        line = lines[i]
        stripped = line.strip()

        if stripped.startswith("```"):
            lang = stripped[3:].strip()
            code_lines = []
            i += 1
            while i < n and not lines[i].strip().startswith("```"):
                code_lines.append(lines[i])
                i += 1
            i += 1
            cls = f' class="language-{html.escape(lang)}"' if lang else ""
            out.append(f"<pre><code{cls}>{html.escape(chr(10).join(code_lines))}</code></pre>")
            continue

        if not stripped:
            i += 1
            continue

        m = re.match(r"^(#{1,6})\s+(.*?)\s*#*\s*$", stripped)
        if m:
            lvl = len(m.group(1))
            out.append(f"<h{lvl}>{inline(m.group(2), current_out, current_src_dir)}</h{lvl}>")
            i += 1
            continue

        if re.match(r"^(-{3,}|\*{3,}|_{3,})$", stripped):
            out.append("<hr>")
            i += 1
            continue

        if stripped.startswith(">"):
            buf = [stripped.lstrip("> ").rstrip()]
            i += 1
            while i < n and lines[i].strip().startswith(">"):
                buf.append(lines[i].strip().lstrip("> ").rstrip())
                i += 1
            inner = inline(" ".join(buf), current_out, current_src_dir)
            out.append(f"<blockquote><p>{inner}</p></blockquote>")
            continue

        # Pipe table: header row followed by separator row.
        if "|" in line and i + 1 < n and is_table_sep(lines[i + 1]):
            def cells(s: str) -> list[str]:
                s = s.strip()
                if s.startswith("|"):
                    s = s[1:]
                if s.endswith("|"):
                    s = s[:-1]
                return [c.strip() for c in s.split("|")]

            header = cells(line)
            i += 2
            rows = []
            while i < n and lines[i].strip() and "|" in lines[i]:
                rows.append(cells(lines[i]))
                i += 1
            thead = "".join(
                f"<th>{inline(c, current_out, current_src_dir)}</th>" for c in header
            )
            tbody = "".join(
                "<tr>" + "".join(f"<td>{inline(c, current_out, current_src_dir)}</td>" for c in r) + "</tr>"
                for r in rows
            )
            out.append(f"<table><thead><tr>{thead}</tr></thead><tbody>{tbody}</tbody></table>")
            continue

        # Lists (flat per indent level; nested supported one level via <ul> inside <li>).
        if re.match(r"^\s*([-*]|\d+\.)\s+", line):
            items: list[tuple[int, str]] = []
            while i < n:
                mm = re.match(r"^(\s*)([-*]|\d+\.)\s+(.*)$", lines[i])
                if not mm:
                    break
                items.append((len(mm.group(1)), mm.group(3)))
                i += 1
            out.append(render_list(items, current_out, current_src_dir))
            continue

        # Paragraph: consume until blank/heading/list/fence.
        buf = [stripped]
        i += 1
        while i < n:
            nxt = lines[i]
            s2 = nxt.strip()
            if (
                not s2
                or s2.startswith("```")
                or re.match(r"^#{1,6}\s", s2)
                or re.match(r"^\s*([-*]|\d+\.)\s+", nxt)
                or s2.startswith(">")
            ):
                break
            buf.append(s2)
            i += 1
        out.append(f"<p>{inline(' '.join(buf), current_out, current_src_dir)}</p>")

    return "\n".join(out)


def render_list(items: list[tuple[int, str]], current_out: str, current_src_dir: str) -> str:
    # Group by indent: level 0 items; deeper indents nest under previous item.
    def render_level(chunk: list[tuple[int, str]]) -> str:
        if not chunk:
            return ""
        base = chunk[0][0]
        parts: list[str] = []
        idx = 0
        while idx < len(chunk):
            text = chunk[idx][1]
            idx += 1
            nested: list[tuple[int, str]] = []
            while idx < len(chunk) and chunk[idx][0] > base:
                nested.append(chunk[idx])
                idx += 1
            inner = inline(text, current_out, current_src_dir)
            if nested:
                inner += render_level(nested)
            parts.append(f"<li>{inner}</li>")
        return "<ul>" + "".join(parts) + "</ul>"

    return render_level(items)


TEMPLATE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} — WPX</title>
<style>
  body {{ font-family: -apple-system, "Segoe UI", Roboto, sans-serif; margin: 0; color: #1f2430; }}
  header {{ background: #2271b1; color: #fff; padding: 12px 20px; }}
  header nav a {{ color: #fff; margin-right: 16px; text-decoration: none; font-weight: 600; }}
  header nav a:hover {{ text-decoration: underline; }}
  main {{ max-width: 880px; margin: 0 auto; padding: 24px 20px 64px; line-height: 1.55; }}
  pre {{ background: #f6f8fa; padding: 12px; overflow-x: auto; border-radius: 6px; }}
  code {{ background: #f6f8fa; padding: 1px 5px; border-radius: 4px; font-size: 0.92em; }}
  pre code {{ background: none; padding: 0; }}
  table {{ border-collapse: collapse; margin: 12px 0; }}
  th, td {{ border: 1px solid #d0d7de; padding: 6px 10px; text-align: left; }}
  th {{ background: #f6f8fa; }}
  blockquote {{ border-left: 4px solid #d0d7de; margin-left: 0; padding-left: 12px; color: #57606a; }}
  footer {{ border-top: 1px solid #d0d7de; padding: 12px 20px; color: #57606a; font-size: 0.9em; }}
</style>
</head>
<body>
<header><nav>
  <a href="{home}">WPX</a>
  <a href="{guide}">Guide</a>
  <a href="{perf}">Performance</a>
  <a href="{bench}">Benchmarks</a>
  <a href="{spec}">Specification</a>
  <a href="{vscode}">VS Code</a>
</nav></header>
<main>
{body}
</main>
<footer>Generated by <code>tools/make_docs_site.py</code> from the WPX repository docs.</footer>
</body>
</html>
"""


def title_of(md: str, fallback: str) -> str:
    for line in md.split("\n"):
        m = re.match(r"^#\s+(.*)$", line.strip())
        if m:
            return m.group(1).strip()
    return fallback


def main() -> int:
    os.makedirs(OUT, exist_ok=True)
    by_out = {out: src for src, out in PAGES}

    def nav_href(current_out: str, target_out: str) -> str:
        return rel_href(current_out, target_out)

    written = []
    for src, out in PAGES:
        src_path = os.path.join(ROOT, src)
        if not os.path.isfile(src_path):
            print(f"missing source: {src}", file=sys.stderr)
            return 1
        md = open(src_path, encoding="utf-8").read()
        src_dir = os.path.dirname(src)
        body = convert(md, out, src_dir)
        page = TEMPLATE.format(
            title=html.escape(title_of(md, out)),
            home=nav_href(out, "index.html"),
            guide=nav_href(out, "guide.html"),
            perf=nav_href(out, "performance.html"),
            bench=nav_href(out, "benchmarks.html"),
            spec=nav_href(out, "language-spec/index.html"),
            vscode=nav_href(out, "vscode.html"),
            body=body,
        )
        dest = os.path.join(OUT, out)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        with open(dest, "w", encoding="utf-8") as f:
            f.write(page)
        written.append(out)
    print(f"wrote {len(written)} pages to {OUT}")
    for w in written:
        print(f"  {w}")
    _ = by_out
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

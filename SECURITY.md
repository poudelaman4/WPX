# Security policy

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please report privately via GitHub's private vulnerability reporting
on this repository (Security → Report a vulnerability), or contact
the maintainers through the tracker. Do not open a public issue for
suspected vulnerabilities.

Include: affected WPX version, a minimal `.wpx` reproducer (or the
generated PHP/JS you expected), and the impact you believe it has.

## Scope notes

- `unsafe php` blocks are an explicit opt-out; their contents are the
  author's responsibility (they are still visibly marked in output).
- Generated code is expected to be safe against *input-driven*
  attacks (SQL injection, XSS, CSRF, over-permissioned endpoints) —
  reports in that class are high priority.
- `docs/security-audit.md` records the standing audit checklist and
  known limitations.

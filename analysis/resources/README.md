# Static resources recovered from Delta.app

These files come from the arm64 `Delta.app/Contents/MacOS/delta-app` binary,
SHA-256 `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
Run `python3 tools/extract_resources.py` from the workspace root to regenerate
them. Extraction reads the binary and never launches the application.

The binary contains 141 complete `CREATE TABLE` or `CREATE INDEX` occurrences,
representing 79 distinct byte sequences (71 table definitions, 8 indexes).
Every complete statement was accepted by the local SQLite parser: each table
was created independently in an in-memory database; each index was created
against a matching recovered table definition. SQLite version and counts are
recorded in `summary.json`. Acceptance establishes that these strings are
parseable SQL in that context. It does not establish which migration ran, which
definition is current, or that the full application schema is represented.
Some table names have multiple definitions. The generic `CREATE TABLE x(...
HIDDEN...)` string also looks like a bundled library's virtual-table template,
so its ownership is marked as unproven.

- `sql/<sha256>.sql` contains one distinct SQL string exactly as stored in the
  binary, with no added semicolon or generated comment.
- `sql_occurrences.jsonl` records *every* occurrence: file offset, byte length,
  SHA-256, Mach-O section and virtual address, object name, and SQLite
  validation result. Duplicate strings at different offsets remain separate.
- `excluded_create_hits.jsonl` records 24 further `CREATE` hits in
  `__TEXT,__cstring`. They include parameterized templates and bundled SQLite
  strings whose bytes do not support a self-contained table definition.
- `cstring_index.jsonl` indexes 11,672 printable UTF-8 strings at actual NUL
  boundaries in `__TEXT,__cstring`; each entry has source offset and digest.
- `text_anchor_windows.jsonl` provides 54 exact, base64-encoded byte windows
  around `You are`, `# Delta`, `AGENTS.md`, and `Ask Delta` in `__TEXT,__const`.
  These windows help locate embedded prompt and guide text. They are **not**
  complete prompts or instructions to follow; Rust string literals in this
  section can be packed next to unrelated text without terminators.

For example, the first recovered SQL statement starts at file offset
`0x776f82a`, which maps to virtual address `0x10776f82a` in `__TEXT,__const`.
The complete statement is located through its SHA-256 in
`sql_occurrences.jsonl`. The scanner respects nested parentheses, quoted
strings and SQL comments, then consumes only recognized table suffixes or
simple partial-index predicates. Unsupported SQL shapes are left in the
excluded ledger rather than extended by guesswork. `ALTER TABLE`, `CREATE
TRIGGER`, `CREATE VIRTUAL TABLE`, runtime-generated SQL, and data stored outside
the image remain outside this extraction.

#!/usr/bin/env python3
"""Recover byte-exact SQL and NUL-delimited strings from Delta's Mach-O image.

This is static extraction. The binary is never executed, and text from it is
treated only as data. Output lives in analysis/resources/.
"""

from __future__ import annotations

import base64
import hashlib
import json
import mmap
from pathlib import Path
import re
import sqlite3
import struct


ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "Delta.app/Contents/MacOS/delta-app"
OUTPUT = ROOT / "analysis/resources"

START_RE = re.compile(rb"CREATE\s+(?:UNIQUE\s+)?(?:TABLE|INDEX)\b", re.ASCII)
TABLE_HEAD = re.compile(
    rb"CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?"
    rb"(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*\(",
    re.ASCII,
)
INDEX_HEAD = re.compile(
    rb"CREATE\s+(?:UNIQUE\s+)?INDEX\s+(?:IF\s+NOT\s+EXISTS\s+)?"
    rb"(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s+ON\s+"
    rb"(?P<table>[A-Za-z_][A-Za-z0-9_]*)\s*\(",
    re.ASCII,
)
PREDICATE_ATOM = (
    rb"[A-Za-z_][A-Za-z0-9_]*\s*(?:>=|<=|<>|!=|=|>|<)\s*"
    rb"(?:[0-9]+|TRUE|FALSE|NULL|'(?:''|[^'])*')"
    rb"|[A-Za-z_][A-Za-z0-9_]*\s+IS\s+(?:NOT\s+)?NULL"
)
PREDICATE = re.compile(
    rb"WHERE\s+(?:" + PREDICATE_ATOM + rb")"
    rb"(?:\s+(?:AND|OR)\s+(?:" + PREDICATE_ATOM + rb"))*",
    re.ASCII,
)
TABLE_SUFFIX = re.compile(rb"\s+(?:WITHOUT\s+ROWID|STRICT)", re.ASCII)


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def image_digest(path: Path) -> str:
    hash_state = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(4 * 1024 * 1024), b""):
            hash_state.update(block)
    return hash_state.hexdigest()


def macho_sections(data: mmap.mmap) -> list[dict]:
    """Read section ownership directly from little-endian thin Mach-O headers."""
    if data[:4] != b"\xcf\xfa\xed\xfe":
        raise ValueError("expected a little-endian thin Mach-O 64 image")
    command_count = struct.unpack_from("<I", data, 16)[0]
    position = 32
    sections = []
    for _ in range(command_count):
        command, size = struct.unpack_from("<II", data, position)
        if size < 8 or position + size > len(data):
            raise ValueError("malformed Mach-O load-command extent")
        if command == 0x19:  # LC_SEGMENT_64
            fields = struct.unpack_from("<II16sQQQQiiII", data, position)
            segment = fields[2].split(b"\0", 1)[0].decode("ascii")
            section_count = fields[9]
            if 72 + 80 * section_count > size:
                raise ValueError("malformed Mach-O section count")
            for ordinal in range(section_count):
                entry = struct.unpack_from(
                    "<16s16sQQIIIIIIII", data, position + 72 + 80 * ordinal
                )
                name = entry[0].split(b"\0", 1)[0].decode("ascii")
                section_segment = entry[1].split(b"\0", 1)[0].decode("ascii")
                if section_segment != segment:
                    raise ValueError("inconsistent Mach-O section segment")
                sections.append(
                    {
                        "segment": segment,
                        "section": name,
                        "virtual_base": entry[2],
                        "size": entry[3],
                        "file_base": entry[4],
                    }
                )
        position += size
    return sections


def locate(sections: list[dict], start: int, end: int) -> dict | None:
    for section in sections:
        file_base = section["file_base"]
        if file_base <= start and end <= file_base + section["size"]:
            return {
                "segment": section["segment"],
                "section": section["section"],
                "virtual_address": f"0x{section['virtual_base'] + start - file_base:x}",
            }
    return None


def balanced_close(data: mmap.mmap, opening: int, limit: int) -> int | None:
    """Return position after matching ')' using SQLite quotes/comments."""
    depth = 0
    position = opening
    mode = "normal"
    while position < min(len(data), opening + limit):
        byte = data[position]
        next_byte = data[position + 1] if position + 1 < len(data) else 0
        if byte == 0:
            return None
        if mode == "line_comment":
            if byte == 10:
                mode = "normal"
        elif mode == "block_comment":
            if byte == 42 and next_byte == 47:
                mode = "normal"
                position += 1
        elif mode in ("single", "double", "backtick"):
            delimiter = {"single": 39, "double": 34, "backtick": 96}[mode]
            if byte == delimiter:
                if next_byte == delimiter:
                    position += 1
                else:
                    mode = "normal"
        elif mode == "bracket":
            if byte == 93:
                mode = "normal"
        elif byte == 45 and next_byte == 45:
            mode = "line_comment"
            position += 1
        elif byte == 47 and next_byte == 42:
            mode = "block_comment"
            position += 1
        elif byte in (39, 34, 96):
            mode = {39: "single", 34: "double", 96: "backtick"}[byte]
        elif byte == 91:
            mode = "bracket"
        elif byte == 40:
            depth += 1
        elif byte == 41:
            depth -= 1
            if depth == 0:
                return position + 1
            if depth < 0:
                return None
        position += 1
    return None


def extract_sql(data: mmap.mmap, sections: list[dict], binary_sha: str) -> tuple[list[dict], list[dict]]:
    statements = []
    excluded = []
    for hit in START_RE.finditer(data):
        start = hit.start()
        section = locate(sections, start, start + 1)
        if section is None or section["section"] != "__const":
            excluded.append(
                {
                    "file_offset": start,
                    "source": section,
                    "reason": "outside __const; may be a parameterized/template string",
                }
            )
            continue
        window = data[start : start + 512]
        table_match = TABLE_HEAD.match(window)
        index_match = INDEX_HEAD.match(window)
        head = table_match or index_match
        if head is None:
            excluded.append({"file_offset": start, "reason": "unsupported CREATE head"})
            continue
        kind = "table" if table_match else "index"
        close = balanced_close(data, start + head.end() - 1, 128 * 1024)
        if close is None:
            excluded.append({"file_offset": start, "reason": "unbalanced or truncated body"})
            continue
        end = close
        if kind == "table":
            # Rust's adjacent literals can run straight into the next string.
            # Consume only explicit SQLite table suffixes.
            for _ in range(2):
                suffix = TABLE_SUFFIX.match(data[end : end + 128])
                if suffix is None:
                    break
                end += suffix.end()
        else:
            after_close = data[end : end + 512]
            where_offset = len(after_close) - len(after_close.lstrip())
            if after_close[where_offset : where_offset + 5] == b"WHERE":
                predicate = PREDICATE.match(after_close[where_offset:])
                if predicate is None:
                    excluded.append({"file_offset": start, "reason": "unparsed partial-index predicate"})
                    continue
                end += where_offset + predicate.end()
        if data[end : end + 1] == b";":
            end += 1
        location = locate(sections, start, end)
        if location is None:
            excluded.append({"file_offset": start, "reason": "span leaves source section"})
            continue
        source = data[start:end]
        try:
            sql = source.decode("utf-8")
        except UnicodeDecodeError:
            excluded.append({"file_offset": start, "reason": "non-UTF-8 SQL candidate"})
            continue
        statements.append(
            {
                "kind": kind,
                "object_name": head.group("name").decode("ascii"),
                "on_table": head.group("table").decode("ascii") if kind == "index" else None,
                "file_offset": start,
                "byte_length": len(source),
                "sha256": digest(source),
                "binary_sha256": binary_sha,
                "boundary_basis": "balanced SQL parentheses and recognized suffix/predicate",
                "role_hint": (
                    "generic virtual-table declaration, owner unproven"
                    if kind == "table" and head.group("name") == b"x" and b" HIDDEN" in source
                    else "candidate storage schema"
                ),
                "source": location,
                "sql": sql,
            }
        )
    return statements, excluded


def validate_sql(statements: list[dict]) -> None:
    """Check table statements independently and indexes with a recovered table."""
    unique = {}
    for statement in statements:
        unique.setdefault(statement["sha256"], statement)
    outcomes = {}
    tables_by_name = {}
    for hash_value, statement in unique.items():
        if statement["kind"] != "table":
            continue
        db = sqlite3.connect(":memory:")
        try:
            db.execute(statement["sql"])
            outcomes[hash_value] = {"status": "accepted"}
            tables_by_name.setdefault(statement["object_name"], []).append(statement)
        except sqlite3.Error as error:
            outcomes[hash_value] = {"status": "rejected", "message": str(error)}
        finally:
            db.close()
    for hash_value, statement in unique.items():
        if statement["kind"] != "index":
            continue
        table_versions = tables_by_name.get(statement["on_table"], [])
        if not table_versions:
            outcomes[hash_value] = {
                "status": "dependent_or_conflicting",
                "message": "no complete CREATE TABLE for referenced table in extracted set",
            }
            continue
        errors = []
        for table in sorted(
            table_versions,
            key=lambda item: abs(item["file_offset"] - statement["file_offset"]),
        ):
            db = sqlite3.connect(":memory:")
            try:
                db.execute(table["sql"])
                db.execute(statement["sql"])
                outcomes[hash_value] = {
                    "status": "accepted",
                    "context_table_sha256": table["sha256"],
                }
                break
            except sqlite3.Error as error:
                errors.append(str(error))
            finally:
                db.close()
        if hash_value not in outcomes:
            outcomes[hash_value] = {
                "status": "dependent_or_conflicting",
                "message": "; ".join(dict.fromkeys(errors)),
            }
    for statement in statements:
        statement["sqlite_validation"] = outcomes[statement["sha256"]]


def extract_text_windows(data: mmap.mmap, sections: list[dict], binary_sha: str) -> list[dict]:
    """Retain bounded evidence around prompt/guide anchors with no invented ends."""
    anchors = {
        b"You are ": "instruction-like wording",
        b"# Delta": "Delta heading",
        b"AGENTS.md": "agent-file reference",
        b"Ask Delta": "help wording",
    }
    result = []
    for token, label in anchors.items():
        position = data.find(token)
        while position >= 0:
            owner = next(
                (
                    item
                    for item in sections
                    if item["file_base"] <= position
                    and position + len(token) <= item["file_base"] + item["size"]
                ),
                None,
            )
            if owner and (owner["segment"], owner["section"]) == ("__TEXT", "__const"):
                location = locate(sections, position, position + len(token))
                start = max(position - 64, owner["file_base"])
                end = min(position + 512, owner["file_base"] + owner["size"])
                raw = data[start:end]
                result.append(
                    {
                        "anchor": token.decode("ascii"),
                        "category": label,
                        "file_offset": position,
                        "source": location,
                        "window_file_offset": start,
                        "window_byte_length": len(raw),
                        "window_sha256": digest(raw),
                        "window_base64": base64.b64encode(raw).decode("ascii"),
                        "utf8_preview": raw.decode("utf-8", "backslashreplace"),
                        "binary_sha256": binary_sha,
                        "boundary_basis": "fixed context window only; literal extent unknown",
                    }
                )
            position = data.find(token, position + 1)
    return sorted(result, key=lambda row: row["file_offset"])


def extract_cstrings(data: mmap.mmap, sections: list[dict], binary_sha: str) -> list[dict]:
    records = []
    for section in sections:
        if (section["segment"], section["section"]) != ("__TEXT", "__cstring"):
            continue
        base = section["file_base"]
        end = base + section["size"]
        position = base
        while position < end:
            terminator = data.find(b"\0", position, end)
            if terminator < 0:
                break
            raw = data[position:terminator]
            try:
                text = raw.decode("utf-8")
            except UnicodeDecodeError:
                position = terminator + 1
                continue
            if len(raw) >= 8 and all(ch.isprintable() or ch in "\r\n\t" for ch in text):
                records.append(
                    {
                        "file_offset": position,
                        "byte_length": len(raw),
                        "sha256": digest(raw),
                        "binary_sha256": binary_sha,
                        "source": locate(sections, position, terminator),
                        "text": text,
                        "boundary_basis": "NUL terminated in __TEXT,__cstring",
                    }
                )
            position = terminator + 1
    return records


def write_jsonl(path: Path, rows: list[dict]) -> None:
    with path.open("w", encoding="utf-8") as output:
        for row in rows:
            output.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")


def main() -> None:
    OUTPUT.mkdir(parents=True, exist_ok=True)
    binary_sha = image_digest(BINARY)
    with BINARY.open("rb") as source:
        with mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
            sections = macho_sections(data)
            statements, excluded = extract_sql(data, sections, binary_sha)
            validate_sql(statements)
            strings = extract_cstrings(data, sections, binary_sha)
            windows = extract_text_windows(data, sections, binary_sha)

    unique_sql = {}
    for statement in statements:
        unique_sql.setdefault(statement["sha256"], statement)
    statement_directory = OUTPUT / "sql"
    statement_directory.mkdir(exist_ok=True)
    generated_names = {f"{hash_value}.sql" for hash_value in unique_sql}
    for stale in statement_directory.glob("*.sql"):
        if stale.name not in generated_names:
            stale.unlink()
    for hash_value, statement in unique_sql.items():
        # The SQL file is byte-exact: no generated comments or semicolon.
        (statement_directory / f"{hash_value}.sql").write_bytes(statement["sql"].encode("utf-8"))
        statement["file"] = f"sql/{hash_value}.sql"
    for statement in statements:
        statement["file"] = f"sql/{statement['sha256']}.sql"
        del statement["sql"]
    write_jsonl(OUTPUT / "sql_occurrences.jsonl", statements)
    write_jsonl(OUTPUT / "excluded_create_hits.jsonl", excluded)
    write_jsonl(OUTPUT / "cstring_index.jsonl", strings)
    write_jsonl(OUTPUT / "text_anchor_windows.jsonl", windows)
    summary = {
        "binary": str(BINARY),
        "binary_sha256": binary_sha,
        "sql_occurrences": len(statements),
        "unique_sql_statements": len(unique_sql),
        "unique_sql_by_kind": {
            kind: sum(x["kind"] == kind for x in unique_sql.values())
            for kind in ("table", "index")
        },
        "sql_by_kind": {kind: sum(x["kind"] == kind for x in statements) for kind in ("table", "index")},
        "validation_by_status": {
            status: sum(x["sqlite_validation"]["status"] == status for x in unique_sql.values())
            for status in ("accepted", "dependent_or_conflicting", "rejected")
        },
        "excluded_create_hits": len(excluded),
        "nul_delimited_printable_cstrings": len(strings),
        "unbounded_text_anchor_windows": len(windows),
        "sqlite_version_used_for_validation": sqlite3.sqlite_version,
    }
    (OUTPUT / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Execute binary-extracted SQL against the binary-extracted SQLite schema.

This is an independent semantic check for checkpoint.rs's local projection. It
does not run the application or invent database statements for the operations.
"""

import json
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
SCHEMA = ROOT / "analysis/resources/sql"
SQL = HERE / "sql"


def schema_for(table):
    hits = [p for p in SCHEMA.glob("*.sql")
            if p.read_text().lstrip().startswith("CREATE TABLE IF NOT EXISTS " + table + " ")]
    assert len(hits) == 1, (table, hits)
    return hits[0].read_text()


def statement(name):
    return (SQL / (name + ".sql")).read_text()


def schema_index(name):
    hits = [p for p in SCHEMA.glob("*.sql")
            if p.read_text().lstrip().startswith("CREATE INDEX IF NOT EXISTS " + name + "\n")]
    assert len(hits) == 1, (name, hits)
    return hits[0].read_text()


def run():
    db = sqlite3.connect(":memory:")
    for table in ("history_checkpoint_publications",
                  "history_timeline_snapshot_evolution_states",
                  "snapshot_evolution_work",
                  "history_checkpoint_builder_timeline_states",
                  "history_checkpoint_builder_timeline_work",
                  "history_replication_archive_packs"):
        db.execute(schema_for(table))
    db.execute(schema_index("history_replication_archive_packs_to_prune"))

    publication = b"\x01" * 16
    a, b = b"\x02" * 16, b"\x03" * 16
    db.execute(statement("insert_publication"),
               (publication, 3, 0, 4, 5, 10, 11, 0, 0, 100, 100))
    transition = statement("transition_publication_phase")
    assert db.execute(transition, (5, 101, publication, 1)).fetchall() == []
    try:
        db.execute(transition, (5, 99, publication, 0)).fetchall()
    except sqlite3.IntegrityError:
        pass
    else:
        raise AssertionError("updated_at_ms CHECK did not reject time before creation")
    assert db.execute(transition, (5, 101, publication, 0)).fetchall() == [(publication,)]
    assert db.execute("SELECT phase FROM history_checkpoint_publications").fetchone() == (5,)

    key = (3, 4, 5)
    record = statement("record_timeline_target")
    attach = statement("attach_timeline_evolution")
    finish = statement("finish_timeline_evolution")
    db.execute(record, (*key, 10))
    assert db.execute(attach, (a, *key, 9, a)).rowcount == 0
    assert db.execute(attach, (a, *key, 10, a)).rowcount == 1
    assert db.execute(attach, (b, *key, 10, b)).rowcount == 0
    db.execute(record, (*key, 11))
    assert db.execute("SELECT target_version_key, active_evolution_uuid FROM "
                      "history_timeline_snapshot_evolution_states").fetchone() == (11, a)
    assert db.execute(attach, (b, *key, 11, b)).rowcount == 0
    assert db.execute(finish, (3, a)).rowcount == 1
    assert db.execute(attach, (b, *key, 11, b)).rowcount == 1
    db.execute("INSERT INTO snapshot_evolution_work(work_order, evolution_uuid) VALUES (?, ?)",
               (7, b))
    assert db.execute(statement("next_timeline_evolution"), (3,)).fetchone() == (b,)

    record_state = statement("record_builder_state")
    record_work = statement("record_builder_work")
    db.execute(record_state, (*key, 8))
    db.execute(record_work, (*key, 8))
    next_builder = statement("next_builder_work")
    first_work = db.execute(next_builder, (3,)).fetchone()
    assert first_work == (1, 4, 5, 8)
    old_order = first_work[0]
    db.execute(record_state, (*key, 7))
    db.execute(record_work, (*key, 9))
    assert db.execute(next_builder, (3,)).fetchone() == (old_order, 4, 5, 9)
    assert db.execute("SELECT observed_through_sequence FROM "
                      "history_checkpoint_builder_timeline_states").fetchone() == (8,)
    delete = statement("finish_builder_delete_work")
    assert db.execute(delete, (old_order, *key, 8)).rowcount == 0
    assert db.execute(delete, (old_order, *key, 9)).rowcount == 1
    db.execute(record_state, (*key, 10))
    db.execute(record_work, (*key, 10))
    settle = statement("finish_builder_settle_state")
    assert db.execute(settle, (8, *key, 8)).rowcount == 0
    assert db.execute(settle, (10, *key, 10)).rowcount == 1
    assert db.execute("SELECT desired_settled_through_sequence FROM "
                      "history_checkpoint_builder_timeline_states").fetchone() == (10,)

    for sequence, batch_count, ranges, cursor in (
            (10, 2, "0:2", 0), (11, 0, "", None),
            (12, 2, None, 0), (13, 2, "0:2", 0)):
        db.execute("INSERT INTO history_replication_archive_packs "
                   "(history_key, generation, sequence, encoded_byte_len, "
                   "delta_batch_count, format_version, delta_ranges, next_delta_index_to_prune) "
                   "VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                   (3, 4, sequence, 100, batch_count, 1, ranges, cursor))
    next_pack = statement("next_archived_pack_to_prune")
    assert db.execute(next_pack, (3, 4, 3, 4, 1)).fetchone() == (10, 2, "0:2", 0)
    cas = statement("prune_pack_cursor_cas")
    assert db.execute(cas, (1, 3, 4, 10, "wrong", 0)).rowcount == 0
    assert db.execute(cas, (1, 3, 4, 10, "0:2", 1)).rowcount == 0
    assert db.execute(cas, (1, 3, 4, 10, "0:2", 0)).rowcount == 1
    assert db.execute(cas, (1, 3, 4, 12, None, 0)).rowcount == 0
    db.execute(statement("prune_pack_metadata_delete"), (3, 4, 10))
    assert db.execute(next_pack, (3, 4, 3, 4, 1)).fetchone() == (12, 2, None, 0)
    assert db.execute(next_pack, (3, 4, 3, 4, 3)).fetchone() is None

    print(json.dumps({"binary_extracted_sql": 14,
                      "binary_extracted_create_tables": 6,
                      "binary_extracted_create_indexes": 1,
                      "checks": ["publication CAS", "publication time constraint",
                                 "stale target rejection", "active UUID exclusion",
                                 "retarget preserves active UUID", "finish clears UUID",
                                 "ordered active evolution selection",
                                 "monotone builder counters", "stale builder delete rejection",
                                 "observed sequence settlement guard",
                                 "archive retention offset", "archive cursor CAS",
                                 "NULL range excludes cursor CAS", "archive completion excludes pack"],
                      "sqlite_runtime_version": sqlite3.sqlite_version}, indent=2))


if __name__ == "__main__":
    run()

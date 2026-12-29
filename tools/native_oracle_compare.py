#!/usr/bin/env python3
"""Compare recovered Rust causal/text behavior with original-code receipts."""
import hashlib
import json
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "analysis/design/oracle"
KACHE_NAME = shutil.which("kache")
if KACHE_NAME is None:
    raise SystemExit("kache is required for Rust compilation")
KACHE = pathlib.Path(KACHE_NAME)
RUSTC = pathlib.Path(subprocess.check_output(["rustup", "which", "rustc"], text=True).strip())


def main():
    ids = json.loads((OUT / "id-eq-receipt.json").read_text())
    text = json.loads((OUT / "text-offset-receipt.json").read_text())
    clock = json.loads((OUT / "clock-receipt.json").read_text())
    actor_codec = json.loads((OUT / "actor-codec-receipt.json").read_text())
    uuid_codec = json.loads((OUT / "uuid-codec-receipt.json").read_text())
    checkpoint_phase = json.loads((OUT / "checkpoint-phase-receipt.json").read_text())
    alias_clip = json.loads((OUT / "alias-clip-receipt.json").read_text())
    causal_parent = json.loads((OUT / "causal-parent-receipt.json").read_text())
    owner_entry = json.loads((OUT / "owner-entry-receipt.json").read_text())
    cycle_edge = json.loads((OUT / "cycle-edge-receipt.json").read_text())
    delta_slice = json.loads((OUT / "delta-slice-receipt.json").read_text())
    map_values = json.loads((OUT / "map-values-receipt.json").read_text())
    inode_location = json.loads((OUT / "inode-location-receipt.json").read_text())
    read_int = json.loads((OUT / "read-int-receipt.json").read_text())
    for receipt in (ids, text, clock, actor_codec, uuid_codec, checkpoint_phase, alias_clip, causal_parent, owner_entry, cycle_edge, delta_slice, map_values, inode_location, read_int):
        if receipt["exit_code"] != 0:
            raise SystemExit("Original-code receipt failed")
    if any(case["tag"] != 255 for case in read_int["cases"]):
        raise SystemExit("Original read_int receipt has a non-success case")
    causal_file = ROOT / "recovered/deltadb-core/src/causal.rs"
    text_file = ROOT / "recovered/deltadb-core/src/text.rs"
    codec_file = ROOT / "recovered/deltadb-core/src/codec.rs"
    checkpoint_file = ROOT / "recovered/deltadb-core/src/checkpoint.rs"
    filesystem_file = ROOT / "recovered/deltadb-core/src/filesystem.rs"
    objects_file = ROOT / "recovered/deltadb-core/src/objects.rs"
    lines = [
        'use deltadb_core_recovered::{causal, text, codec, checkpoint, filesystem, objects};',
        'use causal::{ActorId, ActorUuid, DeltaId, Clock};',
        'fn hex(s: &str) -> Vec<u8> { (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2], 16).unwrap()).collect() }',
        'fn actor(b: &[u8]) -> ActorId { match b[0] { 0 => { let mut p = [0; 20]; p.copy_from_slice(&b[1..21]); ActorId::BlobOid(p) }, 1 => { let mut p = [0; 16]; p.copy_from_slice(&b[1..17]); ActorId::Uuid(ActorUuid(p)) }, _ => panic!("invalid fixture tag") } }',
        'fn delta(b: &[u8]) -> DeltaId { DeltaId::new(u64::from_le_bytes(b[..8].try_into().unwrap()), actor(&b[8..])) }',
        'fn main() {',
        '  let mut checks = 0;',
    ]
    for case in ids["cases"]:
        parse = "actor" if case["subject"] == "ActorId::eq" else "delta"
        expect = str(case["actual"]).lower()
        lines.append('  assert_eq!(' + parse + '(&hex("' + case["left_hex"] + '")) == ' +
                     parse + '(&hex("' + case["right_hex"] + '")), ' + expect +
                     ', "' + case["scenario"] + '"); checks += 1;')
    for case in text["cases"]:
        lines.append('  assert_eq!(text::normalized_offset(std::str::from_utf8(&hex("' +
                     case["input_hex"] + '")).unwrap(), ' + str(case["requested"]) +
                     '), ' + str(case["actual"]) + ', "' + case["scenario"] + ' offset ' +
                     str(case["requested"]) + '"); checks += 1;')
    for case in actor_codec["cases"]:
        tag, prefix = case["tag"], case["prefix"]
        payload_len = 20 if tag == 0 else 16
        variant = ('ActorId::BlobOid({ let mut p = [0u8; 20]; for i in 0..20 { p[i] = 0xa0 + i as u8; } p })'
                   if tag == 0 else
                   'ActorId::Uuid(ActorUuid({ let mut p = [0u8; 16]; for i in 0..16 { p[i] = 0xa0 + i as u8; } p }))')
        lines.append('  { let id = ' + variant + '; let mut out = vec![0x55; ' +
                     str(prefix) + ']; codec::encode_actor_id(&id, &mut out); ' +
                     'assert_eq!(out, hex("' + case["bytes_hex"] + '"), "actor codec tag ' +
                     str(tag) + ' prefix ' + str(prefix) + '"); checks += 1; }')
    for case in uuid_codec["cases"]:
        lines.append('  { let mut payload = [0u8; 16]; for i in 0..16 { payload[i] = (' +
                     str(case["seed"]) + 'u8).wrapping_add(i as u8); } let mut out = vec![0x55; ' +
                     str(case["prefix"]) + ']; codec::encode_bin(&payload, &mut out); ' +
                     'assert_eq!(out, hex("' + case["bytes_hex"] + '"), "UUID codec ' +
                     case["scenario"] + '"); checks += 1; }')
    for case in checkpoint_phase["cases"]:
        lines.append('  assert_eq!(checkpoint::CheckpointPublicationPhase::from_sql(' +
                     str(case["input"]) + ').unwrap() as u8, ' + str(case["phase"]) +
                     ', "checkpoint phase ' + str(case["input"]) + '"); checks += 1;')
    for case in alias_clip["cases"]:
        extent = ('text::Extent::Finite(' + str(case["second"]) + ')'
                  if case["tag"] == 1 else 'text::Extent::Unbounded')
        lines.append('  { let mut length = ' + str(case["initial"]) +
                     '; let included = text::clip_alias_span_at_range(' + str(case["start"]) +
                     ', ' + str(case["first"]) + ', ' + extent + ', &mut length); ' +
                     'assert_eq!((included, length), (' + str(bool(case["result"])).lower() +
                     ', ' + str(case["length"]) + '), "' + case["scenario"] + '"); checks += 1; }')
    for case in causal_parent["cases"]:
        lines.append('  { let base = causal::HistoryVersion::default(); ' +
                     'let dependencies = causal::HistoryVersion::default(); ' +
                     'let events = std::iter::repeat((1u64 << 63, &dependencies)).take(' +
                     str(case["count"]) + '); ' +
                     'let parent = causal::HistoryVersion::causal_parent_from_events(&base, events); ' +
                     'assert!(matches!(parent, std::borrow::Cow::Borrowed(p) if std::ptr::eq(p, &base)), "' +
                     case["scenario"] + '"); checks += 1; }')
    owner_actor = 'ActorId::Uuid(ActorUuid([0u8; 16]))'
    for case in owner_entry["cases"]:
        spec = [case["first_active"], case["first_tombstone"], case["first_counter"]]
        specs = [spec]
        if not case["inline"]:
            specs.append([case["second_active"], case["second_tombstone"], case["second_counter"]])
        record_lines = []
        for active, marker, counter in specs:
            claim = ('filesystem::PathClaim::DeletionMarker { comparison_counter: 0 }'
                     if marker else 'filesystem::PathClaim::Inode(_inode.clone())')
            record_lines.append('filesystem::PathOwner { order_key: ' + str(counter) +
                                ', claim: ' + claim + ', delta: DeltaId::new(0, actor), active: ' +
                                str(bool(active)).lower() + ' }')
        lines.append('  { let actor = ' + owner_actor + '; let _inode = filesystem::InodeId::new(DeltaId::new(0, actor), 0); ' +
                     'let owners = filesystem::PathOwners::from_records(vec![' + ','.join(record_lines) + ']); ' +
                     'let index = match owners.resolve_path() { ' +
                     'filesystem::PathResolution::Owned(p) => owners.records().iter().position(|r| matches!(&r.claim, filesystem::PathClaim::Inode(id) if std::ptr::eq(id, p))).unwrap() as i32, ' +
                     'filesystem::PathResolution::Absent | filesystem::PathResolution::Deleted => -1 }; ' +
                     'assert_eq!(index, ' + str(case["owner_index"]) + ', "' + case["scenario"] + '"); checks += 1; }')
    for case in cycle_edge["cases"]:
        def edge(side):
            tag = case[side + "_tag"]
            actor = ('ActorId::BlobOid([0u8; 20])' if tag == 0 else
                     'ActorId::Uuid(ActorUuid([0u8; 16]))')
            first = 'filesystem::InodeId::new(DeltaId::new(' + str(case[side + "_counter"]) + ', ' + actor + '), 0)'
            second = 'filesystem::InodeId::new(DeltaId::new(0, ActorId::BlobOid([0u8; 20])), 0)'
            return ('filesystem::CycleEdgePriority { rank: ' + str(case[side + "_rank"]) +
                    ', first_inode: ' + first + ', name: String::new(), second_inode: ' + second + ' }')
        lines.append('  { let left = ' + edge('left') + '; let right = ' + edge('right') +
                     '; let sign = match left.cmp(&right) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 }; ' +
                     'assert_eq!(sign, ' + str(case["actual"]) + ', "CycleEdge ' + case["scenario"] + '"); checks += 1; }')
    for case in delta_slice["cases"]:
        def id_slice(side):
            if case[side + "_len"] == 0:
                return 'Vec::<DeltaId>::new()'
            actor = ('ActorId::BlobOid([0u8; 20])' if case[side + "_tag"] == 0 else
                     'ActorId::Uuid(ActorUuid([0u8; 16]))')
            return 'vec![DeltaId::new(' + str(case[side + "_counter"]) + ', ' + actor + ')]'
        lines.append('  { let left = ' + id_slice('left') + '; let right = ' + id_slice('right') +
                     '; let sign = match left.cmp(&right) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 }; ' +
                     'assert_eq!(sign, ' + str(case["actual"]) + ', "DeltaId slice ' + case["scenario"] + '"); checks += 1; }')
    for case in map_values["cases"]:
        inserts = []
        for i in range(case["count"]):
            actor = ('ActorId::BlobOid([0u8; 20])' if case['t' + str(i)] == 0 else
                     'ActorId::Uuid(ActorUuid([0u8; 16]))')
            inserts.append('state.apply_map_insert(1, b"k".to_vec(), DeltaId::new(' +
                           str(case['c' + str(i)]) + ', ' + actor + '), vec![' + str(i) + '], Some(&parent));')
        lines.append('  { let mut state = objects::ObjectState::<u8, u8>::default(); ' +
                     'let parent = objects::ObjectState::<u8, u8>::default(); state.apply_create_map(1); ' +
                     ' '.join(inserts) + ' let values = state.map_values(&1, b"k").unwrap(); ' +
                     'let winner = values.winner().unwrap(); let index = values.all().iter().position(|v| std::ptr::eq(v, winner)).unwrap(); ' +
                     'assert_eq!(index, ' + str(case["index"]) + ', "MapValues ' + case["scenario"] + '"); checks += 1; }')
    for case in inode_location["cases"]:
        def location(side):
            actor = ('ActorId::BlobOid([0u8; 20])' if case[side + "_actor"] == 0 else
                     'ActorId::Uuid(ActorUuid([0u8; 16]))')
            parent = ('Some(filesystem::InodeId::new(DeltaId::new(0, ActorId::BlobOid([0u8; 20])), 0))'
                      if case[side + "_present"] else 'None')
            return ('filesystem::InodeLocation { parent: ' + parent +
                    ', delta: DeltaId::new(' + str(case[side + "_delta"]) + ', ' + actor +
                    '), name: String::new(), rank: ' + str(case[side + "_rank"]) + ' }')
        lines.append('  { let left = ' + location('left') + '; let right = ' + location('right') +
                     '; let sign = match left.compare_priority(&right) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 }; ' +
                     'assert_eq!(sign, ' + str(case["actual"]) + ', "InodeLocation ' + case["scenario"] + '"); checks += 1; }')
    for case in read_int["cases"]:
        lines.append('  { let raw = hex("' + case["input_hex"] + '"); let mut input = raw.as_slice(); ' +
                     'let value = codec::decode_nonnegative_int(&mut input).unwrap(); ' +
                     'assert_eq!((value, raw.len() - input.len(), input.len()), (' +
                     str(case["value"]) + ', ' + str(case["consumed"]) + ', ' +
                     str(case["remaining"]) + '), "read_int ' + case["scenario"] + '"); checks += 1; }')
    clock_rows = []
    for row in clock["stdout"].splitlines():
        fields = row.split("\t")
        clock_rows.append((fields[0], dict(field.split("=", 1) for field in fields[1:])))
    next_row = next(values for name, values in clock_rows if name == "next")
    actor = ('ActorId::Uuid(ActorUuid({ let mut p = [0u8; 16]; p[0] = ' +
             next_row["actor_0"] + '; p }))')
    lines.extend([
        '  let clock = Clock::new(' + actor + ', ' + next_row["returned"] + ');',
        '  assert_eq!(clock.next().timestamp, ' + next_row["returned"] + '); checks += 1;',
        '  assert_eq!(clock.next().timestamp, ' + next_row["state"] + '); checks += 1;',
    ])
    for name, values in clock_rows:
        if name.startswith("observe-"):
            initial = values.get("initial", next_row["state"])
            lines.append('  let clock = Clock::new(' + actor + ', ' + initial + ');')
            lines.append('  clock.observe(&DeltaId::new(' + values["input"] + ', ' + actor + '));')
            lines.append('  assert_eq!(clock.next().timestamp, ' + values["state"] +
                         '); checks += 1;')
        elif name == "reserve":
            lines.append('  let clock = Clock::new(' + actor + ', ' + next_row["returned"] + ');')
            lines.append('  assert_eq!(clock.reserve(' + values["count"] + ').timestamp, ' +
                         values["returned"] + '); checks += 1;')
            lines.append('  assert_eq!(clock.next().timestamp, ' + values["state"] +
                         '); checks += 1;')
        elif name == "next-wrap":
            lines.append('  { let clock = Clock::new(' + actor + ', ' + values["initial"] + '); ' +
                         'assert_eq!(clock.next().timestamp, ' + values["returned"] + '); ' +
                         'assert_eq!(clock.next().timestamp, ' + values["state"] + '); checks += 2; }')
        elif name == "reserve-wrap":
            lines.append('  { let clock = Clock::new(' + actor + ', ' + values["initial"] + '); ' +
                         'assert_eq!(clock.reserve(' + values["count"] + ').timestamp, ' + values["returned"] + '); ' +
                         'assert_eq!(clock.next().timestamp, ' + values["state"] + '); checks += 2; }')
    lines += ['  println!("Rust vs original: {} checks passed", checks);', '}']
    generated = OUT / "rust_compare.rs"
    generated.write_text("\n".join(lines) + "\n")
    binary = OUT / "rust_compare"
    build_result = subprocess.run(["cargo", "build", "--offline", "-p", "deltadb-core-recovered"],
                                  cwd=ROOT, text=True, capture_output=True)
    if build_result.returncode:
        sys.stderr.write(build_result.stderr)
        raise SystemExit(build_result.returncode)
    rlib = ROOT / "target/debug/libdeltadb_core_recovered.rlib"
    compile_result = subprocess.run([str(KACHE), str(RUSTC), "--edition=2021",
                                     "--extern", "deltadb_core_recovered=" + str(rlib),
                                     "-L", "dependency=" + str(ROOT / "target/debug/deps"),
                                     str(generated), "-o", str(binary)],
                                    text=True, capture_output=True)
    run_result = subprocess.run([str(binary)], text=True, capture_output=True) if compile_result.returncode == 0 else None
    receipt = {"original_receipts": ["id-eq-receipt.json", "text-offset-receipt.json", "clock-receipt.json", "actor-codec-receipt.json", "uuid-codec-receipt.json", "checkpoint-phase-receipt.json", "alias-clip-receipt.json", "causal-parent-receipt.json", "owner-entry-receipt.json", "cycle-edge-receipt.json", "delta-slice-receipt.json", "map-values-receipt.json", "inode-location-receipt.json", "read-int-receipt.json"],
               "rust_sources": [{"path": str(p.relative_to(ROOT)), "sha256": hashlib.sha256(p.read_bytes()).hexdigest()}
                                for p in (causal_file, text_file, codec_file, checkpoint_file, filesystem_file, objects_file)],
               "generated_rust_sha256": hashlib.sha256(generated.read_bytes()).hexdigest(),
               "build_command": ["cargo", "build", "--offline", "-p", "deltadb-core-recovered"],
               "compile_command": [str(KACHE), str(RUSTC), "--edition=2021",
                                   "--extern", "deltadb_core_recovered=" + str(rlib.relative_to(ROOT)),
                                   "-L", "dependency=" + str((ROOT / "target/debug/deps").relative_to(ROOT)),
                                   str(generated.relative_to(ROOT)), "-o", str(binary.relative_to(ROOT))],
               "compile_exit_code": compile_result.returncode, "compile_stderr": compile_result.stderr,
               "run_exit_code": None if run_result is None else run_result.returncode,
               "run_stdout": "" if run_result is None else run_result.stdout,
               "run_stderr": "" if run_result is None else run_result.stderr}
    (OUT / "rust-compare-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    sys.stdout.write(receipt["run_stdout"])
    sys.stderr.write(compile_result.stderr + receipt["run_stderr"])
    if compile_result.returncode != 0:
        raise SystemExit(compile_result.returncode)
    if run_result.returncode != 0:
        raise SystemExit(run_result.returncode)


if __name__ == "__main__":
    main()

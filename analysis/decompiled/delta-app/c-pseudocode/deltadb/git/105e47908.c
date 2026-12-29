// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::git::GitMergeMetadata>::write_to
// Address: 0x105e47908; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvMsL_NtCs3D23YHuNlAj_7deltadb3gitNtB5_16GitMergeMetadata8write_to(struct_138 *a0,unsigned long a1,unsigned long a2)
{
  long v1; // stack - 0x60 | x1
  long v2; // stack - 0x48 | x1
  long v3; // x0 | x19 | x2 | x9
  unsigned long v4; // stack - 0x40 | stack - 0x58 | x0
  unsigned long v5; // stack - 0x58 | x0
  unsigned long v6; // stack - 0x38 | stack - 0x50 | x1
  unsigned long v7; // stack - 0x40 | x0
  unsigned long v8; // stack - 0x38 | x1
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v1,a1,a2,"MERGE_HEADMERGE_MSGyou have not agreed to the xcode license agreementsyou have not agreed to the xcode and apple sdks licenseagreeing to the xcode/ios license requires admin privilegesSELECT end_timestamp, batch_count, byte_count, replication_archive_pack_sequence\n             FROM history_run_segments\n             WHERE history_key=? AND actor=? AND run=? AND offset=0missing payload groupbatch_countbyte_countSELECT offset, length(deltas) AS size FROM history_run_segments\n                 WHERE history_key=? AND actor=? AND run=? AND deltas IS NOT NULL ORDER BY offsetpayload group timestamp mismatchpayload group byte count mismatchpayload group batch count mismatchnoncontiguous group bytesmore than 65k node typesmore than 4B referencesnode blob larger than 4 GiB",10);
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v2,a1,a2,"MERGE_MSGyou have not agreed to the xcode license agreementsyou have not agreed to the xcode and apple sdks licenseagreeing to the xcode/ios license requires admin privilegesSELECT end_timestamp, batch_count, byte_count, replication_archive_pack_sequence\n             FROM history_run_segments\n             WHERE history_key=? AND actor=? AND run=? AND offset=0missing payload groupbatch_countbyte_countSELECT offset, length(deltas) AS size FROM history_run_segments\n                 WHERE history_key=? AND actor=? AND run=? AND deltas IS NOT NULL ORDER BY offsetpayload group timestamp mismatchpayload group byte count mismatchpayload group batch count mismatchnoncontiguous group bytesmore than 65k node typesmore than 4B referencesnode blob larger than 4 GiB",9);
  if (a0->field_0x0 != -1) { // branch-flip
    v3 = 0;
    if (a0->field_0x18 != -1)
      v3 = a0->field_0x20;
    v3 = __RNvNtCs3D23YHuNlAj_7deltadb3git21replace_optional_file(v7,v8,v3,a0->field_0x28);
    if (v3) goto label_105e479b0;
    v3 = a0->field_0x8;
    v4 = v5;
  }
  else {
    v3 = __RNvNtCs3D23YHuNlAj_7deltadb3git21replace_optional_file(v5,v6,0);
    if (v3) goto label_105e479b0;
    v3 = 0;
    v4 = v7;
    v6 = v8;
  }
  v3 = __RNvNtCs3D23YHuNlAj_7deltadb3git21replace_optional_file(v4,v6,v3);
label_105e479b0:
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
  if (v1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
  return v3;
}

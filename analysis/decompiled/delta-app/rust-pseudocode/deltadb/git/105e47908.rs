// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::git::GitMergeMetadata>::write_to
// Address: 0x105e47908; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsL_NtCs3D23YHuNlAj_7deltadb3gitNtB5_16GitMergeMetadata8write_to(mut a0: *mut struct_138, mut a1: u64, mut a2: u64) -> i64
{
  let mut v1: i64; // stack - 0x60 | x1
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: i64; // x0 | x19 | x2 | x9
  let mut v4: u64; // stack - 0x40 | stack - 0x58 | x0
  let mut v5: u64; // stack - 0x58 | x0
  let mut v6: u64; // stack - 0x38 | stack - 0x50 | x1
  let mut v7: u64; // stack - 0x40 | x0
  let mut v8: u64; // stack - 0x38 | x1
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v1,a1,a2,_MERGE_HEADMERGE_MSGyou_have_not_agreed_to_the_xcode_license_agreementsyou_have_not_agreed_to_the_xcode_and_apple_sdks_licenseagreeing_to_the_xcode_ios_license_requires_admin_privilegesSELECT_end_timestamp__batch_count__byte_count__replication_archive_pack_sequence_n_____________FROM_history_run_segments_n_____________WHERE_history_key___AND_actor___AND_run___AND_offset_0missing_payload_groupbatch_countbyte_countSELECT_offset__length_deltas__AS_size_FROM_history_run_segments_n_________________WHERE_history_key___AND_actor___AND_run___AND_deltas_IS_NOT_NULL_ORDER_BY_offsetpayload_group_timestamp_mismatchpayload_group_byte_count_mismatchpayload_group_batch_count_mismatchnoncontiguous_group_bytesmore_than_65k_node_typesmore_than_4B_referencesnode_blob_larger_than_4_GiB_,10);
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v2,a1,a2,_MERGE_MSGyou_have_not_agreed_to_the_xcode_license_agreementsyou_have_not_agreed_to_the_xcode_and_apple_sdks_licenseagreeing_to_the_xcode_ios_license_requires_admin_privilegesSELECT_end_timestamp__batch_count__byte_count__replication_archive_pack_sequence_n_____________FROM_history_run_segments_n_____________WHERE_history_key___AND_actor___AND_run___AND_offset_0missing_payload_groupbatch_countbyte_countSELECT_offset__length_deltas__AS_size_FROM_history_run_segments_n_________________WHERE_history_key___AND_actor___AND_run___AND_deltas_IS_NOT_NULL_ORDER_BY_offsetpayload_group_timestamp_mismatchpayload_group_byte_count_mismatchpayload_group_batch_count_mismatchnoncontiguous_group_bytesmore_than_65k_node_typesmore_than_4B_referencesnode_blob_larger_than_4_GiB_,9);
  if (*a0).field_0x0 != -1 { // branch-flip
    v3 = 0;
    if (*a0).field_0x18 != -1 {
      v3 = (*a0).field_0x20;
    }
    v3 = __RNvNtCs3D23YHuNlAj_7deltadb3git21replace_optional_file(v7,v8,v3,(*a0).field_0x28);
    if v3 != 0 {
      /* kuna: unstructured goto to label_105e479b0 */ panic!("kuna: unstructured goto to label_105e479b0");
    }
    v3 = (*a0).field_0x8;
    v4 = v5;
  }
  else {
    v3 = __RNvNtCs3D23YHuNlAj_7deltadb3git21replace_optional_file(v5,v6,0);
    if v3 != 0 {
      /* kuna: unstructured goto to label_105e479b0 */ panic!("kuna: unstructured goto to label_105e479b0");
    }
    v3 = 0;
    v4 = v7;
    v6 = v8;
  }
  v3 = __RNvNtCs3D23YHuNlAj_7deltadb3git21replace_optional_file(v4,v6,v3);
// label_105e479b0:
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
  }
  if v1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
  }
  return v3;
}

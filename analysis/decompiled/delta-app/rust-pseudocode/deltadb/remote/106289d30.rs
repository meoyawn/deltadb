// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::remote::TestDeltaRemote>::new_with_background
// Address: 0x106289d30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote19new_with_background(mut a0: u64, mut a1: *mut struct_95)
{
  let mut v1: [u8; 16]; // q0 | stack - 0xa0 | stack - 0xa8
  let mut v2: [u8; 16]; // q1 | stack - 0x60 | stack - 0x68
  let mut v3: [u8; 16]; // stack - 0x108
  let mut v4: [u8; 16]; // q0 | stack - 0x120 | stack - 0xa0 | stack - 0xa8 | x8
  let mut v5: u64; // stack - 0x120 | stack - 0xa8 | x8
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: *mut [u8; 16]; // x0
  let mut v8: *mut i64; // x2
  let mut v9: [u8; 16]; // q1 | stack - 0x110 | stack - 0x98
  let mut v10: [u8; 16]; // q2 | stack - 0x100 | stack - 0x88
  let mut v11: u64; // d2 | stack - 0x68 | stack - 0xe0
  let mut v12: u64; // q2 | stack - 0x60 | stack - 0xd8
  let mut v13: u64; // d0 | stack - 0x58 | stack - 0xd0
  let mut v14: u64; // q0 | stack - 0x50 | stack - 0xc8
  let mut v15: u64; // d1 | stack - 0x48 | stack - 0xc0
  let mut v16: u64; // q1 | stack - 0x40 | stack - 0xb8
  let mut v17: u64; // stack - 0xa0
  let mut v18: [u8; 16]; // q1 | q3 | stack - 0x98
  let mut v19: [u8; 16]; // q2 | stack - 0x88
  let mut v20: u64; // d0 | stack - 0x78
  let mut v21: u64; // q0 | stack - 0x70
  let mut v22: u64; // d2 | stack - 0x68
  let mut v23: u64; // q2 | stack - 0x60
  let mut v24: u64; // d0 | stack - 0x58 | x8
  let mut v25: u64; // q0 | stack - 0x50
  let mut v26: u64; // d1 | stack - 0x48
  let mut v27: u64; // q1 | stack - 0x40
  let mut v28: u8; // stack - 0x37 | w8
  
  __RNvMsf_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_22InMemoryStorageBackend3new(&mut v5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut [u8; 16];
  if v7 != core::ptr::null_mut__ { // branch-flip
    v2._8_8_ = v23;
    v2._0_8_ = v22;
    v7[2] = v19._0_16_;
    *(v7[3] as *mut u64) = v20;
    *(&mut v7[3][8] as *mut u64) = v21;
    v7[4] = v2._0_16_;
    *(v7[5] as *mut u64) = v24;
    v1._8_8_ = v17;
    v1._0_8_ = v5;
    *v7 = v1._0_16_;
    v7[1] = v18._0_16_;
    v4._0_16_ = ZEXT816(8) << 0x40;
    v3._8_8_ = 0;
    v3._0_8_ = v9._8_8_;
    v9._0_16_ = v3._0_16_ << 0x40;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20TransactionalStorage24new_with_worker_backends(&mut v5,v7,0x10994d710,v4,a1,1);
    if v28 != 0x2 {
      v11 = v22;
      v12 = v23;
      v13 = v24;
      v14 = v25;
      v15 = v26;
      v16 = v27;
      v4._8_8_ = v17;
      v4._0_8_ = v5;
      v9._0_16_ = v18._0_16_;
      v10._0_16_ = v19._0_16_;
      v8 = (*a1).field_0x0;
      v6 = *v8;
      *v8 = v6 + 1;
      if 0 <= v6 {
        __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote10from_parts(a0,0,v8,(*a1).field_0x8,v4);
        return;
      }
      (*(SoftwareBreakpoint(1,0x106289e5c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
  }
  v4._0_8_ = v5;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_failed_to_create_in_memory_storage_for_TestDeltaRemotea_loaded_history_dag_stores_its_deltas_in_the_history_schema_tablesinternal_error__entered_unreachable_code__timeline_existence_was_checked_before_staging_the_epochhistory_dag_latest_state_was_not_migratedthe_timeline_is_trackedevery_batch_dependent_has_a_dependency_countevery_ordered_timeline_has_a_recordtimeline_record_dependencies_contain_a_cyclefork_metadata_requires_a_tracked_timelineno_entry_found_for_keydelta_payload_timestamp_overflowparent_snapshot_cut_count_exceeds_u32staged_delta_count_exceeds_u32staged_actor_count_exceeds_u32staged_actor_was_just_insertedstaged_delta_ids_are_unique_,0x36,v4,0x10994b7b0,0x10994b9d8);
  (*(SoftwareBreakpoint(1,0x106289e5c) as *mut *const ()))();
  return;
}

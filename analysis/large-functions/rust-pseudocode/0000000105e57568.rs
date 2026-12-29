// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105e57568
// Symbol: __RNvNtCs3D23YHuNlAj_7deltadb3git23run_rev_list_with_diffs
// Demangled: deltadb::git::run_rev_list_with_diffs

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb3git23run_rev_list_with_diffs(mut a0: u64, mut a1: *mut [u8; 16], mut a2: *mut i64) -> i64
{
  let mut v1: [u8; 16]; // q0 | stack - 0x10430 | stack - 0x138 | stack - 0x140 | stack - 0x210 | x1:x0
  let mut v2: [u8; 16]; // stack - 0x200
  let mut v3: [u8; 16]; // stack - 0x1f0
  let mut v4: *mut (); // stack - 0x420 | x11 | x22
  let mut v5: i32; // stack - 0x10474 | stack - 0x10478 | w5 | w8
  let mut v6: u32; // stack - 0x21c | w19
  let mut v7: u64; // stack - 0x10498 | stack - 0x150 | stack - 0x218 | x0 | x1 | x10 | x20 | x22 | x26
  let mut v8: [u8; 16]; // q0 | stack - 0x10428 | stack - 0x10430 | stack - 0x10480 | w10 | w9 | x8
  let mut v9: i64; // stack - 0x428 | x1 | x8
  let mut v10: i64; // d0 | q0 | stack - 0x408 | stack - 0x410 | x8
  let mut v11: [u8; 16]; // d0 | q0 | q1 | stack - 0x10450 | stack - 0x10470 | stack - 0x10498 | stack - 0x150 | stack - 0x218 | stack - 0x220 | stack - 0x318 | stack - 0x320 | w19 | w8 | x0 | x1 | x10 | x21 | x22 | x26 | x8
  let mut v12: *mut [u8; 16]; // stack - 0x240 | stack - 0x248 | stack - 0x258 | x10 | x8
  let mut v13: i32; // stack - 0x10434 | stack - 0x10478 | w0 | w8
  let mut v14: i64; // stack - 0x328
  let mut v15: i64; // stack - 0x260 | x8
  let mut v16: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x10440 | stack - 0x10460 | stack - 0x150 | stack - 0x208 | stack - 0x210 | stack - 0x308 | stack - 0x310 | x19 | x8
  let mut v17: u64; // d1 | stack - 0x210 | stack - 0x310
  let mut v18: [u8; 176]; // stack - 0x3f8
  let mut v19: [u8; 24]; // stack - 0x340
  let mut v20: i64; // stack - 0x10420 | stack - 0x10440 | stack - 0x210 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0x10430 | stack - 0x10450 | x8
  let mut v22: [u64; 2]; // stack - 0x10460 | stack - 0x210 | stack - 0x400 | x8
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x10470 | stack - 0x408 | stack - 0x410 | x8
  let mut v24: i32; // stack - 0x10430 | stack - 0x10488 | w9
  let mut v25: [u8; 16]; // d0 | q0 | q1 | stack - 0x150 | stack - 0x210 | stack - 0x220 | x0 | x1 | x20 | x22
  let mut v26: [u8; 40]; // stack - 0x88
  let mut v27: bool; // tmpzr | w19 | zr
  let mut v28: i64; // tmp_ldxn | x8
  let mut v29: *mut [u8; 16]; // stack - 0x248 | stack - 0x258 | tmp_stxn | x0 | x10 | x8
  let mut v30: u64; // stack - 0x148 | stack - 0x220 | x0 | x21 | x22
  let mut v31: u64; // x1 | x20
  let mut v32: i64; // x1
  let mut v33: u64; // stack - 0x418 | x11 | x23 | x8
  let mut v34: u64; // stack - 0x418 | x11 | x21 | x23 | x8
  let mut v35: *mut i64; // tmp_ldxn | x19 | x8
  let mut v36: u64; // x8
  let mut v37: i64; // stack - 0x10498 | stack - 0x148 | stack - 0x210 | stack - 0x218 | stack - 0x328 | tmp_ldxn | x0 | x1 | x10 | x19 | x21 | x22 | x26 | x8 | x9
  let mut v38: i64; // x10
  let mut v39: *mut (); // stack - 0x420 | x11 | x22
  let mut v40: *mut u64; // x0 | x20
  let mut v41: u64; // stack - 0x418 | x21 | x24 | x9
  let mut v42: bool; // w22
  let mut v43: *mut i64; // x25
  let mut v44: i64; // tmp_ldxn | x21 | x26 | x8
  let mut v45: u64; // stack - 0x10490 | x0 | x24
  let mut v46: u32; // stack - 0x1042c | stack - 0x10484 | w10
  let mut v47: u64; // stack - 0x10480 | w0
  let mut v48: i64; // stack - 0x10420 | stack - 0x10478 | w0 | w5 | w8 | x11
  let mut v49: i64; // stack - 0x10420 | x11 | x8
  let mut v50: u32; // stack - 0x10418 | w8
  let mut v51: u64; // stack - 0x10060
  let mut v52: *mut (); // stack - 0x420 | x11 | x22
  let mut v53: u64; // stack - 0x418 | x21 | x23 | x8
  let mut v54: i64; // stack - 0x408
  let mut v55: u64; // stack - 0x400 | x8
  let mut v56: u8; // stack - 0x348 | w8
  let mut v57: u64; // d0 | stack - 0x220 | stack - 0x320
  let mut v58: u64; // q0 | stack - 0x218 | stack - 0x318
  let mut v59: u64; // q1 | stack - 0x208 | stack - 0x308
  let mut v60: [u8; 16]; // q0 | stack - 0x200 | stack - 0x300
  let mut v61: [u8; 16]; // q1 | stack - 0x1f0 | stack - 0x2f0
  let mut v62: i64; // d0 | stack - 0x1e0 | stack - 0x2e0
  let mut v63: u64; // q0 | stack - 0x1d8 | stack - 0x2d8
  let mut v64: i64; // d1 | stack - 0x1d0 | stack - 0x2d0
  let mut v65: u64; // q1 | stack - 0x1c8 | stack - 0x2c8
  let mut v66: i64; // d0 | stack - 0x1c0 | stack - 0x2c0
  let mut v67: u64; // q0 | stack - 0x1b8 | stack - 0x2b8
  let mut v68: i64; // d1 | stack - 0x1b0 | stack - 0x2b0
  let mut v69: u64; // q1 | stack - 0x1a8 | stack - 0x2a8
  let mut v70: i64; // d0 | stack - 0x1a0 | stack - 0x2a0
  let mut v71: u64; // q0 | stack - 0x198 | stack - 0x298
  let mut v72: i64; // d1 | stack - 0x190 | stack - 0x290
  let mut v73: u64; // q1 | stack - 0x188 | stack - 0x288
  let mut v74: i64; // d0 | stack - 0x180 | stack - 0x280
  let mut v75: u64; // q0 | stack - 0x178 | stack - 0x278
  let mut v76: i64; // d1 | stack - 0x170 | stack - 0x270
  let mut v77: u64; // q1 | stack - 0x168 | stack - 0x268
  let mut v78: *mut [u8; 16]; // stack - 0x248 | stack - 0x258 | x10 | x8
  let mut v79: i64; // stack - 0x250 | x1
  let mut v80: *mut [u8; 16]; // stack - 0x240 | stack - 0x248 | x8
  let mut v81: *mut i64; // stack - 0x238 | x11
  let mut v82: i64; // stack - 0x230 | stack - 0x250 | x1
  let mut v83: u64; // stack - 0x228
  let mut v84: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x200 | stack - 0x300
  let mut v85: [u8; 16]; // d0 | q0 | q1 | stack - 0x130 | stack - 0x1f0 | stack - 0x2f0
  let mut v86: i64; // d0 | d1 | stack - 0x110 | stack - 0x1e0 | stack - 0x2e0
  let mut v87: u64; // q0 | q1 | stack - 0x108 | stack - 0x1d8 | stack - 0x2d8
  let mut v88: i64; // d0 | d1 | stack - 0x100 | stack - 0x110 | stack - 0x1d0 | stack - 0x2d0
  let mut v89: u64; // q0 | q1 | stack - 0x108 | stack - 0x1c8 | stack - 0x2c8 | stack - 0xf8
  let mut v90: i64; // d0 | d1 | stack - 0x100 | stack - 0x1c0 | stack - 0x2c0 | stack - 0xf0
  let mut v91: u64; // q0 | q1 | stack - 0x1b8 | stack - 0x2b8 | stack - 0xe8 | stack - 0xf8
  let mut v92: i64; // d0 | d1 | stack - 0x1b0 | stack - 0x2b0 | stack - 0xe0 | stack - 0xf0
  let mut v93: u64; // q0 | q1 | stack - 0x1a8 | stack - 0x2a8 | stack - 0xd8 | stack - 0xe8
  let mut v94: i64; // d0 | d1 | stack - 0x1a0 | stack - 0x2a0 | stack - 0xd0 | stack - 0xe0
  let mut v95: u64; // q0 | q1 | stack - 0x198 | stack - 0x298 | stack - 0xc8 | stack - 0xd8 | x8
  let mut v96: i64; // d0 | d1 | stack - 0x190 | stack - 0x290 | stack - 0xc0 | stack - 0xd0
  let mut v97: u64; // q0 | q1 | stack - 0x188 | stack - 0x288 | stack - 0xb8 | stack - 0xc8
  let mut v98: i64; // d0 | d1 | stack - 0x180 | stack - 0x280 | stack - 0xb0 | stack - 0xc0
  let mut v99: u64; // q0 | q1 | stack - 0x178 | stack - 0x278 | stack - 0xa8 | stack - 0xb8
  let mut v100: i64; // d0 | d1 | stack - 0x170 | stack - 0x270 | stack - 0xa0 | stack - 0xb0
  let mut v101: u64; // q0 | q1 | stack - 0x168 | stack - 0x268 | stack - 0x98 | stack - 0xa8
  let mut v102: i64; // stack - 0x160 | stack - 0x90 | stack - 0xa0 | x11 | x8
  let mut v103: u8; // stack - 0x158
  let mut v104: i64; // d0 | d1 | stack - 0x140 | stack - 0x200
  let mut v105: i64; // q0 | q1 | stack - 0x138 | stack - 0x1f8
  let mut v106: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x1f0
  let mut v107: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0x1d8 | stack - 0x1e0
  let mut v108: i64; // d0 | d1 | stack - 0x110 | stack - 0x1d0 | stack - 0x1e0
  let mut v109: u64; // q0 | q1 | stack - 0x108 | stack - 0x1c8 | stack - 0x1d8
  let mut v110: i64; // d0 | d1 | stack - 0x100 | stack - 0x1c0 | stack - 0x1d0
  let mut v111: u64; // q0 | q1 | stack - 0x1b8 | stack - 0x1c8 | stack - 0xf8
  let mut v112: i64; // d0 | stack - 0x1b0 | stack - 0x1c0 | stack - 0xf0
  let mut v113: u64; // q0 | stack - 0x1a8 | stack - 0x1b8 | stack - 0xe8
  let mut v114: i64; // d0 | d1 | stack - 0x1a0 | stack - 0x1b0 | stack - 0xe0
  let mut v115: u64; // q0 | q1 | stack - 0x198 | stack - 0x1a8 | stack - 0xd8
  let mut v116: i64; // d0 | d1 | stack - 0x190 | stack - 0x1a0 | stack - 0xd0
  let mut v117: u64; // q0 | q1 | stack - 0x188 | stack - 0x198 | stack - 0xc8 | x8
  let mut v118: i64; // d0 | d1 | stack - 0x180 | stack - 0x190 | stack - 0xc0
  let mut v119: u64; // q0 | q1 | stack - 0x178 | stack - 0x188 | stack - 0xb8
  let mut v120: i64; // d0 | stack - 0x170 | stack - 0x180 | stack - 0xb0
  let mut v121: u64; // q0 | stack - 0x168 | stack - 0x178 | stack - 0xa8
  let mut v122: i64; // d0 | d1 | stack - 0x160 | stack - 0x170 | stack - 0xa0 | x8 | x9
  let mut v123: u64; // q0 | q1 | stack - 0x168 | stack - 0x98
  let mut v124: i64; // stack - 0x160 | stack - 0x90 | x11 | x8
  
  v51 = 0;
  __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(v8);
  if v8._0_4_ == 2 {
    v37 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v8._8_8_,_Failed_to_spawn_git_log___rawreading_git_log_outputFailed_to_wait_for_git_log___rawFailed_to_write_to_git_log_stdin_,0x1d);
    if *(*a1 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a1 as i64 + 8) as *mut u64),*(*a1 as *mut i64),1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(a0); // return-dupe
    return v37;
  }
  v24 = v8._0_4_;
  v46 = v8._4_4_;
  v48 = v49;
  v47._0_4_ = SUB164(v8._0_16_,8);
  v47 = CONCAT44(0xffffffff,v47 as u32);
  if (v8._8_8_ as u64) >> 0x20 != 0xffffffff { // branch-flip
    v43 = &mut v9;
    v50 = SUB164(v8._0_16_,0xc);
    v8._0_16_ = *a1;
    v49 = *(a1[1] as *mut i64);
    v11._0_8_ = 0xffffffffffffffff;
    v35 = &mut v10;
    __RINvNtNtCs82bWklYMk3w_3std6thread9lifecycle15spawn_uncheckedNCNvNtCs3D23YHuNlAj_7deltadb3git23run_rev_list_with_diffs0INtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtNtB1X_2io5error5ErrorEEB12_(&mut v10,v11,0);
    v23._8_8_ = v54;
    v23._0_8_ = v10;
    if v10 == 0 {
      v10 = v54;
      v1._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_failed_to_spawn_threadgit_stdin_write_thread_panickedINSERT_OR_IGNORE_INTO_histories__history_uuid__VALUES____SELECT_history_key_FROM_histories_WHERE_history_uuid____history_keywrite_to_StringSELECT_name_FROM_sqlite_master_WHERE_type____table__AND_name____metadata_SELECT_value_FROM_metadata_WHERE_key____schema_version_valueSELECT_COALESCE_end_timestamp__start_timestamp__AS_end_timestamp__n________________CASE_WHEN_octet_length_parent_version_______THEN_parent_version_ELSE_NULL_END_AS_parents_n_________FROM_history_delta_nodes_n_________WHERE_history_key_____AND_actor_____AND_start_timestamp______n_________ORDER_BY_start_timestamp_DESC_LIMIT_1parentshistory_deltas_must_contain_at_least_one_payloadINSERT_INTO_history_delta_value_overflow_chunks_n__________________history_key__actor__timestamp__chunk_index__data__n_____________VALUES________________a_left_only_entry_or_an_unchecked_base_seed_is_pendingUPDATE_histories_SET_n____________sync_status______n____________rejected_delta_actor______n____________rejected_delta_timestamp______n____________rejected_timeline_actor______n____________rejected_timeline_timestamp______n____________unknown_sync_status______n____________requires_reload_flagged_at_ms______n____________requires_reload_cause______n____________rejection_diagnostics_____n_________WHERE_history_key____SELECT_1_AS_present_FROM_history_delta_values_n_________________WHERE_history_key_____AND_actor_____AND_timestamp____INSERT_INTO_history_delta_values_n__________________history_key__actor__timestamp__value__chunk_count__schema_version__n_____________VALUES___________________INSERT_INTO_history_timeline_sync_states_n__________history_key__timeline_actor__timeline_timestamp__sync_status__n__________rejected_delta_actor__rejected_delta_timestamp__n__________unknown_sync_status__flagged_at_ms__cause__rejection_diagnostics__n_________VALUES___________1________NULL__________timestamprefs_heads__,0x16,&mut v10,0x10993d4d0,0x10993c278);
// label_105e58690:
      *v35 = SUB168(v1._0_16_,8);
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_failed_to_spawn_threadgit_stdin_write_thread_panickedINSERT_OR_IGNORE_INTO_histories__history_uuid__VALUES____SELECT_history_key_FROM_histories_WHERE_history_uuid____history_keywrite_to_StringSELECT_name_FROM_sqlite_master_WHERE_type____table__AND_name____metadata_SELECT_value_FROM_metadata_WHERE_key____schema_version_valueSELECT_COALESCE_end_timestamp__start_timestamp__AS_end_timestamp__n________________CASE_WHEN_octet_length_parent_version_______THEN_parent_version_ELSE_NULL_END_AS_parents_n_________FROM_history_delta_nodes_n_________WHERE_history_key_____AND_actor_____AND_start_timestamp______n_________ORDER_BY_start_timestamp_DESC_LIMIT_1parentshistory_deltas_must_contain_at_least_one_payloadINSERT_INTO_history_delta_value_overflow_chunks_n__________________history_key__actor__timestamp__chunk_index__data__n_____________VALUES________________a_left_only_entry_or_an_unchecked_base_seed_is_pendingUPDATE_histories_SET_n____________sync_status______n____________rejected_delta_actor______n____________rejected_delta_timestamp______n____________rejected_timeline_actor______n____________rejected_timeline_timestamp______n____________unknown_sync_status______n____________requires_reload_flagged_at_ms______n____________requires_reload_cause______n____________rejection_diagnostics_____n_________WHERE_history_key____SELECT_1_AS_present_FROM_history_delta_values_n_________________WHERE_history_key_____AND_actor_____AND_timestamp____INSERT_INTO_history_delta_values_n__________________history_key__actor__timestamp__value__chunk_count__schema_version__n_____________VALUES___________________INSERT_INTO_history_timeline_sync_states_n__________history_key__timeline_actor__timeline_timestamp__sync_status__n__________rejected_delta_actor__rejected_delta_timestamp__n__________unknown_sync_status__flagged_at_ms__cause__rejection_diagnostics__n_________VALUES___________1________NULL__________timestamprefs_heads__,0x16,v8,0x10993d4d0,0x10993c278); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v22[0] = v55;
    v5 = v48._4_4_;
    v48 = CONCAT44(0xffffffff,v48 as u32);
    if v5 == -1 {
      /* kuna: unstructured goto to label_105e585b4 */ panic!("kuna: unstructured goto to label_105e585b4");
    }
    v10 = -1;
    v35 = v8 as *mut i64;
    __RINvNtNtCs82bWklYMk3w_3std6thread9lifecycle15spawn_uncheckedNCNvNtCs3D23YHuNlAj_7deltadb3git23run_rev_list_with_diffss_0INtNtCshxvaOLs88l5_5alloc3vec3VechEEB12_(v8,&mut v10,0);
    v1._0_16_ = v8._0_16_;
    if SUB168(v8._0_16_,0) == 0 {
      /* kuna: unstructured goto to label_105e58690 */ panic!("kuna: unstructured goto to label_105e58690");
    }
    v21._0_16_ = v8._0_16_;
    v20 = v49;
    v5 = v48 as i32;
    v48 = CONCAT44(v48._4_4_,0xffffffff);
    if v5 != -1 {
      v13 = v5;
      bzero(v8,0x10000);
      v9 = 0;
      v52 = 0x1 as *mut ();
      v53 = 0;
      v10 = -1;
      v56 = 0;
      v14 = -1;
      v15 = 0;
      v78 = 0x8 as *mut [u8; 16];
      v79 = 0;
      v44 = *a2;
// label_105e57718:
      v1._0_16_ = __RNvMsi_NtNtNtCs82bWklYMk3w_3std3sys2fs4unixNtB5_4File4read(&mut v13,v8,0x10000);
      v31 = SUB168(v1._0_16_,8);
      v45 = a0;
      if SUB168(v1._0_16_,0) == 1 {
// label_105e584c8:
        v37 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v31,_reading_git_log_outputFailed_to_wait_for_git_log___rawFailed_to_write_to_git_log_stdin_,0x16);
        /* kuna: unstructured goto to label_105e58054 */ panic!("kuna: unstructured goto to label_105e58054");
      }
      if 0x10000 < v31 {
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v31,0x10000,0x10993de68);
        v37 = v32;
        /* kuna: unstructured goto to label_105e58520 */ panic!("kuna: unstructured goto to label_105e58520");
      }
      v4 = v52;
      v34 = v53;
      if v9 - v53 < v31 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v9,v53,v31,1,1);
        v4 = v52;
        v34 = v53;
      }
      v52 = v4;
      if v31 != 0 {
        v53 = v34;
        memcpy((v4 as i64 + v34) as *mut (),v8,v31);
      }
      v33 = 0;
      v34 += v31;
      v53 = v34;
      while v33 != v34 {
        v37 = 0;
        v39 = v4;
        while *((v39 as i64 + v33) as *mut u8) != b'\0' {
          v39 = (v39 as i64 + 1) as *mut ();
          v37 -= 1;
          if v33 - v34 == v37 {
            if v33 > v34 {
              __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v33,v34,0x10993bd50);
              v33 = v36;
              /* kuna: unstructured goto to label_105e58590 */ panic!("kuna: unstructured goto to label_105e58590");
            }
            v41 = v34 - v33;
            /* kuna: unstructured goto to label_105e5791c */ panic!("kuna: unstructured goto to label_105e5791c");
          }
        }
        v41 = v33 - v37;
        if (v41 < v33 || (v34 < v41)) {
          v30 = __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v33,v41,v34,0x10993de38);
          /* kuna: unstructured goto to label_105e58560 */ panic!("kuna: unstructured goto to label_105e58560");
        }
        __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser12handle_token(v11,&mut v10,v4 as i64 + v33,-v37,&mut v14);
        v30 = v11._0_8_;
        v7 = v11._8_8_;
        v37 = v11._8_8_;
        if v11._0_8_ == -2 {
          /* kuna: unstructured goto to label_105e5837c */ panic!("kuna: unstructured goto to label_105e5837c");
        }
        v116 = v96;
        v117 = v97;
        v118 = v98;
        v119 = v99;
        v120 = v100;
        v121 = v101;
        v122 = v102;
        v108 = v88;
        v109 = v89;
        v110 = v90;
        v111 = v91;
        v112 = v92;
        v113 = v93;
        v114 = v94;
        v115 = v95;
        v25._0_16_ = v16._0_16_;
        v104 = v84._0_8_;
        v105 = v84._8_8_;
        v107._8_8_ = v87;
        v107._0_8_ = v86;
        v106._0_16_ = v85._0_16_;
        if ((v15 - v79) as u64) < ((v11._0_8_ != -1) as u64) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v15,v79,(v11._0_8_ != -1) as u64,8,200);
        }
        if v30 != -1 {
          v35 = (v78 as i64 + v79 * 200) as *mut i64;
          *v35 = v30;
          v35[1] = v7;
          v35[0x12] = v116;
          v35[0x13] = v117;
          v35[0x14] = v118;
          v35[0x15] = v119;
          v35[0x16] = v120;
          v35[0x17] = v121;
          v35[0x18] = v122;
          v35[10] = v108;
          v35[0xb] = v109;
          v35[0xc] = v110;
          v35[0xd] = v111;
          v35[0xe] = v112;
          v35[0xf] = v113;
          v35[0x10] = v114;
          v35[0x11] = v115;
          v35[2] = v25._0_8_;
          v35[3] = v25._8_8_;
          v35[4] = v104;
          v35[5] = v105;
          v35[6] = v106._0_8_;
          v35[7] = v106._8_8_;
          *(&mut v35[8] as *mut [u8; 16]) = v107._0_16_;
          v79 += 1;
        }
        v33 = v41 + 1;
        if v34 < v33 {
// label_105e58590:
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v33,v34,v34,0x10993de50);
          /* kuna: unstructured goto to label_105e585a8 */ panic!("kuna: unstructured goto to label_105e585a8");
        }
      }
      v41 = 0;
      v33 = v34;
// label_105e5791c:
      if v33 != 0 { // branch-flip
        v53 = 0;
        if v34 == v33 {
          /* kuna: unstructured goto to label_105e57954 */ panic!("kuna: unstructured goto to label_105e57954");
        }
        memmove(v4,(v4 as i64 + v33) as *mut (),v41);
// label_105e57c60:
        v53 = v41;
        if v31 == 0 {
          /* kuna: unstructured goto to label_105e5795c */ panic!("kuna: unstructured goto to label_105e5795c");
        }
// label_105e57c68:
        v82 = v79;
      }
      else {
        if v34 != 0 {
          /* kuna: unstructured goto to label_105e57c60 */ panic!("kuna: unstructured goto to label_105e57c60");
        }
// label_105e57954:
        v53 = 0;
        v41 = 0;
        if v31 != 0 {
          /* kuna: unstructured goto to label_105e57c68 */ panic!("kuna: unstructured goto to label_105e57c68");
        }
// label_105e5795c:
        if v41 != 0 {
          __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser12handle_token(v11,&mut v10,v4,v41,&mut v14);
          v30 = v11._0_8_;
          v7 = v11._8_8_;
          v37 = v11._8_8_;
          if v11._0_8_ == -2 {
// label_105e5837c:
            /* kuna: unstructured goto to label_105e58054 */ panic!("kuna: unstructured goto to label_105e58054");
          }
          v116 = v96;
          v117 = v97;
          v118 = v98;
          v119 = v99;
          v120 = v100;
          v121 = v101;
          v122 = v102;
          v108 = v88;
          v109 = v89;
          v110 = v90;
          v111 = v91;
          v112 = v92;
          v113 = v93;
          v114 = v94;
          v115 = v95;
          v25._0_16_ = v16._0_16_;
          v104 = v84._0_8_;
          v105 = v84._8_8_;
          v107._8_8_ = v87;
          v107._0_8_ = v86;
          v106._0_16_ = v85._0_16_;
          if ((v15 - v79) as u64) < ((v11._0_8_ != -1) as u64) {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v15,v79,(v11._0_8_ != -1) as u64,8,200);
          }
          if v30 != -1 {
            v35 = (v78 as i64 + v79 * 200) as *mut i64;
            *v35 = v30;
            v35[1] = v7;
            v35[0x12] = v116;
            v35[0x13] = v117;
            v35[0x14] = v118;
            v35[0x15] = v119;
            v35[0x16] = v120;
            v35[0x17] = v121;
            v35[0x18] = v122;
            v35[10] = v108;
            v35[0xb] = v109;
            v35[0xc] = v110;
            v35[0xd] = v111;
            v35[0xe] = v112;
            v35[0xf] = v113;
            v35[0x10] = v114;
            v35[0x11] = v115;
            v35[2] = v25._0_8_;
            v35[3] = v25._8_8_;
            v35[4] = v104;
            v35[5] = v105;
            v35[6] = v106._0_8_;
            v35[7] = v106._8_8_;
            v35[8] = v107._0_8_;
            v35[9] = v107._8_8_;
            v79 += 1;
          }
        }
        if 2 <= v56 {
          /* kuna: unstructured goto to label_105e585cc */ panic!("kuna: unstructured goto to label_105e585cc");
        }
        __RNvMsF_NtCs3D23YHuNlAj_7deltadb3gitNtB5_12GitLogParser14finish_current(v11,&mut v10,&mut v14);
        v30 = v11._0_8_;
        v7 = v11._8_8_;
        if v11._0_8_ == -2 {
          v37 = v11._8_8_;
          /* kuna: unstructured goto to label_105e58054 */ panic!("kuna: unstructured goto to label_105e58054");
        }
        v116 = v96;
        v117 = v97;
        v118 = v98;
        v119 = v99;
        v120 = v100;
        v121 = v101;
        v122 = v102;
        v108 = v88;
        v109 = v89;
        v110 = v90;
        v111 = v91;
        v112 = v92;
        v113 = v93;
        v114 = v94;
        v115 = v95;
        v25._0_16_ = v16._0_16_;
        v104 = v84._0_8_;
        v105 = v84._8_8_;
        v107._8_8_ = v87;
        v107._0_8_ = v86;
        v106._0_16_ = v85._0_16_;
        v37 = v14;
        if ((v15 - v79) as u64) < ((v11._0_8_ != -1) as u64) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v15,v79,(v11._0_8_ != -1) as u64,8,200);
          v37 = v14;
        }
        if v30 != -1 {
          v35 = (v78 as i64 + v79 * 200) as *mut i64;
          *v35 = v30;
          v35[1] = v7;
          v35[0x12] = v116;
          v35[0x13] = v117;
          v35[0x14] = v118;
          v35[0x15] = v119;
          v35[0x16] = v120;
          v35[0x17] = v121;
          v35[0x18] = v122;
          v35[10] = v108;
          v35[0xb] = v109;
          v35[0xc] = v110;
          v35[0xd] = v111;
          v35[0xe] = v112;
          v35[0xf] = v113;
          v35[0x10] = v114;
          v35[0x11] = v115;
          v35[2] = v25._0_8_;
          v35[3] = v25._8_8_;
          v35[4] = v104;
          v35[5] = v105;
          v35[6] = v106._0_8_;
          v35[7] = v106._8_8_;
          v35[8] = v107._0_8_;
          v35[9] = v107._8_8_;
          v79 += 1;
        }
        v11._8_8_ = v58;
        v11._0_8_ = v57;
        v16._8_8_ = v59;
        v16._0_8_ = v17;
        v14 = -1;
        v79 = v79;
        v84._0_16_ = v60._0_16_;
        v85._0_16_ = v61._0_16_;
        v86 = v62;
        v87 = v63;
        v88 = v64;
        v89 = v65;
        v90 = v66;
        v91 = v67;
        v92 = v68;
        v93 = v69;
        v94 = v70;
        v95 = v71;
        v96 = v72;
        v97 = v73;
        v98 = v74;
        v99 = v75;
        v100 = v76;
        v101 = v77;
        if ((v15 - v79) as u64) < ((v37 != -1) as u64) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v15,v79,(v37 != -1) as u64,8,200);
        }
        v82 = v79;
        if v37 != -1 {
          v35 = (v78 as i64 + v82 * 200) as *mut i64;
          *v35 = v37;
          v35[0x11] = v94;
          v35[0x12] = v95;
          v35[0x13] = v96;
          v35[0x14] = v97;
          v35[0x15] = v98;
          v35[0x16] = v99;
          v35[0x17] = v100;
          v35[0x18] = v101;
          v35[9] = v86;
          v35[10] = v87;
          v35[0xb] = v88;
          v35[0xc] = v89;
          v35[0xd] = v90;
          v35[0xe] = v91;
          v35[0xf] = v92;
          v35[0x10] = v93;
          v35[1] = v11._0_8_;
          v35[2] = v11._8_8_;
          v35[3] = v16._0_8_;
          v35[4] = v16._8_8_;
          v35[5] = v84._0_8_;
          v35[6] = v84._8_8_;
          v35[7] = v85._0_8_;
          v35[8] = v85._8_8_;
          v82 += 1;
        }
      }
      v37 = v82 * 200;
      v80 = (v78 as i64 + v37) as *mut [u8; 16];
      v79 = 0;
      v81 = &mut v15;
      v83 = 0;
      v12 = v78;
      if v82 != 0 {
        v29 = v78;
        if v44 == 0 {
// label_105e57c9c:
          v12 = &mut v29[0xc][8] as *mut [u8; 16];
          v118 = *(v29[9] as *mut i64);
          v119 = *(&mut v29[9][8] as *mut u64);
          v120 = *(v29[10] as *mut i64);
          v121 = *(&mut v29[10][8] as *mut u64);
          v122 = *(v29[0xb] as *mut i64);
          v123 = *(&mut v29[0xb][8] as *mut u64);
          v124 = *(v29[0xc] as *mut i64);
          v110 = *(v29[5] as *mut i64);
          v111 = *(&mut v29[5][8] as *mut u64);
          v112 = *(v29[6] as *mut i64);
          v113 = *(&mut v29[6][8] as *mut u64);
          v114 = *(v29[7] as *mut i64);
          v115 = *(&mut v29[7][8] as *mut u64);
          v116 = *(v29[8] as *mut i64);
          v117 = *(&mut v29[8][8] as *mut u64);
          v104 = *(v29[1] as *mut i64);
          v105 = *(&mut v29[1][8] as *mut i64);
          v16._0_16_ = v29[1];
          v84._0_16_ = v29[2];
          v106._0_16_ = v29[2];
          v85._0_16_ = v29[3];
          v107._0_16_ = v29[3];
          v108 = *(v29[4] as *mut i64);
          v109 = *(&mut v29[4][8] as *mut u64);
          v25._0_16_ = *v29;
          v103 = 1;
          v11._0_16_ = v25._0_16_;
          v86 = v108;
          v87 = v109;
          v88 = v110;
          v89 = v111;
          v90 = v112;
          v91 = v113;
          v92 = v114;
          v93 = v115;
          v94 = v116;
          v95 = v117;
          v96 = v118;
          v97 = v119;
          v98 = v120;
          v99 = v121;
          v100 = v122;
          v101 = v123;
          v102 = v124;
          if *(*v29 as *mut i64) == -2 {
            /* kuna: unstructured goto to label_105e57d4c */ panic!("kuna: unstructured goto to label_105e57d4c");
          }
          if *(*v29 as *mut i64) != -1 { // branch-flip
// label_105e5835c:
            v103 = 1;
            v25._0_16_ = v11._0_16_;
            v108 = v86;
            v109 = v87;
            v110 = v88;
            v111 = v89;
            v112 = v90;
            v113 = v91;
            v114 = v92;
            v115 = v93;
            v116 = v94;
            v117 = v95;
            v118 = v96;
            v119 = v97;
            v120 = v98;
            v121 = v99;
            v122 = v100;
            v123 = v101;
            v124 = v102;
            if 2 <= v95 {
              v103 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96,v95 * 0x14,1);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb3git17GitCommitMetadataEBF_(&mut v16[8]);
            if v16._0_8_ != 0 {
              v40 = (v11._8_8_ + 0x10) as *mut u64;
              v37 = v16._0_8_;
              loop {
                v35 = v40[-2] as *mut i64;
                if v35 != core::ptr::null_mut__ {
                  v44 = *v35;
                  *v35 = v44 + -1;
                  LORelease();
                  if v44 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v40[-2]);
                  }
                }
                v44 = *(*v40 as *mut i64);
                *(*v40 as *mut i64) = v44 + -1;
                LORelease();
                if v44 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v40);
                }
                v40 = &mut v40[5];
                v37 -= 1;
                if !(v37 != 0) {
                  break;
                }
              }
            }
            if v11._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_ * 0x28,8);
            }
          }
          else {
// label_105e58034:
            v103 = 1;
            __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v11 as u64 | 8);
          }
          __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&mut v12);
          v37 = 0;
          /* kuna: unstructured goto to label_105e58054 */ panic!("kuna: unstructured goto to label_105e58054");
        }
// label_105e57db4:
        loop {
          v12 = &mut v29[0xc][8] as *mut [u8; 16];
          v118 = *(v29[9] as *mut i64);
          v119 = *(&mut v29[9][8] as *mut u64);
          v120 = *(v29[10] as *mut i64);
          v121 = *(&mut v29[10][8] as *mut u64);
          v122 = *(v29[0xb] as *mut i64);
          v123 = *(&mut v29[0xb][8] as *mut u64);
          v124 = *(v29[0xc] as *mut i64);
          v110 = *(v29[5] as *mut i64);
          v111 = *(&mut v29[5][8] as *mut u64);
          v112 = *(v29[6] as *mut i64);
          v113 = *(&mut v29[6][8] as *mut u64);
          v114 = *(v29[7] as *mut i64);
          v115 = *(&mut v29[7][8] as *mut u64);
          v116 = *(v29[8] as *mut i64);
          v117 = *(&mut v29[8][8] as *mut u64);
          v104 = *(v29[1] as *mut i64);
          v105 = *(&mut v29[1][8] as *mut i64);
          v1._0_16_ = v29[1];
          v2 = v29[2];
          v106._0_16_ = v29[2];
          v3 = v29[3];
          v107._0_16_ = v29[3];
          v108 = *(v29[4] as *mut i64);
          v109 = *(&mut v29[4][8] as *mut u64);
          v25._0_16_ = *v29;
          v34 = *((v44 + 0x20) as *mut u64);
          loop {
            if 0 <= (v34 as i64) {
              v103 = 1;
              v11._0_8_ = SUB168(v25._0_16_,0);
              v11._0_16_ = v25._0_16_;
              v16._0_16_ = v1._0_16_;
              v84._0_16_ = v2;
              v85._0_16_ = v3;
              v86 = v108;
              v87 = v109;
              v88 = v110;
              v89 = v111;
              v90 = v112;
              v91 = v113;
              v92 = v114;
              v93 = v115;
              v94 = v116;
              v95 = v117;
              v96 = v118;
              v97 = v119;
              v98 = v120;
              v99 = v121;
              v100 = v122;
              v101 = v123;
              v102 = v124;
              if v11._0_8_ == -2 {
                v29 = v12;
                if v12 == v80 {
                  /* kuna: unstructured goto to label_105e57708 */ panic!("kuna: unstructured goto to label_105e57708");
                }
                /* kuna: unstructured goto to label_105e57db4 */ panic!("kuna: unstructured goto to label_105e57db4");
              }
              v27 = v11._0_8_ != -1;
              if !v27 {
                /* kuna: unstructured goto to label_105e58034 */ panic!("kuna: unstructured goto to label_105e58034");
              }
              /* kuna: unstructured goto to label_105e5835c */ panic!("kuna: unstructured goto to label_105e5835c");
            }
            if (v34 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finisheda_newly_constructed_mount_owns_its_error_streamrepository_index_exceeds_SQLite_integer_rangeINSERT_OR_REPLACE_INTO_app_repositories_n__________id__repository_index__state__n_________VALUES__________SELECT_id__repository_index__state_n_________FROM_app_repositories_n_________ORDER_BY_repository_indexidinvalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x46,0x109946910);
              v37 = v38;
              /* kuna: unstructured goto to label_105e5837c */ panic!("kuna: unstructured goto to label_105e5837c");
            }
            v41 = v34 + 1;
            v33 = *((v44 + 0x20) as *mut u64);
            v27 = v33 != v34;
            v34 = v33;
            if !(v27) {
              break;
            }
          }
          *((v44 + 0x20) as *mut u64) = v41 | 0x8000000000000000;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd0,8) as *mut [u8; 16];
          if v29 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd0);
            /* kuna: unstructured goto to label_105e584c8 */ panic!("kuna: unstructured goto to label_105e584c8");
          }
          *(v29[10] as *mut i64) = v120;
          *(&mut v29[10][8] as *mut u64) = v121;
          *(v29[0xb] as *mut i64) = v122;
          *(&mut v29[0xb][8] as *mut u64) = v123;
          *(v29[6] as *mut i64) = v112;
          *(&mut v29[6][8] as *mut u64) = v113;
          *(v29[7] as *mut i64) = v114;
          *(&mut v29[7][8] as *mut u64) = v115;
          *(v29[8] as *mut i64) = v116;
          *(&mut v29[8][8] as *mut u64) = v117;
          *(v29[9] as *mut i64) = v118;
          *(&mut v29[9][8] as *mut u64) = v119;
          *(v29[2] as *mut u64) = v106._0_8_;
          *(&mut v29[2][8] as *mut u64) = v106._8_8_;
          *(v29[3] as *mut u64) = v107._0_8_;
          *(&mut v29[3][8] as *mut u64) = v107._8_8_;
          *(v29[4] as *mut i64) = v108;
          *(&mut v29[4][8] as *mut u64) = v109;
          *(v29[5] as *mut i64) = v110;
          *(&mut v29[5][8] as *mut u64) = v111;
          v1._8_8_ = v105;
          v1._0_8_ = v104;
          *v29 = v25._0_16_;
          v29[1] = v1._0_16_;
          *(v29[0xc] as *mut i64) = v124;
          *(&mut v29[0xc][8] as *mut u64) = 0;
          LOAcquire();
          v37 = *((v44 + 0x10) as *mut i64);
          *((v44 + 0x10) as *mut i64) = v29 as i64;
          LORelease();
          *((v37 + 200) as *mut *mut [u8; 16]) = v29;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v44 + 0x30);
          v29 = v12;
          if !(v12 != v80) {
            break;
          }
        }
      }
      /* kuna: unstructured goto to label_105e57708 */ panic!("kuna: unstructured goto to label_105e57708");
    }
  }
  else {
// label_105e585a8:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993ddf0);
// label_105e585b4:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993de08);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993de20);
// label_105e585cc:
  v37 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_incomplete_git_log___raw__z_entryvar_l_,0x21);
// label_105e58054:
  v42 = 1;
  v27 = 1;
  /* kuna: unstructured goto to label_105e5805c */ panic!("kuna: unstructured goto to label_105e5805c");
// label_105e57d4c:
  v37 -= 200;
  v29 = v12;
  if v37 == 0 {
    /* kuna: unstructured goto to label_105e57d58 */ panic!("kuna: unstructured goto to label_105e57d58");
  }
  /* kuna: unstructured goto to label_105e57c9c */ panic!("kuna: unstructured goto to label_105e57c9c");
// label_105e57d58:
  v12 = v80;
// label_105e57708:
  __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&mut v12);
  if v31 == 0 {
    /* kuna: unstructured goto to label_105e583b4 */ panic!("kuna: unstructured goto to label_105e583b4");
  }
  /* kuna: unstructured goto to label_105e57718 */ panic!("kuna: unstructured goto to label_105e57718");
// label_105e583b4:
  __RNvMsT_NtCs82bWklYMk3w_3std7processNtB5_5Child4wait(v11,&mut v24);
  if v11._0_4_ == 1 {
    v37 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v11._8_8_,_Failed_to_wait_for_git_log___rawFailed_to_write_to_git_log_stdin_,0x20);
    /* kuna: unstructured goto to label_105e58054 */ panic!("kuna: unstructured goto to label_105e58054");
  }
  v6 = v11._4_4_;
  v11._0_16_ = v23._0_16_;
  v16._0_8_ = v22[0];
  __RNvMs1_NtNtCs82bWklYMk3w_3std6thread9lifecycleINtB5_9JoinInnerINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtNtB13_2io5error5ErrorEE4joinCs3D23YHuNlAj_7deltadb(v25,v11);
  if v25._0_8_ != 0 { // branch-flip
    v37 = __RNCNvNtCs3D23YHuNlAj_7deltadb3git23run_rev_list_with_diffss1_0B5_(v25._0_8_,v25._8_8_);
// label_105e58538:
    v27 = 0;
    v42 = 1;
  }
  else {
    v37 = v25._8_8_;
    if v25._8_8_ != 0 {
// label_105e58520:
      v37 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v37,_Failed_to_write_to_git_log_stdin_,0x20);
      /* kuna: unstructured goto to label_105e58538 */ panic!("kuna: unstructured goto to label_105e58538");
    }
    v11._0_16_ = v21._0_16_;
    v16._0_8_ = v20;
    __RNvMs1_NtNtCs82bWklYMk3w_3std6thread9lifecycleINtB5_9JoinInnerINtNtCshxvaOLs88l5_5alloc3vec3VechEE4joinCs3D23YHuNlAj_7deltadb(v25,v11);
    v7 = v25._0_8_;
    v30 = v25._8_8_;
    if v25._0_8_ != -1 { // branch-flip
      if v6 == 0 {
        if v25._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25._8_8_,v25._0_8_,1);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v15);
        if v15 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v15 * 200,8);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsEEB11_(&mut v14);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb3git12GitLogParserEBF_(&mut v10);
        if v9 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v9,1);
        }
        close(v13);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process5ChildECs3D23YHuNlAj_7deltadb(&mut v24);
        v37 = 0;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(a0);
        return v37;
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(v11,v25._8_8_,v104);
      v25._8_8_ = __RNvXsb_NtCshxvaOLs88l5_5alloc6borrowINtB5_3CoweENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCs3D23YHuNlAj_7deltadb as u64;
      v25._0_8_ = v11 as u64;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v26,0x109437385,v25);
      if 1 <= (v11._0_8_ as i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_,1);
      }
      v37 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v26);
      if v7 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v7,1);
      }
    }
    else {
// label_105e58560:
      v37 = __RNCNvNtCs3D23YHuNlAj_7deltadb3git23run_rev_list_with_diffss2_0B5_(v30,v104);
    }
    v42 = 0;
    v27 = 0;
  }
// label_105e5805c:
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb3git18GitCommitWithDiffsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v15);
  if v43[0x39] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[0x3a],v43[0x39] * 200,8);
  }
  if v43[0x20] != -1 {
    if 2 <= (v43[0x31] as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[0x32],v43[0x31] * 0x14,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb3git17GitCommitMetadataEBF_(&mut v17);
    v44 = v43[0x22];
    if v44 != 0 {
      v40 = (v43[0x21] + 0x10) as *mut u64;
      loop {
        v35 = v40[-2] as *mut i64;
        if v35 != core::ptr::null_mut__ {
          v28 = *v35;
          *v35 = v28 + -1;
          LORelease();
          if v28 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v40[-2]);
          }
        }
        v28 = *(*v40 as *mut i64);
        *(*v40 as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v40);
        }
        v40 = &mut v40[5];
        v44 -= 1;
        if !(v44 != 0) {
          break;
        }
      }
    }
    if v43[0x20] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[0x21],v43[0x20] * 0x28,8);
    }
  }
  if v43[3] != -1 {
    if 2 <= (v43[0x14] as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[0x15],v43[0x14] * 0x14,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb3git17GitCommitMetadataEBF_(v18);
    v44 = v43[5];
    if v44 != 0 {
      v40 = (v43[4] + 0x10) as *mut u64;
      loop {
        v35 = v40[-2] as *mut i64;
        if v35 != core::ptr::null_mut__ {
          v28 = *v35;
          *v35 = v28 + -1;
          LORelease();
          if v28 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v40[-2]);
          }
        }
        v28 = *(*v40 as *mut i64);
        *(*v40 as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v40);
        }
        v40 = &mut v40[5];
        v44 -= 1;
        if !(v44 != 0) {
          break;
        }
      }
    }
    if v43[3] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[4],v43[3] * 0x28,8);
    }
  }
  if *(&mut v43[0x1c] as *mut u8) == 0x3 {
    v44 = *(v43[0x1d] as *mut i64);
    *(v43[0x1d] as *mut i64) = v44 + -1;
    LORelease();
    if v44 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v19);
    }
  }
  if *v43 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[1],*v43,1);
  }
  close(v13);
  if v42 {
    __RNvXs1_NtNtNtCs82bWklYMk3w_3std3sys6thread4unixNtB5_6ThreadNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v20);
    v44 = *(v21._0_8_ as *mut i64);
    *(v21._0_8_ as *mut i64) = v44 + -1;
    LORelease();
    if v44 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs82bWklYMk3w_3std6thread6thread5InnerNtNtBM_5alloc6SystemE9drop_slowBM_(v21);
    }
    v44 = *(v21._8_8_ as *mut i64);
    *(v21._8_8_ as *mut i64) = v44 + -1;
    LORelease();
    if v44 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs82bWklYMk3w_3std6thread9lifecycle6PacketINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(v21 as u64 | 8);
    }
  }
  if v27 {
    __RNvXs1_NtNtNtCs82bWklYMk3w_3std3sys6thread4unixNtB5_6ThreadNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v22);
    v44 = *(v23._0_8_ as *mut i64);
    *(v23._0_8_ as *mut i64) = v44 + -1;
    LORelease();
    if v44 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs82bWklYMk3w_3std6thread6thread5InnerNtNtBM_5alloc6SystemE9drop_slowBM_(v23);
    }
    v44 = *(v23._8_8_ as *mut i64);
    *(v23._8_8_ as *mut i64) = v44 + -1;
    LORelease();
    if v44 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs82bWklYMk3w_3std6thread9lifecycle6PacketINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtNtB1y_2io5error5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(v23 as u64 | 8);
    }
  }
  if v47._4_4_ != -1 {
    close(v47._4_4_);
  }
  if v48 as i32 != -1 {
    close(v48 as i32);
  }
  a0 = v45;
  if v48._4_4_ != -1 {
    close(v48._4_4_);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(a0);
  return v37;
}
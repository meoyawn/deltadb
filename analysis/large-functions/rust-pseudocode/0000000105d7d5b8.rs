// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d7d5b8
// Symbol: __RNvNtCs3D23YHuNlAj_7deltadb7history27reclaim_history_batch_inner
// Demangled: deltadb::history::reclaim_history_batch_inner

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb7history27reclaim_history_batch_inner(mut a0: *mut i64, mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: *mut *const ()) // return-dupe x3
{
  let mut v1: *mut *const (); // stack - 0x2e0 | x2 | x23 | x28
  let mut v2: [u8; 16]; // q0 | stack - 0x138 | stack - 0x140 | stack - 0xc0 | stack - 0xc8 | x20 | x8
  let mut v3: u64; // stack - 0x258 | x26
  let mut v4: [u8; 8]; // stack - 0x100 | x23
  let mut v5: u64; // stack - 0x2b0 | x0
  let mut v6: *mut u64; // stack - 0x210 | x1 | x20 | x8 | x9
  let mut v7: [u8; 16]; // q0 | q1 | ram 0x106fe7200 | stack - 0x208 | stack - 0x210 | stack - 0x258 | stack - 0x260 | stack - 0x2f0 | w8 | x1 | x23 | x25 | x26 | x27 | x28 | x8
  let mut v8: [u8; 16]; // q0 | q1 | stack - 0x100 | stack - 0x1f8 | stack - 0x200 | stack - 0x250 | x0 | x26 | x27 | x8
  let mut v9: *mut i64; // stack - 0x290 | x8
  let mut v10: *mut u64; // stack - 0x210 | stack - 0x2a8 | x8 | x9
  let mut v11: *mut u64; // q0 | stack - 0x200 | stack - 0x258 | x8 | x9
  let mut v12: *mut u64; // d0 | q0 | stack - 0x108 | stack - 0x208 | stack - 0x2d8 | stack - 0xd0 | stack - 0xe0 | x0 | x1 | x20 | x21 | x8
  let mut v13: *mut u64; // d0 | stack - 0x208 | stack - 0x2d8 | stack - 0xd0 | stack - 0xe0 | x0 | x1 | x20 | x23 | x25 | x8
  let mut v14: u64; // d0 | stack - 0xc8 | x13 | x25 | x9
  let mut v15: u64; // stack - 0x120 | stack - 0x280 | x9
  let mut v16: *mut u64; // stack - 0xe8 | x1 | x23 | x8
  let mut v17: *mut *const (); // stack - 0x1f8 | stack - 0x2e0 | x2 | x23 | x28 | x8 | x9
  let mut v18: *mut u64; // stack - 0xd0 | stack - 0xf8 | x20 | x8
  let mut v19: u64; // stack - 0x120 | stack - 0x280 | x9
  let mut v20: u64; // stack - 0x140 | stack - 0x270 | x11
  let mut v21: *mut i64; // d1 | stack - 0x1e0 | stack - 0x230 | x8
  let mut v22: *mut u64; // d0 | stack - 0x110 | stack - 0xe8 | x1 | x20 | x23 | x8
  let mut v23: *mut u64; // stack - 0x300 | stack - 0xd8 | x2 | x27 | x8
  let mut v24: bool; // cy | tmpcy | tmpzr | zr
  let mut v25: i64; // stack - 0x258 | stack - 0x2d0 | x0 | x1 | x20 | x23 | x26 | x27 | x8 | x9
  let mut v26: *mut u64; // stack - 0x110 | stack - 0x208 | stack - 0x210 | stack - 0x250 | stack - 0x2a0 | stack - 0x2d8 | x0 | x1 | x20 | x8
  let mut v27: *mut u64; // stack - 0x100 | stack - 0x300 | stack - 0xd8 | x0 | x1 | x10 | x22 | x26 | x27 | x8 | x9
  let mut v28: i64; // d0 | stack - 0x138 | stack - 0xc0 | x0 | x1 | x11 | x20 | x27 | x28 | x8 | x9
  let mut v29: *mut u64; // x0 | x26
  let mut v30: *mut u64; // x0 | x1 | x22 | x25 | x26 | x27 | x9
  let mut v31: u64; // d4 | q0 | stack - 0x258 | stack - 0x260 | stack - 0x2f0 | x0 | x2 | x23 | x25 | x26 | x28 | x8
  let mut v32: u8; // w8
  let mut v33: *mut u8; // x8
  let mut v34: *mut u8; // x8
  let mut v35: *mut i64; // x8
  let mut v36: *mut u64; // x9
  let mut v37: i64; // d0 | q0 | x1 | x25 | x9
  let mut v38: *mut *const (); // stack - 0x308 | x10 | x28
  let mut v39: u64; // tmp_ldxn | x0 | x20 | x22 | x8 | x9
  let mut v40: *mut u64; // stack - 0xd0 | x1 | x20 | x25 | x26 | x27 | x8
  let mut v41: *mut u64; // stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | x20 | x23 | x25 | x8
  let mut v42: u64; // d0 | d1 | tmp_ldxn | x11 | x25 | x8 | x9
  let mut v43: *mut u64; // stack - 0x300 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x20 | x23 | x25 | x27 | x8
  let mut v44: *mut u64; // stack - 0x2f8 | x26
  let mut v45: *mut u64; // stack - 0x2f8 | x26
  let mut v46: *mut *const (); // stack - 0x1e8 | stack - 0x2e0 | stack - 0x308 | x2 | x20 | x23 | x28 | x8
  let mut v47: i64; // d1 | q0
  let mut v48: i64; // q1
  let mut v49: i64; // d2
  let mut v50: i64; // q2
  let mut v51: i64; // d3
  let mut v52: i64; // q3
  let mut v53: i64; // d4
  let mut v54: i64; // q4
  let mut v55: i64; // d5
  let mut v56: i64; // q5
  let mut v57: i64; // d6
  let mut v58: i64; // q6
  let mut v59: i64; // d7
  let mut v60: i64; // q7
  let mut v61: i64; // d16
  let mut v62: i64; // q16
  let mut v63: i64; // d17
  let mut v64: i64; // q17
  let mut v65: i64; // d18
  let mut v66: i64; // q18
  let mut v67: i64; // d19
  let mut v68: i64; // q19
  let mut v69: i64; // d20
  let mut v70: i64; // q20
  let mut v71: i64; // d21
  let mut v72: i64; // q21
  let mut v73: i64; // d22
  let mut v74: i64; // q22
  let mut v75: i64; // d23
  let mut v76: i64; // q23
  let mut v77: [u8; 16]; // x1:x0
  let mut v78: *mut u64; // stack - 0x2f8 | x26
  let mut v79: u64; // q24 | stack - 0x2c8
  let mut v80: i64; // stack - 0x2b8 | x24 | x8
  let mut v81: *mut u64; // stack - 0x2a0 | x0
  let mut v82: [u8; 8]; // q0 | stack - 0x298 | x8
  let mut v83: *mut u8; // stack - 0x1f0 | stack - 0x288 | x10
  let mut v84: u64; // stack - 0x118 | stack - 0x278 | x10
  let mut v85: u64; // stack - 0x138 | stack - 0x268 | x12
  let mut v86: u64; // stack - 0x240 | x8
  let mut v87: u64; // stack - 0x238
  let mut v88: *mut i64; // d1 | stack - 0x230
  let mut v89: u64; // q1 | stack - 0x228
  let mut v90: u64; // stack - 0x220 | x8
  let mut v91: *mut *const (); // stack - 0x208 | x1 | x8
  let mut v92: *mut u8; // stack - 0x1f0 | x10 | x8 | x9
  let mut v93: *mut *const (); // stack - 0x1e8 | stack - 0x2e0 | stack - 0x308 | x1 | x2 | x20 | x23 | x28
  let mut v94: u64; // q1 | stack - 0x1d8 | stack - 0x228
  let mut v95: *mut u8; // stack - 0x1d0
  let mut v96: u64; // stack - 0x1c8
  let mut v97: *mut u8; // stack - 0x1c0
  let mut v98: u64; // stack - 0x1b8
  let mut v99: *mut u8; // stack - 0x1b0
  let mut v100: u64; // stack - 0x1a8
  let mut v101: *mut u8; // stack - 0x1a0
  let mut v102: u64; // stack - 0x198
  let mut v103: *mut u8; // stack - 0x190
  let mut v104: u64; // stack - 0x188
  let mut v105: *mut u8; // stack - 0x180
  let mut v106: u64; // stack - 0x178
  let mut v107: *mut u8; // stack - 0x170
  let mut v108: u64; // stack - 0x168
  let mut v109: *mut u8; // stack - 0x160
  let mut v110: u64; // stack - 0x158
  let mut v111: *mut u8; // stack - 0x150
  let mut v112: u64; // stack - 0x148
  let mut v113: u64; // stack - 0x130 | stack - 0xb8 | x4
  let mut v114: u64; // stack - 0x118 | stack - 0x278 | x10
  let mut v115: [u8; 8]; // q0 | q1 | stack - 0x100 | stack - 0x250 | x23
  let mut v116: u64; // stack - 0x240 | stack - 0xf0 | x8
  let mut v117: *mut u64; // stack - 0xd0 | x20 | x25 | x8
  let mut v118: i64; // stack - 0x138 | stack - 0xc0 | x0 | x20 | x8
  let mut v119: u64; // stack - 0xb8 | x4
  
  if a3 != core::ptr::null_mut__ { // branch-flip
    v39 = *a1;
    v25 = (**((*((v39 + 0x128) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v39 + 0x120) as *mut u64));
    if v25 != 0 {
      v80 = v39 + 0x120;
      v5 = 0x10994e280;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v25);
      v8._0_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u64;
      if v8._0_8_ == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v44 = &mut v5;
      v31 = *((*a2 as i64 + 8) as *mut u64);
      *v8._0_8_ = *(*a2 as *mut u64);
      v8._0_8_[1] = v31;
      v7._0_16_ = dat_106fe7200;
      v8._8_8_ = 0x10;
      __RNvXsa_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection24ReadOnlySqliteConnection5query(&mut v6,v80,_SELECT_history_key_FROM_histories_WHERE_history_uuid_____,0x38,v7,1);
      if v6 != 0xffffffffffffffff as *mut u64 { // branch-flip
        v9 = v17 as *mut i64;
        v82._0_8_ = v11 as [u8; 8];
        v83 = v92;
        v10 = v6;
        v81 = v91 as *mut u64;
        if 3 <= (v7._0_8_ as u64) {
          if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
            v39 = *v8._0_8_;
            *v8._0_8_ = v39 - 1;
            if v39 - 1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
            }
          }
          else if v7._8_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._0_8_,v7._8_8_,1);
          }
        }
        if (v82._0_8_ == 0 || (v81 == core::ptr::null_mut__)) {
// label_105d7e500:
          v25 = *v9;
          *v9 = v25 + -1;
          if v25 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v9);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v10);
          if v10 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v10 as i64 * 0x28,8);
          }
          if v80 == 0 {
            /* kuna: unstructured goto to label_105d7e54c */ panic!("kuna: unstructured goto to label_105d7e54c");
          }
          /* kuna: unstructured goto to label_105d7e554 */ panic!("kuna: unstructured goto to label_105d7e554");
        }
        v77 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v81,_history_key_,0xb);
        v26 = SUB168(v77,8);
        if SUB168(v77,0) != 1 { // branch-flip
          v6 = 0x1 as *mut u64;
          v91 = v26 as *mut *const ();
          v77 = __RNvXsb_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection16SqliteConnection7execute(v80,0x1091d93f2,0x214,&mut v6,1);
          v39 = SUB168(v77,0);
          if v39 & 1 == 0 {
            if (0x3 as *mut u64) <= v6 {
              if (v6 != 0x3 as *mut u64 && (v91 == 0xffffffffffffffff as *mut *const ())) {
                v42 = *v11;
                *v11 = v42 - 1;
                if v42 - 1 == 0 {
                  v39 = __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v11);
                }
              }
              else if v91 != core::ptr::null_mut__ {
                v39 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v91,1);
              }
            }
            v25 = 0;
            v11 = 0x1091d9e3c as *mut u64;
            v17 = 0x6af as *mut *const ();
            v92 = 0x1091da4eb as *mut u8;
            v93 = 0x6df as *mut *const ();
            v21 = 0x1091dabca as *mut i64;
            v94 = 499;
            v45 = 0x1 as *mut u64;
            v95 = 0x1091dadbd as *mut u8;
            v96 = 0x1ad;
            v97 = 0x1091daf6a as *mut u8;
            v98 = 0x21e;
            v99 = 0x1091db188 as *mut u8;
            v100 = 0x217;
            v101 = 0x1091db39f as *mut u8;
            v102 = 0x20a;
            v103 = 0x1091db5a9 as *mut u8;
            v104 = 0x20f;
            v105 = _DELETE_FROM_snapshot_evolution_work_n_________WHERE_work_order_IN___n_____________SELECT_work_work_order_n_____________FROM_snapshot_evolution_work_AS_work_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___work_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_work_work_order_n_____________LIMIT_1_n__________DELETE_FROM_snapshot_evolution_operations_n_________WHERE__evolution_uuid__operation_index__IN___n_____________SELECT_operations_evolution_uuid__operations_operation_index_n_____________FROM_snapshot_evolution_operations_AS_operations_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___operations_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_operations_evolution_uuid__operations_operation_index_n_____________LIMIT_1_n__________DELETE_FROM_snapshot_evolution_cut_versions_n_________WHERE__evolution_uuid__cut_id__IN___n_____________SELECT_cuts_evolution_uuid__cuts_cut_id_n_____________FROM_snapshot_evolution_cut_versions_AS_cuts_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___cuts_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_cuts_evolution_uuid__cuts_cut_id_n_____________LIMIT_1_n__________DELETE_FROM_snapshot_evolution_pins_n_________WHERE__evolution_uuid__version__IN___n_____________SELECT_pins_evolution_uuid__pins_version_n_____________FROM_snapshot_evolution_pins_AS_pins_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___pins_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_pins_evolution_uuid__pins_version_n_____________LIMIT_1_n__________payload_byteshistory_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__;
            v106 = 0x182;
            v107 = _DELETE_FROM_snapshot_evolution_operations_n_________WHERE__evolution_uuid__operation_index__IN___n_____________SELECT_operations_evolution_uuid__operations_operation_index_n_____________FROM_snapshot_evolution_operations_AS_operations_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___operations_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_operations_evolution_uuid__operations_operation_index_n_____________LIMIT_1_n__________DELETE_FROM_snapshot_evolution_cut_versions_n_________WHERE__evolution_uuid__cut_id__IN___n_____________SELECT_cuts_evolution_uuid__cuts_cut_id_n_____________FROM_snapshot_evolution_cut_versions_AS_cuts_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___cuts_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_cuts_evolution_uuid__cuts_cut_id_n_____________LIMIT_1_n__________DELETE_FROM_snapshot_evolution_pins_n_________WHERE__evolution_uuid__version__IN___n_____________SELECT_pins_evolution_uuid__pins_version_n_____________FROM_snapshot_evolution_pins_AS_pins_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___pins_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_pins_evolution_uuid__pins_version_n_____________LIMIT_1_n__________payload_byteshistory_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__;
            v108 = 0x1fd;
            v109 = _DELETE_FROM_snapshot_evolution_cut_versions_n_________WHERE__evolution_uuid__cut_id__IN___n_____________SELECT_cuts_evolution_uuid__cuts_cut_id_n_____________FROM_snapshot_evolution_cut_versions_AS_cuts_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___cuts_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_cuts_evolution_uuid__cuts_cut_id_n_____________LIMIT_1_n__________DELETE_FROM_snapshot_evolution_pins_n_________WHERE__evolution_uuid__version__IN___n_____________SELECT_pins_evolution_uuid__pins_version_n_____________FROM_snapshot_evolution_pins_AS_pins_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___pins_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_pins_evolution_uuid__pins_version_n_____________LIMIT_1_n__________payload_byteshistory_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__;
            v110 = 0x1c2;
            v111 = _DELETE_FROM_snapshot_evolution_pins_n_________WHERE__evolution_uuid__version__IN___n_____________SELECT_pins_evolution_uuid__pins_version_n_____________FROM_snapshot_evolution_pins_AS_pins_n_____________JOIN_snapshot_evolutions_AS_evolutions_n_______________ON_evolutions_evolution_uuid___pins_evolution_uuid_n_____________WHERE_evolutions_history_key_____n_____________ORDER_BY_pins_evolution_uuid__pins_version_n_____________LIMIT_1_n__________payload_byteshistory_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__;
            v112 = 0x1b5;
            v16 = 0x1 as *mut u64;
            v13 = v26;
            loop {
              v40 = v117;
              v43 = v23;
              v41 = v16;
              v30 = (&mut v11)[v25 * 2];
              v1 = (&mut v17)[v25 * 2];
              if v1 != core::ptr::null_mut__ { // branch-flip
                if 8 <= v1 { // branch-flip
                  if 0x20 <= v1 { // branch-flip
                    v28 = 0;
                    v37 = 0;
                    v47 = 0;
                    v48 = 0;
                    v46 = (v1 as u64 & 0xffffffffffffffe0) as *mut *const ();
                    v49 = 0;
                    v50 = 0;
                    v27 = &mut v30[2];
                    v51 = 0;
                    v52 = 0;
                    v42 = v1 as u64 & 0xffffffffffffffe0;
                    v61 = 0;
                    v62 = 0;
                    v53 = 0;
                    v54 = 0;
                    v57 = 0;
                    v58 = 0;
                    v55 = 0;
                    v56 = 0;
                    v65 = 0;
                    v66 = 0;
                    v59 = 0;
                    v60 = 0;
                    v67 = 0;
                    v68 = 0;
                    v73 = 0;
                    v74 = 0;
                    v63 = 0;
                    v64 = 0;
                    v71 = 0;
                    v72 = 0;
                    v69 = 0;
                    v70 = 0;
                    v75 = 0;
                    v76 = 0;
                    loop {
                      v65 += (-(*((v27 as i64 + -2) as *mut u8) == b'?') & 1) as u64;
                      v66 += (-(*((v27 as i64 + -1) as *mut u8) == b'?') & 1) as u64;
                      v55 += (-(*((v27 as i64 + -4) as *mut u8) == b'?') & 1) as u64;
                      v56 += (-(*((v27 as i64 + -3) as *mut u8) == b'?') & 1) as u64;
                      v57 += (-(*((v27 as i64 + -6) as *mut u8) == b'?') & 1) as u64;
                      v58 += (-(*((v27 as i64 + -5) as *mut u8) == b'?') & 1) as u64;
                      v61 += (-(*((v27 as i64 + -10) as *mut u8) == b'?') & 1) as u64;
                      v62 += (-(*((v27 as i64 + -9) as *mut u8) == b'?') & 1) as u64;
                      v53 += (-(*(&mut v27[0xffffffffffffffff] as *mut u8) == b'?') & 1) as u64;
                      v54 += (-(*((v27 as i64 + -7) as *mut u8) == b'?') & 1) as u64;
                      v51 += (-(*((v27 as i64 + -0xc) as *mut u8) == b'?') & 1) as u64;
                      v52 += (-(*((v27 as i64 + -0xb) as *mut u8) == b'?') & 1) as u64;
                      v49 += (-(*((v27 as i64 + -0xe) as *mut u8) == b'?') & 1) as u64;
                      v50 += (-(*((v27 as i64 + -0xd) as *mut u8) == b'?') & 1) as u64;
                      v79 = (-(*((v27 as i64 + -0xf) as *mut u8) == b'?') & 1) as u64;
                      v47 += (-(*(&mut v27[0xfffffffffffffffe] as *mut u8) == b'?') & 1) as u64;
                      v48 += v79;
                      v75 += (-(*((v27 as i64 + 0xe) as *mut u8) == b'?') & 1) as u64;
                      v76 += (-(*((v27 as i64 + 0xf) as *mut u8) == b'?') & 1) as u64;
                      v69 += (-(*((v27 as i64 + 0xc) as *mut u8) == b'?') & 1) as u64;
                      v70 += (-(*((v27 as i64 + 0xd) as *mut u8) == b'?') & 1) as u64;
                      v71 += (-(*((v27 as i64 + 10) as *mut u8) == b'?') & 1) as u64;
                      v72 += (-(*((v27 as i64 + 0xb) as *mut u8) == b'?') & 1) as u64;
                      v73 += (-(*((v27 as i64 + 6) as *mut u8) == b'?') & 1) as u64;
                      v74 += (-(*((v27 as i64 + 7) as *mut u8) == b'?') & 1) as u64;
                      v63 += (-(*(&mut v27[1] as *mut u8) == b'?') & 1) as u64;
                      v64 += (-(*((v27 as i64 + 9) as *mut u8) == b'?') & 1) as u64;
                      v67 += (-(*((v27 as i64 + 4) as *mut u8) == b'?') & 1) as u64;
                      v68 += (-(*((v27 as i64 + 5) as *mut u8) == b'?') & 1) as u64;
                      v28 += (-(*((v27 as i64 + 2) as *mut u8) == b'?') & 1) as u64;
                      v37 += (-(*((v27 as i64 + 3) as *mut u8) == b'?') & 1) as u64;
                      v59 += (-(*(v27 as *mut u8) == b'?') & 1) as u64;
                      v60 += (-(*((v27 as i64 + 1) as *mut u8) == b'?') & 1) as u64;
                      v27 = &mut v27[4];
                      v42 -= 0x20;
                      if !(v42 != 0) {
                        break;
                      }
                    }
                    v42 = v59 + v47 + v63 + v53 + v67 + v51 + v69 + v55 + v28 + v49 + v71 + v57 + v73 + v61 + v75 + v65 + v60 + v48 + v64 + v54 + v68 + v52 + v70 + v56 + v37 + v50 + v72 + v58 + v74 + v62 + v76 + v66;
                    if v1 == v46 {
                      /* kuna: unstructured goto to label_105d7dc1c */ panic!("kuna: unstructured goto to label_105d7dc1c");
                    }
                    if v1 as u64 & 0x18 == 0 {
                      v27 = (v30 as i64 + v46 as i64) as *mut u64;
                      /* kuna: unstructured goto to label_105d7dc04 */ panic!("kuna: unstructured goto to label_105d7dc04");
                    }
                  }
                  else {
                    v46 = core::ptr::null_mut__;
                    v42 = 0;
                  }
                  v38 = (v1 as u64 & 0xfffffffffffffff8) as *mut *const ();
                  v27 = (v30 as i64 + v38 as i64) as *mut u64;
                  v37 = 0;
                  v47 = 0;
                  v48 = 0;
                  v28 = v46 as i64 - v38 as i64;
                  v49 = 0;
                  v50 = 0;
                  v51 = 0;
                  v52 = 0;
                  v34 = (v30 as i64 + v46 as i64) as *mut u8;
                  loop {
                    v33 = &mut v34[8];
                    v31 = *(v34 as *mut u64);
                    v51 += (-(((v31 as u64) >> 0x30) as u8 == b'?') & 1) as u64;
                    v52 += (-(((v31 as u64) >> 0x38) as u8 == b'?') & 1) as u64;
                    v37 += (-(((v31 as u64) >> 0x20) as u8 == b'?') & 1) as u64;
                    v47 += (-(((v31 as u64) >> 0x28) as u8 == b'?') & 1) as u64;
                    v49 += (-(((v31 as u64) >> 0x10) as u8 == b'?') & 1) as u64;
                    v50 += (-(((v31 as u64) >> 0x18) as u8 == b'?') & 1) as u64;
                    v42 += -(v31 as u8 == b'?') & 1;
                    v48 += (-(((v31 as u64) >> 8) as u8 == b'?') & 1) as u64;
                    v28 += 8;
                    v34 = v33;
                    if !(v28 != 0) {
                      break;
                    }
                  }
                  v42 = v42 + v37 + v49 + v51 + v48 + v47 + v50 + v52;
                  if v1 == v38 {
                    /* kuna: unstructured goto to label_105d7dc1c */ panic!("kuna: unstructured goto to label_105d7dc1c");
                  }
                }
                else {
                  v42 = 0;
                  v27 = v30;
                }
// label_105d7dc04:
                loop {
                  v36 = (v27 as i64 + 1) as *mut u64;
                  if *(v27 as *mut u8) == b'?' {
                    v42 += 1;
                  }
                  v27 = v36;
                  if !(v36 != (v30 as i64 + v1 as i64) as *mut u64) {
                    break;
                  }
                }
              }
              else {
                v42 = 0;
              }
// label_105d7dc1c:
              if 2 <= (v16 as i64) {
                if v16 == 0x2 as *mut u64 {
                  v12 = v13;
                  /* kuna: unstructured goto to label_105d7dcf4 */ panic!("kuna: unstructured goto to label_105d7dcf4");
                }
                if v16 == 0x3 as *mut u64 {
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v13);
                  /* kuna: unstructured goto to label_105d7dcf4 */ panic!("kuna: unstructured goto to label_105d7dcf4");
                }
                v18 = v40;
                if v13 == 0xffffffffffffffff as *mut u64 {
                  v39 = *v23;
                  *v23 = v39 + 1;
                  if v39 != 0xffffffffffffffff {
                    v12 = 0xffffffffffffffff as *mut u64;
                    v27 = v23;
                    /* kuna: unstructured goto to label_105d7dce8 */ panic!("kuna: unstructured goto to label_105d7dce8");
                  }
                  (*(SoftwareBreakpoint(1,0x105d7e9c4) as *mut *const ()))(); // jump-as-call, return-dupe
                  return;
                }
                if (v117 as i64) < 0 {
                  /* kuna: unstructured goto to label_105d7ddf8 */ panic!("kuna: unstructured goto to label_105d7ddf8");
                }
                if v117 == core::ptr::null_mut__ {
                  v18 = core::ptr::null_mut__;
                  v12 = v40;
                  v27 = 0x1 as *mut u64;
// label_105d7dce8:
                  v115._0_8_ = v27 as [u8; 8];
                  /* kuna: unstructured goto to label_105d7dcf4 */ panic!("kuna: unstructured goto to label_105d7dcf4");
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v39);
                v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut u64;
                if v27 != core::ptr::null_mut__ {
                  memcpy(v27,v43,v40 as u64);
                  v12 = v40;
                  /* kuna: unstructured goto to label_105d7dce8 */ panic!("kuna: unstructured goto to label_105d7dce8");
                }
// label_105d7ddfc:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v45,v40);
                /* kuna: unstructured goto to label_105d7de08 */ panic!("kuna: unstructured goto to label_105d7de08");
              }
              if v16 != core::ptr::null_mut__ {
                v12 = v13;
              }
// label_105d7dcf4:
              v31 = 0;
              v22 = v41;
              v40 = (v42 * 0x20) as *mut u64;
              if (v42 >> 0x3b != 0 || ((0x7ffffffffffffff8 as *mut u64) < v40)) {
// label_105d7ddf0:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v31,v40);
// label_105d7ddf8:
                v45 = core::ptr::null_mut__;
                /* kuna: unstructured goto to label_105d7ddfc */ panic!("kuna: unstructured goto to label_105d7ddfc");
              }
              if v40 != core::ptr::null_mut__ { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
                v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,8);
                v31 = 8;
                if v28 == 0 {
                  /* kuna: unstructured goto to label_105d7ddf0 */ panic!("kuna: unstructured goto to label_105d7ddf0");
                }
                v14 = v42;
              }
              else {
                v14 = 0;
                v28 = 8;
              }
              v119 = 0;
              v7._8_8_ = v12 as u64;
              v7._0_8_ = v22 as u64;
              v8._0_16_ = v115._0_16_;
              v118 = v28;
              __RNvMs3_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueE11extend_withBL_(&mut v14,v42,v7);
              v28 = v118;
              v113 = v119;
              v2._8_8_ = v118;
              v2._0_8_ = v14;
              v77 = __RNvXsb_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection16SqliteConnection7execute(v80,v30,v1,v118,v119);
              v37 = SUB168(v77,8);
              v39 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v2);
              if (SUB168(v77,0) & 1 != 0 || (v37 != 0)) {
                if v2._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v2._0_8_ << 5,8);
                }
                if (0x3 as *mut u64) <= v16 {
                  if (v16 != 0x3 as *mut u64 && (v13 == 0xffffffffffffffff as *mut u64)) {
                    v39 = *v23;
                    *v23 = v39 - 1;
                    if v39 - 1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v23);
                    }
                  }
                  else if v13 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v13,1);
                  }
                }
                if SUB168(v77,0) & 1 != 0 {
                  *a0 = v37;
                  /* kuna: unstructured goto to label_105d7d730 */ panic!("kuna: unstructured goto to label_105d7d730");
                }
                if v37 == 0 {
                  /* kuna: unstructured goto to label_105d7df38 */ panic!("kuna: unstructured goto to label_105d7df38");
                }
                *a0 = v37;
                *(&mut a0[1] as *mut u8) = 0;
                /* kuna: unstructured goto to label_105d7d820 */ panic!("kuna: unstructured goto to label_105d7d820");
              }
              if v2._0_8_ != 0 {
                v39 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v2._0_8_ << 5,8);
              }
              v25 += 1;
              if !(v25 != 0xc) {
                break;
              }
            }
            if (0x3 as *mut u64) <= v16 {
              if (v16 != 0x3 as *mut u64 && (v13 == 0xffffffffffffffff as *mut u64)) {
                v39 = *v23;
                *v23 = v39 - 1;
                if v39 - 1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v23);
                }
              }
              else if v13 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v13,1);
              }
            }
// label_105d7df38:
            v25 = 0;
            v1 = a3;
            if (0x7fffffffffffffff as *mut *const ()) <= a3 {
              v1 = 0x7fffffffffffffff as *mut *const ();
            }
            loop {
              v19 = *((v25 + 0x109939b70) as *mut u64);
              v84 = *((v25 + 0x109939b78) as *mut u64);
              v20 = *(*((v25 + 0x109939b80) as *mut [u8; 16]) as *mut u64);
              v85 = *((v25 + 0x109939b88) as *mut u64);
              v46 = a3;
              v78 = v44;
              if *((v25 + 0x109939b90) as *mut u64) != 0 {
                v118 = *((v25 + 0x109939b98) as *mut i64);
                v6 = &mut v14;
                v11 = &mut v15;
                v91 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                v92 = v2;
                v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                v93 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                v2._0_16_ = *((v25 + 0x109939b80) as *mut [u8; 16]);
                v15 = v19;
                v114 = v84;
                v14 = *((v25 + 0x109939b90) as *mut u64);
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x1094359d1,&mut v6);
                v41 = v13;
                v6 = 0x1 as *mut u64;
                v92 = 0x1 as *mut u8;
                v91 = v26 as *mut *const ();
                v93 = v1;
                __RNvXsa_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection24ReadOnlySqliteConnection5query(v7,v80,v13,v23,&mut v6,2);
                v31 = v7._0_8_;
                v30 = v7._8_8_ as *mut u64;
                if v7._0_8_ as *mut u64 == 0xffffffffffffffff as *mut u64 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&mut v6,2);
                  if v16 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v16,1);
                  }
                  /* kuna: unstructured goto to label_105d7e8c8 */ panic!("kuna: unstructured goto to label_105d7e8c8");
                }
                v115._0_16_ = v8._0_16_;
                v116 = v86;
                v22 = v7._0_8_ as *mut u64;
                v12 = v7._8_8_ as *mut u64;
                if (0x3 as *mut u64) <= v6 {
                  if (v6 != 0x3 as *mut u64 && (v91 == 0xffffffffffffffff as *mut *const ())) {
                    v39 = *v11;
                    *v11 = v39 - 1;
                    if v39 - 1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v11);
                    }
                  }
                  else if v91 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v91,1);
                  }
                }
                if (0x3 as *mut u8) <= v92 {
                  if (v92 != 0x3 as *mut u8 && (v93 == 0xffffffffffffffff as *mut *const ())) {
                    v28 = *v21;
                    *v21 = v28 + -1;
                    if v28 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v21);
                    }
                  }
                  else if v93 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v93,1);
                  }
                }
                if v16 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v16,1);
                }
                v4 = v115._0_8_;
                v41 = &mut (v30 as u64)[v115._0_8_ as i64 * 5] as *mut u64;
                v16 = v30;
                v13 = v30;
                v23 = v31 as *mut u64;
                v117 = v41; // branch-flip
                if v115._0_8_ != 0 {
                  v43 = &mut (v30 as u64)[5] as *mut u64;
                  v7._0_16_ = *(&mut (v30 as u64)[1] as *mut [u8; 16]);
                  v8._0_16_ = *(&mut (v30 as u64)[3] as *mut [u8; 16]);
                  if *v30 as *mut u64 != 0xffffffffffffffff as *mut u64 { // branch-flip
                    v92 = SUB168(v8._0_16_,8);
                    v17 = SUB168(v8._0_16_,0);
                    v6 = *v30 as *mut u64;
                    v91 = *(*(&mut (v30 as u64)[1] as *mut [u8; 16]) as *mut *mut u64) as *mut *const ();
                    v11 = *(&mut (v30 as u64)[2] as *mut *mut u64);
                    v77 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&mut v6,_payload_byteshistory_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__,0xd);
                    v40 = SUB168(v77,8);
                    if SUB168(v77,0) & 1 != 0 {
// label_105d7e834:
                      v25 = *(v17 as *mut i64) + -1;
                      *(v17 as *mut i64) = v25;
                      v30 = v40;
                      v13 = v43;
                      /* kuna: unstructured goto to label_105d7e84c */ panic!("kuna: unstructured goto to label_105d7e84c");
                    }
                    if (v40 as i64) < 0 {
                      /* kuna: unstructured goto to label_105d7e974 */ panic!("kuna: unstructured goto to label_105d7e974");
                    }
                    v28 = *(v17 as *mut i64);
                    *(v17 as *mut i64) = v28 + -1;
                    if v28 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v17);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v6);
                    if v6 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,(v6 as i64) << 5,8);
                    }
                    v38 = ((v4 as i64 - 1 & 0x1fffffffffffffff) + 1) as *mut *const ();
                    if v4 != 1 { // branch-flip
                      v46 = 0x1 as *mut *const ();
                      v43 = &mut (v30 as u64)[10] as *mut u64;
                      v27 = v40;
                      loop {
                        v7._0_16_ = *(&mut v43[-4] as *mut [u8; 16]);
                        v8._0_16_ = *(&mut v43[-2] as *mut [u8; 16]);
                        if v43[-5] as *mut u64 == 0xffffffffffffffff as *mut u64 {
                          /* kuna: unstructured goto to label_105d7e1a0 */ panic!("kuna: unstructured goto to label_105d7e1a0");
                        }
                        v92 = SUB168(v8._0_16_,8);
                        v17 = SUB168(v8._0_16_,0);
                        v6 = v43[-5] as *mut u64;
                        v91 = *(*(&mut v43[-4] as *mut [u8; 16]) as *mut *mut u64) as *mut *const ();
                        v11 = v43[-3] as *mut u64;
                        v77 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&mut v6,_payload_byteshistory_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__,0xd);
                        v40 = SUB168(v77,8);
                        if SUB168(v77,0) & 1 != 0 {
                          /* kuna: unstructured goto to label_105d7e834 */ panic!("kuna: unstructured goto to label_105d7e834");
                        }
                        if (v40 as i64) < 0 {
                          /* kuna: unstructured goto to label_105d7e974 */ panic!("kuna: unstructured goto to label_105d7e974");
                        }
                        v24 = CARRY8(v27 as u64,v40 as u64);
                        v27 = (v27 as i64 + v40 as i64) as *mut u64;
                        if v24 {
                          v27 = 0xffffffffffffffff as *mut u64;
                        }
                        if (0x400000 as *mut u64) < v27 {
                          v28 = *(v17 as *mut i64);
                          *(v17 as *mut i64) = v28 + -1;
                          v13 = v43;
                          if v28 + -1 == 0 {
                            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v17);
                          }
                          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v6);
                          if v6 != core::ptr::null_mut__ {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,(v6 as i64) << 5,8);
                          }
                          /* kuna: unstructured goto to label_105d7e1a4 */ panic!("kuna: unstructured goto to label_105d7e1a4");
                        }
                        v28 = *(v17 as *mut i64);
                        *(v17 as *mut i64) = v28 + -1;
                        if v28 + -1 == 0 {
                          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v17);
                        }
                        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v6);
                        if v6 != core::ptr::null_mut__ {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,(v6 as i64) << 5,8);
                        }
                        v40 = &mut v43[5];
                        v46 = &mut v46[1];
                        v24 = v43 != v41;
                        v43 = v40;
                        if !(v24) {
                          break;
                        }
                      }
                      v43 = v41;
                      v46 = v38;
                    }
                    else {
                      v43 = v41;
                      v46 = v38;
                    }
                  }
                  else {
                    v46 = core::ptr::null_mut__;
                  }
// label_105d7e1a0:
                  v13 = v43;
                }
                else {
                  v46 = core::ptr::null_mut__;
                  v43 = v30;
                }
// label_105d7e1a4:
                if v41 as i64 - v43 as i64 != 0 {
                  v39 = (v41 as i64 - v43 as i64) as u64 / 0x28;
                  loop {
                    v35 = v43[3] as *mut i64;
                    v28 = *v35 + -1;
                    *v35 = v28;
                    if v28 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v43[3]);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v43);
                    if *v43 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43[1],*v43 << 5,8);
                    }
                    v43 = &mut v43[5];
                    v39 -= 1;
                    if !(v39 != 0) {
                      break;
                    }
                  }
                }
                if v31 as *mut u64 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v31 * 0x28,8);
                }
                v39 = *v18;
                *v18 = v39 - 1;
                if v39 - 1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v18);
                }
              }
              if v46 != core::ptr::null_mut__ {
                if (0x7fffffffffffffff as *mut *const ()) <= v46 {
                  v46 = 0x7fffffffffffffff as *mut *const ();
                }
                v6 = &mut v19;
                v11 = &mut v20;
                v91 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x1091d9ccc,&mut v6);
                v31 = v7._0_8_;
                v3 = v7._8_8_;
                v6 = 0x1 as *mut u64;
                v92 = 0x1 as *mut u8;
                v91 = v26 as *mut *const ();
                v93 = v46;
                v77 = __RNvXsb_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection16SqliteConnection7execute(v80,v7._8_8_,v8._0_8_,&mut v6,2);
                v28 = SUB168(v77,8);
                if SUB168(v77,0) & 1 != 0 {
                  *a0 = v28;
                  *(&mut a0[1] as *mut u8) = 2;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&mut v6,2);
                  if v31 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v31,1);
                  }
                  /* kuna: unstructured goto to label_105d7d820 */ panic!("kuna: unstructured goto to label_105d7d820");
                }
                if (0x3 as *mut u64) <= v6 {
                  if (v6 != 0x3 as *mut u64 && (v91 == 0xffffffffffffffff as *mut *const ())) {
                    v39 = *v11;
                    *v11 = v39 - 1;
                    if v39 - 1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v11);
                    }
                  }
                  else if v91 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v91,1);
                  }
                }
                if (0x3 as *mut u8) <= v92 {
                  if (v92 != 0x3 as *mut u8 && (v93 == 0xffffffffffffffff as *mut *const ())) {
                    v37 = *v21;
                    *v21 = v37 + -1;
                    if v37 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v21);
                    }
                  }
                  else if v93 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v93,1);
                  }
                }
                if v31 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v31,1);
                }
                if v28 != 0 {
                  *a0 = v28;
                  *(&mut a0[1] as *mut u8) = 0;
                  /* kuna: unstructured goto to label_105d7d820 */ panic!("kuna: unstructured goto to label_105d7d820");
                }
              }
              v25 += 0x30;
              if !(v25 != 0x690) {
                break;
              }
            }
            /* kuna: unstructured goto to label_105d7e500 */ panic!("kuna: unstructured goto to label_105d7e500");
          }
          *a0 = SUB168(v77,8);
          *(&mut a0[1] as *mut u8) = 2;
          if (0x3 as *mut u64) <= v6 {
            if (v6 != 0x3 as *mut u64 && (v45 = v44, v91 == 0xffffffffffffffff as *mut *const ())) {
// label_105d7de08:
              v39 = *v11;
              *v11 = v39 - 1;
              v44 = v45;
              if v39 - 1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v11);
              }
            }
            else if v91 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v91,1);
            }
          }
        }
        else {
          *a0 = v26 as i64;
// label_105d7d730:
          *(&mut a0[1] as *mut u8) = 2;
        }
// label_105d7d820:
        v25 = *v9;
        *v9 = v25 + -1;
        if v25 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v9);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v10);
        if v10 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105d7d864 */ panic!("kuna: unstructured goto to label_105d7d864");
        }
        v31 = 8;
        v26 = v81;
        v25 = v10 as i64 * 0x28;
      }
      else {
        *a0 = v91 as i64;
        *(&mut a0[1] as *mut u8) = 2;
        if (v7._0_8_ as u64) <= 2 {
          /* kuna: unstructured goto to label_105d7d864 */ panic!("kuna: unstructured goto to label_105d7d864");
        }
        if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
          v39 = *v8._0_8_;
          *v8._0_8_ = v39 - 1;
          if v39 - 1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
          }
          /* kuna: unstructured goto to label_105d7d864 */ panic!("kuna: unstructured goto to label_105d7d864");
        }
        if v7._8_8_ == 0 {
          /* kuna: unstructured goto to label_105d7d864 */ panic!("kuna: unstructured goto to label_105d7d864");
        }
        v31 = 1;
        v26 = v8._0_8_;
        v25 = v7._8_8_;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v25,v31);
// label_105d7d864:
      if v80 == 0 {
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v44);
        return;
      }
      return;
    }
    v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_SQL_access_is_unavailable_for_this_storage_backenda_run_must_contain_batchesinvalid_run_batch_byte_rangerun_batch_IDs_overlaprun_payload_timestamp_underflowempty_run_batchrun_byte_length_mismatchNode_is_already_loadedNode_must_be_loaded_to_serializefailed_to_write_the_buffered_data_,0x32);
    v80 = 0;
// label_105d7e54c:
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
// label_105d7e554:
    v91 = SUB168(*a2,8);
    v6 = SUB168(*a2,0);
    v77 = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtB8_7history13StoredHistoryEB8_(a1,&mut v6);
    v26 = SUB168(v77,8);
    if SUB168(v77,0) & 1 == 0 {
      if v26 != core::ptr::null_mut__ {
        v22 = v26;
        v12 = a1;
        v77 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtB2_17StorageRootRefMutNtNtB4_7history13StoredHistoryENCNvMsl_B2_INtB2_14StorageRootMutB1m_E10borrow_mut0EB4_(&mut v22,0x10994e5b8);
        v43 = SUB168(v77,0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v43);
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v29 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_105d7e974:
          v13 = v43;
          v30 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3num5error15TryFromIntErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(3,_history_payload_byte_count_exceeds_usizeDirSymlinkTimelineIdHistoryVersionScratchFileIdworktree_idgenesis__,0x28) as *mut u64;
          v25 = *(v17 as *mut i64) + -1;
          *(v17 as *mut i64) = v25;
// label_105d7e84c:
          if v25 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v17);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v6);
          if v6 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,(v6 as i64) << 5,8);
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&mut v16);
          v39 = *v18;
          *v18 = v39 - 1;
          if v39 - 1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v18);
          }
// label_105d7e8c8:
          *a0 = v30 as i64;
          *(&mut a0[1] as *mut u8) = 2;
          v44 = v78;
          /* kuna: unstructured goto to label_105d7d820 */ panic!("kuna: unstructured goto to label_105d7d820");
        }
        *v29 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut v43[0x49]);
        v29[1] = 0;
        v6 = 0x1 as *mut u64;
        v91 = v29 as *mut *const ();
        if (0x8 as *mut *const ()) <= a3 {
          a3 = 0x8 as *mut *const ();
        }
        v11 = 0x1 as *mut u64;
        v17 = a3;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2p_4take4TakeINtNtNtB2r_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB47_10CowHashMapB11_INtB13_15HistorySnapshotNtNtB15_7storage16StorageAllocatorNtB13_19DurableWorktreeFileEB5F_E4iter0EENCNvB13_27reclaim_history_batch_inner0EE9from_iterB15_(v7,&mut v6);
        v31 = v7._8_8_;
        v3 = v8._0_8_ as u64;
        if v8._0_8_ != core::ptr::null_mut__ {
          v28 = v8._0_8_ as i64 * 0x28;
          v25 = v7._8_8_;
          loop {
            __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1c_15HistorySnapshotNtNtB1e_7storage16StorageAllocatorNtB1c_19DurableWorktreeFileEB2m_E6removeB1e_(&mut v6,&mut v43[0x49],v25);
            if v6 != core::ptr::null_mut__ {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtBE_19DurableWorktreeFileEEBG_(&mut v6);
            }
            v25 += 0x28;
            v28 -= 0x28;
            if !(v28 != 0) {
              break;
            }
          }
          v30 = (v31 + 0x20) as *mut u64;
          v25 = v3;
          loop {
            if 2 <= *v30 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[-4],*v30 << 5,8);
            }
            v30 = &mut v30[5];
            v25 -= 1;
            if !(v25 != 0) {
              break;
            }
          }
        }
        if v7._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v7._0_8_ * 0x28,8);
        }
        *SUB168(v77,8) = *SUB168(v77,8) + 1;
        v39 = *v26;
        *v26 = v39 - 1;
        LORelease();
        if v39 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&mut v22);
        }
        if v3 != 0 {
          *a0 = v3;
          *(&mut a0[1] as *mut u8) = 0;
          return;
        }
      }
      v91 = SUB168(*a2,8);
      v6 = SUB168(*a2,0);
      v77 = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtB8_7history13StoredHistoryEB8_(a1,&mut v6);
      v26 = SUB168(v77,8);
      if SUB168(v77,0) != 1 {
        if v26 != core::ptr::null_mut__ {
          v39 = *a1;
          v6 = v26; // branch-flip
          v91 = a1 as *mut *const ();
          if *((v39 + 0x68) as *mut i64) != 0 {
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994cb98);
          }
          else {
            *((v39 + 0x68) as *mut u64) = 0xffffffffffffffff;
            v42 = *v26;
            *v26 = v42 + 1;
            if (v42 as i64) < 0 {
              (*(SoftwareBreakpoint(1,0x105d7e9c4) as *mut *const ()))();
              return;
            }
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBT_(v39 + 0x70,v26);
            *((v39 + 0x68) as *mut i64) = *((v39 + 0x68) as *mut i64) + 1;
            if v26[2] == 0 {
              v26[2] = 0xffffffffffffffff;
              v25 = __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory6delete(v26[3],a1);
              v26[2] = v26[2] + 1;
              v39 = *v26;
              *v26 = v39 - 1;
              LORelease();
              if v25 != 0 {
                if v39 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&mut v6);
                }
                /* kuna: unstructured goto to label_105d7e798 */ panic!("kuna: unstructured goto to label_105d7e798");
              }
              if v39 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&mut v6);
              }
              v25 = 1;
              /* kuna: unstructured goto to label_105d7e7fc */ panic!("kuna: unstructured goto to label_105d7e7fc");
            }
          }
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994d680);
          (*(SoftwareBreakpoint(1,0x105d7e9c4) as *mut *const ()))();
          return;
        }
        v22 = *(*a2 as *mut *mut u64);
        v12 = *((*a2 as i64 + 8) as *mut *mut u64);
        v91 = SUB168(*a2,8);
        v6 = SUB168(*a2,0);
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut a1[1],&mut v6);
        (**((*((*a1 + 0x38) as *mut i64) + 0x418) as *mut *mut *const ()))(v7,*((*a1 + 0x30) as *mut u64),&mut v22);
        if v7._0_4_ != -1 {
          v93 = v87 as *mut *const ();
          v92 = v86 as *mut u8;
          v21 = v88;
          v94 = v89;
          v95 = v90 as *mut u8;
          v91 = SUB168(v7._0_16_,8);
          v6 = SUB168(v7._0_16_,0);
          v17 = SUB168(v8._0_16_,8);
          v11 = SUB168(v8._0_16_,0);
          v25 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&mut v6);
          /* kuna: unstructured goto to label_105d7e798 */ panic!("kuna: unstructured goto to label_105d7e798");
        }
        v25 = 0;
// label_105d7e7fc:
        *a0 = v25;
        v32 = 1;
        /* kuna: unstructured goto to label_105d7e6d8 */ panic!("kuna: unstructured goto to label_105d7e6d8");
      }
    }
    *a0 = v26 as i64;
  }
  else {
    v25 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(s_1091d9e0d,0x2f);
// label_105d7e798:
    *a0 = v25;
  }
  v32 = 2;
// label_105d7e6d8:
  *(&mut a0[1] as *mut u8) = v32;
  return;
}
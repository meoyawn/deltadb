// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105e36168
// Symbol: __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE48validate_history_replication_archive_batch_nodesB9_
// Demangled: <deltadb::storage::backend::SqliteStorageBackend<deltadb::storage::rusqlite_connection::RusqliteConnection>>::validate_history_replication_archive_batch_nodes

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE48validate_history_replication_archive_batch_nodesB9_(mut a0: *mut i64, mut a1: i64, mut a2: u64, mut a3: i64, mut a4: *mut u64, mut a5: *mut i64, mut a6: i32) // return-dupe x2, ite-dedupe
{
  let mut v1: *mut u16; // tmp
  let mut v2: *mut [u8; 16]; // x10
  let mut v3: *mut u64; // x26
  let mut v4: i32; // stack - 0x8f | stack - 0xff | w14 | w22
  let mut v5: [u8; 16]; // q0 | stack - 0x280 | x8
  let mut v6: [[u8; 16]; 2]; // q0 | stack - 0x23c | stack - 0x240 | stack - 0x270 | x9
  let mut v7: [u8; 16]; // q0 | stack - 0x15f | stack - 0x163 | stack - 0x167 | stack - 0x168 | stack - 0x16b | stack - 0xa0 | stack - 0xc0 | x1:x0
  let mut v8: [u8; 16]; // q0 | stack - 0x15b | stack - 0x15f | stack - 0x163 | stack - 0x167 | stack - 0x168
  let mut v9: [u8; 16]; // q0 | stack - 0x153 | stack - 0x158 | stack - 0x15b | stack - 0x15f | stack - 0x160 | stack - 0xd0 | x21 | x28
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x14b | stack - 0x150 | stack - 0x153 | stack - 0x158 | stack - 0x190
  let mut v11: *mut u64; // stack - 0x2b0 | stack - 0x97 | x12 | x21
  let mut v12: u32; // stack - 0x103
  let mut v13: *mut i64; // stack - 0x120 | stack - 0x2d0 | x24 | x8
  let mut v14: [u8; 7]; // stack - 0x10f
  let mut v15: u8; // stack - 0x108
  let mut v16: i32; // stack - 0x240 | w8
  let mut v17: u64; // stack - 0x16c | stack - 0x170 | w13 | w8 | w9
  let mut v18: i64; // q0 | stack - 0x228
  let mut v19: i64; // d0 | stack - 0x210
  let mut v20: [u64; 2]; // stack - 0x1f8
  let mut v21: [u64; 2]; // stack - 0x1e0
  let mut v22: [u64; 2]; // stack - 0x1c8
  let mut v23: *mut i64; // stack - 0x290 | x19 | x8
  let mut v24: [u8; 17]; // stack - 0x71
  let mut v25: *mut i64; // stack - 0x118 | stack - 0x128 | stack - 0x288 | stack - 0x2e0 | x28 | x5 | x8
  let mut v26: u8; // stack - 0x110 | stack - 0x168 | stack - 0xa0 | w10 | w11
  let mut v27: u64; // stack - 0xf0 | x8
  let mut v28: u8; // stack - 0x110 | w10
  let mut v29: *mut i64; // stack - 0xd8 | x19
  let mut v30: u8; // stack - 0xc0 | w9
  let mut v31: u8; // stack - 0x108 | stack - 0x168
  let mut v32: u64; // d0 | stack - 0x170 | stack - 0x1b0
  let mut v33: *mut i64; // stack - 0x118 | stack - 0x128 | stack - 0x288 | stack - 0x2e0 | x28 | x5 | x8
  let mut v34: i64; // stack - 0x298 | stack - 0x2f8 | x23 | x3 | x8
  let mut v35: bool; // tmpzr | w8 | zr
  let mut v36: *mut i64; // stack - 0x118 | stack - 0x230 | stack - 0x278 | stack - 0x290 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x308 | stack - 0xd8 | x0 | x10 | x11 | x12 | x19 | x25 | x26 | x27 | x9
  let mut v37: *mut i64; // stack - 0x118 | stack - 0x120 | stack - 0x2a8 | x0 | x10 | x19 | x26 | x27
  let mut v38: *mut u64; // stack - 0x2b0 | stack - 0x97 | stack - 0xe8 | x0 | x12 | x21 | x8
  let mut v39: u64; // stack - 0xd0 | stack - 0xe0 | x0 | x12 | x14 | x21 | x28 | x5
  let mut v40: i64; // stack - 0x2a0 | stack - 0x9f | stack - 0xa0 | tmp_ldxn | x0 | x1 | x10 | x13 | x14 | x19 | x8 | x9
  let mut v41: i32; // w8
  let mut v42: i32; // stack - 0x107 | stack - 0x170 | w8
  let mut v43: *mut u8; // stack - 0x170 | x8
  let mut v44: *mut i64; // stack - 0xd8 | x12 | x19 | x26 | x8
  let mut v45: u64; // x8
  let mut v46: *mut i64; // stack - 0x118 | stack - 0x120 | stack - 0x250 | stack - 0xd8 | x0 | x10 | x19 | x26 | x8
  let mut v47: u8; // b0 | d0 | h0 | s0 | stack - 0x110 | w10
  let mut v48: u32; // stack - 0x2d4 | w10 | w26
  let mut v49: *mut i64; // stack - 0x230 | stack - 0xd8 | x10 | x11 | x19 | x26 | x8
  let mut v50: i64; // stack - 0x170 | stack - 0x280 | stack - 0x98 | stack - 0xc8 | x0 | x1 | x10 | x11 | x2 | x24 | x28 | x8
  let mut v51: u64; // d0 | stack - 0x110 | stack - 0x90 | x10 | x9
  let mut v52: u8; // b0 | d0 | h0 | s0 | w11
  let mut v53: i64; // d0 | stack - 0x158 | stack - 0x168 | x10 | x11 | x15 | x17 | x24 | x8 | x9
  let mut v54: u64; // x16
  let mut v55: u64; // x14 | x15 | x16 | x9
  let mut v56: i64; // x17 | x19
  let mut v57: u64; // stack - 0x88 | stack - 0xd0 | x10 | x13 | x15 | x19 | x21 | x28 | x3 | x8 | x9
  let mut v58: *mut u64; // stack - 0xe8 | x21
  let mut v59: i64; // x23 | x8
  let mut v60: *mut u64; // x22 | x25
  let mut v61: u64; // stack - 0xb3 | x25 | x9
  let mut v62: i64; // x26
  let mut v63: u64; // d1 | stack - 0x300 | x0 | x26 | x27 | x8
  let mut v64: [u8; 16]; // d1 | q1
  let mut v65: [u8; 16]; // d1 | q1
  let mut v66: u8; // h1
  let mut v67: u8; // s1
  let mut v68: u8; // s1
  let mut v69: u8; // d1
  let mut v70: u8; // d1
  let mut v71: u8; // d1
  let mut v72: u8; // d1
  let mut v73: *mut i64; // stack - 0x118 | stack - 0x2a8 | x10 | x19 | x26 | x27
  let mut v74: i64; // stack - 0x280 | x0 | x8
  let mut v75: *mut i64; // stack - 0x278 | x25 | x8
  let mut v76: *mut i64; // stack - 0x250 | x0 | x26
  let mut v77: i64; // stack - 0x248 | x1 | x27
  let mut v78: u32; // stack - 0x23c | w9
  let mut v79: *mut *const (); // stack - 0x238 | x1 | x10 | x8
  let mut v80: *mut i64; // d0 | stack - 0x230 | x19 | x8
  let mut v81: i64; // d1 | stack - 0x220
  let mut v82: i64; // q1 | stack - 0x218
  let mut v83: i64; // q0 | stack - 0x208
  let mut v84: i64; // stack - 0x200 | x11
  let mut v85: u64; // stack - 0x1e8
  let mut v86: u64; // stack - 0x1d0
  let mut v87: u64; // stack - 0x1b8
  let mut v88: u64; // q0 | stack - 0x168 | stack - 0x1a8
  let mut v89: [u8; 16]; // q1 | stack - 0x160 | stack - 0x1a0
  let mut v90: i64; // stack - 0x180 | x8 | x9
  let mut v91: i32; // stack - 0x107 | stack - 0x167
  let mut v92: u32; // stack - 0x103 | stack - 0x160 | stack - 0x163
  let mut v93: i32; // stack - 0x15f | stack - 0xff | w17
  let mut v94: [u8; 3]; // stack - 0x15b | stack - 0x93
  let mut v95: [u8; 5]; // stack - 0x158
  let mut v96: [u8; 3]; // stack - 0x153
  let mut v97: [u8; 5]; // stack - 0x150
  let mut v98: [u8; 3]; // stack - 0x14b
  let mut v99: [u8; 5]; // stack - 0x148
  let mut v100: [u8; 3]; // stack - 0x143
  let mut v101: [u8; 5]; // stack - 0x140
  let mut v102: [u8; 3]; // stack - 0x13b
  let mut v103: [u8; 5]; // stack - 0x138
  let mut v104: [u8; 3]; // stack - 0x133
  let mut v105: u32; // stack - 0x130
  let mut v106: u32; // stack - 0x12c | w10
  let mut v107: *mut i64; // stack - 0x120 | stack - 0x2d0 | x0 | x24 | x26 | x8
  let mut v108: *mut i64; // stack - 0x118 | stack - 0x128 | stack - 0x288 | stack - 0x2e0 | x1 | x26 | x28 | x5
  let mut v109: [u8; 7]; // stack - 0x10f
  let mut v110: u8; // stack - 0x108
  let mut v111: i32; // stack - 0x107
  let mut v112: u32; // stack - 0x103
  let mut v113: i32; // stack - 0x8f | stack - 0xff | w0 | w14 | w22
  let mut v114: *mut u64; // stack - 0xe8 | x0 | x21 | x8
  let mut v115: u64; // stack - 0xe0 | x21 | x5 | x8
  let mut v116: [u8; 7]; // stack - 0xbf
  let mut v117: u8; // stack - 0xb8
  let mut v118: u32; // stack - 0xb7
  let mut v119: u32; // stack - 0xb3
  let mut v120: i32; // stack - 0xaf | w13
  let mut v121: [u8; 3]; // stack - 0xab
  let mut v122: [u8; 7]; // stack - 0x10f | stack - 0x9f
  let mut v123: u8; // stack - 0x108 | stack - 0x160 | stack - 0x98
  let mut v124: i32; // stack - 0x107 | stack - 0x15f | stack - 0x97
  let mut v125: u32; // stack - 0x103 | stack - 0x93
  let mut v126: i32; // stack - 0x8f | stack - 0xff | w14 | w2 | w22 | w4
  let mut v127: [u8; 3]; // stack - 0x8b
  let mut v128: u64; // stack - 0x88 | x19
  
  v34 = a3;
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&mut v16);
  if v16 != -1 {
    a0[2] = v80 as i64;
    a0[3] = v18;
    a0[4] = v81;
    a0[5] = v82;
    a0[6] = v19;
    a0[7] = v83;
    a0[8] = v84;
    *(a0 as *mut i32) = v16;
    *((a0 as i64 + 4) as *mut u32) = v78;
    a0[1] = v79 as i64;
    return;
  }
  v23 = v79 as *mut i64;
  v17._4_4_ = 1;
  v17._0_4_ = 0x91eb7b4;
  v92 = (v92._3_1_ as u32) << 0x18;
  v91 = 0;
  v31 = 0x21;
  v36 = a0;
  if a3 <= -1 {
// label_105e3703c:
    v78 = ((&mut v17 as u64) >> 0x20) as u32;
    v16 = &mut v17 as i32;
    v79 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v40 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&mut v16);
    *(v36 as *mut u32) = 10;
    v36[1] = v40;
    /* kuna: unstructured goto to label_105e363d8 */ panic!("kuna: unstructured goto to label_105e363d8");
  }
  if a5 <= (0x333333333333333 as *mut i64) {
    /* kuna: unstructured goto to label_105e36244 */ panic!("kuna: unstructured goto to label_105e36244");
  }
  v63 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v63,v62);
// label_105e36244:
    if a5 == core::ptr::null_mut__ {
      v74 = 8;
      break;
    }
    v62 = a5 as i64 * 0x28;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = 8;
    v74 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v62,8);
    if !(v74 == 0) {
      break;
    }
  }
  v75 = core::ptr::null_mut__;
  v33 = a5;
  v36 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
    v7._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v77 = SUB168(v7._0_16_,8);
    v46 = SUB168(v7._0_16_,0);
    v36[1] = v77;
    *(&mut v36[2] as *mut u8) = 1;
  }
  else {
    v46 = *v36 as *mut i64;
    v77 = v36[1];
  }
  *v36 = v46 as i64 + 1;
  __RINvMsa_NtCs3fRkGY2FHAU_9hashbrown3rawNtB6_13RawTableInner22fallible_with_capacityNtNtCshxvaOLs88l5_5alloc5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v16,0x10,8,a5,1);
  v6[0]._4_4_ = v78;
  v6[0]._0_4_ = v16;
  v6[0]._8_8_ = v79 as u64;
  v80 = &mut v23[2];
  v78 = (((a1 + 0x88) as u64) >> 0x20) as u32;
  v16 = (a1 + 0x88) as i32;
  v79 = 0x10993e048 as *mut *const ();
  v18 = 0;
  v87 = 0;
  v82 = 0;
  v19 = 0;
  v84 = 0;
  v20[0] = 0;
  v85 = 0;
  v21[0] = 0;
  v86 = 0;
  v22[0] = 0;
  v76 = v46;
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&mut v17,a1,a2);
  v43 = CONCAT44(v17._4_4_,v17 as i32) as *mut u8;
  if v17 as i32 != -1 {
    *((a0 as i64 + 0x15) as *mut u64) = CONCAT53(v95,v94);
    *((a0 as i64 + 0x1d) as *mut u64) = CONCAT53(v97,v96);
    *((a0 as i64 + 0x25) as *mut u64) = CONCAT53(v99,v98);
    *((a0 as i64 + 0x2d) as *mut u64) = CONCAT53(v101,v100);
    *((a0 as i64 + 0x35) as *mut u64) = CONCAT53(v103,v102);
    *((a0 as i64 + 0x3d) as *mut u64) = CONCAT17(v106 as u8,CONCAT43(v105,v104));
    *((a0 as i64 + 0x44) as *mut u32) = v106;
    v7[3] = v31;
    v7._0_3_ = v17._5_3_;
    v7._4_4_ = v91;
    v7._8_4_ = v92;
    v7._12_4_ = v93;
    *((a0 as i64 + 5) as *mut [u8; 16]) = v7._0_16_;
    *(a0 as *mut i32) = v17 as i32;
    *((a0 as i64 + 4) as *mut u8) = v17._4_1_;
    /* kuna: unstructured goto to label_105e36360 */ panic!("kuna: unstructured goto to label_105e36360");
  }
  if v17._4_4_ & 1 != 0 {
    v36 = ((a5 as i64) << 5) as *mut i64;
    if a5 == core::ptr::null_mut__ {
      v25 = core::ptr::null_mut__;
      v107 = 0x8 as *mut i64;
      v108 = core::ptr::null_mut__;
      /* kuna: unstructured goto to label_105e3648c */ panic!("kuna: unstructured goto to label_105e3648c");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v36,8) as *mut i64;
    if v37 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105e37154 */ panic!("kuna: unstructured goto to label_105e37154");
    }
    memcpy(v37,a4,v36 as u64);
    v107 = v37;
    v43 = v24;
    v17._4_4_ = ((v43 as u64) >> 0x20) as u32;
    v17._0_4_ = v43 as i32;
    v25 = a5;
    v108 = a5;
    if a5 == 0x1 as *mut i64 {
      /* kuna: unstructured goto to label_105e3648c */ panic!("kuna: unstructured goto to label_105e3648c");
    }
    v46 = v37;
    if (0x15 as *mut i64) <= a5 {
      /* kuna: unstructured goto to label_105e37160 */ panic!("kuna: unstructured goto to label_105e37160");
    }
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB8_SB1m_20sort_unstable_by_keyTNtB1o_7ActorIdINtNtBa_3cmp7ReverseyEENCINvMs_NtNtB1q_7storage10delta_runsNtB3k_9RunReader8prefetchINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterTNtNtB3m_7backend13StoredDeltaIdNtNtB1q_7history12DeltaBatchIdEENCNvMs2_B54_INtB54_20SqliteStorageBackendNtNtB3m_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas0_0EE0E0EB1q_(v37,a5,1,&mut v17);
// label_105e36470:
    v43 = CONCAT44(v17._4_4_,v17 as i32) as *mut u8;
// label_105e3648c:
    v17._4_4_ = ((v43 as u64) >> 0x20) as u32;
    v17._0_4_ = v43 as i32;
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&mut v25);
    if v108 != core::ptr::null_mut__ {
      v37 = core::ptr::null_mut__;
      v50 = 0;
      v53 = v108 as i64 * 0x20 + v37 as i64 * -0x20;
      v44 = &mut v36[1];
// label_105e36a64:
      v46 = v108;
      v13 = v107;
      v49 = v80;
      v36 = &mut v107[v37 as i64 * 4];
      v51 = v36[1];
      v109 = (v51 >> 8) as [u8; 7];
      v14 = v109;
      v28 = v51 as u8;
      v47 = v28;
      v111 = ((v36[2] as u64) >> 8) as i32;
      v42 = v111;
      v110 = v36[2] as u8;
      v15 = v110;
      v113 = ((*((v36 as i64 + 0x15) as *mut u64) as u64) >> 0x20) as i32;
      v112 = *((v36 as i64 + 0x15) as *mut u64) as u32;
      v12 = v112;
      v11 = CONCAT44(v112,v111) as *mut u64;
      v40 = CONCAT17(v110,v109);
      v48 = v28 as u32;
      if v51 & 1 != 0 { // branch-flip
        loop {
          v91 = ((v44[1] as u64) >> 8) as i32;
          v31 = v44[1] as u8;
          v92 = *((v44 as i64 + 0xd) as *mut u64) as u32;
          v17._0_1_ = *v44 as u8;
          if (v17 as u8 == b'\0' || (CONCAT44(v92,v91) as *mut u64 != v11 || CONCAT17(v31,((*v44 as u64) >> 8) as [u8; 7]) != v40)) {
            /* kuna: unstructured goto to label_105e36b5c */ panic!("kuna: unstructured goto to label_105e36b5c");
          }
          v50 += 1;
          v44 = &mut v44[4];
          v53 -= 0x20;
          if !(v53 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v91 = ((v44[1] as u64) >> 8) as i32;
          v31 = v44[1] as u8;
          v93 = ((*((v44 as i64 + 0xd) as *mut u64) as u64) >> 0x20) as i32;
          v92 = *((v44 as i64 + 0xd) as *mut u64) as u32;
          v17._0_1_ = *v44 as u8;
          if (v17 as u8 != b'\0' || ((CONCAT17(v31,((*v44 as u64) >> 8) as [u8; 7]) != CONCAT17(v110,v109) || CONCAT44(v92,v91) != CONCAT44(v112,v111)) || v93 != v113)) {
            /* kuna: unstructured goto to label_105e36b5c */ panic!("kuna: unstructured goto to label_105e36b5c");
          }
          v50 += 1;
          v44 = &mut v44[4];
          v53 -= 0x20;
          if !(v53 != 0) {
            break;
          }
        }
      }
      v73 = v108;
      /* kuna: unstructured goto to label_105e36b64 */ panic!("kuna: unstructured goto to label_105e36b64");
    }
    v36 = core::ptr::null_mut__;
// label_105e36c54:
    if v25 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,(v25 as i64) << 5,8);
    }
    if v36 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105e36c88 */ panic!("kuna: unstructured goto to label_105e36c88");
    }
    *(a0 as *mut u32) = 10;
    a0[1] = v36 as i64;
    /* kuna: unstructured goto to label_105e36360 */ panic!("kuna: unstructured goto to label_105e36360");
  }
// label_105e36c88:
  if a5 != core::ptr::null_mut__ {
    v60 = &mut a4[a5 as i64 * 4];
    v38 = &mut v17;
    loop {
      v36 = v23;
      v116 = ((a4 as u64) >> 8) as [u8; 7];
      v30 = a4 as u8;
      v32 = *a4;
      v88 = a4[1];
      v89._0_16_ = *(&mut a4[2] as *mut [u8; 16]);
      v17._4_4_ = ((v32 as u64) >> 0x20) as u32;
      v17._0_4_ = v32 as i32;
      v92._0_3_ = ((v88 as u64) >> 0x28) as [u8; 3];
      v91 = ((v88 as u64) >> 8) as i32;
      v31 = v88 as u8;
      v96 = SUB163(v89._0_16_,0xd);
      v95 = SUB165(v89._0_16_,8);
      v94 = SUB163(v89._0_16_,5);
      v93 = SUB164(v89._0_16_,1);
      v92._3_1_ = SUB161(v89._0_16_,0);
      v7._0_16_ = *(&mut a4[1] as *mut [u8; 16]);
      v124 = SUB164(v7._0_16_,9);
      v123 = SUB161(v7._0_16_,8);
      v122 = SUB167(v7._0_16_,1);
      v26 = SUB161(v7._0_16_,0);
      v126 = ((*((a4 as i64 + 0x15) as *mut u64) as u64) >> 0x20) as i32;
      v125 = *((a4 as i64 + 0x15) as *mut u64) as u32;
      if v23[5] == 0 {
// label_105e36f14:
        v122 = ((&mut v30 as u64) >> 8) as [u8; 7];
        v26 = &mut v30 as u8;
        v125 &= 0xff000000;
        v124 = 0x105d7fe;
        v123 = 0x80;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v31,0x109358ec9,&mut v26);
        a0[3] = CONCAT35(v96,v95);
        a0[4] = CONCAT35(v98,v97);
        a0[5] = CONCAT35(v100,v99);
        a0[6] = CONCAT35(v102,v101);
        a0[7] = CONCAT35(v104,v103);
        a0[8] = CONCAT44(v106,v105);
        v8._1_4_ = v91;
        v8[0] = v31;
        v8._5_4_ = v92;
        v8._9_4_ = v93;
        v8._13_3_ = v94;
        *(a0 as *mut u32) = 8;
        *((a0 as i64 + 4) as *mut u32) = v17._4_4_;
        *(&mut a0[1] as *mut [u8; 16]) = v8._0_16_;
        /* kuna: unstructured goto to label_105e36360 */ panic!("kuna: unstructured goto to label_105e36360");
      }
      v39 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&mut v23[6],&mut v31);
      v40 = v36[2];
      v51 = v36[3];
      v47 = (v39 >> 0x39) as u8;
      if v26 & 1 != 0 { // branch-flip
        v50 = 0;
        v39 &= v51;
        v64._0_8_ = *((v40 + v39) as *mut u64);
        v64._8_8_ = 0;
        v57 = CONCAT17(-((v64._0_8_ >> 0x38) as u8 == v47),CONCAT16(-((v64._0_8_ >> 0x30) as u8 == v47),CONCAT15(-((v64._0_8_ >> 0x28) as u8 == v47),CONCAT14(-((v64._0_8_ >> 0x20) as u8 == v47),CONCAT13(-((v64._0_8_ >> 0x18) as u8 == v47),CONCAT12(-((v64._0_8_ >> 0x10) as u8 == v47),CONCAT11(-((v64._0_8_ >> 8) as u8 == v47),-(v64._0_8_ as u8 == v47)))))))) & 0x8080808080808080;
// label_105e36d40:
        if v57 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v64._0_16_,7) == 0xff),CONCAT16(-(SUB161(v64._0_16_,6) == 0xff),CONCAT15(-(SUB161(v64._0_16_,5) == 0xff),CONCAT14(-(SUB161(v64._0_16_,4) == 0xff),CONCAT13(-(SUB161(v64._0_16_,3) == 0xff),CONCAT12(-(SUB161(v64._0_16_,2) == 0xff),CONCAT11(-(SUB161(v64._0_16_,1) == 0xff),-(SUB161(v64._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
            v50 += 8;
            v39 = v39 + v50 & v51;
            v64._0_8_ = *((v40 + v39) as *mut u64);
            v64._8_8_ = 0;
            v57 = CONCAT17(-((v64._0_8_ >> 0x38) as u8 == v47),CONCAT16(-((v64._0_8_ >> 0x30) as u8 == v47),CONCAT15(-((v64._0_8_ >> 0x28) as u8 == v47),CONCAT14(-((v64._0_8_ >> 0x20) as u8 == v47),CONCAT13(-((v64._0_8_ >> 0x18) as u8 == v47),CONCAT12(-((v64._0_8_ >> 0x10) as u8 == v47),CONCAT11(-((v64._0_8_ >> 8) as u8 == v47),-(v64._0_8_ as u8 == v47)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_105e36d40 */ panic!("kuna: unstructured goto to label_105e36d40");
          }
          /* kuna: unstructured goto to label_105e36f14 */ panic!("kuna: unstructured goto to label_105e36f14");
        }
        v55 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
        v55 = (v55 & 0xffff0000ffff0000) >> 0x10 | (v55 & 0xffff0000ffff) << 0x10;
        v55 = v39 + ((LZCOUNT(v55 >> 0x20 | v55 << 0x20) as u64) >> 3) & v51;
        v53 = v40 + v55 * -0x20;
        if (*((v53 + -0x20) as *mut u8) != v26 || (CONCAT44(v125,v124) != *((v53 + -0x17) as *mut i64) || CONCAT17(v123,v122) != *((v53 + -0x1f) as *mut i64))) {
          v57 = v57 - 1 & v57;
          /* kuna: unstructured goto to label_105e36d40 */ panic!("kuna: unstructured goto to label_105e36d40");
        }
      }
      else {
        v50 = 0;
        v39 &= v51;
        v65._0_8_ = *((v40 + v39) as *mut u64);
        v65._8_8_ = 0;
        v57 = CONCAT17(-((v65._0_8_ >> 0x38) as u8 == v47),CONCAT16(-((v65._0_8_ >> 0x30) as u8 == v47),CONCAT15(-((v65._0_8_ >> 0x28) as u8 == v47),CONCAT14(-((v65._0_8_ >> 0x20) as u8 == v47),CONCAT13(-((v65._0_8_ >> 0x18) as u8 == v47),CONCAT12(-((v65._0_8_ >> 0x10) as u8 == v47),CONCAT11(-((v65._0_8_ >> 8) as u8 == v47),-(v65._0_8_ as u8 == v47)))))))) & 0x8080808080808080;
// label_105e36dd4:
        if v57 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v65._0_16_,7) == 0xff),CONCAT16(-(SUB161(v65._0_16_,6) == 0xff),CONCAT15(-(SUB161(v65._0_16_,5) == 0xff),CONCAT14(-(SUB161(v65._0_16_,4) == 0xff),CONCAT13(-(SUB161(v65._0_16_,3) == 0xff),CONCAT12(-(SUB161(v65._0_16_,2) == 0xff),CONCAT11(-(SUB161(v65._0_16_,1) == 0xff),-(SUB161(v65._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
            v50 += 8;
            v39 = v39 + v50 & v51;
            v65._0_8_ = *((v40 + v39) as *mut u64);
            v65._8_8_ = 0;
            v57 = CONCAT17(-((v65._0_8_ >> 0x38) as u8 == v47),CONCAT16(-((v65._0_8_ >> 0x30) as u8 == v47),CONCAT15(-((v65._0_8_ >> 0x28) as u8 == v47),CONCAT14(-((v65._0_8_ >> 0x20) as u8 == v47),CONCAT13(-((v65._0_8_ >> 0x18) as u8 == v47),CONCAT12(-((v65._0_8_ >> 0x10) as u8 == v47),CONCAT11(-((v65._0_8_ >> 8) as u8 == v47),-(v65._0_8_ as u8 == v47)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_105e36dd4 */ panic!("kuna: unstructured goto to label_105e36dd4");
          }
          /* kuna: unstructured goto to label_105e36f14 */ panic!("kuna: unstructured goto to label_105e36f14");
        }
        v55 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
        v55 = (v55 & 0xffff0000ffff0000) >> 0x10 | (v55 & 0xffff0000ffff) << 0x10;
        v55 = v39 + ((LZCOUNT(v55 >> 0x20 | v55 << 0x20) as u64) >> 3) & v51;
        v53 = v40 + v55 * -0x20;
        if (*((v53 + -0x20) as *mut u8) != v26 || ((CONCAT17(v123,v122) != *((v53 + -0x1f) as *mut i64) || CONCAT44(v125,v124) != *((v53 + -0x17) as *mut i64)) || v126 != *((v53 + -0xf) as *mut i32))) {
          v57 = v57 - 1 & v57;
          /* kuna: unstructured goto to label_105e36dd4 */ panic!("kuna: unstructured goto to label_105e36dd4");
        }
      }
      v61 = *((v40 + v55 * -0x20 + -8) as *mut u64);
      v63 = CONCAT44(v17._4_4_,v17 as i32);
      if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend13StoredDeltaIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBT_(v6,v61,v63) & 1 != 0 {
        /* kuna: unstructured goto to label_105e370a8 */ panic!("kuna: unstructured goto to label_105e370a8");
      }
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE33history_delta_batch_node_locationB9_(&mut v17,a1,a2,v23[0xe],v61,v63,&mut v32,&mut v16);
      v42 = v17 as i32;
      if v17 as i32 != -1 {
        /* kuna: unstructured goto to label_105e36ff0 */ panic!("kuna: unstructured goto to label_105e36ff0");
      }
      v36 = v75;
      v40 = CONCAT35(v92 as [u8; 3],CONCAT41(v91,v31));
      v50 = CONCAT35(v94,CONCAT41(v93,v92._3_1_));
      v90 = CONCAT35(v100,v99);
      v10._5_3_ = v96;
      v10._0_5_ = v95;
      v10._8_5_ = v97;
      v10._13_3_ = v98;
      v122 = ((v40 as u64) >> 8) as [u8; 7];
      v26 = v31;
      v125 = CONCAT13(v125._3_1_,v94);
      v124 = v93;
      v123 = v92._3_1_;
      if v40 != 1 { // branch-flip
        if a6 != 0 {
// label_105e370c4:
          v94 = ((&mut v26 as u64) >> 0x28) as [u8; 3];
          v93 = ((&mut v26 as u64) >> 8) as i32;
          v92._3_1_ = &mut v26 as u8;
          v12 = v92._3_1_ as u32;
          v96 = 0;
          v95 = 0x105e6e0b4;
          v98 = ((&mut v34 as u64) >> 0x28) as [u8; 3];
          v97 = SUB85(&mut v34,0);
          v100 = 0;
          v99 = 0x106d3c274;
          v63 = 0x10935a1b6;
          /* kuna: unstructured goto to label_105e370fc */ panic!("kuna: unstructured goto to label_105e370fc");
        }
      }
      else if v50 != a3 {
        /* kuna: unstructured goto to label_105e370c4 */ panic!("kuna: unstructured goto to label_105e370c4");
      }
      if v75 == v33 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(&mut v33);
      }
      a4 = &mut a4[4];
      v46 = (v74 + v36 as i64 * 0x28) as *mut i64;
      *v46 = v40;
      v46[1] = v50;
      v46[2] = v10._0_8_;
      v46[3] = v10._8_8_;
      v46[4] = v90;
      v75 = (v36 as i64 + 1) as *mut i64;
      if !(a4 != v60) {
        break;
      }
    }
  }
  v5._8_8_ = v74;
  v5._0_8_ = v33 as u64;
  *(&mut a0[1] as *mut [u8; 16]) = v5._0_16_;
  a0[3] = v75 as i64;
  *(a0 as *mut u32) = 0xffffffff;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs9StoredRunENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&mut v18);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs10RunSummaryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&mut v19);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecNtNtNtB19_7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(v20);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(v21);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEENtNtB26_4drop4Drop4dropB19_(v22);
  if (v6[0]._8_8_ == 0 || (v40 = v6[0]._8_8_ * 0x11 + 0x19, v40 == 0)) {
    /* kuna: unstructured goto to label_105e363d8 */ panic!("kuna: unstructured goto to label_105e363d8");
  }
  v50 = v6[0]._0_8_ + v6[0]._8_8_ * -0x10 + -0x10;
  /* kuna: unstructured goto to label_105e363d0 */ panic!("kuna: unstructured goto to label_105e363d0");
// label_105e36b5c:
  v73 = (v50 + v37 as i64) as *mut i64;
// label_105e36b64:
  v50 = *v36;
  v17._4_4_ = ((v50 as u64) >> 0x20) as u32;
  v17._0_4_ = v50 as i32;
  v53 = *(*(&mut v36[1] as *mut [u8; 16]) as *mut i64);
  v92._0_3_ = ((v53 as u64) >> 0x28) as [u8; 3];
  v91 = ((v53 as u64) >> 8) as i32;
  v31 = v53 as u8;
  v93 = ((v36[2] as u64) >> 8) as i32;
  v92._3_1_ = v36[2] as u8;
  v95 = ((*((v36 as i64 + 0x15) as *mut u64) as u64) >> 0x18) as [u8; 5];
  v94 = *((v36 as i64 + 0x15) as *mut u64) as [u8; 3];
  v7._0_16_ = *(&mut v36[1] as *mut [u8; 16]);
  v124 = SUB164(v7._0_16_,9);
  v123 = SUB161(v7._0_16_,8);
  v122 = SUB167(v7._0_16_,1);
  v26 = SUB161(v7._0_16_,0);
  v126 = ((*((v36 as i64 + 0x15) as *mut u64) as u64) >> 0x20) as i32;
  v125 = *((v36 as i64 + 0x15) as *mut u64) as u32;
  v36 = v80;
  if v80[3] != 0 {
    v39 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&mut v80[4],&mut v31);
    v4 = v113;
    v53 = 0;
    v59 = *v49;
    v57 = v49[1];
    v52 = (v39 >> 0x39) as u8;
    loop {
      v39 &= v57;
      v63 = *((v59 + v39) as *mut u64);
      v66 = ((v63 as u64) >> 8) as u8;
      v67 = ((v63 as u64) >> 0x10) as u8;
      v68 = ((v63 as u64) >> 0x18) as u8;
      v69 = ((v63 as u64) >> 0x20) as u8;
      v70 = ((v63 as u64) >> 0x28) as u8;
      v71 = ((v63 as u64) >> 0x30) as u8;
      v72 = ((v63 as u64) >> 0x38) as u8;
      v55 = CONCAT17(-(v72 == v52),CONCAT16(-(v71 == v52),CONCAT15(-(v70 == v52),CONCAT14(-(v69 == v52),CONCAT13(-(v68 == v52),CONCAT12(-(v67 == v52),CONCAT11(-(v66 == v52),-(v63 as u8 == v52)))))))) & 0x8080808080808080;
      if v55 != 0 {
        if v26 & 1 != 0 { // branch-flip
          loop {
            v54 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
            v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
            v54 = v39 + ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) & v57;
            v56 = v59 + v54 * -0x20;
            if (*((v56 + -0x20) as *mut u8) == v26 && (CONCAT44(v125,v124) == *((v56 + -0x17) as *mut i64) && CONCAT17(v123,v122) == *((v56 + -0x1f) as *mut i64))) {
              /* kuna: unstructured goto to label_105e36584 */ panic!("kuna: unstructured goto to label_105e36584");
            }
            v55 = v55 - 1 & v55;
            if !(v55 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v54 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
            v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
            v54 = v39 + ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) & v57;
            v56 = v59 + v54 * -0x20;
            if (*((v56 + -0x20) as *mut u8) == v26 && ((CONCAT17(v123,v122) == *((v56 + -0x1f) as *mut i64) && CONCAT44(v125,v124) == *((v56 + -0x17) as *mut i64)) && v126 == *((v56 + -0xf) as *mut i32))) {
              /* kuna: unstructured goto to label_105e36584 */ panic!("kuna: unstructured goto to label_105e36584");
            }
            v55 = v55 - 1 & v55;
            if !(v55 != 0) {
              break;
            }
          }
        }
      }
      v36 = v73;
      if NEON_umaxv(CONCAT17(-(v72 == 0xff),CONCAT16(-(v71 == 0xff),CONCAT15(-(v70 == 0xff),CONCAT14(-(v69 == 0xff),CONCAT13(-(v68 == 0xff),CONCAT12(-(v67 == 0xff),CONCAT11(-(v66 == 0xff),-(v63 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v53 += 8;
      v39 += v53;
    }
  }
  if v46 <= v37 {
    /* kuna: unstructured goto to label_105e37140 */ panic!("kuna: unstructured goto to label_105e37140");
  }
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&mut v16,&mut v28,0,v50);
// label_105e36bf0:
  v37 = v73;
  if v108 <= v73 {
    v36 = core::ptr::null_mut__;
    /* kuna: unstructured goto to label_105e36c54 */ panic!("kuna: unstructured goto to label_105e36c54");
  }
  /* kuna: unstructured goto to label_105e36aa8 */ panic!("kuna: unstructured goto to label_105e36aa8");
// label_105e36584:
  if v37 < v73 {
    v63 = *((v59 + v54 * -0x20 + -8) as *mut u64);
    loop {
      v46 = (v48 as u64) as *mut i64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8) as *mut u64;
      v36 = v73;
      if v38 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105e37134 */ panic!("kuna: unstructured goto to label_105e37134");
      }
      v27 = 0x62;
      v114 = v38;
      v115 = 0;
      if v37 < v73 {
        v39 = 0;
        loop {
          loop {
            if 0x62 <= v39 {
              /* kuna: unstructured goto to label_105e3677c */ panic!("kuna: unstructured goto to label_105e3677c");
            }
            if v108 <= v37 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v37,v108,0x10993c1e8);
              /* kuna: unstructured goto to label_105e37128 */ panic!("kuna: unstructured goto to label_105e37128");
            }
            v57 = v13[v37 as i64 * 4];
            v26 = v47;
            v125 = v12;
            v124 = v42;
            v123 = v15;
            v122 = v14;
            v126 = v4;
            v128 = v57;
            __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEyE5rangeB18_INtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusiveB18_EEB1d_(&mut v17,v21,&mut v26);
            v39 = v115;
            v50 = CONCAT35(v96,v95);
            if CONCAT44(v17._4_4_,v17 as i32) != 0 {
              break;
            }
            if v50 != 0 {
              /* kuna: unstructured goto to label_105e36680 */ panic!("kuna: unstructured goto to label_105e36680");
            }
// label_105e36744:
            if v115 == v27 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecdE8grow_oneCslBJGJYIEZkg_4tiff(&mut v27);
            }
            v114[v39] = v57;
            v115 = v39 + 1;
            v37 = (v37 as i64 + 1) as *mut i64;
            v39 = v115;
            if v37 == v73 {
              /* kuna: unstructured goto to label_105e36774 */ panic!("kuna: unstructured goto to label_105e36774");
            }
          }
          if CONCAT44(v17._4_4_,v17 as i32) != v50 { // branch-flip
            v38 = v11;
            if v50 == 0 {
              /* kuna: unstructured goto to label_105e36fe4 */ panic!("kuna: unstructured goto to label_105e36fe4");
            }
          }
          else if CONCAT35(v94,CONCAT41(v93,v92._3_1_)) == CONCAT35(v100,v99) {
            /* kuna: unstructured goto to label_105e36744 */ panic!("kuna: unstructured goto to label_105e36744");
          }
// label_105e36680:
          v55 = CONCAT35(v100,v99);
          if v55 != 0 { // branch-flip
            if v50 == 0 {
              /* kuna: unstructured goto to label_105e37090 */ panic!("kuna: unstructured goto to label_105e37090");
            }
          }
          else {
            v53 = v50;
            loop {
              v50 = *((v53 + 0x160) as *mut i64);
              if v50 == 0 {
                /* kuna: unstructured goto to label_105e37090 */ panic!("kuna: unstructured goto to label_105e37090");
              }
              v55 = *((v53 + 0x1c0) as *mut u16) as u64;
              v53 = v50;
              if !(v55 == 0) {
                break;
              }
            }
          }
          v2 = (v50 + (v55 - 1) * 0x20) as *mut [u8; 16];
          v7._0_16_ = *v2;
          v118 = SUB164(v7._0_16_,9);
          v117 = SUB161(v7._0_16_,8);
          v116 = SUB167(v7._0_16_,1);
          v30 = SUB161(v7._0_16_,0);
          v61 = *(&mut (*v2)[0xd] as *mut u64);
          v120 = ((v61 as u64) >> 0x20) as i32;
          v119 = v61 as u32;
          v126 = v4;
          v122 = v14;
          v123 = v15;
          v124 = v42;
          v125 = v12;
          if v30 != v48 {
            /* kuna: unstructured goto to label_105e36744 */ panic!("kuna: unstructured goto to label_105e36744");
          }
          if v51 & 1 == 0 {
            if (SUB168(v7._0_16_,1) == v40 && CONCAT44(v119,v118) as *mut u64 == v11) && v120 == v4 {
              /* kuna: unstructured goto to label_105e3673c */ panic!("kuna: unstructured goto to label_105e3673c");
            }
            /* kuna: unstructured goto to label_105e36744 */ panic!("kuna: unstructured goto to label_105e36744");
          }
          if CONCAT44(v119,v118) as *mut u64 != v11 || SUB168(v7._0_16_,1) != v40 {
            /* kuna: unstructured goto to label_105e36744 */ panic!("kuna: unstructured goto to label_105e36744");
          }
// label_105e3673c:
          if *((v50 + (v55 - 1) * 8 + 0x168) as *mut u64) < v57 {
            /* kuna: unstructured goto to label_105e36744 */ panic!("kuna: unstructured goto to label_105e36744");
          }
          v37 = (v37 as i64 + 1) as *mut i64;
          if !(v37 != v73) {
            break;
          }
        }
// label_105e36774:
        v37 = v73;
        if v39 == 0 {
// label_105e36a50:
          if v27 != 0 {
            v50 = v27 << 3;
            v38 = v114;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v50,8); // crossjump-dupe
          }
          /* kuna: unstructured goto to label_105e365c0 */ panic!("kuna: unstructured goto to label_105e365c0");
        }
// label_105e3677c:
        __RNvNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17predecessor_pages(&mut v17,CONCAT44(v78,v16),v79,v80[0xc],v63,v114,v39);
        v36 = CONCAT35(v92 as [u8; 3],CONCAT41(v91,v31)) as *mut i64;
        if CONCAT44(v17._4_4_,v17 as i32) != 1 {
          v9._1_4_ = v93;
          v9[0] = v92._3_1_;
          v9._5_3_ = v94;
          v9._8_5_ = v95;
          v9._13_3_ = v96;
          v29 = v36;
          if v115 != 0 {
            v3 = &mut v114[v115];
            v58 = v114;
            loop {
              loop {
                v38 = &mut v58[1];
                v39 = *v58;
                if (v39 as i64) < 0 {
                  v63 = 2;
                  /* kuna: unstructured goto to label_105e36c1c */ panic!("kuna: unstructured goto to label_105e36c1c");
                }
                __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapxINtNtBc_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEE5rangexINtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusivexEEB1v_(&mut v17,&mut v29,v39);
                v46 = CONCAT35(v96,v95) as *mut i64;
                v58 = v38;
                if CONCAT44(v17._4_4_,v17 as i32) as *mut i64 != core::ptr::null_mut__ {
                  break;
                }
                if v46 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105e36824 */ panic!("kuna: unstructured goto to label_105e36824");
                }
// label_105e367cc:
                __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&mut v16,&mut v28,0,v39);
                if v38 == v3 {
                  /* kuna: unstructured goto to label_105e368a8 */ panic!("kuna: unstructured goto to label_105e368a8");
                }
              }
              if CONCAT44(v17._4_4_,v17 as i32) as *mut i64 != v46 { // branch-flip
                if v46 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105e36fe4 */ panic!("kuna: unstructured goto to label_105e36fe4");
                }
              }
              else if CONCAT35(v94,CONCAT41(v93,v92._3_1_)) == CONCAT35(v100,v99) {
                /* kuna: unstructured goto to label_105e367cc */ panic!("kuna: unstructured goto to label_105e367cc");
              }
// label_105e36824:
              v57 = CONCAT35(v100,v99);
              if v57 != 0 { // branch-flip
                if v46 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105e37090 */ panic!("kuna: unstructured goto to label_105e37090");
                }
              }
              else {
                v49 = v46;
                loop {
                  v46 = *v49 as *mut i64;
                  if v46 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105e37090 */ panic!("kuna: unstructured goto to label_105e37090");
                  }
                  v57 = *(&mut v49[0x2d] as *mut u16) as u64;
                  v49 = v46;
                  if !(v57 == 0) {
                    break;
                  }
                }
              }
              if &mut v46[v57] == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105e367cc */ panic!("kuna: unstructured goto to label_105e367cc");
              }
              v50 = v46[v57];
              if v50 < 0 {
                /* kuna: unstructured goto to label_105e36c10 */ panic!("kuna: unstructured goto to label_105e36c10");
              }
              if v46[v57 * 3 + 0xb] == 0 {
                __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993c1d0);
                /* kuna: unstructured goto to label_105e3703c */ panic!("kuna: unstructured goto to label_105e3703c");
              }
              v57 = *((v46[v57 * 3 + 10] + v46[v57 * 3 + 0xb] * 0x58 + -0x28) as *mut u64);
              if v57 <= v39 {
                v57 = v39;
              }
              __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&mut v16,&mut v28,v50,v57);
              if !(v38 != v3) {
                break;
              }
            }
          }
// label_105e368a8:
          v35 = v36 != core::ptr::null_mut__;
          if (v36 != core::ptr::null_mut__ && (v9._8_8_ != 0)) {
            v46 = core::ptr::null_mut__;
            v39 = v9._0_8_;
            v50 = v9._8_8_;
            loop {
              if !v35 {
                /* kuna: unstructured goto to label_105e37128 */ panic!("kuna: unstructured goto to label_105e37128");
              }
              v49 = v36; // branch-flip
              if v46 != core::ptr::null_mut__ {
                v57 = v39;
                v49 = v46;
                v44 = v46;
                if v39 >= *((v46 as i64 + 0x16a) as *mut u16) {
// label_105e3691c:
                  loop {
                    v44 = *v49 as *mut i64;
                    if v44 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105e3709c */ panic!("kuna: unstructured goto to label_105e3709c");
                    }
                    v36 = (v36 as i64 + 1) as *mut i64;
                    v1 = &mut v49[0x2d] as *mut u16;
                    v57 = *v1 as u64;
                    v49 = v44;
                    if !(*((v44 as i64 + 0x16a) as *mut u16) <= *v1) {
                      break;
                    }
                  }
                }
              }
              else {
                while v39 != 0 {
                  v39 -= 1;
                  v49 = v49[0x2e] as *mut i64;
                }
                v36 = core::ptr::null_mut__;
                v57 = 0;
                v44 = v49;
                if *((v49 as i64 + 0x16a) as *mut i16) == 0 {
                  /* kuna: unstructured goto to label_105e3691c */ panic!("kuna: unstructured goto to label_105e3691c");
                }
              }
              if v36 != core::ptr::null_mut__ { // branch-flip
                v49 = &mut v44[v57 + 0x2f];
                loop {
                  v46 = *v49 as *mut i64;
                  v49 = &mut v46[0x2e];
                  v36 = (v36 as i64 + -1) as *mut i64;
                  if !(v36 != core::ptr::null_mut__) {
                    break;
                  }
                }
                v39 = 0;
                v53 = v44[v57 + 1];
              }
              else {
                v39 = v57 + 1;
                v53 = v44[v57 + 1];
                v46 = v44;
              }
              if v53 < 0 {
                /* kuna: unstructured goto to label_105e36c10 */ panic!("kuna: unstructured goto to label_105e36c10");
              }
              v91 = v111;
              v31 = v110;
              v17._4_4_ = ((v109 as [u8; 7]) >> 0x18) as u32;
              v17._0_4_ = CONCAT71(v109,v28) as i32;
              v93 = v113;
              v92 = v112;
              v96 = ((v53 as u64) >> 0x28) as [u8; 3];
              v95 = v53 as [u8; 5];
              __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBL_(&mut v26,&mut v44[v57 * 3 + 0xc]);
              __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBb_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEE6insertB1c_(&mut v30,v20,&mut v17,&mut v26);
              v53 = CONCAT71(v116,v30);
              if v53 != -1 {
                v56 = CONCAT35(v119 as [u8; 3],CONCAT41(v118,v117));
                v59 = CONCAT35(v121,CONCAT41(v120,v119._3_1_));
                if v59 != 0 {
                  v60 = (v56 + 0x20) as *mut u64;
                  loop {
                    if v60[-4] != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60[-3],v60[-4] << 4,8);
                    }
                    v45 = v60[-1];
                    if v45 != -1 && v45 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v60,v45 << 4,8);
                    }
                    v60 = &mut v60[0xb];
                    v59 -= 1;
                    if !(v59 != 0) {
                      break;
                    }
                  }
                }
                if v53 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v53 * 0x58,8);
                }
              }
              v36 = core::ptr::null_mut__;
              v35 = 1;
              v50 -= 1;
              if !(v50 != 0) {
                break;
              }
            }
          }
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&mut v29);
          /* kuna: unstructured goto to label_105e36a50 */ panic!("kuna: unstructured goto to label_105e36a50");
        }
        /* kuna: unstructured goto to label_105e36c3c */ panic!("kuna: unstructured goto to label_105e36c3c");
      }
      v50 = 0x310;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v50,8);
// label_105e365c0:
      if !(v37 < v73) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_105e36bf0 */ panic!("kuna: unstructured goto to label_105e36bf0");
// label_105e36fe4:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993fd40);
  v42 = v41;
  /* kuna: unstructured goto to label_105e36ff0 */ panic!("kuna: unstructured goto to label_105e36ff0");
// label_105e37090:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099401b0);
// label_105e3709c:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
  /* kuna: unstructured goto to label_105e370a8 */ panic!("kuna: unstructured goto to label_105e370a8");
// label_105e37128:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
// label_105e37134:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x310);
// label_105e37140:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v37,v46,0x10993c200);
// label_105e37154:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v36);
  v43 = CONCAT44(v17._4_4_,v17 as i32) as *mut u8;
// label_105e37160:
  v17._4_4_ = ((v43 as u64) >> 0x20) as u32;
  v17._0_4_ = v43 as i32;
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB6_SBT_20sort_unstable_by_keyTNtBV_7ActorIdINtNtB8_3cmp7ReverseyEENCINvMs_NtNtBX_7storage10delta_runsNtB2P_9RunReader8prefetchINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterNtNtBX_7history12DeltaBatchIdENCNvMs2_NtB2R_7backendINtB57_20SqliteStorageBackendNtNtB2R_19rusqlite_connection18RusqliteConnectionE48validate_history_replication_archive_batch_nodes0EE0E0EBX_(v46,a5,&mut v17);
  /* kuna: unstructured goto to label_105e36470 */ panic!("kuna: unstructured goto to label_105e36470");
// label_105e36c10:
  v63 = 3;
// label_105e36c1c:
  v36 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(v63) as *mut i64;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&mut v29);
// label_105e36c3c:
  if v27 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v27 << 3,8);
  }
  /* kuna: unstructured goto to label_105e36c54 */ panic!("kuna: unstructured goto to label_105e36c54");
// label_105e36ff0:
  v7._0_16_ = *(&mut v38[3] as *mut [u8; 16]);
  v125._0_3_ = SUB163(v7._0_16_,0xd);
  v124 = SUB164(v7._0_16_,9);
  v123 = SUB161(v7._0_16_,8);
  v122 = SUB167(v7._0_16_,1);
  v26 = SUB161(v7._0_16_,0);
  v51 = v38[5];
  v127 = (v51 >> 0x28) as [u8; 3];
  v126 = (v51 >> 8) as i32;
  v125._3_1_ = v51 as u8;
  a0[6] = CONCAT35(v102,v101);
  a0[7] = CONCAT35(v104,v103);
  a0[8] = CONCAT44(v106,v105);
  *(&mut a0[3] as *mut [u8; 16]) = v7._0_16_;
  a0[5] = v51;
  *(a0 as *mut i32) = v42;
  *((a0 as i64 + 4) as *mut u32) = v17._4_4_;
  a0[1] = CONCAT35(v92 as [u8; 3],CONCAT41(v91,v31));
  a0[2] = CONCAT35(v94,CONCAT41(v93,v92._3_1_));
  /* kuna: unstructured goto to label_105e36360 */ panic!("kuna: unstructured goto to label_105e36360");
// label_105e370a8:
  v12 = v92 >> 0x18;
  v63 = 0x10935a17f;
// label_105e370fc:
  v92 = v12 << 0x18;
  v17._4_4_ = ((&mut v30 as u64) >> 0x20) as u32;
  v17._0_4_ = &mut v30 as i32;
  v91 = 0x105d7fe;
  v31 = 0x80;
  v40 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v63,&mut v17);
  *(a0 as *mut u32) = 10;
  a0[1] = v40;
// label_105e36360:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs9StoredRunENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&mut v18);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs10RunSummaryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&mut v19);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecNtNtNtB19_7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(v20);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(v21);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEENtNtB26_4drop4Drop4dropB19_(v22);
  if (v6[0]._8_8_ != 0 && (v40 = v6[0]._8_8_ * 0x11 + 0x19, v40 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6[0]._0_8_ + v6[0]._8_8_ * -0x10 + -0x10,v40,8);
  }
  if v33 != core::ptr::null_mut__ {
    v40 = v33 as i64 * 0x28;
    v50 = v74;
// label_105e363d0:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v40,8);
  }
// label_105e363d8:
  v40 = *v23;
  *v23 = v40 + -1;
  LORelease();
  if v40 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&mut v23);
    return;
  }
  return;
}
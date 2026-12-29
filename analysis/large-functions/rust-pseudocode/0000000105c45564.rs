// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105c45564
// Symbol: __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20record_seal_metadataB7_
// Demangled: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>::record_seal_metadata

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20record_seal_metadataB7_(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: i64) -> u64 // early-return
{
  let mut v1: *mut [u8; 16]; // stack - 0xbc8 | stack - 0xc60 | x20 | x21
  let mut v2: u32; // stack - 0xe0 | w21 | w22
  let mut v3: u8; // stack - 0xc14 | w19 | w23
  let mut v4: u8; // stack - 0x38f | stack - 0xc18 | w14 | w20 | w8
  let mut v5: u8; // stack - 0x2ef | stack - 0x467 | stack - 0xaf | w19 | w20
  let mut v6: u8; // w27
  let mut v7: u8; // w24
  let mut v8: u8; // stack - 0x2ef | stack - 0x38f | stack - 0x430 | stack - 0x49f | stack - 0xc34 | w0 | w20 | w21
  let mut v9: [u8; 16]; // q0 | q2 | q3 | stack - 0x310 | stack - 0x450 | stack - 0x460 | stack - 0xec
  let mut v10: [u8; 16]; // q0 | q1 | q2 | stack - 0x320 | stack - 0x3a0 | stack - 0x460 | stack - 0x466 | stack - 0x467 | stack - 0x468 | w19 | w8
  let mut v11: [u8; 16]; // q1 | stack - 0x2e0 | stack - 0x393 | stack - 0x397 | stack - 0x398 | stack - 0x39f | stack - 0x3a0 | w13
  let mut v12: [u8; 8]; // d0 | q0 | stack - 0x4a0 | stack - 0xe7 | stack - 0xe8 | stack - 0xec | stack - 0xf0 | w20 | w21 | w27
  let mut v13: [u8; 16]; // q1 | stack - 0x488 | stack - 0x490 | stack - 0xd4 | stack - 0xd8 | stack - 0xdc | stack - 0xe0 | x11 | x8
  let mut v14: [u8; 7]; // tmp
  let mut v15: [u8; 16]; // q0 | stack - 0xc4 | stack - 0xc8 | stack - 0xcc | stack - 0xd0
  let mut v16: [u8; 16]; // q0 | q1 | stack - 0x294 | stack - 0x2e0 | stack - 0x3b0 | stack - 0x470 | stack - 0x480 | stack - 0xb0 | stack - 0xf0 | x1:x0
  let mut v17: u64; // q0 | ram 0x106fe71f8 | stack - 0xc68
  let mut v18: u32; // stack - 0xd8
  let mut v19: *mut u8; // stack - 0xbd8 | x9
  let mut v20: u64; // d0 | stack - 0x2f0 | stack - 0x390 | stack - 0x3b0 | stack - 0x3f0 | stack - 0xf0 | w20 | w21 | w8 | x8 | x9
  let mut v21: u8; // stack - 0x2e8 | stack - 0x3a8 | w9
  let mut v22: u64; // stack - 0xbf0 | x8
  let mut v23: u32; // stack - 0xec | stack - 0xf0
  let mut v24: *mut u64; // stack - 0x490 | stack - 0x4b8 | x19 | x8
  let mut v25: u64; // d0 | stack - 0x350 | stack - 0x3b0 | x11 | x9
  let mut v26: *mut [u8; 16]; // stack - 0x498 | stack - 0x4a0 | stack - 0x4b0 | x9
  let mut v27: u64; // q0 | stack - 0x460
  let mut v28: u64; // q0 | stack - 0x2e8 | stack - 0x388
  let mut v29: [u8; 16]; // d0 | q0 | stack - 0x2b8 | stack - 0x3f0 | stack - 0x4a0 | w19 | w8
  let mut v30: [u8; 16]; // q0 | stack - 0xc10 | stack - 0xc20 | w8 | x8 | x9
  let mut v31: u64; // q0 | stack - 0x428
  let mut v32: u64; // d0 | stack - 0x2b8 | stack - 0x430 | stack - 0x468 | w20
  let mut v33: [u8; 16]; // d1 | q0 | q1 | stack - 0x4a0 | stack - 0xb0 | w19 | w8
  let mut v34: [u8; 7]; // stack - 0x2e7 | stack - 0x3a7
  let mut v35: u8; // stack - 0x2e8 | stack - 0xe8 | w8
  let mut v36: [u64; 17]; // stack - 0x178
  let mut v37: [u64; 225]; // stack - 0xbc0 | w8
  let mut v38: bool; // tmpzr | zr
  let mut v39: i32; // w0 | w8
  let mut v40: *mut u64; // stack - 0x4a8 | stack - 0xc40 | x0 | x10 | x19 | x20 | x23 | x8
  let mut v41: u64; // q0 | stack - 0x338 | x0
  let mut v42: *mut u64; // x0
  let mut v43: u64; // d0 | ram 0x106fe71f0 | stack - 0xc70 | x0 | x19
  let mut v44: u64; // d0 | q0 | stack - 0x2f0 | stack - 0xbe0 | stack - 0xe8 | x0 | x1 | x23 | x28 | x8
  let mut v45: *mut [u8; 16]; // x1
  let mut v46: u32; // stack - 0xc34 | w8
  let mut v47: u32; // w8
  let mut v48: i64; // q0 | stack - 0x338 | stack - 0xbd0 | x22 | x8 | x9
  let mut v49: *mut i64; // stack - 0x188 | x11 | x8
  let mut v50: *mut u64; // x8 | x9
  let mut v51: *mut u8; // stack - 0x2e8 | stack - 0xd0 | x8
  let mut v52: *mut u64; // stack - 0x490 | stack - 0x4b8 | stack - 0xc40 | x10 | x19 | x23 | x8
  let mut v53: *mut [u8; 16]; // stack - 0xc58 | x10
  let mut v54: *mut u64; // stack - 0xc40 | x0 | x19 | x23 | x8
  let mut v55: *mut [u8; 16]; // stack - 0x4b0 | stack - 0xbc8 | stack - 0xbe8 | stack - 0xc20 | stack - 0xc60 | x2 | x20 | x21 | x25 | x8
  let mut v56: *mut u8; // x21
  let mut v57: u8; // stack - 0x3ef | stack - 0x467 | stack - 0x49f | stack - 0x4a0 | w19 | w21 | w22 | w27
  let mut v58: u64; // d0 | q1 | stack - 0x2f0 | stack - 0x338 | stack - 0x430 | stack - 0x468 | stack - 0xf0 | x0 | x2 | x23 | x8 | x9
  let mut v59: i64; // x11 | x23 | x9
  let mut v60: *mut (); // stack - 0xc28 | x0 | x24
  let mut v61: *mut [u8; 16]; // stack - 0xc20 | x2 | x25 | x8
  let mut v62: *mut [u8; 16]; // stack - 0xbe8 | stack - 0xc78 | x26
  let mut v63: u64; // x27
  let mut v64: u8; // w28
  let mut v65: u64; // d0 | q0 | stack - 0x310 | stack - 0x338 | stack - 0xe0
  let mut v66: u64; // d0 | q0 | stack - 0x330 | stack - 0xd8
  let mut v67: u64; // q0 | stack - 0x308
  let mut v68: u64; // q0 | q1 | stack - 0x318
  let mut v69: u64; // q1 | stack - 0x338 | stack - 0xc10 | stack - 0xc20 | x8 | x9
  let mut v70: *mut [u8; 16]; // stack - 0xc78 | x0
  let mut v71: [u8; 16]; // q1 | stack - 0xc00
  let mut v72: *mut [u8; 16]; // stack - 0xbe8 | x10 | x26 | x8
  let mut v73: u64; // stack - 0xbe0 | x23 | x28 | x8
  let mut v74: *mut *const (); // stack - 0xbd0
  let mut v75: *mut [u8; 16]; // stack - 0xbc8 | stack - 0xc60 | x20 | x21
  let mut v76: *mut [u8; 16]; // stack - 0x498 | stack - 0x4a0 | stack - 0x4b0 | stack - 0xc78 | x0 | x8 | x9
  let mut v77: *mut u64; // stack - 0x4a8 | x10 | x20 | x8
  let mut v78: [u8; 16]; // d0 | q0 | q2 | stack - 0x480 | stack - 0xcc | stack - 0xd0 | x8
  let mut v79: u64; // stack - 0x2c0 | stack - 0x470 | x8
  let mut v80: u8; // stack - 0x468 | w8
  let mut v81: u8; // stack - 0x467 | w19
  let mut v82: [u8; 6]; // stack - 0x466
  let mut v83: u64; // d0 | d1 | stack - 0x458 | stack - 0xdc
  let mut v84: u64; // q0 | q1 | stack - 0x450 | stack - 0xd4
  let mut v85: u64; // d0 | d2 | stack - 0x448 | stack - 0xcc
  let mut v86: u64; // q0 | q2 | stack - 0x440 | stack - 0xc4
  let mut v87: u64; // stack - 0x438 | x8
  let mut v88: [u8; 16]; // q1 | stack - 0x2a8 | stack - 0x420 | stack - 0x458
  let mut v89: [u8; 16]; // q0 | q2 | stack - 0x410 | stack - 0x448
  let mut v90: u64; // stack - 0x400 | x8
  let mut v91: [u8; 16]; // d1 | q1 | stack - 0x2e0 | stack - 0x3e0 | stack - 0x490
  let mut v92: [u8; 16]; // q0 | q2 | stack - 0x3d0 | stack - 0x480
  let mut v93: u64; // stack - 0x2c0 | stack - 0x3c0 | stack - 0x470 | x8
  let mut v94: u64; // d0 | stack - 0x3b0 | x9
  let mut v95: u8; // stack - 0x3a8 | w9
  let mut v96: [u8; 7]; // stack - 0x3a7
  let mut v97: u8; // stack - 0x3a0
  let mut v98: [u8; 7]; // stack - 0x39f
  let mut v99: u8; // stack - 0x398
  let mut v100: i32; // stack - 0x397 | w13
  let mut v101: [u8; 3]; // stack - 0x393
  let mut v102: u64; // d0 | stack - 0x390 | w20 | w8 | w9
  let mut v103: u64; // d1 | stack - 0x380
  let mut v104: u64; // q1 | stack - 0x378
  let mut v105: [u8; 16]; // q0 | stack - 0x370
  let mut v106: u64; // stack - 0x2c0 | stack - 0x360 | x8
  let mut v107: u8; // stack - 0x348 | stack - 0x3a8 | w11 | w9
  let mut v108: [u8; 7]; // stack - 0x347 | stack - 0x3a7
  let mut v109: u8; // stack - 0x340 | stack - 0x3a0
  let mut v110: [u8; 7]; // stack - 0x33f | stack - 0x39f
  let mut v111: u8; // stack - 0x338 | stack - 0x398
  let mut v112: i32; // stack - 0x337 | stack - 0x397 | w13 | w14
  let mut v113: [u8; 3]; // stack - 0x333 | stack - 0x393
  let mut v114: [u8; 16]; // q0 | stack - 0x330 | w11 | x11
  let mut v115: i64; // d0 | d1 | stack - 0x320 | x11
  let mut v116: u8; // stack - 0x318 | w11
  let mut v117: [u8; 7]; // stack - 0x317
  let mut v118: u8; // stack - 0x310
  let mut v119: [u8; 7]; // stack - 0x30f
  let mut v120: u8; // stack - 0x308
  let mut v121: i32; // stack - 0x307 | w15
  let mut v122: [u8; 3]; // stack - 0x303
  let mut v123: [u8; 16]; // q3 | stack - 0x300 | w11 | x10
  let mut v124: u8; // stack - 0x2e0 | stack - 0x3a0
  let mut v125: [u8; 7]; // stack - 0x2df | stack - 0x39f
  let mut v126: u8; // stack - 0x2d8 | stack - 0x398
  let mut v127: [u8; 7]; // stack - 0x2d7
  let mut v128: [u8; 16]; // d0 | q0 | q2 | stack - 0x2d0 | stack - 0x370 | stack - 0x3d0 | stack - 0x480 | stack - 0x4a0
  let mut v129: [u8; 16]; // d0 | q0 | q1 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x360 | stack - 0x3c0 | stack - 0x3f0 | stack - 0x430 | stack - 0x470 | stack - 0x490 | x8
  let mut v130: u64; // d0 | q0 | stack - 0x2b0 | stack - 0x3e8 | stack - 0x428 | stack - 0x480
  let mut v131: u64; // d1 | q0 | stack - 0x2a8 | stack - 0x3e0 | stack - 0x478
  let mut v132: u64; // q1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x3d8 | stack - 0x470 | x8 | x9
  let mut v133: [u8; 16]; // q0 | q2 | stack - 0x298 | stack - 0x3d0 | stack - 0x410 | stack - 0x480
  let mut v134: u64; // stack - 0x288 | stack - 0x2c0 | stack - 0x3c0 | stack - 0x400 | stack - 0x470 | x8
  let mut v135: u8; // stack - 0x278
  let mut v136: u8; // stack - 0x218
  let mut v137: *mut i64; // stack - 0x188 | x11 | x28
  let mut v138: u32; // stack - 0x180 | w9
  let mut v139: [u8; 7]; // stack - 0x2e7 | stack - 0xe7
  let mut v140: u32; // stack - 0xe0
  let mut v141: u32; // stack - 0xdc
  let mut v142: u32; // stack - 0xd8
  let mut v143: u32; // stack - 0xd4
  let mut v144: u32; // stack - 0xd0
  let mut v145: u32; // stack - 0xcc
  let mut v146: u32; // stack - 0xc8
  let mut v147: u32; // stack - 0xc4
  let mut v148: u32; // stack - 0xc0
  let mut v149: u64; // q1 | stack - 0x438 | stack - 0xbc | x8
  let mut v150: [u8; 16]; // q0 | q1 | stack - 0x490 | stack - 0xa0
  let mut v151: [u8; 16]; // q0 | stack - 0x90
  let mut v152: u64; // stack - 0x80 | x8
  
  v17 = dat_106fe71f8;
  v43 = dat_106fe71f0;
  if a3 != 0 {
    v53 = &mut a2[a3 * 7];
    v1 = (a0 as i64 + 200) as *mut [u8; 16];
    loop {
      v57 = 1;
      v30._0_16_ = *a1;
      v71._0_16_ = a1[1];
      v52 = &mut a2[3][8] as *mut u64;
      v3 = *(v52 as *mut u8);
      v58 = v3 as u64;
      v4 = (*a2)[0];
      if v4 == b'\0' {
        if v3 == 0 {
          /* kuna: unstructured goto to label_105c455f8 */ panic!("kuna: unstructured goto to label_105c455f8");
        }
// label_105c45644:
        v22 = 0;
        v72 = 0x8 as *mut [u8; 16];
        v73 = 0;
        v48 = *((a0 as i64 + 0xe8) as *mut i64);
        if *((a0 as i64 + 0xd0) as *mut i64) != 0 { // branch-flip
          if v48 == 0 {
            v19 = core::ptr::null_mut__;
            v48 = a0 as i64 + 0xd0;
            /* kuna: unstructured goto to label_105c45670 */ panic!("kuna: unstructured goto to label_105c45670");
          }
// label_105c46c24:
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105c46c3c:
          v16._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
          v44 = SUB168(v16._0_16_,8);
          v58 = SUB168(v16._0_16_,0);
// label_105c46c54:
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v58,v44,0x1099301d0);
// label_105c46c60:
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
        }
        else {
          v19 = 0x1 as *mut u8;
          if v48 == 0 {
            v19 = 0x2 as *mut u8;
          }
// label_105c45670:
          v37[0]._0_4_ = 0;
          v128._0_16_ = *a2;
          v129._0_16_ = a2[1];
          v131 = SUB168(a2[2],8);
          v130 = SUB168(a2[2],0);
          v132 = *(a2[3] as *mut u64);
          v20 = 0;
          v21 = 1;
          v126 = 0;
          v125 = 0;
          v124 = 0;
          v34 = 0;
          v16._12_4_ = 0;
          v16._0_12_ = v133._4_12_;
          v133._0_16_ = v16._0_16_ << 0x20;
          v74 = v48 as *mut *const ();
          v75 = v1;
          __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB19_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB17_17SealedIntervalKeyB1X_EENtNtB8_9allocator12ArcAllocatorE17seek_forward_withB2W_DINtB17_19SealedBoundaryOrderB1X_EEL_EB19_(&mut v19,&mut v20,0,a0,0x1099310b8);
          v40 = __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB7_9allocator12ArcAllocatorE9prev_itemB18_(&mut v19) as *mut u64;
          v55 = v1;
          if v40 != core::ptr::null_mut__ {
            v44 = v40[0xc];
            v16._0_16_ = *(&mut v40[0xe] as *mut [u8; 16]);
            v34 = (v40[0xd] >> 8) as [u8; 7];
            v21 = v40[0xd] as u8;
            v127 = SUB167(v16._0_16_,9);
            v126 = SUB161(v16._0_16_,8);
            v125 = SUB167(v16._0_16_,1);
            v124 = SUB161(v16._0_16_,0);
            v128._0_16_ = *(&mut v40[0x10] as *mut [u8; 16]);
            v129._0_8_ = v40[0x12];
            v20._0_1_ = v44 as u8;
            if v20 as u8 != 0x2 {
              v20 = v44;
              if v20 as u8 != 0x1 { // branch-flip
                if v4 != b'\0' {
                  /* kuna: unstructured goto to label_105c457c0 */ panic!("kuna: unstructured goto to label_105c457c0");
                }
              }
              else if v4 != b'\0' {
                v20._1_1_ = (v44 >> 8) as u8;
                v8 = v20._1_1_;
                v5 = (*a2)[1];
                v55 = (v5 as u64) as *mut [u8; 16];
                v41 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v21,&mut (*a2)[8]);
                v54 = v40;
                v44 = v20;
                if v41 & 0xff != 0 { // branch-flip
                  if v41 as u32 & 0xff == 0xfe {
                    /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                  }
                  if b'\0' > (v41 as u8) {
                    /* kuna: unstructured goto to label_105c457c0 */ panic!("kuna: unstructured goto to label_105c457c0");
                  }
                }
                else if v8 != b'\0' {
                  if v5 & 1 == 0 {
                    /* kuna: unstructured goto to label_105c457c0 */ panic!("kuna: unstructured goto to label_105c457c0");
                  }
                }
              }
            }
            v20 = v44;
            v44 = v73;
            v5 = *(&mut v40[4] as *mut u8);
            if v5 == 1 {
              v20 = v40[6];
              v34 = (v40[7] >> 8) as [u8; 7];
              v21 = v40[7] as u8;
              v125 = (v40[8] >> 8) as [u8; 7];
              v124 = v40[8] as u8;
              v127 = (v40[9] >> 8) as [u8; 7];
              v126 = v40[9] as u8;
              v57 = *(&mut v40[10] as *mut u8);
              v58 = v40[5];
              v62 = (*((v40 as i64 + 0x21) as *mut u8) as u64) as *mut [u8; 16];
            }
            v6 = *(&mut v40[0xc] as *mut u8);
            v63 = v6 as u64;
            v60 = a0;
            v55 = a2;
            if v6 == 1 {
              v12._0_16_ = *(&mut v40[0xe] as *mut [u8; 16]);
              v13._0_16_ = *(&mut v40[0x10] as *mut [u8; 16]);
              v54 = (*(&mut v40[0x12] as *mut u8) as u64) as *mut u64;
              v60 = v40[0xd] as *mut ();
              v55 = (*((v40 as i64 + 0x61) as *mut u8) as u64) as *mut [u8; 16];
            }
            v2 = *(&mut v40[0xb] as *mut u32);
            v25 = *v40;
            v108 = (v40[1] >> 8) as [u8; 7];
            v107 = v40[1] as u8;
            v41 = v40[3];
            v110 = (v40[2] >> 8) as [u8; 7];
            v109 = v40[2] as u8;
            v113 = (v41 >> 0x28) as [u8; 3];
            v112 = (v41 >> 8) as i32;
            v111 = v41 as u8;
            v23._4_4_ = (v20 >> 0x20) as u32;
            v23._0_4_ = v20 as u32;
            v139 = v34;
            v35 = v21;
            v141 = ((v125 as [u8; 7]) >> 0x18) as u32;
            v140 = CONCAT71(v125,v124) as u32;
            v143 = ((v127 as [u8; 7]) >> 0x18) as u32;
            v142 = CONCAT71(v127,v126) as u32;
            v33._0_16_ = v12._0_16_;
            v150._0_16_ = v13._0_16_;
            if v73 == v22 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v22);
            }
            v40 = (v72 as i64 + v44 * 0x98) as *mut u64;
            *v40 = v25;
            v40[1] = CONCAT71(v108,v107);
            v40[2] = CONCAT71(v110,v109);
            v40[3] = CONCAT35(v113,CONCAT41(v112,v111));
            *(&mut v40[4] as *mut u8) = v5;
            *((v40 as i64 + 0x21) as *mut u8) = v62 as u8;
            v40[5] = v58;
            v40[6] = CONCAT44(v23._4_4_,v23 as u32);
            v40[7] = CONCAT71(v139,v35);
            v40[8] = CONCAT44(v141,v140);
            v40[9] = CONCAT44(v143,v142);
            *(&mut v40[10] as *mut u8) = v57;
            *(&mut v40[0xb] as *mut u32) = v2;
            *(&mut v40[0xc] as *mut u8) = v6;
            *((v40 as i64 + 0x61) as *mut u8) = v55 as u8;
            v40[0xd] = v60 as u64;
            v40[0xe] = v33._0_8_;
            v40[0xf] = v33._8_8_;
            *(&mut v40[0x10] as *mut [u8; 16]) = v150._0_16_;
            *(&mut v40[0x12] as *mut u8) = v54 as u8;
            v73 = v44 + 1;
            v55 = (v5 as u64) as *mut [u8; 16];
          }
// label_105c457c0:
          if v37[0] as u32 != 0 {
// label_105c45904:
            v64 = SUB81(&mut v23,0);
            v56 = v12;
            v49 = *((v37 as i64 + ((v37[0] as u32) as u64 * 0xe + -1) * 2 * 4) as *mut *mut i64);
            if *v49 != 1 {
              /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
            }
            v58 = *((v37 as i64 + (v37[0] as u32) as u64 * 0x1c * 4) as *mut u64);
            if *(&mut v49[0x263] as *mut u32) <= v58 {
              /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
            }
            v44 = v49[v58 * 0x13 + 0x268];
            v34 = ((v49[v58 * 0x13 + 0x269] as u64) >> 8) as [u8; 7];
            v21 = v49[v58 * 0x13 + 0x269] as u8;
            v125 = ((v49[v58 * 0x13 + 0x26a] as u64) >> 8) as [u8; 7];
            v124 = v49[v58 * 0x13 + 0x26a] as u8;
            v127 = ((v49[v58 * 0x13 + 0x26b] as u64) >> 8) as [u8; 7];
            v126 = v49[v58 * 0x13 + 0x26b] as u8;
            v128._0_16_ = *(&mut v49[v58 * 0x13 + 0x26c] as *mut [u8; 16]);
            v129._0_8_ = v49[v58 * 0x13 + 0x26e];
            v20._0_1_ = v44 as u8;
            if v20 as u8 != b'\0' { // branch-flip
              v20 = v44;
              if v20 as u8 != 0x1 { // branch-flip
                if v3 != 2 {
                  /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
                }
              }
              else {
                if v3 != 1 {
                  if v3 == 2 {
                    /* kuna: unstructured goto to label_105c45978 */ panic!("kuna: unstructured goto to label_105c45978");
                  }
                  /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
                }
                v20._1_1_ = (v44 >> 8) as u8;
                v5 = v20._1_1_;
                v55 = (v20._1_1_ as u64) as *mut [u8; 16];
                v57 = a2[3][9];
                v54 = (v57 as u64) as *mut u64;
                v44 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v21,&mut a2[4]);
                if v44 & 0xff != 0 {
                  if v44 as u32 & 0xff == 0xfe {
                    /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                  }
                  v62 = ((((v44 as u8) as i32) as u32) as u64) as *mut [u8; 16];
                  if 1 <= v44 as u8 {
                    /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
                  }
                  /* kuna: unstructured goto to label_105c4598c */ panic!("kuna: unstructured goto to label_105c4598c");
                }
                if v5 != 0 {
                  v44 = v20;
                  if v57 & 1 == 0 {
                    /* kuna: unstructured goto to label_105c45978 */ panic!("kuna: unstructured goto to label_105c45978");
                  }
                  /* kuna: unstructured goto to label_105c45988 */ panic!("kuna: unstructured goto to label_105c45988");
                }
                if v57 & 1 != 0 {
                  /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
                }
              }
// label_105c45988:
              v62 = core::ptr::null_mut__;
            }
            else {
// label_105c45978:
              v20 = v44;
              v62 = 0xff as *mut [u8; 16];
            }
// label_105c4598c:
            v44 = v73;
            v8 = *(&mut v49[v58 * 0x13 + 0x268] as *mut u8);
            v61 = a2;
            if v8 == 0x1 {
              v20 = v49[v58 * 0x13 + 0x26a];
              v34 = ((v49[v58 * 0x13 + 0x26b] as u64) >> 8) as [u8; 7];
              v21 = v49[v58 * 0x13 + 0x26b] as u8;
              v125 = ((v49[v58 * 0x13 + 0x26c] as u64) >> 8) as [u8; 7];
              v124 = v49[v58 * 0x13 + 0x26c] as u8;
              v127 = ((v49[v58 * 0x13 + 0x26d] as u64) >> 8) as [u8; 7];
              v126 = v49[v58 * 0x13 + 0x26d] as u8;
              v55 = (*(&mut v49[v58 * 0x13 + 0x26e] as *mut u8) as u64) as *mut [u8; 16];
              v63 = v49[v58 * 0x13 + 0x269];
              v61 = (*((v49 as i64 + v58 * 0x98 + 0x1341) as *mut u8) as u64) as *mut [u8; 16];
            }
            v2 = *(&mut v49[v58 * 0x13 + 0x26f] as *mut u32);
            v7 = *(&mut v49[v58 * 0x13 + 0x270] as *mut u8);
            if v7 == 0x1 {
              v12._0_16_ = *(&mut v49[v58 * 0x13 + 0x272] as *mut [u8; 16]);
              v13._0_16_ = *(&mut v49[v58 * 0x13 + 0x274] as *mut [u8; 16]);
              v64 = *(&mut v49[v58 * 0x13 + 0x276] as *mut u8);
              v56 = v49[v58 * 0x13 + 0x271] as *mut u8;
              v54 = (*((v49 as i64 + v58 * 0x98 + 0x1381) as *mut u8) as u64) as *mut u64;
            }
            v25 = v49[v58 * 0x13 + 0x264];
            v108 = ((v49[v58 * 0x13 + 0x265] as u64) >> 8) as [u8; 7];
            v107 = v49[v58 * 0x13 + 0x265] as u8;
            v48 = v49[v58 * 0x13 + 0x267];
            v110 = ((v49[v58 * 0x13 + 0x266] as u64) >> 8) as [u8; 7];
            v109 = v49[v58 * 0x13 + 0x266] as u8;
            v113 = ((v48 as u64) >> 0x28) as [u8; 3];
            v112 = ((v48 as u64) >> 8) as i32;
            v111 = v48 as u8;
            v23._4_4_ = (v20 >> 0x20) as u32;
            v23._0_4_ = v20 as u32;
            v139 = v34;
            v35 = v21;
            v141 = ((v125 as [u8; 7]) >> 0x18) as u32;
            v140 = CONCAT71(v125,v124) as u32;
            v143 = ((v127 as [u8; 7]) >> 0x18) as u32;
            v142 = CONCAT71(v127,v126) as u32;
            v33._0_16_ = v12._0_16_;
            v150._0_16_ = v13._0_16_;
            if v73 == v22 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v22);
            }
            v40 = (v72 as i64 + v44 * 0x98) as *mut u64;
            *v40 = v25;
            v40[1] = CONCAT71(v108,v107);
            v40[2] = CONCAT71(v110,v109);
            v40[3] = CONCAT35(v113,CONCAT41(v112,v111));
            *(&mut v40[4] as *mut u8) = v8;
            *((v40 as i64 + 0x21) as *mut u8) = v61 as u8;
            v40[5] = v63;
            v40[6] = CONCAT44(v23._4_4_,v23 as u32);
            v40[7] = CONCAT71(v139,v35);
            v40[8] = CONCAT44(v141,v140);
            v40[9] = CONCAT44(v143,v142);
            *(&mut v40[10] as *mut u8) = v55 as u8;
            *(&mut v40[0xb] as *mut u32) = v2;
            *(&mut v40[0xc] as *mut u8) = v7;
            *((v40 as i64 + 0x61) as *mut u8) = v54 as u8;
            v40[0xd] = v56 as u64;
            *(&mut v40[0xe] as *mut [u8; 16]) = v33._0_16_;
            *(&mut v40[0x10] as *mut [u8; 16]) = v150._0_16_;
            *(&mut v40[0x12] as *mut u8) = v64;
            v73 = v44 + 1;
            if (v62 as u64 & 0xff == 0 || (__RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB7_9allocator12ArcAllocatorE4nextB18_(&mut v19), v37[0] as u32 == 0)) {
              /* kuna: unstructured goto to label_105c46978 */ panic!("kuna: unstructured goto to label_105c46978");
            }
            /* kuna: unstructured goto to label_105c45904 */ panic!("kuna: unstructured goto to label_105c45904");
          }
// label_105c46978:
          if v73 > 0xd79435e50d7941 {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v70);
            a1 = v45;
            break;
          }
          v54 = (v73 + 2) as *mut u64;
          v62 = (v54 as i64 * 0x98) as *mut [u8; 16];
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v62,8) as *mut [u8; 16];
          if v70 != core::ptr::null_mut__ {
            v24 = v54;
            v76 = v70;
            v77 = core::ptr::null_mut__;
            v102 = *(*a2 as *mut u64);
            v28 = *(&mut (*a2)[8] as *mut u64);
            v103 = *(a2[1] as *mut u64);
            v104 = *(&mut a2[1][8] as *mut u64);
            v105._0_16_ = a2[2];
            v106 = *(a2[3] as *mut u64);
            if v73 != 0 {
              v48 = v73 * 0x98;
              v69 = v30._0_8_;
              v46 = v30[8] as u32;
              v62 = v72;
// label_105c45c28:
              v12._0_16_ = v62[2];
              v13._0_16_ = v62[3];
              v78._0_16_ = v62[4];
              v79 = *(v62[5] as *mut u64);
              v32 = *(v62[6] as *mut u64);
              v82 = (v32 >> 0x10) as [u8; 6];
              v81 = (v32 >> 8) as u8;
              v80 = v32 as u8;
              v27 = *(&mut v62[6][8] as *mut u64);
              v88._0_16_ = v62[7];
              v84 = SUB168(v88._0_16_,8);
              v83 = SUB168(v88._0_16_,0);
              v89._0_16_ = v62[8];
              v86 = SUB168(v89._0_16_,8);
              v85 = SUB168(v89._0_16_,0);
              v87 = *(v62[9] as *mut u64);
              v90 = *(v62[9] as *mut u64);
              v31 = *(&mut v62[6][8] as *mut u64);
              v44 = *(v62[6] as *mut u64);
              v20 = v44;
              v58 = v20;
              v34 = ((*(&mut v62[6][8] as *mut u64) as u64) >> 8) as [u8; 7];
              v21 = *(&mut v62[6][8] as *mut u64) as u8;
              v125 = ((*(v62[7] as *mut u64) as u64) >> 8) as [u8; 7];
              v124 = *(v62[7] as *mut u64) as u8;
              v127 = ((*(&mut v62[7][8] as *mut u64) as u64) >> 8) as [u8; 7];
              v126 = *(&mut v62[7][8] as *mut u64) as u8;
              v128._0_16_ = v62[8];
              v129._0_8_ = *(v62[9] as *mut u64);
              v20._0_1_ = v44 as u8;
              if v20 as u8 != b'\0' { // branch-flip
                v20 = v58;
                if v20 as u8 != 0x1 { // branch-flip
                  if v4 == 0x2 {
                    /* kuna: unstructured goto to label_105c45cfc */ panic!("kuna: unstructured goto to label_105c45cfc");
                  }
                }
                else if v4 != b'\0' {
                  if v4 == 0x2 {
                    /* kuna: unstructured goto to label_105c45cfc */ panic!("kuna: unstructured goto to label_105c45cfc");
                  }
                  v57 = (*a2)[1];
                  v54 = (v57 as u64) as *mut u64;
                  v41 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v21,&mut (*a2)[8]);
                  v58 = v20;
                  if v41 & 0xff != 0 { // branch-flip
                    if v41 as u32 & 0xff == 0xfe {
                      /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                    }
                    if b'\0' >= (v41 as u8) {
                      /* kuna: unstructured goto to label_105c45cfc */ panic!("kuna: unstructured goto to label_105c45cfc");
                    }
                  }
                  else if (v44 & 0x100 != 0 || (v57 == 0)) {
                    /* kuna: unstructured goto to label_105c45cfc */ panic!("kuna: unstructured goto to label_105c45cfc");
                  }
                }
                v29._0_16_ = v12._0_16_;
                v91._0_16_ = v13._0_16_;
                v92._0_16_ = v78._0_16_;
                v93 = v79;
                v57 = v12[0];
                v63 = v12[0] as u64;
                if v12[0] != 2 {
                  if v12[0] != 1 { // branch-flip
                    if v3 != 0 {
                      if v4 != b'\0' {
                        v25 = *(*v62 as *mut u64);
                        v108 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 8) as [u8; 7];
                        v107 = *(&mut (*v62)[8] as *mut u64) as u8;
                        v65 = *(&mut v62[1][8] as *mut u64);
                        v110 = ((*(v62[1] as *mut u64) as u64) >> 8) as [u8; 7];
                        v109 = *(v62[1] as *mut u64) as u8;
                        v113 = ((v65 as u64) >> 0x28) as [u8; 3];
                        v112 = ((v65 as u64) >> 8) as i32;
                        v111 = v65 as u8;
                        v20 = v12._0_8_ as u64;
                        v34 = SUB167(v12._0_16_,9);
                        v21 = SUB161(v12._0_16_,8);
                        v125 = SUB167(v13._0_16_,1);
                        v124 = SUB161(v13._0_16_,0);
                        v127 = SUB167(v13._0_16_,9);
                        v126 = SUB161(v13._0_16_,8);
                        v128._0_16_ = v78._0_16_;
                        v130 = *(&mut (*a2)[8] as *mut u64);
                        v129._8_8_ = *(*a2 as *mut u64);
                        v129._0_8_ = v79;
                        v132 = SUB168(a2[1],8);
                        v131 = SUB168(a2[1],0);
                        v133._0_16_ = a2[2];
                        v134 = *(a2[3] as *mut u64);
                        __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,&mut v25,&mut v20);
                        /* kuna: unstructured goto to label_105c45ec4 */ panic!("kuna: unstructured goto to label_105c45ec4");
                      }
                      /* kuna: unstructured goto to label_105c45ee0 */ panic!("kuna: unstructured goto to label_105c45ee0");
                    }
                  }
                  else if v3 != 0 {
                    if v3 == 2 {
// label_105c45e20:
                      if v4 == b'\0' {
                        /* kuna: unstructured goto to label_105c45ee0 */ panic!("kuna: unstructured goto to label_105c45ee0");
                      }
                      v8 = v12[1];
                      v57 = (*a2)[1];
                      v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v26,&mut (*a2)[8]);
                      if v58 & 0xff != 0 { // branch-flip
                        if v58 as u32 & 0xff == 0xfe {
                          /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                        }
                        if (v58 as u8) <= 0xff {
// label_105c462ac:
                          v25 = *(*v62 as *mut u64);
                          v108 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 8) as [u8; 7];
                          v107 = *(&mut (*v62)[8] as *mut u64) as u8;
                          v65 = *(&mut v62[1][8] as *mut u64);
                          v110 = ((*(v62[1] as *mut u64) as u64) >> 8) as [u8; 7];
                          v109 = *(v62[1] as *mut u64) as u8;
                          v113 = ((v65 as u64) >> 0x28) as [u8; 3];
                          v112 = ((v65 as u64) >> 8) as i32;
                          v111 = v65 as u8;
                          v20 = v12._0_8_ as u64;
                          v34 = SUB167(v12._0_16_,9);
                          v21 = SUB161(v12._0_16_,8);
                          v125 = SUB167(v13._0_16_,1);
                          v124 = SUB161(v13._0_16_,0);
                          v127 = SUB167(v13._0_16_,9);
                          v126 = SUB161(v13._0_16_,8);
                          v128._0_16_ = v78._0_16_;
                          v130 = *(&mut (*a2)[8] as *mut u64);
                          v129._8_8_ = *(*a2 as *mut u64);
                          v129._0_8_ = v79;
                          v132 = SUB168(a2[1],8);
                          v131 = SUB168(a2[1],0);
                          v133._0_16_ = a2[2];
                          v134 = *(a2[3] as *mut u64);
                          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,&mut v25,&mut v20);
                        }
                      }
                      else if (v8 != b'\0' && (v57 & 1 == 0)) {
                        /* kuna: unstructured goto to label_105c462ac */ panic!("kuna: unstructured goto to label_105c462ac");
                      }
                      v8 = v12[1];
                      v57 = (*a2)[1];
                      v54 = (v57 as u64) as *mut u64;
                      v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v26,&mut (*a2)[8]);
                      if v58 & 0xff != 0 { // branch-flip
                        if v58 as u32 & 0xff == 0xfe {
                          /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                        }
                        if (v58 as u8) <= 0xff {
// label_105c45ec4:
                          v29._0_16_ = *a2;
                          v91._0_16_ = a2[1];
                          v92._0_16_ = a2[2];
                          v93 = *(a2[3] as *mut u64);
                        }
                      }
                      else if (v8 != b'\0' && (v57 & 1 == 0)) {
                        /* kuna: unstructured goto to label_105c45ec4 */ panic!("kuna: unstructured goto to label_105c45ec4");
                      }
// label_105c45ee0:
                      if v102 as u8 != 0x2 {
                        if v102 as u8 != 0x1 { // branch-flip
                          if v29[0] != b'\0' {
                            /* kuna: unstructured goto to label_105c45f44 */ panic!("kuna: unstructured goto to label_105c45f44");
                          }
                        }
                        else if v29[0] != b'\0' {
                          if v29[0] != 0x2 { // branch-flip
                            v8 = v102._1_1_;
                            v57 = v29[1];
                            v54 = (v29[1] as u64) as *mut u64;
                            v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v28,&mut v29[8]);
                            if v58 & 0xff != 0 { // branch-flip
                              if v58 as u32 & 0xff == 0xfe {
                                /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                              }
                              if (v58 as u8) <= 0xff {
                                /* kuna: unstructured goto to label_105c45f44 */ panic!("kuna: unstructured goto to label_105c45f44");
                              }
                            }
                            else if (v8 != b'\0' && (v57 & 1 == 0)) {
                              /* kuna: unstructured goto to label_105c45f44 */ panic!("kuna: unstructured goto to label_105c45f44");
                            }
                          }
                          else {
// label_105c45f44:
                            v130 = v29._8_8_;
                            v131 = v91._0_8_;
                            v132 = v91._8_8_;
                            v133._0_16_ = v92._0_16_;
                            v134 = v93;
                            v20 = v102;
                            v34 = (v28 >> 8) as [u8; 7];
                            v21 = v28 as u8;
                            v127 = (v104 >> 8) as [u8; 7];
                            v126 = v104 as u8;
                            v125 = (v103 >> 8) as [u8; 7];
                            v124 = v103 as u8;
                            v128._0_16_ = v105._0_16_;
                            v129._8_8_ = v29._0_8_;
                            v129._0_8_ = v106;
                            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,v30,&mut v20);
                          }
                        }
                      }
                      v58 = v32;
                      v8 = v32 as u8;
                      if v32 as u8 != b'\0' { // branch-flip
                        if v32 as u8 != 0x1 {
                          if v3 != 2 {
                            /* kuna: unstructured goto to label_105c46380 */ panic!("kuna: unstructured goto to label_105c46380");
                          }
                          /* kuna: unstructured goto to label_105c45ffc */ panic!("kuna: unstructured goto to label_105c45ffc");
                        }
                        if v3 != 1 {
                          /* kuna: unstructured goto to label_105c45ffc */ panic!("kuna: unstructured goto to label_105c45ffc");
                        }
                        v57 = a2[3][9];
                        v54 = (v57 as u64) as *mut u64;
                        v44 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v31,&mut a2[4]);
                        if v44 & 0xff != 0 { // branch-flip
                          if v44 as u32 & 0xff == 0xfe {
                            /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                          }
                          if (v44 as u8) <= b'\0' {
                            /* kuna: unstructured goto to label_105c45ffc */ panic!("kuna: unstructured goto to label_105c45ffc");
                          }
// label_105c46380:
                          v40 = v52;
                        }
                        else {
                          v40 = &mut v32;
                          if (v58 & 0x100 == 0 && (v57 != 0)) {
                            /* kuna: unstructured goto to label_105c46380 */ panic!("kuna: unstructured goto to label_105c46380");
                          }
                        }
                      }
                      else {
// label_105c45ffc:
                        v40 = &mut v32;
                      }
                      v102 = *v40;
                      v28 = v40[1];
                      v103 = v40[2];
                      v104 = v40[3];
                      v105._0_16_ = *(&mut v40[4] as *mut [u8; 16]);
                      v106 = v40[6];
                      v20 = *(*v62 as *mut u64);
                      v34 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 8) as [u8; 7];
                      v21 = *(&mut (*v62)[8] as *mut u64) as u8;
                      v125 = ((*(v62[1] as *mut u64) as u64) >> 8) as [u8; 7];
                      v124 = *(v62[1] as *mut u64) as u8;
                      v127 = ((*(&mut v62[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
                      v126 = *(&mut v62[1][8] as *mut u64) as u8;
                      v47 = 0;
                      if v20 < (v69 as u64) {
                        v47 = 0xffffffff;
                      }
                      if v20 == v69 {
                        v47 = v21 - v46;
                        if v47 == 0 {
                          v58 = 0x10;
                          if v21 == 0 {
                            v58 = 0x14;
                          }
                          v39 = memcmp(&mut v34,&mut v30[9],v58);
                          v47 = 0;
                          if v39 <= -1 {
                            v47 = 0xffffffff;
                          }
                        }
                      }
                      v50 = v30 as *mut u64;
                      if v47 & 0x80 == 0 {
                        v50 = &mut v20;
                      }
                      v58 = v50[3];
                      v25 = *v50;
                      v108 = (v50[1] >> 8) as [u8; 7];
                      v107 = v50[1] as u8;
                      v110 = (v50[2] >> 8) as [u8; 7];
                      v109 = v50[2] as u8;
                      v113 = (v58 >> 0x28) as [u8; 3];
                      v112 = (v58 >> 8) as i32;
                      v111 = v58 as u8;
                      v129._8_8_ = *v40;
                      v130 = v40[1];
                      v131 = v40[2];
                      v132 = v40[3];
                      v133._0_16_ = *(&mut v40[4] as *mut [u8; 16]);
                      v134 = v40[6];
                      v20 = v29._0_8_;
                      v34 = SUB167(v29._0_16_,9);
                      v21 = SUB161(v29._0_16_,8);
                      v127 = SUB167(v91._0_16_,9);
                      v126 = SUB161(v91._0_16_,8);
                      v125 = SUB167(v91._0_16_,1);
                      v124 = SUB161(v91._0_16_,0);
                      v128._0_16_ = v92._0_16_;
                      v129._0_8_ = v93;
                      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,&mut v25,&mut v20);
                      v58 = v32;
                      if v8 != b'\0' {
                        if v8 != 0x1 {
                          if v3 != 2 {
// label_105c45b94:
                            v25 = *(*v62 as *mut u64);
                            v108 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 8) as [u8; 7];
                            v107 = *(&mut (*v62)[8] as *mut u64) as u8;
                            v65 = *(&mut v62[1][8] as *mut u64);
                            v110 = ((*(v62[1] as *mut u64) as u64) >> 8) as [u8; 7];
                            v109 = *(v62[1] as *mut u64) as u8;
                            v113 = ((v65 as u64) >> 0x28) as [u8; 3];
                            v112 = ((v65 as u64) >> 8) as i32;
                            v111 = v65 as u8;
                            v20 = *v52;
                            v34 = ((*(a2[4] as *mut u64) as u64) >> 8) as [u8; 7];
                            v21 = *(a2[4] as *mut u64) as u8;
                            v125 = ((*(&mut a2[4][8] as *mut u64) as u64) >> 8) as [u8; 7];
                            v124 = *(&mut a2[4][8] as *mut u64) as u8;
                            v127 = ((*(a2[5] as *mut u64) as u64) >> 8) as [u8; 7];
                            v126 = *(a2[5] as *mut u64) as u8;
                            v128._0_16_ = *(&mut a2[5][8] as *mut [u8; 16]);
                            v130 = v31;
                            v129._8_8_ = v32;
                            v129._0_8_ = *(&mut a2[6][8] as *mut u64);
                            v132 = SUB168(v88._0_16_,8);
                            v131 = SUB168(v88._0_16_,0);
                            v133._0_16_ = v89._0_16_;
                            v134 = v90;
                            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,&mut v25,&mut v20);
                            v102 = *v52;
                            v28 = *(a2[4] as *mut u64);
                            v103 = *(&mut a2[4][8] as *mut u64);
                            v104 = *(a2[5] as *mut u64);
                            v105._0_16_ = *(&mut a2[5][8] as *mut [u8; 16]);
                            v106 = *(&mut a2[6][8] as *mut u64);
                            v54 = v52;
                          }
                          /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                        }
                        if v3 == 0 {
                          /* kuna: unstructured goto to label_105c45b94 */ panic!("kuna: unstructured goto to label_105c45b94");
                        }
                        if v3 != 2 {
                          v57 = a2[3][9];
                          v54 = (v57 as u64) as *mut u64;
                          v44 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v31,&mut a2[4]);
                          if v44 & 0xff != 0 { // branch-flip
                            if v44 as u32 & 0xff == 0xfe {
                              /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                            }
                            if 0x1 <= (v44 as u8) {
                              /* kuna: unstructured goto to label_105c45b94 */ panic!("kuna: unstructured goto to label_105c45b94");
                            }
                          }
                          else if (v58 & 0x100 == 0 && (v57 != 0)) {
                            /* kuna: unstructured goto to label_105c45b94 */ panic!("kuna: unstructured goto to label_105c45b94");
                          }
                        }
                      }
                      /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                    }
                    v8 = v12[1];
                    v5 = a2[3][9];
                    v54 = (v5 as u64) as *mut u64;
                    v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v26,&mut a2[4]);
                    if v58 & 0xff != 0 { // branch-flip
                      if v58 as u32 & 0xff == 0xfe {
                        /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                      }
                      if (v58 as u8) <= 0xff {
                        /* kuna: unstructured goto to label_105c45e20 */ panic!("kuna: unstructured goto to label_105c45e20");
                      }
                    }
                    else if (v8 != b'\0' && (v5 & 1 == 0)) {
                      /* kuna: unstructured goto to label_105c45e20 */ panic!("kuna: unstructured goto to label_105c45e20");
                    }
                  }
                }
                if v102 as u8 != 0x2 {
                  if v102 as u8 != 0x1 { // branch-flip
                    if v3 != 0 {
                      /* kuna: unstructured goto to label_105c46158 */ panic!("kuna: unstructured goto to label_105c46158");
                    }
                  }
                  else if v3 != 0 {
                    if v3 != 2 { // branch-flip
                      v8 = v102._1_1_;
                      v5 = a2[3][9];
                      v54 = (v5 as u64) as *mut u64;
                      v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v28,&mut a2[4]);
                      if v58 & 0xff != 0 { // branch-flip
                        if v58 as u32 & 0xff == 0xfe {
                          /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                        }
                        if (v58 as u8) <= 0xff {
                          /* kuna: unstructured goto to label_105c46158 */ panic!("kuna: unstructured goto to label_105c46158");
                        }
                      }
                      else if (v8 != b'\0' && (v5 & 1 == 0)) {
                        /* kuna: unstructured goto to label_105c46158 */ panic!("kuna: unstructured goto to label_105c46158");
                      }
                    }
                    else {
// label_105c46158:
                      v130 = *(a2[4] as *mut u64);
                      v131 = *(&mut a2[4][8] as *mut u64);
                      v132 = *(a2[5] as *mut u64);
                      v133._0_16_ = *(&mut a2[5][8] as *mut [u8; 16]);
                      v134 = *(&mut a2[6][8] as *mut u64);
                      v20 = v102;
                      v34 = (v28 >> 8) as [u8; 7];
                      v21 = v28 as u8;
                      v127 = (v104 >> 8) as [u8; 7];
                      v126 = v104 as u8;
                      v125 = (v103 >> 8) as [u8; 7];
                      v124 = v103 as u8;
                      v128._0_16_ = v105._0_16_;
                      v129._8_8_ = *v52;
                      v129._0_8_ = v106;
                      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,v30,&mut v20);
                      v102 = *v52;
                      v28 = *(a2[4] as *mut u64);
                      v103 = *(&mut a2[4][8] as *mut u64);
                      v104 = *(a2[5] as *mut u64);
                      v105._0_16_ = *(&mut a2[5][8] as *mut [u8; 16]);
                      v106 = *(&mut a2[6][8] as *mut u64);
                      v54 = v52;
                    }
                  }
                }
                v5 = v81;
                v16._0_16_ = *v62;
                v10._0_16_ = v62[1];
                v96 = SUB167(v16._0_16_,9);
                v95 = SUB161(v16._0_16_,8);
                v94 = SUB168(v16._0_16_,0);
                v101 = SUB163(v10._0_16_,0xd);
                v100 = SUB164(v10._0_16_,9);
                v99 = SUB161(v10._0_16_,8);
                v98 = SUB167(v10._0_16_,1);
                v97 = SUB161(v10._0_16_,0);
                if v57 == 2 {
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
                if v57 != 1 {
                  if v80 != b'\0' {
                    /* kuna: unstructured goto to label_105c46238 */ panic!("kuna: unstructured goto to label_105c46238");
                  }
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
                if v80 == b'\0' {
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
                if v80 != 0x2 {
                  v8 = v12[1];
                  v54 = (v81 as u64) as *mut u64;
                  v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v26,&mut v27);
                  if v58 & 0xff != 0 { // branch-flip
                    if v58 as u32 & 0xff == 0xfe {
                      /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                    }
                    if (v58 as u8) <= 0xff {
                      /* kuna: unstructured goto to label_105c46238 */ panic!("kuna: unstructured goto to label_105c46238");
                    }
                  }
                  else if (v8 != b'\0' && (v5 & 1 == 0)) {
                    /* kuna: unstructured goto to label_105c46238 */ panic!("kuna: unstructured goto to label_105c46238");
                  }
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
// label_105c46238:
                v40 = v77;
                v16._0_16_ = v33._0_16_;
                if v77 != core::ptr::null_mut__ {
                  v59 = v76 as i64 + v77 as i64 * 0x98;
                  v58 = *((v59 + -0x98) as *mut u64);
                  v44 = *((v59 + -0x90) as *mut u64);
                  v23._4_4_ = (v58 >> 0x20) as u32;
                  v23._0_4_ = v58 as u32;
                  v139 = (v44 >> 8) as [u8; 7];
                  v35 = v44 as u8;
                  v65 = *((v59 + -0x88) as *mut u64);
                  v66 = *((v59 + -0x80) as *mut u64);
                  v141 = ((v65 as u64) >> 0x20) as u32;
                  v140 = v65 as u32;
                  v2 = v140;
                  v143 = ((v66 as u64) >> 0x20) as u32;
                  v142 = v66 as u32;
                  v18 = v142;
                  if (v58 == v94 && (v35 == v95)) {
                    v140._0_1_ = v65 as u8; // branch-flip
                    v142._0_1_ = v66 as u8;
                    v14 = ((v65 as u64) >> 8) as [u8; 7];
                    if v44 & 1 != 0 {
                      if !(CONCAT17(v142 as u8,v14) != CONCAT17(v99,v98) || CONCAT17(v140 as u8,v139) != CONCAT17(v97,v96)) {
// label_105c46528:
                        v33._0_16_ = *((v59 + -0x38) as *mut [u8; 16]);
                        v16._0_16_ = v33._0_16_;
                        v150._0_16_ = *((v59 + -0x28) as *mut [u8; 16]);
                        v151._0_16_ = *((v59 + -0x18) as *mut [u8; 16]);
                        v152 = *((v59 + -8) as *mut u64);
                        v33[0] = *(*((v59 + -0x38) as *mut [u8; 16]) as *mut u64) as u8;
                        if v33[0] != 0x2 {
                          v38 = v33[0] == 0x1;
                          v140 = v2;
                          v142 = v18;
                          v33._0_16_ = v16._0_16_;
                          if !v38 {
                            /* kuna: unstructured goto to label_105c46558 */ panic!("kuna: unstructured goto to label_105c46558");
                          }
// label_105c460a8:
                          v40 = v77;
                          v16._0_16_ = v33._0_16_;
                          if v63 as i32 != 1 {
                            /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                          }
                          v5 = v33[1];
                          v54 = (v33[1] as u64) as *mut u64;
                          v57 = v12[1];
                          v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v33[8],&mut v26);
                          v16._0_16_ = v33._0_16_;
                          if v58 & 0xff != 0 { // branch-flip
                            if v58 as u32 & 0xff == 0xfe {
                              /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                            }
                          }
                          else if v5 == v57 {
                            /* kuna: unstructured goto to label_105c46648 */ panic!("kuna: unstructured goto to label_105c46648");
                          }
                        }
                      }
                    }
                    else if (CONCAT17(v140 as u8,v139) == CONCAT17(v97,v96) && CONCAT17(v142 as u8,v14) == CONCAT17(v99,v98)) && ((v66 as u64) >> 8) as i32 == v100 {
                      /* kuna: unstructured goto to label_105c46528 */ panic!("kuna: unstructured goto to label_105c46528");
                    }
                  }
                }
// label_105c4655c:
                v33._0_16_ = v16._0_16_;
                v128._0_16_ = v12._0_16_;
                v129._0_16_ = v13._0_16_;
                v130 = v78._0_8_;
                v131 = v78._8_8_;
                v132 = v79;
                v11._1_7_ = v98;
                v11[0] = v97;
                v11[8] = v99;
                v11._9_4_ = v100;
                v11._13_3_ = v101;
                v20 = v94;
                v34 = v96;
                v21 = v95;
                v127 = SUB167(v11._0_16_,9);
                v126 = v99;
                v125 = v98;
                v124 = v97;
                v149 = v87;
                v146 = ((v85 as u64) >> 0x20) as u32;
                v145 = v85 as u32;
                v148 = ((v86 as u64) >> 0x20) as u32;
                v147 = v86 as u32;
                v142 = ((v83 as u64) >> 0x20) as u32;
                v141 = v83 as u32;
                v144 = ((v84 as u64) >> 0x20) as u32;
                v143 = v84 as u32;
                v65 = CONCAT62(v82,CONCAT11(v81,v80));
                v9._8_8_ = v27;
                v9._0_8_ = v65;
                v140 = (v27 >> 0x20) as u32;
                v139 = SUB167(v9._0_16_,5);
                v35 = ((v82 as [u8; 6]) >> 0x10) as u8;
                v23._4_4_ = v65 as u32;
                if v40 == v24 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v24);
                }
                v50 = (v76 as i64 + v40 as i64 * 0x98) as *mut u64;
                v50[4] = v128._0_8_;
                v50[5] = v128._8_8_;
                v50[6] = v129._0_8_;
                v50[7] = v129._8_8_;
                v50[8] = v130;
                v50[9] = v131;
                v50[10] = v132;
                *v50 = v20;
                v50[1] = CONCAT71(v34,v21);
                v50[2] = CONCAT71(v125,v124);
                v50[3] = CONCAT71(v127,v126);
                *(&mut v50[0xb] as *mut u32) = 0;
                v15._4_4_ = v145;
                v15._0_4_ = v144;
                v15._8_4_ = v146;
                v15._12_4_ = v147;
                *((v50 as i64 + 0x5c) as *mut u64) = CONCAT44(v23._4_4_,v23 as u32);
                *((v50 as i64 + 100) as *mut u64) = CONCAT71(v139,v35);
                v50[0x11] = CONCAT44(v148,v147);
                v50[0x12] = v149;
                *((v50 as i64 + 0x7c) as *mut [u8; 16]) = v15._0_16_;
                *((v50 as i64 + 0x6c) as *mut u64) = CONCAT44(v141,v140);
                *((v50 as i64 + 0x74) as *mut u64) = CONCAT44(v143,v142);
                v77 = (v40 as i64 + 1) as *mut u64;
              }
              else {
// label_105c45cfc:
                v20 = v58;
                v57 = v81;
                v16._0_16_ = *v62;
                v10._0_16_ = v62[1];
                v96 = SUB167(v16._0_16_,9);
                v95 = SUB161(v16._0_16_,8);
                v94 = SUB168(v16._0_16_,0);
                v101 = SUB163(v10._0_16_,0xd);
                v100 = SUB164(v10._0_16_,9);
                v99 = SUB161(v10._0_16_,8);
                v98 = SUB167(v10._0_16_,1);
                v97 = SUB161(v10._0_16_,0);
                v63 = v12[0] as u64;
                if v12[0] == 2 {
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
                if v12[0] != 1 {
                  if v80 != b'\0' {
                    /* kuna: unstructured goto to label_105c45d68 */ panic!("kuna: unstructured goto to label_105c45d68");
                  }
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
                if v80 == b'\0' {
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
                if v80 != 0x2 {
                  v8 = v12[1];
                  v54 = (v81 as u64) as *mut u64;
                  v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v26,&mut v27);
                  if v58 & 0xff != 0 { // branch-flip
                    if v58 as u32 & 0xff == 0xfe {
                      /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                    }
                    if (v58 as u8) <= 0xff {
                      /* kuna: unstructured goto to label_105c45d68 */ panic!("kuna: unstructured goto to label_105c45d68");
                    }
                  }
                  else if (v8 != b'\0' && (v57 & 1 == 0)) {
                    /* kuna: unstructured goto to label_105c45d68 */ panic!("kuna: unstructured goto to label_105c45d68");
                  }
                  /* kuna: unstructured goto to label_105c45c1c */ panic!("kuna: unstructured goto to label_105c45c1c");
                }
// label_105c45d68:
                v40 = v77;
                v16._0_16_ = v33._0_16_;
                if v77 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                }
                v59 = v76 as i64 + v77 as i64 * 0x98;
                v58 = *((v59 + -0x98) as *mut u64);
                v44 = *((v59 + -0x90) as *mut u64);
                v23._4_4_ = (v58 >> 0x20) as u32;
                v23._0_4_ = v58 as u32;
                v139 = (v44 >> 8) as [u8; 7];
                v35 = v44 as u8;
                v65 = *((v59 + -0x88) as *mut u64);
                v66 = *((v59 + -0x80) as *mut u64);
                v141 = ((v65 as u64) >> 0x20) as u32;
                v140 = v65 as u32;
                v2 = v140;
                v143 = ((v66 as u64) >> 0x20) as u32;
                v142 = v66 as u32;
                v18 = v142;
                if (v58 != v94 || (v35 != v95)) {
                  /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                }
                v140._0_1_ = v65 as u8;
                v142._0_1_ = v66 as u8;
                v14 = ((v65 as u64) >> 8) as [u8; 7];
                if v44 & 1 == 0 {
                  if (CONCAT17(v140 as u8,v139) == CONCAT17(v97,v96) && CONCAT17(v142 as u8,v14) == CONCAT17(v99,v98)) && ((v66 as u64) >> 8) as i32 == v100 {
                    /* kuna: unstructured goto to label_105c46078 */ panic!("kuna: unstructured goto to label_105c46078");
                  }
                  /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                }
                if !(CONCAT17(v142 as u8,v14) == CONCAT17(v99,v98) && CONCAT17(v140 as u8,v139) == CONCAT17(v97,v96)) {
                  /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                }
// label_105c46078:
                v33._0_16_ = *((v59 + -0x38) as *mut [u8; 16]);
                v16._0_16_ = v33._0_16_;
                v150._0_16_ = *((v59 + -0x28) as *mut [u8; 16]);
                v151._0_16_ = *((v59 + -0x18) as *mut [u8; 16]);
                v152 = *((v59 + -8) as *mut u64);
                v33[0] = *(*((v59 + -0x38) as *mut [u8; 16]) as *mut u64) as u8;
                if v33[0] == 0x2 {
                  /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                }
                v38 = v33[0] != 0x1;
                v140 = v2;
                v142 = v18;
                v33._0_16_ = v16._0_16_;
                if !v38 {
                  /* kuna: unstructured goto to label_105c460a8 */ panic!("kuna: unstructured goto to label_105c460a8");
                }
// label_105c46558:
                v40 = v77;
                v16._0_16_ = v33._0_16_;
                if v63 as i32 != 0 {
                  /* kuna: unstructured goto to label_105c4655c */ panic!("kuna: unstructured goto to label_105c4655c");
                }
// label_105c46648:
                v65 = *((v59 + -0x58) as *mut u64);
                v67 = *((v59 + -0x50) as *mut u64);
                v119 = ((v65 as u64) >> 8) as [u8; 7];
                v118 = v65 as u8;
                v122 = ((v67 as u64) >> 0x28) as [u8; 3];
                v121 = ((v67 as u64) >> 8) as i32;
                v120 = v67 as u8;
                v68 = *((v59 + -0x60) as *mut u64);
                v115 = *((v59 + -0x68) as *mut i64);
                v117 = ((v68 as u64) >> 8) as [u8; 7];
                v116 = v68 as u8;
                v66 = *(*((v59 + -0x78) as *mut [u8; 16]) as *mut u64);
                v114._0_16_ = *((v59 + -0x78) as *mut [u8; 16]);
                v123._0_8_ = *((v59 + -0x48) as *mut u64);
                v25 = v94;
                v108 = v96;
                v107 = v95;
                v110 = v98;
                v109 = v97;
                v113 = v101;
                v112 = v100;
                v111 = v99;
                *((v59 + -0x98) as *mut u64) = v94;
                *((v59 + -0x90) as *mut u64) = CONCAT71(v96,v95);
                *((v59 + -0x88) as *mut u64) = CONCAT71(v98,v97);
                *((v59 + -0x80) as *mut u64) = CONCAT35(v101,CONCAT41(v100,v99));
                *((v59 + -0x58) as *mut u64) = v65;
                *((v59 + -0x50) as *mut u64) = v67;
                *((v59 + -0x48) as *mut u64) = *((v59 + -0x48) as *mut u64);
                *((v59 + -0x78) as *mut u64) = v66;
                *((v59 + -0x70) as *mut u64) = *((v59 + -0x70) as *mut u64);
                *((v59 + -0x68) as *mut i64) = *((v59 + -0x68) as *mut i64);
                *((v59 + -0x60) as *mut u64) = v68;
                *((v59 + -0x40) as *mut u32) = 0;
                v10[1] = v81;
                v10[0] = v80;
                v10._2_6_ = v82;
                v10._8_8_ = v27;
                *((v59 + -8) as *mut u64) = v87;
                *((v59 + -0x28) as *mut u64) = v83;
                *((v59 + -0x20) as *mut u64) = v84;
                *((v59 + -0x18) as *mut u64) = v85;
                *((v59 + -0x10) as *mut u64) = v86;
                *((v59 + -0x38) as *mut [u8; 16]) = v10._0_16_;
              }
// label_105c45c1c:
              v62 = &mut v62[9][8] as *mut [u8; 16];
              v48 -= 0x98;
              if v48 == 0 {
                /* kuna: unstructured goto to label_105c466c8 */ panic!("kuna: unstructured goto to label_105c466c8");
              }
              /* kuna: unstructured goto to label_105c45c28 */ panic!("kuna: unstructured goto to label_105c45c28");
            }
// label_105c466c8:
            if v102 as u8 != 0x2 {
              if v102 as u8 != 0x1 { // branch-flip
                if v3 != 0 {
                  /* kuna: unstructured goto to label_105c46728 */ panic!("kuna: unstructured goto to label_105c46728");
                }
              }
              else if v3 != 0 {
                if v3 != 2 { // branch-flip
                  v4 = v102._1_1_;
                  v3 = a2[3][9];
                  v54 = (v3 as u64) as *mut u64;
                  v58 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v28,&mut a2[4]);
                  if v58 & 0xff != 0 { // branch-flip
                    if v58 as u32 & 0xff == 0xfe {
                      /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
                    }
                    if (v58 as u8) <= 0xff {
                      /* kuna: unstructured goto to label_105c46728 */ panic!("kuna: unstructured goto to label_105c46728");
                    }
                  }
                  else if (v4 != b'\0' && (v3 & 1 == 0)) {
                    /* kuna: unstructured goto to label_105c46728 */ panic!("kuna: unstructured goto to label_105c46728");
                  }
                }
                else {
// label_105c46728:
                  v130 = *(a2[4] as *mut u64);
                  v131 = *(&mut a2[4][8] as *mut u64);
                  v132 = *(a2[5] as *mut u64);
                  v133._0_16_ = *(&mut a2[5][8] as *mut [u8; 16]);
                  v134 = *(&mut a2[6][8] as *mut u64);
                  v20 = v102;
                  v34 = (v28 >> 8) as [u8; 7];
                  v21 = v28 as u8;
                  v127 = (v104 >> 8) as [u8; 7];
                  v126 = v104 as u8;
                  v125 = (v103 >> 8) as [u8; 7];
                  v124 = v103 as u8;
                  v128._0_16_ = v105._0_16_;
                  v129._8_8_ = *v52;
                  v129._0_8_ = v106;
                  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23push_effective_seal_runB7_(a0,&mut v24,v30,&mut v20);
                }
              }
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
            if v42 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2630);
              /* kuna: unstructured goto to label_105c46c24 */ panic!("kuna: unstructured goto to label_105c46c24");
            }
            *v42 = 1;
            v42[1] = 1;
            v42[2] = v43;
            v42[3] = v17;
            *(&mut v42[4] as *mut u32) = 0;
            *(&mut v42[0x265] as *mut u32) = 0;
            v16._0_16_ = *v1;
            v139 = SUB167(v16._0_16_,9);
            v35 = SUB161(v16._0_16_,8);
            v23._4_4_ = SUB164(v16._0_16_,4);
            v23._0_4_ = SUB164(v16._0_16_,0);
            v141 = ((*((a0 as i64 + 0xd8) as *mut u64) as u64) >> 0x20) as u32;
            v140 = *((a0 as i64 + 0xd8) as *mut u64) as u32;
            v143 = ((*((a0 as i64 + 0xe0) as *mut u64) as u64) >> 0x20) as u32;
            v142 = *((a0 as i64 + 0xe0) as *mut u64) as u32;
            v51 = *((a0 as i64 + 0xe8) as *mut *mut u8);
            v145 = ((v51 as u64) >> 0x20) as u32;
            v144 = SUB84(v51,0);
            *((a0 as i64 + 200) as *mut *mut u64) = v42;
            *((a0 as i64 + 0xd0) as *mut u64) = 0;
            *((a0 as i64 + 0xe8) as *mut u64) = 0;
            if v73 != 0 { // branch-flip
              v55 = v72;
            }
            else {
              if v77 == core::ptr::null_mut__ {
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              v55 = v76;
            }
            v25 = *(*v55 as *mut u64);
            v69 = *(&mut v55[1][8] as *mut u64);
            v110 = ((*(v55[1] as *mut u64) as u64) >> 8) as [u8; 7];
            v109 = *(v55[1] as *mut u64) as u8;
            v113 = ((v69 as u64) >> 0x28) as [u8; 3];
            v112 = ((v69 as u64) >> 8) as i32;
            v111 = v69 as u8;
            v108 = ((*(&mut (*v55)[8] as *mut u64) as u64) >> 8) as [u8; 7];
            v107 = *(&mut (*v55)[8] as *mut u64) as u8;
            v114._0_16_ = v55[2];
            v10._0_16_ = v55[3];
            v9._0_16_ = v55[4];
            v123._0_16_ = v55[5];
            v122 = SUB163(v9._0_16_,0xd);
            v121 = SUB164(v9._0_16_,9);
            v120 = SUB161(v9._0_16_,8);
            v119 = SUB167(v9._0_16_,1);
            v118 = SUB161(v9._0_16_,0);
            v117 = SUB167(v10._0_16_,9);
            v116 = SUB161(v10._0_16_,8);
            v115 = SUB168(v10._0_16_,0);
            if SUB168(v16._0_16_,8) != 0 { // branch-flip
              if v51 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105c46c3c */ panic!("kuna: unstructured goto to label_105c46c3c");
              }
              v20 = 0;
              v51 = &mut v35;
            }
            else {
              v20 = 1;
              if v51 == core::ptr::null_mut__ {
                v20 = 2;
              }
            }
            v138 = 0;
            v126 = 2;
            v135 = 2;
            v136 = 0xff;
            v34 = ((v51 as u64) >> 8) as [u8; 7];
            v21 = v51 as u8;
            v137 = &mut v23;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB8_9allocator12ArcAllocatorE9seek_withB2Z_DINtB1a_19SealedBoundaryOrderB20_EEL_EB1c_(&mut v20,&mut v25,0,a0,0x1099310b8);
            if v73 != 0 {
              if v138 == 0 {
                __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8); // return-dupe
                v19 = v30; // return-dupe
                v74 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v19);
                return v43;
              }
              v48 = (v138 as u64) << 3;
              v52 = v36;
              v49 = v137;
              loop {
                v59 = *v49;
                v40 = &mut v52[1];
                v58 = *v52;
                v44 = *((v59 + 0x1328) as *mut u32) as u64;
                if *((v59 + 0x10) as *mut u32) & 1 != 0 {
                  break;
                }
                if v44 <= v58 {
                  /* kuna: unstructured goto to label_105c46c54 */ panic!("kuna: unstructured goto to label_105c46c54");
                }
                v49 = (v59 + v58 * 8 + 0x1330) as *mut i64;
                v48 -= 8;
                v52 = v40;
                if v48 == 0 {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
                  v19 = v30;
                  v74 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                  v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v19);
                  return v43;
                }
              }
              if v44 <= v58 {
// label_105c46bbc:
                v43 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_effective_seal_run_disappeared_while_replacing_itseal_start_boundary_fragment_is_missingnon_root_path_must_follow_its_parent_directorynon_root_path_has_a_basenamesplit_prefixes_are_boundedassertion_failed__new_cap____lenassertion_failed__index___lenindex_exceeds_lengthfile_tree_should_have_a_root_directorycreated_entry_path_has_no_parentnon_root_entry_path_has_no_parentnon_root_entry_path_has_no_basenamerelocated_child_inode_not_foundrelocated_child_is_not_located_under_its_parentcoalesced_inodes_must_both_be_directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x31);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEEB1u_(&mut v23);
                if v24 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v24 as i64 * 0x98,8);
                }
                if v22 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v22 * 0x98,8);
                }
                return v43;
              }
              v59 += v58 * 0x98;
              if *((v59 + 5000) as *mut i32) != v123._8_4_ {
                /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
              }
              if *((v59 + 0x1350) as *mut u8) != v114[0] {
                /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
              }
              if *((v59 + 0x1350) as *mut u8) == 0x1 {
                if ((*((v59 + 0x1380) as *mut u8) != v123[0] || (*((v59 + 0x1360) as *mut i64) != v115)) || (*((v59 + 0x1368) as *mut u8) != v116)) {
                  /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
                }
                if *((v59 + 0x1368) as *mut u8) != b'\0' { // branch-flip
                  if *((v59 + 0x1371) as *mut i64) != CONCAT17(v120,v119) || *((v59 + 0x1369) as *mut i64) != CONCAT17(v118,v117) {
                    /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
                  }
                }
                else if (*((v59 + 0x1369) as *mut i64) != CONCAT17(v118,v117) || *((v59 + 0x1371) as *mut i64) != CONCAT17(v120,v119)) || *((v59 + 0x1379) as *mut i32) != v121 {
                  /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
                }
                if (*((v59 + 0x1358) as *mut i64) != v114._8_8_ || (*((v59 + 0x1351) as *mut u8) != v114[1])) {
                  /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
                }
              }
              if (*((v59 + 0x1330) as *mut u64) != v25 || (*((v59 + 0x1338) as *mut u8) != v107)) {
                /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
              }
              if *((v59 + 0x1338) as *mut u8) != 0 { // branch-flip
                if *((v59 + 0x1341) as *mut i64) != CONCAT17(v111,v110) || *((v59 + 0x1339) as *mut i64) != CONCAT17(v109,v108) {
                  /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
                }
              }
              else if (*((v59 + 0x1339) as *mut i64) != CONCAT17(v109,v108) || *((v59 + 0x1341) as *mut i64) != CONCAT17(v111,v110)) || *((v59 + 0x1349) as *mut i32) != v112 {
                /* kuna: unstructured goto to label_105c46bbc */ panic!("kuna: unstructured goto to label_105c46bbc");
              }
              v12._0_16_ = *((v72 as i64 + v73 * 0x98 + -0x98) as *mut [u8; 16]);
              v13._0_16_ = *((v72 as i64 + v73 * 0x98 + -0x88) as *mut [u8; 16]);
              v78._0_16_ = *((v72 as i64 + v73 * 0x98 + -0x78) as *mut [u8; 16]);
              v16._0_16_ = *((v72 as i64 + v73 * 0x98 + -0x68) as *mut [u8; 16]);
              v10._0_16_ = *((v72 as i64 + v73 * 0x98 + -0x58) as *mut [u8; 16]);
              v9._0_16_ = *((v72 as i64 + v73 * 0x98 + -0x48) as *mut [u8; 16]);
              v85 = SUB168(v9._0_16_,8);
              v84 = SUB168(v9._0_16_,0);
              v83 = SUB168(v10._0_16_,8);
              v27 = SUB168(v10._0_16_,0);
              v82 = SUB166(v16._0_16_,10);
              v81 = SUB161(v16._0_16_,9);
              v80 = SUB161(v16._0_16_,8);
              v79 = SUB168(v16._0_16_,0);
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB8_9allocator12ArcAllocatorE11remove_withB2Z_EB1c_(&mut v20,v12,1,a0,0x1099310b8);
            }
            v26 = v76;
            v12._0_8_ = v76 as [u8; 8];
            v13._8_8_ = v76 as i64 + v77 as i64 * 0x98;
            v13._0_8_ = v24 as u64;
            v52 = v24;
            if v77 != core::ptr::null_mut__ {
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1b_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB19_17SealedIntervalKeyB1Z_EENtNtB7_9allocator12ArcAllocatorE20extend_with_iteratorB1b_(&mut v20,v12,0x10992d220,a0,0x1099310b8);
              v52 = v13._0_8_ as *mut u64;
            }
            if v52 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._0_8_,v52 as i64 * 0x98,8);
            }
            v16._0_16_ = v78._0_16_;
            v12._4_4_ = v23._4_4_;
            v12._0_4_ = v23 as u32;
            v12[8] = v35;
            v12._9_7_ = v139;
            v13._4_4_ = v141;
            v13._0_4_ = v140;
            v13._8_4_ = v142;
            v13._12_4_ = v143;
            v78._4_4_ = v145;
            v78._0_4_ = v144;
            v78._8_8_ = SUB168(v16._0_16_,8);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEEB1u_(a0 as i64 + 200);
            *v1 = v12._0_16_;
            *((a0 as i64 + 0xd8) as *mut [u8; 16]) = v13._0_16_;
            *((a0 as i64 + 0xe8) as *mut u64) = v78._0_8_;
            if v22 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v22 * 0x98,8);
            }
            /* kuna: unstructured goto to label_105c455f8 */ panic!("kuna: unstructured goto to label_105c455f8");
          }
        }
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v62);
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
      }
      if v4 != 0x1 {
        if v3 != 2 {
          v19 = v30;
          v74 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v19);
          return v43;
        }
        /* kuna: unstructured goto to label_105c455f8 */ panic!("kuna: unstructured goto to label_105c455f8");
      }
      if v3 != 1 {
        if v3 != 2 {
          v19 = v30;
          v74 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v19);
          return v43;
        }
        /* kuna: unstructured goto to label_105c45644 */ panic!("kuna: unstructured goto to label_105c45644");
      }
      v8 = (*a2)[1];
      v5 = a2[3][9];
      v54 = (v5 as u64) as *mut u64;
      v44 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut (*a2)[8],&mut a2[4]);
      if v44 & 0xff != 0 {
        if v44 as u32 & 0xff != 0xfe {
          if b'\0' < (v44 as u8) {
            v19 = v30;
            v74 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
            v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v19);
            return v43;
          }
          if v44 as u8 != b'\0' {
            /* kuna: unstructured goto to label_105c45644 */ panic!("kuna: unstructured goto to label_105c45644");
          }
          /* kuna: unstructured goto to label_105c455f8 */ panic!("kuna: unstructured goto to label_105c455f8");
        }
        /* kuna: unstructured goto to label_105c46c60 */ panic!("kuna: unstructured goto to label_105c46c60");
      }
      if v8 != b'\0' { // branch-flip
        if v5 & 1 == 0 {
          /* kuna: unstructured goto to label_105c45644 */ panic!("kuna: unstructured goto to label_105c45644");
        }
      }
      else if v5 & 1 != 0 {
        v19 = v30;
        v74 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v19);
        return v43;
      }
// label_105c455f8:
      a2 = &mut a2[7];
      if !(a2 != v53) {
        break;
      }
    }
  }
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23insert_observed_seal_idB7_(a0,a1);
  return 0;
}
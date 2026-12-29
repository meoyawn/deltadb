// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101b35344
// Symbol: __RNvNtCsf6Ugp14WWaS_9delta_app9workspace27synchronize_workspace_state
// Demangled: delta_app::workspace::synchronize_workspace_state

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app9workspace27synchronize_workspace_state(mut a0: u64, mut a1: *mut (), mut a2: *mut ()) -> *mut i64
{
  let mut v1: *mut u64; // x24
  let mut v2: u8; // stack - 0xcf8 | w10 | w12 | w9
  let mut v3: bool; // tmp
  let mut v4: bool; // tmp
  let mut v5: [u8; 16]; // q0 | stack - 0x12c7 | stack - 0x12c8 | stack - 0x90 | stack - 0xa0
  let mut v6: [u8; 16]; // q1 | stack - 0x12b7 | stack - 0x12b8 | stack - 0x12c0 | stack - 0x1b0
  let mut v7: [u8; 16]; // q0 | stack - 0x12a7 | stack - 0x12a8 | stack - 0x12b0 | stack - 0x1a0
  let mut v8: [u8; 16]; // q0 | q1 | stack - 0x1290 | stack - 0x12b7 | stack - 0x720 | stack - 0x90 | stack - 0xa0 | stack - 0xce7 | stack - 0xf0 | x1:x0
  let mut v9: [u8; 16]; // q1 | stack - 0x90 | stack - 0xa0 | stack - 0xc0
  let mut v10: u64; // d0 | q0 | ram 0x106fe7200 | ram 0x106fed4f8 | stack - 0x1350 | stack - 0x1368 | stack - 0x80 | stack - 0xb8
  let mut v11: u64; // stack - 0x80
  let mut v12: [u8; 8]; // stack - 0x760 | x19
  let mut v13: [u8; 8]; // stack - 0x760 | x23
  let mut v14: [u8; 8]; // stack - 0x760 | x26
  let mut v15: i64; // stack - 0x148 | x26
  let mut v16: i64; // stack - 0x1318 | stack - 0x1378 | x27 | x28 | x8 | x9
  let mut v17: [u8; 8]; // d0 | q0 | stack - 0x740 | stack - 0x760 | x1 | x10 | x19 | x23 | x24 | x26 | x8
  let mut v18: i64; // d0 | q0 | ram 0x106fed4f0 | stack - 0x1320 | stack - 0x1338 | stack - 0x1370 | stack - 0x720 | stack - 0x758 | x0 | x1 | x12 | x13 | x14 | x22 | x23 | x24 | x28 | x8
  let mut v19: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x12d0 | stack - 0x1c0 | x9
  let mut v20: i64; // d0 | stack - 0x12a0 | stack - 0xcf7 | x0 | x14 | x16 | x9
  let mut v21: i64; // stack - 0xd00 | x8 | x9
  let mut v22: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x12d0 | stack - 0x1c0 | x8
  let mut v23: *mut i64; // stack - 0xe8 | x9
  let mut v24: *mut i64; // stack - 0xc8 | x9
  let mut v25: i64; // stack - 0x100 | stack - 0xa0 | x27
  let mut v26: u64; // d0 | stack - 0xb8
  let mut v27: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x738 | stack - 0xa0 | x1 | x24 | x27
  let mut v28: i64; // stack - 0x170 | x8
  let mut v29: i64; // stack - 0x158 | x8
  let mut v30: *mut i64; // stack - 0x188
  let mut v31: *mut i64; // d0 | stack - 0x1320 | stack - 0x750 | stack - 0x758 | x0 | x13 | x26 | x27 | x8 | x9
  let mut v32: [u8; 16]; // d0 | q0 | ram 0x106fe7200 | ram 0x106fe7208 | stack - 0x1338 | stack - 0x1348 | stack - 0x1350 | stack - 0x718 | stack - 0x720 | stack - 0x758 | x0 | x1 | x14 | x28 | x8
  let mut v33: *mut i64; // stack - 0xd8 | x10 | x9
  let mut v34: *mut i64; // q0 | stack - 0x88 | x8
  let mut v35: *mut i64; // d0 | stack - 0x1300 | stack - 0x758 | x23 | x8
  let mut v36: *mut i64; // stack - 0x730 | x8
  let mut v37: *mut i64; // stack - 0x710 | x0 | x8
  let mut v38: [u8; 17]; // stack - 0x71
  let mut v39: bool; // tmpzr | w24 | zr
  let mut v40: i32; // w0
  let mut v41: *mut i64; // stack - 0x1328 | x0 | x16 | x28 | x8
  let mut v42: u64; // x1
  let mut v43: u64; // stack - 0xe0 | x1
  let mut v44: u64; // stack - 0xc0 | x8
  let mut v45: *mut i64; // d0 | ram 0x106fed4f0 | stack - 0x1328 | stack - 0x1370 | stack - 0xc8 | x0 | x16 | x28 | x8
  let mut v46: *mut u64; // x8
  let mut v47: *mut *const (); // d1 | pc | stack - 0x1340 | stack - 0x1398 | stack - 0xd0 | x1 | x10 | x11 | x8
  let mut v48: i64; // d0 | stack - 0x1308 | stack - 0x1390 | stack - 0x760 | stack - 0xd00 | x11 | x13 | x26 | x8 | x9
  let mut v49: u64; // x8
  let mut v50: *mut i64; // d0 | ram 0x106fed4f0 | stack - 0x1320 | stack - 0x1370 | stack - 0x758 | stack - 0x98 | stack - 0xf8 | x12 | x14 | x16 | x24 | x8 | x9
  let mut v51: *mut i64; // stack - 0x1320 | stack - 0x1340 | stack - 0x738 | stack - 0x748 | stack - 0x758 | x0 | x13 | x14 | x15 | x16 | x8 | x9
  let mut v52: u64; // q0 | ram 0x106fe7208 | stack - 0x1348 | stack - 0x80 | stack - 0xb0 | x10
  let mut v53: i64; // d2 | stack - 0x160 | x10 | x26
  let mut v54: *mut i64; // stack - 0x12f0 | stack - 0x1380 | stack - 0x708 | stack - 0x718 | x10 | x16 | x21 | x22
  let mut v55: i64; // q1 | stack - 0x1388 | stack - 0x760 | x11 | x12
  let mut v56: *mut i64; // stack - 0x1370 | stack - 0xd8 | x10 | x12
  let mut v57: i64; // q0 | stack - 0x100 | stack - 0x1330 | stack - 0x1338 | stack - 0xa0 | x13 | x15 | x17 | x27 | x8
  let mut v58: *mut i64; // stack - 0x12f8 | stack - 0x1340 | stack - 0x738 | stack - 0x750 | x0 | x13 | x15 | x20 | x26
  let mut v59: *mut i64; // stack - 0x12f0 | stack - 0x1320 | stack - 0x1350 | stack - 0x750 | stack - 0x758 | x0 | x13 | x21 | x22 | x26 | x8
  let mut v60: *mut [u8; 16]; // x22
  let mut v61: *mut i64; // stack - 0x1300 | stack - 0x1310 | stack - 0x1328 | stack - 0x1378 | stack - 0x758 | stack - 0xd8 | x0 | x16 | x22 | x23 | x28 | x8
  let mut v62: i64; // x1 | x22 | x23 | x27
  let mut v63: *mut i64; // stack - 0x12f8 | stack - 0x1300 | stack - 0x1310 | stack - 0x1358 | stack - 0x1378 | stack - 0x750 | stack - 0x758 | stack - 0xc8 | stack - 0xd8 | x0 | x13 | x15 | x23 | x26 | x27 | x8
  let mut v64: u32; // stack - 0x1d0 | w24
  let mut v65: *mut i64; // x24
  let mut v66: [u8; 8]; // stack - 0x740 | stack - 0x760 | stack - 0xd8 | x24
  let mut v67: *mut i64; // stack - 0x1320 | stack - 0x1338 | stack - 0x718 | stack - 0x720 | stack - 0x758 | stack - 0xcd8 | x0 | x1 | x10 | x13 | x14 | x19 | x22 | x24 | x26 | x28 | x8
  let mut v68: *mut i64; // stack - 0x12f8 | stack - 0x750 | x0 | x13 | x15 | x20 | x26 | x9
  let mut v69: u64; // stack - 0x760 | stack - 0xa8 | x27
  let mut v70: i64; // q2 | x10 | x28
  let mut v71: *mut i64; // d0 | ram 0x106fed4f0 | stack - 0x1370 | x12 | x8
  let mut v72: *mut i64; // stack - 0x12f8 | stack - 0x1310 | stack - 0x1358 | stack - 0x750 | x0 | x13 | x15 | x20 | x22 | x23 | x26 | x27 | x8
  let mut v73: i64; // stack - 0x1308 | x26 | x8
  let mut v74: *mut i64; // q0 | stack - 0x12f8 | stack - 0x750 | x26
  let mut v75: *mut i64; // d0 | stack - 0x12f0 | x21 | x22
  let mut v76: [u8; 7]; // stack - 0x12e8
  let mut v77: u8; // stack - 0x12a8 | stack - 0x12e1
  let mut v78: [u8; 7]; // stack - 0x12a7 | stack - 0x12e0
  let mut v79: u8; // stack - 0x12c8 | w8
  let mut v80: [u8; 7]; // stack - 0x12c7
  let mut v81: u64; // stack - 0x12c0 | stack - 0x90 | x8
  let mut v82: u8; // stack - 0x12b8
  let mut v83: [u8; 7]; // stack - 0x12b7
  let mut v84: u64; // stack - 0x12b0
  let mut v85: u8; // stack - 0x12a8 | stack - 0x12e1
  let mut v86: [u8; 7]; // stack - 0x12a7 | stack - 0x12e0
  let mut v87: i64; // q0 | stack - 0x1298 | stack - 0xcef | x0 | x13 | x15 | x2 | x8
  let mut v88: [u8; 15]; // stack - 0x1290
  let mut v89: u8; // stack - 0x1281 | stack - 0xcd8
  let mut v90: [u8; 7]; // stack - 0x1280 | stack - 0xcd7
  let mut v91: u64; // stack - 0x1060
  let mut v92: u8; // stack - 0xcf8 | w10 | w9
  let mut v93: [u8; 7]; // stack - 0xcf7
  let mut v94: u8; // stack - 0xcf0
  let mut v95: i64; // q0 | stack - 0x1298 | stack - 0xcef | x0 | x13 | x15 | x2
  let mut v96: i32; // stack - 0xce7 | w2 | w4
  let mut v97: [u8; 3]; // stack - 0xce3
  let mut v98: i64; // stack - 0xce0 | x12 | x14
  let mut v99: u8; // stack - 0x1281 | stack - 0xcd8
  let mut v100: [u8; 7]; // stack - 0x1280 | stack - 0xcd7
  let mut v101: u64; // stack - 0x780
  let mut v102: u64; // stack - 0x778
  let mut v103: u32; // stack - 0x770
  let mut v104: u32; // stack - 0x76c
  let mut v105: *mut i64; // q0 | stack - 0x1320 | stack - 0x1340 | stack - 0x738 | stack - 0x748 | stack - 0x758 | x0 | x13 | x15 | x8
  let mut v106: [u8; 16]; // d0 | q0 | stack - 0x738 | stack - 0x740 | stack - 0x760 | stack - 0xa0 | x1 | x24 | x8
  let mut v107: u64; // stack - 0x728 | stack - 0x90 | x8
  let mut v108: *mut i64; // stack - 0x1380 | stack - 0x708 | x10 | x16
  let mut v109: u64; // stack - 0x700
  let mut v110: u64; // stack - 0x6f8
  let mut v111: u64; // stack - 0x1e0
  let mut v112: u32; // stack - 0x1d0 | w24
  let mut v113: u32; // stack - 0x1cc
  let mut v114: u64; // q0 | stack - 0x1b8
  let mut v115: *mut i64; // stack - 0x1320 | stack - 0x180 | stack - 0x758 | x0 | x13 | x8
  let mut v116: *mut i64; // stack - 0x178 | stack - 0x750 | x26
  let mut v117: i64; // stack - 0x168 | x8
  let mut v118: i64; // stack - 0x160 | x26 | x8
  let mut v119: i64; // stack - 0x150 | x8
  let mut v120: i64; // stack - 0x148 | x26 | x8
  let mut v121: [u8; 16]; // q0 | stack - 0x140 | stack - 0xd0
  let mut v122: u64; // stack - 0x130 | stack - 0xc0 | x11 | x8
  let mut v123: [u8; 16]; // q1 | stack - 0x120 | stack - 0xf0
  let mut v124: u64; // stack - 0x110 | stack - 0xe0 | x12 | x2
  let mut v125: *mut i64; // stack - 0x98 | stack - 0xf8 | x9
  let mut v126: [u8; 8]; // d0 | q1 | stack - 0x120 | stack - 0xf0 | x1 | x8 | x9
  let mut v127: u64; // stack - 0x110 | stack - 0xe0 | x12 | x2
  let mut v128: *mut *const (); // d1 | stack - 0x1398 | stack - 0xd0 | x1 | x10 | x11
  let mut v129: u64; // stack - 0x130 | stack - 0xc0 | x11 | x8
  let mut v130: u64; // q0 | stack - 0xb0
  let mut v131: u64; // stack - 0xa8 | x9
  let mut v132: [u8; 8]; // d0 | q0 | q1 | stack - 0x90 | x1 | x2 | x8
  let mut v133: u64; // stack - 0x80 | x10
  
  v91 = 0;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCsd3o7nXBhynO_6thread8ThreadIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysB11_NtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEEE9from_iterB3M_(&mut v16,*((a1 as i64 + 0x358) as *mut i64),*((a1 as i64 + 0x358) as *mut i64) + *((a1 as i64 + 0x360) as *mut i64) * 0x5c0);
  if *((a2 as i64 + 0x360) as *mut i64) != 0 {
    v62 = *((a2 as i64 + 0x360) as *mut i64) * 0x5c0;
    v60 = (*((a2 as i64 + 0x358) as *mut i64) + 0x580) as *mut [u8; 16];
    v65 = 0x30 as *mut i64;
    loop {
      if __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a1 as i64 + 0x350,v60) != 1 {
        v48 = v73;
        v17._0_16_ = *v60;
        v31 = *(v60[1] as *mut *mut i64);
        v105 = *(&mut v60[1][8] as *mut *mut i64);
        v106._0_16_ = v60[2];
        if v73 == v16 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread8ThreadIdE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v16);
        }
        v61 = &mut v72[v48 * 6];
        *v61 = v17._0_8_ as i64;
        v61[1] = v18 as i64;
        v61[2] = v31 as i64;
        v61[3] = v105 as i64;
        *(&mut v61[4] as *mut [u8; 16]) = v106._0_16_;
        v73 = v48 + 1;
      }
      v60 = &mut v60[0x5c];
      v62 -= 0x5c0;
      if !(v62 != 0) {
        break;
      }
    }
  }
  if v73 != 0 {
    v63 = (v73 * 0x30) as *mut i64;
    v65 = 0x5c0 as *mut i64;
    v61 = v72;
    loop {
      v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a1 as i64 + 0x350,v61);
      v43 = SUB168(v8._0_16_,8);
      if SUB168(v8._0_16_,0) != 1 { // branch-flip
        v67 = core::ptr::null_mut__;
        v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a2 as i64 + 0x350,v61);
        v43 = SUB168(v8._0_16_,8);
        if SUB168(v8._0_16_,0) == 1 {
          /* kuna: unstructured goto to label_101b354c4 */ panic!("kuna: unstructured goto to label_101b354c4");
        }
// label_101b35490:
        v45 = core::ptr::null_mut__;
        if v67 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101b35498 */ panic!("kuna: unstructured goto to label_101b35498");
        }
// label_101b354dc:
        if v45 != core::ptr::null_mut__ {
// label_101b354e0:
          if *v45 != 0 || v45[1] != 0 {
            v17._0_16_ = *(&mut v45[0x9c] as *mut [u8; 16]);
            v67 = __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction19mark_history_shared(a0,v17) as *mut i64;
            if v67 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_101b35560 */ panic!("kuna: unstructured goto to label_101b35560");
            }
          }
        }
      }
      else {
        v44 = *((a1 as i64 + 0x360) as *mut u64);
        if v44 <= v43 {
          /* kuna: unstructured goto to label_101b36704 */ panic!("kuna: unstructured goto to label_101b36704");
        }
        v67 = (*((a1 as i64 + 0x358) as *mut i64) + v43 * 0x5c0) as *mut i64;
        v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a2 as i64 + 0x350,v61);
        v43 = SUB168(v8._0_16_,8);
        if SUB168(v8._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_101b35490 */ panic!("kuna: unstructured goto to label_101b35490");
        }
// label_101b354c4:
        v44 = *((a2 as i64 + 0x360) as *mut u64);
        if v44 <= v43 {
          /* kuna: unstructured goto to label_101b36704 */ panic!("kuna: unstructured goto to label_101b36704");
        }
        v45 = (*((a2 as i64 + 0x358) as *mut i64) + v43 * 0x5c0) as *mut i64;
        if v67 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101b354dc */ panic!("kuna: unstructured goto to label_101b354dc");
        }
// label_101b35498:
        if (v45 != core::ptr::null_mut__ && (*v67 == 0 && v67[1] == 0)) {
          /* kuna: unstructured goto to label_101b354e0 */ panic!("kuna: unstructured goto to label_101b354e0");
        }
      }
      v61 = &mut v61[6];
      v63 = &mut v63[-6];
      if !(v63 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(v17,a0);
  if v17._0_8_ != 0 { // branch-flip
    __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(v17,a0);
    v12 = v17._0_8_;
    v61 = v18;
    if v17._0_8_ != 0 {
      __RNvYNtNtCsf6Ugp14WWaS_9delta_app9workspace20StoredWorkspaceStateNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedB6_(v17,a1);
      v13 = v17._0_8_;
      v66 = v18 as [u8; 8];
      if v17._0_8_ != 0xffffffffffffffff { // branch-flip
        v63 = v31;
        __RNvYNtNtCsf6Ugp14WWaS_9delta_app9workspace20StoredWorkspaceStateNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedB6_(v17,a2);
        v14 = v17._0_8_;
        v67 = v18;
        if v17._0_8_ == 0xffffffffffffffff {
          if v13 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v13,1);
          }
          /* kuna: unstructured goto to label_101b366d8 */ panic!("kuna: unstructured goto to label_101b366d8");
        }
        if (v63 != v31 || (v40 = memcmp(v66 as *mut (),v18,v63 as u64), v40 != 0)) {
          if v14 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v14,1);
          }
          if v13 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v13,1);
          }
          v67 = __RNvNtCsf6Ugp14WWaS_9delta_app9workspace19write_workspace_row(v12,v61,a2) as *mut i64;
          /* kuna: unstructured goto to label_101b366d8 */ panic!("kuna: unstructured goto to label_101b366d8");
        }
        if v14 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v14,1);
        }
        if v13 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v13,1);
        }
      }
      else {
// label_101b366d8:
        if v67 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101b35560 */ panic!("kuna: unstructured goto to label_101b35560");
        }
      }
      v10 = dat_106fed4f8;
      v45 = dat_106fed4f0;
      if v73 != 0 {
        v62 = v73 * 6;
        v71 = dat_106fed4f0;
        v63 = v72;
        loop {
          v35 = *(*((v63 as i64 + 9) as *mut [u8; 16]) as *mut *mut i64);
          v74 = *((v63 as i64 + 0x11) as *mut *mut i64);
          v75 = *(*((v63 as i64 + 0x19) as *mut [u8; 16]) as *mut *mut i64);
          v76 = *((v63 as i64 + 0x21) as *mut u64) as [u8; 7];
          v8._0_16_ = *((v63 as i64 + 0x19) as *mut [u8; 16]);
          v78 = ((v63[5] as u64) >> 8) as [u8; 7];
          v77 = v63[5] as u8;
          if *(&mut v63[1] as *mut u8) == 0x2 {
            break;
          }
          v82 = ((v74 as u64) >> 0x38) as u8;
          v81 = SUB168(*((v63 as i64 + 9) as *mut [u8; 16]),7);
          v80 = SUB87(v35,0);
          v84 = SUB168(v8._0_16_,7);
          v83 = SUB167(v8._0_16_,0);
          v19 = *v63 as *mut *mut *mut *mut *mut *mut *mut u64;
          v79 = *(&mut v63[1] as *mut u8);
          v85 = v77;
          v86 = v78;
          v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a1 as i64 + 0x350,&mut v19);
          v43 = SUB168(v8._0_16_,8);
          if SUB168(v8._0_16_,0) != 1 { // branch-flip
            v20 = 2;
            v87 = 0;
            v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a2 as i64 + 0x350,&mut v19);
            v43 = SUB168(v8._0_16_,8);
            if SUB168(v8._0_16_,0) == 1 {
              /* kuna: unstructured goto to label_101b356fc */ panic!("kuna: unstructured goto to label_101b356fc");
            }
// label_101b356ac:
            v93 = 0;
            v92 = 0;
            v21 = 2;
            v114 = CONCAT71(v80,v79);
            v6[8] = v82;
            v6._0_8_ = v81;
            v6._9_7_ = v83;
            v22 = v19;
            v7[8] = v85;
            v7._0_8_ = v84;
            v7._9_7_ = v86;
            if v20 != 2 || v87 != 0 {
              /* kuna: unstructured goto to label_101b3577c */ panic!("kuna: unstructured goto to label_101b3577c");
            }
// label_101b35808:
            v48 = CONCAT71(v93,v92);
          }
          else {
            v44 = *((a1 as i64 + 0x360) as *mut u64);
            if v44 <= v43 {
              /* kuna: unstructured goto to label_101b36704 */ panic!("kuna: unstructured goto to label_101b36704");
            }
            __RNvXs2S_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB6_12StoredThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,*((a1 as i64 + 0x358) as *mut i64) + v43 * 0x5c0);
            v112 = 0;
            v111 = 0;
            memcpy(&mut v20,v17,0x5a0);
            v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a2 as i64 + 0x350,&mut v19);
            v43 = SUB168(v8._0_16_,8);
            if SUB168(v8._0_16_,0) != 1 {
              /* kuna: unstructured goto to label_101b356ac */ panic!("kuna: unstructured goto to label_101b356ac");
            }
// label_101b356fc:
            v44 = *((a2 as i64 + 0x360) as *mut u64);
            if v44 <= v43 {
              /* kuna: unstructured goto to label_101b36704 */ panic!("kuna: unstructured goto to label_101b36704");
            }
            __RNvXs2S_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB6_12StoredThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,*((a2 as i64 + 0x358) as *mut i64) + v43 * 0x5c0);
            v3 = v20 == 2;
            v4 = v87 == 0;
            v39 = v3 && v4;
            v66 = (v39 as u64) as *mut i64;
            v64 = v39 as u32;
            v113 = 0x1b;
            v111 = 0;
            v112 = v64;
            memcpy(&mut v21,v17,0x5a0);
            v114 = CONCAT71(v80,v79);
            v6[8] = v82;
            v6._0_8_ = v81;
            v6._9_7_ = v83;
            v22 = v19;
            v7[8] = v85;
            v7._0_8_ = v84;
            v7._9_7_ = v86;
            if v21 == 2 && CONCAT71(v93,v92) == 0 {
              if !v3 || !v4 {
// label_101b3577c:
                v22 = v19;
                __RNvNtCsf6Ugp14WWaS_9delta_app9workspace19thread_row_identity(v17,&mut v22);
                v8._0_16_ = (*(v61[8] as *mut *const ()))(v12,0x107dcc064 as *mut u8,0x39,v17,2);
                if SUB168(v8._0_16_,0) == 1 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECsf6Ugp14WWaS_9delta_app(v17,2);
                  v67 = SUB168(v8._0_16_,8);
                  v66 = SUB168(v8._0_16_,8) as [u8; 8];
                  /* kuna: unstructured goto to label_101b35e2c */ panic!("kuna: unstructured goto to label_101b35e2c");
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECsf6Ugp14WWaS_9delta_app(v17,2);
              }
              /* kuna: unstructured goto to label_101b35808 */ panic!("kuna: unstructured goto to label_101b35808");
            }
            if v64 != 0 { // branch-flip
              v67 = __RNvNtCsf6Ugp14WWaS_9delta_app9workspace16write_thread_row(v12,v61,&mut v22,&mut v21,v103,v104,v101,v102) as *mut i64;
            }
            else {
              __RNvNtCsf6Ugp14WWaS_9delta_app9workspace17thread_row_values(v17,&mut v20);
              v66 = v17._0_8_;
              v51 = v18;
              v67 = v18;
              if v17._0_8_ != 0xffffffffffffffff {
                v59 = v31;
                v30 = v17._0_8_ as *mut i64;
                v115 = v18;
                v116 = v31;
                __RNvNtCsf6Ugp14WWaS_9delta_app9workspace17thread_row_values(v17,&mut v21);
                v68 = v31;
                v67 = v18;
                if v17._0_8_ != 0xffffffffffffffff { // branch-flip
                  v28 = 0;
                  v117 = 8;
                  v118 = 0;
                  v29 = 0;
                  v119 = 8;
                  v120 = 0;
                  v58 = &mut v51[v59 as i64 * 4];
                  v36 = core::ptr::null_mut__;
                  v107 = 0;
                  v54 = &mut v18[v31 as i64 * 4];
                  v109 = 0;
                  v110 = 0;
                  v48 = 0x1095dd500;
                  v18 = 0x1095dd5d0 as *mut i64;
                  v31 = v51;
                  v106._8_8_ = v58 as u64;
                  v106._0_8_ = v66;
                  v32._0_8_ = v67 as u64;
                  v8._0_16_ = v32._0_16_;
                  v37 = v17._0_8_ as *mut i64;
                  v108 = v54;
                  if v59 != core::ptr::null_mut__ {
                    v57 = 0x1095dd4f0;
                    v48 = (((v59 as i64 * 0x20 - 0x20) as u64) >> 1) + 0x1095dd510;
                    v55 = v68 as i64 * 0x10 + 0x1095dd500;
                    v53 = 0;
                    v59 = v51;
                    v32._0_16_ = v8._0_16_;
                    loop {
                      v70 = v53;
                      v1 = (v51 as i64 + v70) as *mut u64;
                      v50 = *v1 as *mut i64;
                      if v50 == 0xffffffffffffffff as *mut i64 {
                        v48 = v57 + 0x10;
                        v51 = &mut v1[4];
                        /* kuna: unstructured goto to label_101b35cf0 */ panic!("kuna: unstructured goto to label_101b35cf0");
                      }
                      v8._0_16_ = *(&mut v1[1] as *mut [u8; 16]);
                      v52 = v1[3];
                      v27._8_8_ = v50 as u64;
                      v27._0_8_ = v57;
                      if (v68 as i64) << 5 == v70 {
// label_101b35c94:
                        v105 = (v51 as i64 + v70 + 0x20) as *mut i64;
                        v17._0_8_ = v55 as [u8; 8];
                        v32._8_8_ = v54 as u64;
                        if 3 <= v50 {
                          v132._0_8_ = SUB168(v8._0_16_,0);
                          v34 = SUB168(v8._0_16_,8);
                          if (v50 != 0x3 as *mut i64 && (v132._0_8_ == 0xffffffffffffffff)) {
                            v48 = *v34;
                            *v34 = v48 + -1;
                            if v48 + -1 == 0 {
                              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v34);
                            }
                          }
                          else if v132._0_8_ != 0 {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v132._0_8_,1);
                          }
                        }
                        /* kuna: unstructured goto to label_101b35d04 */ panic!("kuna: unstructured goto to label_101b35d04");
                      }
                      v56 = *((v67 as i64 + v70) as *mut *mut i64);
                      if v56 == 0xffffffffffffffff as *mut i64 {
                        v55 = v57 + 0x10;
                        v54 = (v67 as i64 + v70 + 0x20) as *mut i64;
                        /* kuna: unstructured goto to label_101b35c94 */ panic!("kuna: unstructured goto to label_101b35c94");
                      }
                      v121._0_16_ = *((v67 as i64 + v70 + 8) as *mut [u8; 16]);
                      v122 = *((v67 as i64 + v70 + 0x18) as *mut u64);
                      v123._0_16_ = *(&mut v1[1] as *mut [u8; 16]);
                      v124 = v1[3];
                      v24 = SUB168(v121._0_16_,8);
                      v128 = SUB168(v121._0_16_,0);
                      v47 = v128;
                      v25 = v57;
                      v125 = v50;
                      if v50 != v56 { // branch-flip
// label_101b35ac4:
                        v27._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app as u64;
                        v27._0_8_ = &mut v25 as u64;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x1093811eb,v27);
                        v53 = v118;
                        if v118 == v28 {
                          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v28);
                        }
                        v15 = v120;
                        v46 = (v117 + v53 * 0x18) as *mut u64;
                        *v46 = v26;
                        v46[1] = v130;
                        v46[2] = v131;
                        v8._8_8_ = v128 as u64;
                        v8._0_8_ = v33 as u64;
                        v9._8_8_ = v129;
                        v9._0_8_ = v24 as u64;
                        v118 = v53 + 1;
                        if v120 == v29 {
                          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v29);
                        }
                        v46 = (v119 + v15 * 0x20) as *mut u64;
                        *v46 = v27._0_8_;
                        v46[1] = v27._8_8_;
                        v46[2] = v132._0_8_;
                        v46[3] = v34 as u64;
                        v120 = v15 + 1;
                      }
                      else {
                        v126._0_8_ = SUB168(v123._0_16_,0);
                        if (v50 as i64) > 1 {
                          if v50 != 0x2 as *mut i64 { // branch-flip
                            v23 = SUB168(v123._0_16_,8);
                            if v50 != 0x3 as *mut i64 { // branch-flip
                              if (v126._0_8_ == 0xffffffffffffffff) == (v128 == 0xffffffffffffffff as *mut *const ()) {
                                if v126._0_8_ != 0xffffffffffffffff { // branch-flip
                                  if v124 == v122 {
                                    v40 = memcmp(v23,v24,v124);
                                    if v40 == 0 {
                                      /* kuna: unstructured goto to label_101b35ab4 */ panic!("kuna: unstructured goto to label_101b35ab4");
                                    }
                                  }
                                }
                                else {
                                  v126._0_16_ = v123._0_16_;
                                  if __RNvXs4_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_12ExternalBlobNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v23,&mut v24) & 1 != 0 {
                                    if v33 <= (0x2 as *mut i64) {
                                      /* kuna: unstructured goto to label_101b35b7c */ panic!("kuna: unstructured goto to label_101b35b7c");
                                    }
                                    if v33 == 0x3 as *mut i64 {
                                      /* kuna: unstructured goto to label_101b359e4 */ panic!("kuna: unstructured goto to label_101b359e4");
                                    }
                                    v47 = v128;
// label_101b35ab4:
                                    if v47 != 0xffffffffffffffff as *mut *const () { // branch-flip
                                      if v47 != core::ptr::null_mut__ {
                                        /* kuna: unstructured goto to label_101b359ec */ panic!("kuna: unstructured goto to label_101b359ec");
                                      }
                                    }
                                    else {
                                      v53 = *v24;
                                      *v24 = v53 + -1;
                                      if v53 + -1 == 0 {
                                        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v24);
                                      }
                                    }
                                    /* kuna: unstructured goto to label_101b35b7c */ panic!("kuna: unstructured goto to label_101b35b7c");
                                  }
                                }
                              }
                            }
                            else if v124 == v122 {
                              v40 = memcmp(v23,v24,v124);
                              if v40 == 0 {
// label_101b359e4:
                                v47 = v128;
                                if v128 == core::ptr::null_mut__ {
                                  /* kuna: unstructured goto to label_101b35b7c */ panic!("kuna: unstructured goto to label_101b35b7c");
                                }
// label_101b359ec:
                                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v47,1);
                                /* kuna: unstructured goto to label_101b35b7c */ panic!("kuna: unstructured goto to label_101b35b7c");
                              }
                            }
                          }
                          else if v126._0_8_ as f64 == v128 as f64 {
                            /* kuna: unstructured goto to label_101b35b7c */ panic!("kuna: unstructured goto to label_101b35b7c");
                          }
                          /* kuna: unstructured goto to label_101b35ac4 */ panic!("kuna: unstructured goto to label_101b35ac4");
                        }
                        if (v50 != core::ptr::null_mut__ && (v126._0_8_ != v128 as [u8; 8])) {
                          /* kuna: unstructured goto to label_101b35ac4 */ panic!("kuna: unstructured goto to label_101b35ac4");
                        }
                      }
// label_101b35b7c:
                      if (0x3 as *mut i64) <= v125 {
                        if (v125 != 0x3 as *mut i64 && (v126._0_8_ == 0xffffffffffffffff)) {
                          v53 = *v23;
                          *v23 = v53 + -1;
                          if v53 + -1 == 0 {
                            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v23);
                          }
                        }
                        else if v126._0_8_ != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v126._0_8_,1);
                        }
                      }
                      if v70 == 0x1a0 {
                        v51 = &mut v59[4];
                        v48 = 0x1095dd5d0;
                        /* kuna: unstructured goto to label_101b35ce4 */ panic!("kuna: unstructured goto to label_101b35ce4");
                      }
                      v57 += 0x10;
                      v59 = &mut v1[4];
                      v53 = v70 + 0x20;
                      if !(v59 != v58) {
                        break;
                      }
                    }
                    v51 = v58;
// label_101b35ce4:
                    v70 += 0x20;
// label_101b35cf0:
                    v67 = (v67 as i64 + v70) as *mut i64;
                  }
                  v17._0_8_ = v48 as [u8; 8];
                  v32._8_8_ = v67 as u64;
                  v105 = v51;
// label_101b35d04:
                  v66 = v17 as *mut i64;
                  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v31);
                  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v32);
                  if v118 != 0 { // branch-flip
                    __RNvNtCsf6Ugp14WWaS_9delta_app9workspace19thread_row_identity(&mut v31,&mut v22);
                    v18 = v10 as *mut i64;
                    v17._0_8_ = v45 as [u8; 8];
                    __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueE14extend_trustedINtNtNtCs8Mbv00yxnRz_4core5array4iter8IntoIterBG_Kj2_EECsf6Ugp14WWaS_9delta_app(&mut v29,v17);
                    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsf6Ugp14WWaS_9delta_app(v17,v117,v118,___INSERT_INTO_app_history_reclamations___n________________workspace_id__thread_id__history_id_n_______________VALUES__________workspace_schema_versionALTER_TABLE_app_threads_n_________________ADD_COLUMN_local_content_state_INTEGER_NOT_NULL_DEFAULT_0ALTER_TABLE_app_threads_n_________________ADD_COLUMN_local_content_evict_after_INTEGERSELECT_local_content_state__local_content_evict_after_n_________FROM_app_threads_n_________WHERE_id_____AND_workspace_id____SELECT_id_FROM_app_threads_n_________WHERE_workspace_id_____n___________AND_archived___1_n___________AND_local_content_state_____n___________AND_local_content_evict_after_IS_NOT_NULL_n___________AND_local_content_evict_after______n_________ORDER_BY_local_content_evict_after__id_n_________LIMIT_64UPDATE_app_threads_n_________SET_local_content_evict_after_____n_________WHERE_archived___1_n___________AND_local_content_state_____n___________AND_local_content_evict_after_IS_NULLSELECT_id_n_____________FROM_app_threads_n_____________WHERE_history_id_____AND_id______n_____________LIMIT_1SELECT_1_n_____________FROM_app_history_reclamations_n_____________WHERE_thread_id_____AND_workspace_id_____n_____________LIMIT_1UPDATE_app_threads_n_________________SET_pinned_position_____n_________________WHERE_id_____AND_workspace_id____TimelineIdHistoryVersionHistoryIdoverflow_when_multiplying_duration_by_scalara_Display_implementation_returned_an_error_unexpectedlyError_Ready__polled_after_completion_,2);
                    v128 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v27,0x1093811ae,&mut v33);
                    if v17._0_8_ != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v17._0_8_,1);
                    }
                    v66 = v27._8_8_ as [u8; 8];
                    v8._0_16_ = (*(v61[8] as *mut *const ()))(v12,v27._8_8_,v132._0_8_,v119,v120);
                    v67 = SUB168(v8._0_16_,8);
                    if SUB168(v8._0_16_,0) & 1 == 0 {
                      if v27._0_8_ != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v27._0_8_,1);
                      }
                      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v29);
                      if v29 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v119,v29 << 5,8);
                      }
                      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v28);
                      if v28 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v28 * 0x18,8);
                      }
                      /* kuna: unstructured goto to label_101b35808 */ panic!("kuna: unstructured goto to label_101b35808");
                    }
                    if v27._0_8_ != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v27._0_8_,1);
                    }
                  }
                  else {
                    v67 = core::ptr::null_mut__;
                  }
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v29);
                  if v29 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v119,v29 << 5,8);
                  }
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v28);
                  if v28 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v28 * 0x18,8);
                  }
                }
                else {
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v30);
                  if v66 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,(v66 as i64) << 5,8);
                  }
                }
              }
            }
// label_101b35e2c:
            v48 = CONCAT71(v93,v92);
            if v67 != core::ptr::null_mut__ {
              if v21 != 2 || v48 != 0 { // branch-flip
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEBF_(&mut v21);
                if v20 != 2 || v87 != 0 {
// label_101b36680:
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEBF_(&mut v20);
                }
              }
              else if v20 != 2 || v87 != 0 {
                /* kuna: unstructured goto to label_101b36680 */ panic!("kuna: unstructured goto to label_101b36680");
              }
              if v16 == 0 {
                return (v67 as u64) as *mut i64;
              }
              v62 = v16 * 0x30;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v62,8); // return-dupe
              return v67;
            }
          }
          if v21 != 2 || v48 != 0 { // branch-flip
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEBF_(&mut v21);
            if v20 != 2 || v87 != 0 {
// label_101b35e70:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEBF_(&mut v20);
            }
          }
          else if v20 != 2 || v87 != 0 {
            /* kuna: unstructured goto to label_101b35e70 */ panic!("kuna: unstructured goto to label_101b35e70");
          }
          v63 = &mut v63[6];
          if !(v63 != &mut v72[v62]) {
            break;
          }
        }
      }
      if v16 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v16 * 0x30,8);
      }
      v51 = *((a1 as i64 + 0x3a0) as *mut *mut i64);
      v59 = *((a1 as i64 + 0x3a8) as *mut *mut i64);
      v45 = *((a2 as i64 + 0x3a0) as *mut *mut i64);
      v62 = *((a2 as i64 + 0x3a8) as *mut i64);
      v47 = v61[8] as *mut *const ();
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsf6Ugp14WWaS_9delta_app(v17,v59,0,8,0x30);
      v61 = v18;
      v63 = v18;
      if v17._0_8_ == 1 {
        /* kuna: unstructured goto to label_101b36718 */ panic!("kuna: unstructured goto to label_101b36718");
      }
      v68 = v31;
      v35 = v18;
      v74 = v31;
      v75 = core::ptr::null_mut__;
      if v59 != core::ptr::null_mut__ {
        memcpy(v31,v51,v59 as i64 * 0x30);
        v75 = v59;
      }
      v54 = v59;
      if v62 != 0 {
        v66 = 0x30;
        v68 = v74;
        v61 = v45;
        loop {
          if v54 != core::ptr::null_mut__ {
            v48 = v54 as i64 * 0x30;
            v2 = *(&mut v61[1] as *mut u8);
            if v2 & 1 != 0 { // branch-flip
              v63 = v68;
              loop {
                if ((v63[5] == v61[5] && v63[4] == v61[4] && (*v63 == *v61)) && ((*(&mut v63[1] as *mut u8) == v2 && (*((v63 as i64 + 0x11) as *mut i64) == *((v61 as i64 + 0x11) as *mut i64) && *((v63 as i64 + 9) as *mut i64) == *((v61 as i64 + 9) as *mut i64))))) {
                  /* kuna: unstructured goto to label_101b360e0 */ panic!("kuna: unstructured goto to label_101b360e0");
                }
                v63 = &mut v63[6];
                v48 -= 0x30;
                if !(v48 != 0) {
                  break;
                }
              }
            }
            else {
              v63 = v68;
              loop {
                if (((v63[5] == v61[5] && v63[4] == v61[4] && (*v63 == *v61)) && (*(&mut v63[1] as *mut u8) == v2)) && ((*((v63 as i64 + 9) as *mut i64) == *((v61 as i64 + 9) as *mut i64) && *((v63 as i64 + 0x11) as *mut i64) == *((v61 as i64 + 0x11) as *mut i64)) && *((v63 as i64 + 0x19) as *mut i32) == *((v61 as i64 + 0x19) as *mut i32))) {
                  /* kuna: unstructured goto to label_101b360e0 */ panic!("kuna: unstructured goto to label_101b360e0");
                }
                v63 = &mut v63[6];
                v48 -= 0x30;
                if !(v48 != 0) {
                  break;
                }
              }
            }
          }
          if v54 == v35 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread8ThreadIdE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v35);
            v68 = v74;
          }
          v63 = &mut v68[v54 as i64 * 6];
          v55 = v61[3];
          v48 = v61[4];
          v57 = v61[5];
          v53 = *v61;
          v70 = v61[1];
          v63[2] = v61[2];
          v63[3] = v55;
          v63[4] = v48;
          v63[5] = v57;
          *v63 = v53;
          v63[1] = v70;
          v54 = (v54 as i64 + 1) as *mut i64;
          v75 = v54;
// label_101b360e0:
          v61 = &mut v61[6];
          if !(v61 != &mut v45[v62 * 6]) {
            break;
          }
        }
        v61 = v35;
      }
      v52 = dat_106fe7208;
      v10 = dat_106fe7200;
      if v54 != core::ptr::null_mut__ {
        v58 = v68;
        v63 = v61;
// label_101b3614c:
        v48 = *v58;
        v2 = *(&mut v58[1] as *mut u8);
        v20 = *((v58 as i64 + 9) as *mut i64);
        v87 = *((v58 as i64 + 0x11) as *mut i64);
        v8._0_16_ = *((v58 as i64 + 0x19) as *mut [u8; 16]);
        v90 = ((v58[5] as u64) >> 8) as [u8; 7];
        v89 = SUB161(v8._0_16_,0xf);
        v88._0_15_ = SUB1615(v8._0_16_,0);
        if v2 != 2 {
          v94 = ((v20 as u64) >> 0x38) as u8;
          v93 = v20 as [u8; 7];
          v98 = SUB168(v8._0_16_,7);
          v97 = SUB163(v8._0_16_,4);
          v96 = SUB164(v8._0_16_,0);
          v67 = CONCAT71(v90,v89) as *mut i64;
          v100 = v90;
          v99 = v89;
          if v59 != core::ptr::null_mut__ {
            v67 = core::ptr::null_mut__;
            if v2 & 1 != 0 { // branch-flip
              v57 = v59 as i64 * 0x30;
              v50 = v51;
              loop {
                if (((v50[5] == CONCAT71(v90,v89) && v50[4] == v98 && (*v50 == v48)) && (*(&mut v50[1] as *mut u8) == v2)) && (*((v50 as i64 + 0x11) as *mut i64) == v87 && *((v50 as i64 + 9) as *mut i64) == v20)) {
                  /* kuna: unstructured goto to label_101b3627c */ panic!("kuna: unstructured goto to label_101b3627c");
                }
                v50 = &mut v50[6];
                v67 = (v67 as i64 + 1) as *mut i64;
                v57 -= 0x30;
                if !(v57 != 0) {
                  break;
                }
              }
            }
            else {
              v57 = v59 as i64 * 0x30;
              v50 = v51;
              loop {
                if ((v50[5] == CONCAT71(v90,v89) && v50[4] == v98 && (*v50 == v48)) && ((*(&mut v50[1] as *mut u8) == v2 && ((*((v50 as i64 + 9) as *mut i64) == v20 && *((v50 as i64 + 0x11) as *mut i64) == v87) && *((v50 as i64 + 0x19) as *mut i32) == v96)))) {
                  /* kuna: unstructured goto to label_101b3627c */ panic!("kuna: unstructured goto to label_101b3627c");
                }
                v50 = &mut v50[6];
                v67 = (v67 as i64 + 1) as *mut i64;
                v57 -= 0x30;
                if !(v57 != 0) {
                  break;
                }
              }
            }
          }
          v3 = 0;
          /* kuna: unstructured goto to label_101b36288 */ panic!("kuna: unstructured goto to label_101b36288");
        }
        /* kuna: unstructured goto to label_101b3656c */ panic!("kuna: unstructured goto to label_101b3656c");
      }
      v67 = core::ptr::null_mut__;
      /* kuna: unstructured goto to label_101b3657c */ panic!("kuna: unstructured goto to label_101b3657c");
    }
    v67 = v18;
  }
  else {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v18);
    __RNvXs1S_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB6_23PersistedWorkspaceStateNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,a2);
    v67 = __RNvNtNtCsf6Ugp14WWaS_9delta_app9workspace13legacy_import5write(a0,v17) as *mut i64;
  }
// label_101b35560:
  if v16 == 0 {
    return (v67 as u64) as *mut i64;
  }
  v62 = v16 * 0x30;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v62,8);
  return v67;
// label_101b36364:
  v3 = (v3 ^ 1) as bool;
  if v67 != v56 {
    v3 = 1;
  }
  if !v3 {
    /* kuna: unstructured goto to label_101b36140 */ panic!("kuna: unstructured goto to label_101b36140");
  }
  v69 = 1;
  v71 = v56;
  /* kuna: unstructured goto to label_101b36390 */ panic!("kuna: unstructured goto to label_101b36390");
// label_101b3656c:
  v67 = core::ptr::null_mut__;
// label_101b3657c:
  if v61 == core::ptr::null_mut__ {
    return (v67 as u64) as *mut i64;
  }
  v62 = v61 as i64 * 0x30;
  v72 = v68;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v62,8);
  return v67;
// label_101b3627c:
  v3 = 1;
// label_101b36288:
  v50 = v66 as *mut i64;
  v21 = v48;
  v92 = v2;
  v95 = v87;
  if v62 != 0 {
    v56 = core::ptr::null_mut__;
    if v2 & 1 != 0 { // branch-flip
      v41 = v45;
      v57 = v62 * 0x30;
      loop {
        if ((v41[5] == CONCAT71(v90,v89) && v41[4] == v98 && (*v41 == v48)) && ((*(&mut v41[1] as *mut u8) == v2 && (*((v41 as i64 + 0x11) as *mut i64) == v87 && *((v41 as i64 + 9) as *mut i64) == v20)))) {
          /* kuna: unstructured goto to label_101b36364 */ panic!("kuna: unstructured goto to label_101b36364");
        }
        v41 = &mut v41[6];
        v56 = (v56 as i64 + 1) as *mut i64;
        v57 -= 0x30;
        if !(v57 != 0) {
          break;
        }
      }
    }
    else {
      v57 = v62 * 0x30;
      v41 = v45;
      loop {
        if ((v41[5] == CONCAT71(v90,v89) && v41[4] == v98 && (*v41 == v48)) && ((*(&mut v41[1] as *mut u8) == v2 && ((*((v41 as i64 + 9) as *mut i64) == v20 && *((v41 as i64 + 0x11) as *mut i64) == v87) && *((v41 as i64 + 0x19) as *mut i32) == v96)))) {
          /* kuna: unstructured goto to label_101b36364 */ panic!("kuna: unstructured goto to label_101b36364");
        }
        v41 = &mut v41[6];
        v56 = (v56 as i64 + 1) as *mut i64;
        v57 -= 0x30;
        if !(v57 != 0) {
          break;
        }
      }
    }
  }
  if !v3 {
    /* kuna: unstructured goto to label_101b36140 */ panic!("kuna: unstructured goto to label_101b36140");
  }
  v69 = 0;
// label_101b36390:
  v50 = v71;
  if v69 as i32 == 0 {
    v50 = v66 as *mut i64;
  }
  v19 = core::ptr::null_mut__;
  v80 = 0;
  v79 = 0x1;
  v81 = 0;
  v6._0_8_ = 0x60000020;
  v22 = &mut v19 as *mut *mut *mut *mut *mut *mut *mut u64;
  v114 = 0x1095dd678;
  if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v21,&mut v22) == 0 {
    v5[8] = v79;
    v5._0_8_ = v19 as u64;
    v5._9_7_ = v80;
    v132._0_8_ = v81 as [u8; 8];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v67 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
    if v67 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v67 = dat_107dca84f;
    v67[1] = dat_107dca857;
    v18 = v50;
    v17._0_8_ = v69 as [u8; 8];
    v36 = v27._8_8_ as *mut i64;
    v63 = v17 as *mut i64;
    v107 = v132._0_8_;
    v32._8_8_ = v52;
    v32._0_8_ = v10;
    v106._8_8_ = v27._0_8_;
    v106._0_8_ = 3;
    v37 = v67;
    v108 = 0x10 as *mut i64;
    v8._0_16_ = (*v47)(v12,_UPDATE_app_threads_n_________________SET_pinned_position_____n_________________WHERE_id_____AND_workspace_id____TimelineIdHistoryVersionHistoryIdoverflow_when_multiplying_duration_by_scalara_Display_implementation_returned_an_error_unexpectedlyError_Ready__polled_after_completion_,0x6e,v17,3);
    v67 = SUB168(v8._0_16_,8);
    if SUB168(v8._0_16_,0) & 1 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECsf6Ugp14WWaS_9delta_app(v17,3);
      /* kuna: unstructured goto to label_101b3657c */ panic!("kuna: unstructured goto to label_101b3657c");
    }
    if 3 <= (v17._0_8_ as u64) {
      if (v17._0_8_ != 3 && (v18 == 0xffffffffffffffff as *mut i64)) {
        v48 = *v31;
        *v31 = v48 + -1;
        if v48 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v31);
        }
      }
      else if v18 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v18,1);
      }
    }
    if 3 <= (v106._0_8_ as u64) {
      if (v106._0_8_ != 3 && (v106._8_8_ == -1)) {
        v48 = *v36;
        *v36 = v48 + -1;
        if v48 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v36);
        }
      }
      else if v106._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v106._8_8_,1);
      }
    }
    if 3 <= (v32._0_8_ as u64) {
      if (v32._0_8_ != 3 && (v32._8_8_ == -1)) {
        v48 = *v37;
        *v37 = v48 + -1;
        if v48 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v37);
        }
      }
      else if v32._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v32._8_8_,1);
      }
    }
// label_101b36140:
    v58 = &mut v58[6];
    v66 = v50 as [u8; 8];
    if v58 == &mut v68[v54 as i64 * 6] {
      /* kuna: unstructured goto to label_101b3656c */ panic!("kuna: unstructured goto to label_101b3656c");
    }
    /* kuna: unstructured goto to label_101b3614c */ panic!("kuna: unstructured goto to label_101b3614c");
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_Ready__polled_after_completion_,0x37,v38,0x1095dd060,0x1095dd6a8);
  v43 = v42;
  v44 = v49;
// label_101b36704:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v43,v44,0x1095fa4f0);
// label_101b36718:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v63,v31);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
}
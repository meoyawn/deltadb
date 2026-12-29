// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105ccd620
// Symbol: __RNvMsu_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_23CaseCollisionQuarantine14for_filesystem
// Demangled: <deltadb::worktree::CaseCollisionQuarantine>::for_filesystem

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsu_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_23CaseCollisionQuarantine14for_filesystem(mut a0: *mut u64, mut a1: i32, mut a2: i64) // return-dupe x3
{
  let mut v1: *mut u64; // x10 | x26
  let mut v2: u64; // stack - 0x470 | stack - 0xb0 | x13 | x23
  let mut v3: u64; // tmp
  let mut v4: [u8; 16]; // q0 | q1 | ram 0x1099371d0 | stack - 0x250 | stack - 0x390 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x440
  let mut v5: [u8; 16]; // q0 | stack - 0x1fe | stack - 0x200 | stack - 0x206 | stack - 0x208 | stack - 0x396 | stack - 0x398 | stack - 0x39e | stack - 0x3a0 | stack - 0xb8 | stack - 0xc0 | w8 | x1 | x21 | x23 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x256 | stack - 0x258 | stack - 0x3c8
  let mut v7: [u8; 16]; // stack - 0x1e8 | x1:x0
  let mut v8: [u8; 16]; // stack - 0x1e8
  let mut v9: [u8; 16]; // q0 | q1 | ram 0x1099371c0 | stack - 0x1d0 | stack - 0x1e8 | stack - 0x260 | stack - 0x3a0 | stack - 0x3c0 | stack - 0x430 | x1:x0
  let mut v10: u64; // stack - 0x3f8 | stack - 0x418 | stack - 0x450 | x11 | x23
  let mut v11: u32; // stack - 0x1e0
  let mut v12: u16; // stack - 0x1dc
  let mut v13: u16; // stack - 0x1da
  let mut v14: u64; // stack - 0xb8 | x21 | x23
  let mut v15: *mut [u8; 16]; // stack - 0x1c0 | x11
  let mut v16: [u8; 16]; // q0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x450 | stack - 0x480 | x0 | x10 | x15 | x22 | x25 | x28 | x8 | x9
  let mut v17: [u8; 24]; // stack - 0x380
  let mut v18: [u64; 33]; // stack - 0x368 | w8
  let mut v19: *mut i64; // stack - 0x218 | stack - 0xd0 | x1 | x20 | x24 | x8
  let mut v20: [u8; 16]; // q0 | q1 | ram 0x1099371c0 | stack - 0x3a0 | stack - 0x3c0 | stack - 0x420 | stack - 0x430 | x19 | x20 | x21 | x22 | x23 | x9
  let mut v21: *mut i64; // stack - 0x210 | stack - 0x460 | stack - 0xc8 | x2 | x23 | x25 | x8
  let mut v22: *mut i64; // stack - 0x90 | x22 | x8
  let mut v23: u16; // stack - 0x260
  let mut v24: [u8; 16]; // q0 | q1 | ram 0x1099371c0 | stack - 0x3a0 | stack - 0x3c0 | stack - 0x400 | stack - 0x430 | stack - 0x450 | stack - 0x458 | x11 | x12
  let mut v25: *mut i64; // d0 | stack - 0x3d8 | x20 | x8
  let mut v26: u16; // stack - 0x3a0
  let mut v27: u16; // stack - 0x208
  let mut v28: *mut i64; // stack - 0x218 | x0 | x24 | x8 | x9
  let mut v29: u64; // q1 | stack - 0x3c0
  let mut v30: i64; // stack - 0x98 | x1 | x9
  let mut v31: [u8; 8]; // stack - 0x3e0
  let mut v32: *mut i64; // stack - 0x228 | x22 | x23 | x8
  let mut v33: i64; // d0 | tmp_ldxn | x28 | x9
  let mut v34: *mut i64; // stack - 0x1b8 | stack - 0x210 | stack - 0x228 | stack - 0x3c8 | stack - 0x3d8 | stack - 0x460 | stack - 0x90 | stack - 0xc8 | x0 | x10 | x2 | x20 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v35: u64; // d0 | stack - 0x468 | x0 | x14 | x15 | x22 | x8
  let mut v36: *mut u64; // x0
  let mut v37: *mut (); // stack - 0x1e8 | x0 | x1 | x25
  let mut v38: u8; // b8 | d8 | h8 | s8 | w8 | w9
  let mut v39: i64; // d0 | stack - 0x388 | stack - 0x448 | tmp_ldxn | x1 | x20 | x22 | x8
  let mut v40: *mut i64; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x218 | stack - 0x228 | stack - 0x468 | stack - 0xd0 | x1 | x10 | x20 | x21 | x22 | x23 | x24 | x8
  let mut v41: i64; // x8
  let mut v42: *mut i64; // stack - 0x90 | stack - 0xc8 | stack - 0xd0 | x20 | x22 | x25 | x8
  let mut v43: i64; // d0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x220 | stack - 0x408 | stack - 0x448 | stack - 0x450 | stack - 0x480 | tmp_ldxn | x0 | x1 | x10 | x19 | x20 | x22 | x23 | x25 | x28 | x8 | x9
  let mut v44: u64; // stack - 0x430 | x1 | x12 | x21 | x24 | x25 | x9
  let mut v45: u64; // d0 | stack - 0x440 | x11 | x13 | x15 | x25 | x27 | x8 | x9
  let mut v46: i64; // d0 | stack - 0x1e0 | stack - 0x3d0 | stack - 0x458 | stack - 0x470 | stack - 0x98 | stack - 0xc0 | tmp_ldxn | x0 | x1 | x10 | x14 | x22 | x23 | x8 | x9
  let mut v47: *mut u64; // x10 | x26
  let mut v48: *mut u64; // x10 | x26
  let mut v49: *mut [u8; 16]; // stack - 0x1c0 | x11
  let mut v50: *mut i64; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x468 | stack - 0xc8 | x1 | x20 | x23
  let mut v51: *mut (); // stack - 0x460 | x0 | x20 | x26 | x8
  let mut v52: [u8; 16]; // d0 | q0 | q1 | stack - 0x1d0 | x1:x0
  let mut v53: u64; // q0 | stack - 0x1d7 | stack - 0x400 | stack - 0x420 | stack - 0x458 | x12 | x20
  let mut v54: u64; // d0 | d9 | stack - 0x1df | stack - 0x418 | x1 | x19
  let mut v55: *mut (); // stack - 0x490 | x0 | x25
  let mut v56: *mut (); // stack - 0x478 | x0 | x20 | x26 | x8
  let mut v57: u64; // stack - 0x1d8 | stack - 0x470 | x8 | x9
  let mut v58: [u8; 16]; // q0 | q1 | ram 0x1099371d0 | stack - 0x390 | stack - 0x3b0 | stack - 0x410 | stack - 0x440 | x20 | x8
  let mut v59: [u8; 16]; // q0 | q1 | ram 0x1099371d0 | stack - 0x390 | stack - 0x3b0 | stack - 0x3f0 | stack - 0x440 | x8
  let mut v60: i64; // q0 | stack - 0x3d0 | x23 | x8
  let mut v61: *mut i64; // d1 | stack - 0x3c8 | x1 | x24 | x8
  let mut v62: u64; // stack - 0x3b8 | x8
  let mut v63: u64; // stack - 0x3b0
  let mut v64: i64; // stack - 0x388 | stack - 0x3a8 | x8
  let mut v65: [u8; 6]; // stack - 0x39e
  let mut v66: u16; // stack - 0x398
  let mut v67: [u8; 6]; // stack - 0x396
  let mut v68: u16; // stack - 0x390 | w8
  let mut v69: [u8; 6]; // stack - 0x38e
  let mut v70: i64; // stack - 0x388 | stack - 0x3a8 | x20
  let mut v71: [u8; 6]; // stack - 0x25e
  let mut v72: u16; // stack - 0x258
  let mut v73: [u8; 6]; // stack - 0x256
  let mut v74: u16; // stack - 0x250 | w8
  let mut v75: [u8; 6]; // stack - 0x24e
  let mut v76: u64; // stack - 0x248
  let mut v77: u64; // stack - 0x240 | x8
  let mut v78: i64; // stack - 0x230 | x8
  let mut v79: i64; // stack - 0x220 | x22 | x23
  let mut v80: *mut i64; // stack - 0x210 | x1 | x23
  let mut v81: [u8; 6]; // stack - 0x206
  let mut v82: u16; // stack - 0x200
  let mut v83: [u8; 6]; // stack - 0x1fe
  let mut v84: u16; // stack - 0x1f8 | w8
  let mut v85: [u8; 6]; // stack - 0x1f6
  let mut v86: u32; // stack - 0x1df | stack - 0x1e0
  let mut v87: u16; // stack - 0x1dc
  let mut v88: u16; // stack - 0x1da
  let mut v89: u32; // stack - 0x1d8
  let mut v90: u32; // stack - 0x1d4
  let mut v91: u32; // stack - 0x1d0
  let mut v92: u32; // stack - 0x1cc
  let mut v93: u32; // stack - 0x1c8
  let mut v94: u32; // stack - 0x1c4
  let mut v95: *mut [u8; 16]; // stack - 0x1c0 | x11
  let mut v96: *mut i64; // stack - 0x1b8 | stack - 0x90 | stack - 0xc8 | x22 | x25
  let mut v97: i64; // stack - 0x1b0 | x8
  let mut v98: u64; // stack - 0x1a8
  let mut v99: u64; // stack - 0x1a0
  let mut v100: u8; // stack - 0x198
  let mut v101: u32; // stack - 0x190
  let mut v102: u16; // stack - 0x18c
  let mut v103: [u8; 16]; // q0 | stack - 0x18a
  let mut v104: u16; // stack - 0x17a
  let mut v105: u32; // stack - 0x170
  let mut v106: u8; // stack - 0x16c
  let mut v107: u64; // stack - 0x470 | stack - 0xb0 | x13 | x23 | x8
  let mut v108: i64; // stack - 0xa0 | x8
  let mut v109: u64; // stack - 0x88 | x25 | x8
  
  v4._0_16_ = dat_1099371d0;
  v9._0_16_ = dat_1099371c0;
  v55 = core::ptr::null_mut__;
  if a1 == 0 {
    *(&mut a0[3] as *mut [u8; 16]) = dat_1099371c0;
    *(&mut a0[5] as *mut [u8; 16]) = v4._0_16_;
    *a0 = 0;
    a0[1] = 8;
    a0[2] = 0;
    return;
  }
  v20._0_16_ = dat_1099371c0;
  v58._0_16_ = dat_1099371d0;
  v39 = *((a2 + 0x118) as *mut i64);
  v43 = *((a2 + 0x130) as *mut i64);
  if v39 != 0 { // branch-flip
    if v43 != 0 {
      /* kuna: unstructured goto to label_105cce904 */ panic!("kuna: unstructured goto to label_105cce904");
    }
    v16._0_8_ = 0;
    v16._8_8_ = a2 + 0x118;
  }
  else {
    v16._0_8_ = 1;
    if v43 == 0 {
      v16._0_8_ = 2;
    }
    v16._8_8_ = v43;
  }
  v46 = a2 + 0x110;
  v89 = 0;
  v88 = ((v46 as u64) >> 0x30) as u16;
  v13 = v88;
  v87 = ((v46 as u64) >> 0x20) as u16;
  v12 = v87;
  v86 = v46 as u32;
  v11 = v86;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(v16);
  memcpy(v17,v16,0x120);
// label_105ccd6f0:
  if v18[0] as u32 != 0 {
    v40 = *((v18 as i64 + (ZEXT48(v18[0] as u32) * 2 + -1) * 2 * 4) as *mut *mut i64);
    if (*v40 != 1 || (v44 = *((v18 as i64 + ZEXT48(v18[0] as u32) * 4 * 4) as *mut u64), *(&mut v40[99] as *mut u32) <= v44)) {
      /* kuna: unstructured goto to label_105ccd994 */ panic!("kuna: unstructured goto to label_105ccd994");
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextB18_(v17);
    v45 = v40[v44 * 0xf + 0x69];
    v34 = v40[v44 * 0xf + 0x68] as *mut i64;
    if (v40[v44 * 0xf + 0x67] as u64) <= 1 {
      v45 = v40[v44 * 0xf + 0x67];
      v34 = &mut v40[v44 * 0xf + 0x68];
    }
    v46 = v45 * 0x58;
    v15 = &mut v34[-0xb] as *mut [u8; 16];
    loop {
      v49 = v15;
      if v46 == 0 {
        /* kuna: unstructured goto to label_105ccd6f0 */ panic!("kuna: unstructured goto to label_105ccd6f0");
      }
      v15 = (v49[5] as i64 + 8) as *mut [u8; 16];
      v46 -= 0x58;
      if !(*((v49[10] as i64 + 8) as *mut u8) != 0x1) {
        break;
      }
    }
    if *((v49[6] as i64 + 8) as *mut u8) != 0x2 {
      v54 = *((v49[6] as i64 + 9) as *mut u64);
      v53 = *((v49[7] as i64 + 1) as *mut u64);
      v52._0_16_ = *((v49[7] as i64 + 8) as *mut [u8; 16]);
      v94 = SUB164(v52._0_16_,0xc);
      v93 = SUB164(v52._0_16_,8);
      v92 = SUB164(v52._0_16_,4);
      v89._0_1_ = ((v54 as u64) >> 0x38) as u8;
      v88 = ((v54 as u64) >> 0x28) as u16;
      v87 = ((v54 as u64) >> 0x18) as u16;
      v86._1_3_ = v54 as [u8; 3];
      v91._1_3_ = SUB163(v52._0_16_,1);
      v91._0_1_ = ((v53 as u64) >> 0x38) as u8;
      v90 = ((v53 as u64) >> 0x18) as u32;
      v89._1_3_ = v53 as [u8; 3];
      v16._0_16_ = *v15;
      v86 = CONCAT31(v86._1_3_,*((v49[6] as i64 + 8) as *mut u8));
      v95 = v15;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v19,&mut v49[0xb],&mut v34[v45 * 0xb],v16);
      if v5[0] != 0x2 {
        v46 = v40[v44 * 0xf + 100];
        v34 = v40[v44 * 0xf + 0x65] as *mut i64;
        v33 = *v34;
        *v34 = v33 + 1;
        if v46 != 2 { // branch-flip
          if v46 != 1 { // branch-flip
            if v33 < 0 {
              (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))(); // jump-as-call, return-dupe
              return;
            }
            v46 = v40[v44 * 0xf + 0x66];
            v21 = v34;
            v19 = 0x1 as *mut i64;
          }
          else {
            if v33 <= -1 {
              (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
              return;
            }
            v46 = v40[v44 * 0xf + 0x66];
            v21 = v34;
            v19 = core::ptr::null_mut__;
          }
        }
        else {
          if v33 < 0 {
            (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
            return;
          }
          v46 = v40[v44 * 0xf + 0x66];
          v21 = v34;
          v19 = 0x2 as *mut i64;
        }
        v5._0_8_ = v46;
        if v46 != 0 {
          v21 = v34;
          v52._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v34[2],v46);
          v46 = SUB168(v52._0_16_,0);
          v54 = 0; // branch-flip
          if v46 != 0 {
            v54 = SUB168(v52._0_16_,8);
          }
          else {
            v46 = 1;
          }
          v52._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(v46,v54);
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryCs3D23YHuNlAj_7deltadb(v16,v20,SUB168(v52._0_16_,0),SUB168(v52._0_16_,8));
          if v16._0_8_ != 0 { // branch-flip
            v34 = CONCAT26(v88,CONCAT24(v87,v86)) as *mut i64;
            v40 = *v34 as *mut i64;
            v44 = v34[1];
            v45 = v44 & CONCAT44(v90,v89);
            v46 = *((v40 as i64 + v45) as *mut i64);
            v35 = CONCAT17(-(v46 < 0),CONCAT16(-((((v46 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v46 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v46 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v46 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v46 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v46 as u64) >> 8) as u8) < b'\0'),-((v46 as u8) < b'\0'))))))));
            if v35 == 0 {
              v46 = 8;
              loop {
                v45 = v45 + v46 & v44;
                v33 = *((v40 as i64 + v45) as *mut i64);
                v35 = CONCAT17(-(v33 < 0),CONCAT16(-((((v33 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v33 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v33 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v33 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v33 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v33 as u64) >> 8) as u8) < b'\0'),-((v33 as u8) < b'\0'))))))));
                v46 += 8;
                if !(v35 == 0) {
                  break;
                }
              }
            }
            v35 = (v35 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v35 & 0x5555555555555555) << 1;
            v35 = (v35 & 0xcccccccccccccccc) >> 2 | (v35 & 0x3333333333333333) << 2;
            v35 = (v35 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v35 & 0xf0f0f0f0f0f0f0f) << 4;
            v35 = (v35 & 0xff00ff00ff00ff00) >> 8 | (v35 & 0xff00ff00ff00ff) << 8;
            v35 = (v35 & 0xffff0000ffff0000) >> 0x10 | (v35 & 0xffff0000ffff) << 0x10;
            v35 = v45 + ((LZCOUNT(v35 >> 0x20 | v35 << 0x20) as u64) >> 3) & v44;
            v45 = *((v40 as i64 + v35) as *mut u8) as u64;
            if b'\0' <= *((v40 as i64 + v35) as *mut u8) {
              v46 = *v40;
              v45 = CONCAT17(-(v46 < 0),CONCAT16(-((((v46 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v46 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v46 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v46 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v46 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v46 as u64) >> 8) as u8) < b'\0'),-((v46 as u8) < b'\0'))))))));
              v45 = (v45 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v45 & 0x5555555555555555) << 1;
              v45 = (v45 & 0xcccccccccccccccc) >> 2 | (v45 & 0x3333333333333333) << 2;
              v45 = (v45 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v45 & 0xf0f0f0f0f0f0f0f) << 4;
              v45 = (v45 & 0xff00ff00ff00ff00) >> 8 | (v45 & 0xff00ff00ff00ff) << 8;
              v45 = (v45 & 0xffff0000ffff0000) >> 0x10 | (v45 & 0xffff0000ffff) << 0x10;
              v35 = (LZCOUNT(v45 >> 0x20 | v45 << 0x20) as u64) >> 3;
              v45 = *((v40 as i64 + v35) as *mut u8) as u64;
            }
            v38 = ((v90 as u32) >> 0x18) as u8;
            *((v40 as i64 + v35) as *mut u8) = v38 >> 1;
            *((v40 as i64 + (v35 - 8 & v44) + 8) as *mut u8) = v38 >> 1;
            v40[v35 * -3 + -3] = v16._0_8_;
            v40[v35 * -3 + -2] = v16._8_8_;
            v40[v35 * -3 + -1] = 0;
            v52._0_8_ = v34[2] - (v45 & 1);
            v52._8_8_ = v34[3] + 1;
            *(&mut v34[2] as *mut [u8; 16]) = v52._0_16_;
            v40[v35 * -3 + -1] = v40[v35 * -3 + -1] + 1;
          }
          else {
            *((v16._8_8_ + -8) as *mut i64) = *((v16._8_8_ + -8) as *mut i64) + 1;
          }
          v34 = v21;
        }
        v46 = *v34;
        *v34 = v46 + -1;
        LORelease();
        if v46 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v21);
        }
      }
    }
    /* kuna: unstructured goto to label_105ccd6f0 */ panic!("kuna: unstructured goto to label_105ccd6f0");
  }
// label_105ccd994:
  v24._0_16_ = v9._0_16_;
  v59._0_16_ = v4._0_16_;
  if v39 != 0 { // branch-flip
    if v43 != 0 {
      /* kuna: unstructured goto to label_105cce904 */ panic!("kuna: unstructured goto to label_105cce904");
    }
    v16._0_8_ = 0;
    v16._8_8_ = a2 + 0x118;
  }
  else {
    v16._0_8_ = 1;
    if v43 == 0 {
      v16._0_8_ = 2;
    }
    v16._8_8_ = v43;
  }
  v89 = 0;
  v86 = v11;
  v87 = v12;
  v88 = v13;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(v16);
  memcpy(v17,v16,0x120);
// label_105ccda0c:
  if v18[0] as u32 != 0 {
    v40 = *((v18 as i64 + (ZEXT48(v18[0] as u32) * 2 + -1) * 2 * 4) as *mut *mut i64);
    if (*v40 != 1 || (v44 = *((v18 as i64 + ZEXT48(v18[0] as u32) * 4 * 4) as *mut u64), *(&mut v40[99] as *mut u32) <= v44)) {
      /* kuna: unstructured goto to label_105cce0f4 */ panic!("kuna: unstructured goto to label_105cce0f4");
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextB18_(v17);
    v45 = v40[v44 * 0xf + 0x69];
    v34 = v40[v44 * 0xf + 0x68] as *mut i64;
    if (v40[v44 * 0xf + 0x67] as u64) <= 1 {
      v45 = v40[v44 * 0xf + 0x67];
      v34 = &mut v40[v44 * 0xf + 0x68];
    }
    v46 = v45 * 0x58;
    v15 = &mut v34[-0xb] as *mut [u8; 16];
    loop {
      v49 = v15;
      if v46 == 0 {
        /* kuna: unstructured goto to label_105ccda0c */ panic!("kuna: unstructured goto to label_105ccda0c");
      }
      v15 = (v49[5] as i64 + 8) as *mut [u8; 16];
      v46 -= 0x58;
      if !(*((v49[10] as i64 + 8) as *mut u8) != 0x1) {
        break;
      }
    }
    if *((v49[6] as i64 + 8) as *mut u8) != 0x2 {
      v54 = *((v49[6] as i64 + 9) as *mut u64);
      v53 = *((v49[7] as i64 + 1) as *mut u64);
      v52._0_16_ = *((v49[7] as i64 + 8) as *mut [u8; 16]);
      v94 = SUB164(v52._0_16_,0xc);
      v93 = SUB164(v52._0_16_,8);
      v92 = SUB164(v52._0_16_,4);
      v89._0_1_ = ((v54 as u64) >> 0x38) as u8;
      v88 = ((v54 as u64) >> 0x28) as u16;
      v87 = ((v54 as u64) >> 0x18) as u16;
      v86._1_3_ = v54 as [u8; 3];
      v91._1_3_ = SUB163(v52._0_16_,1);
      v91._0_1_ = ((v53 as u64) >> 0x38) as u8;
      v90 = ((v53 as u64) >> 0x18) as u32;
      v89._1_3_ = v53 as [u8; 3];
      v16._0_16_ = *v15;
      v86 = CONCAT31(v86._1_3_,*((v49[6] as i64 + 8) as *mut u8));
      v95 = v15;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v19,&mut v49[0xb],&mut v34[v45 * 0xb],v16);
      if v5[0] != 0x2 {
        v46 = v40[v44 * 0xf + 100];
        v34 = v40[v44 * 0xf + 0x65] as *mut i64;
        v33 = *v34;
        *v34 = v33 + 1;
        if v46 != 2 { // branch-flip
          if v46 != 1 {
            if 0 <= v33 {
              v46 = 1;
              v44 = v40[v44 * 0xf + 0x66];
              v22 = v34;
              v109 = v44;
              v30 = 1;
              /* kuna: unstructured goto to label_105ccdb54 */ panic!("kuna: unstructured goto to label_105ccdb54");
            }
            (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
            return;
          }
          if v33 < 0 {
            (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
            return;
          }
          v46 = 0;
          v44 = v40[v44 * 0xf + 0x66];
          v22 = v34;
          v109 = v44;
          v30 = 0;
          if v44 != 0 {
            /* kuna: unstructured goto to label_105ccdb74 */ panic!("kuna: unstructured goto to label_105ccdb74");
          }
// label_105ccdcec:
          if v46 != 0 {
            /* kuna: unstructured goto to label_105cce0dc */ panic!("kuna: unstructured goto to label_105cce0dc");
          }
          v46 = *v22;
          *v22 = v46 + -1;
          LORelease();
        }
        else {
          if v33 < 0 {
            (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
            return;
          }
          v46 = 2;
          v44 = v40[v44 * 0xf + 0x66];
          v22 = v34;
          v109 = v44;
          v30 = 2;
// label_105ccdb54:
          v22 = v34;
          v109 = v44;
          if v44 == 0 {
            /* kuna: unstructured goto to label_105ccdcec */ panic!("kuna: unstructured goto to label_105ccdcec");
          }
// label_105ccdb74:
          v1 = &mut v34[2] as *mut u64;
          v22 = v34;
          v52._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v1,v44);
          v40 = SUB168(v52._0_16_,8);
          v51 = SUB168(v52._0_16_,0);
          if v51 == core::ptr::null_mut__ {
            v46 = v30;
            /* kuna: unstructured goto to label_105ccdcec */ panic!("kuna: unstructured goto to label_105ccdcec");
          }
          v7._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(v1,v44);
          v46 = SUB168(v7._0_16_,0);
          v54 = 0; // branch-flip
          if v46 != 0 {
            v54 = SUB168(v7._0_16_,8);
          }
          else {
            v46 = 1;
          }
          v7._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(v46,v54);
          v81 = SUB166(v7._0_16_,2);
          v27 = SUB162(v7._0_16_,0);
          v83 = SUB166(v7._0_16_,10);
          v82 = SUB162(v7._0_16_,8);
          if v58._8_8_ != 0 { // branch-flip
            v45 = v44;
            if 8 <= v44 { // branch-flip
              v35 = 0;
              v47 = v1;
              loop {
                v48 = &mut v47[1];
                v35 = (*v47 ^ (v35 >> 0x3b | v35 << 5)) * 0x517cc1b727220a95;
                v45 -= 8;
                v47 = v48;
                if !(7 < v45) {
                  break;
                }
              }
            }
            else {
              v35 = 0;
              v48 = v1;
            }
            v47 = v48;
            if 4 <= v45 {
              v47 = (v48 as i64 + 4) as *mut u64;
              v35 = (*(v48 as *mut u32) as u64 ^ (v35 >> 0x3b | v35 << 5)) * 0x517cc1b727220a95;
              v45 -= 4;
            }
            while v45 != 0 {
              v48 = (v47 as i64 + 1) as *mut u64;
              v35 = (*(v47 as *mut u8) as u64 ^ (v35 >> 0x3b | v35 << 5)) * 0x517cc1b727220a95;
              v45 -= 1;
              v47 = v48;
            }
            v46 = 0;
            v35 = ((v35 >> 0x3b | v35 << 5) ^ 0xff) * 0x517cc1b727220a95;
            v53 = v20._0_8_;
            v10 = v20._8_8_;
            v38 = (v35 >> 0x39) as u8;
            v35 &= v20._8_8_;
            v54 = *((v20._0_8_ + v35) as *mut u64);
            v45 = CONCAT17(-(((v54 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v54 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v54 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v54 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v54 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v54 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v54 as u64) >> 8) as u8 == v38),-(v54 as u8 == v38))))))));
            loop {
              v45 &= 0x8080808080808080;
              if v45 != 0 {
                loop {
                  v2 = (v45 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v45 >> 7 & 0xff00ff00ff00ff) << 8;
                  v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                  v33 = v53 + (v35 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x18;
                  if (v44 == *((v33 + -0x10) as *mut u64) && (v41 = *((v33 + -0x18) as *mut i64), memcmp(v1,(v41 + 0x10) as *mut (),v44) == 0)) {
                    v57 = *((v33 + -8) as *mut u64);
                    /* kuna: unstructured goto to label_105ccdd54 */ panic!("kuna: unstructured goto to label_105ccdd54");
                  }
                  v45 = v45 - 1 & v45;
                  if !(v45 != 0) {
                    break;
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(((v54 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v54 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v54 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v54 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v54 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v54 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v54 as u64) >> 8) as u8 == 0xff),-(v54 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v46 += 8;
              v35 = v35 + v46 & v10;
              v54 = *((v53 + v35) as *mut u64);
              v45 = CONCAT17(-(((v54 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v54 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v54 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v54 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v54 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v54 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v54 as u64) >> 8) as u8 == v38),-(v54 as u8 == v38))))))));
            }
            v57 = 0;
          }
          else {
            v57 = 0;
          }
// label_105ccdd54:
          v46 = *SUB168(v7._0_16_,0);
          *SUB168(v7._0_16_,0) = v46 + 1;
          if v46 < 0 {
            (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
            return;
          }
          v34 = CONCAT62(v81,v27) as *mut i64;
          v46 = CONCAT62(v83,v82);
          __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(&mut v19,v51,v40);
          v42 = v21;
          v97 = v21 as i64 + v5._0_8_;
          v74 = 0;
          v73 = 0;
          v72 = 0;
          v71 = 0;
          v86 = 0;
          v87 = 0;
          v89 &= 0xffffff00;
          v90 = 0;
          v91 &= 0xffffff00;
          v92 = 0;
          v93 &= 0xffffff00;
          v94 = 0;
          v95 = (((v95 as u64) >> 8 & 0xffffff) << 8) as *mut [u8; 16];
          v96 = v21;
          v7._8_8_ = 0;
          v7._0_8_ = v16._8_8_;
          v16._0_16_ = v7._0_16_ << 0x40;
          v101 = 0;
          v102 = 0;
          v98 = 0;
          v99 = 0;
          v100 = 0;
          v103._0_16_ = ZEXT216(v23);
          v104 = 0;
          v105 = 0xffffffff;
          v106 = 0;
          __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtCshRqPpPxSssl_21unicode_normalization9recompose14RecompositionsNtNtNtBU_3str4iter5CharsEECs3D23YHuNlAj_7deltadb(&mut v23,v16);
          if v19 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v19,1);
          }
          v61 = CONCAT62(v71,v23) as *mut i64;
          v6._8_2_ = v72;
          v6._0_8_ = v61 as u64;
          v6._10_6_ = v73;
          v29 = SUB168(v6._0_16_,8);
          v62 = CONCAT62(v75,v74);
          v25 = v34;
          v60 = v46;
          v34 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtBU_6string6StringETB22_jEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_ECs3D23YHuNlAj_7deltadb(v24,&mut v25) as *mut i64;
          if v34 != core::ptr::null_mut__ { // branch-flip
            if (v34[2] as *mut i64 != v40 || (v37 = v34[1] as *mut (), memcmp(v37,v51,v40 as u64) != 0)) {
              if v57 > (v34[3] as u64) {
                if (v40 as i64) < 0 {
                  /* kuna: unstructured goto to label_105cce8f8 */ panic!("kuna: unstructured goto to label_105cce8f8");
                }
                if v40 != core::ptr::null_mut__ { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut ();
                  v50 = v40;
                  if v56 == core::ptr::null_mut__ {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v50); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                  }
                  memcpy(v56,v51,v40 as u64);
                  v51 = v56;
                }
                else {
                  v51 = 0x1 as *mut ();
                  v56 = 0x1 as *mut ();
                }
                if *v34 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[1],*v34,1);
                }
                *v34 = v40 as i64;
                v34[1] = v51 as i64;
                v34[2] = v40 as i64;
                v34[3] = v57;
              }
            }
            else {
              if v57 <= (v34[3] as u64) {
                v57 = v34[3];
              }
              v34[3] = v57;
            }
            v46 = *v25;
            *v25 = v46 + -1;
            LORelease();
            if v46 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v25);
            }
            if v61 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v61,1);
            }
            v46 = *(CONCAT62(v81,v27) as *mut i64);
            *(CONCAT62(v81,v27) as *mut i64) = v46 + -1;
            LORelease();
            if v46 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v27);
            }
          }
          else {
            v42 = CONCAT62(v81,v27) as *mut i64;
            v50 = CONCAT62(v83,v82) as *mut i64;
            __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(&mut v23,v51,v40);
            v34 = CONCAT62(v73,v72) as *mut i64;
            v97 = v34 as i64 + CONCAT62(v75,v74);
            v68 = 0;
            v67 = 0;
            v66 = 0;
            v65 = 0;
            v86 = 0;
            v87 = 0;
            v89 &= 0xffffff00;
            v90 = 0;
            v91 &= 0xffffff00;
            v92 = 0;
            v93 &= 0xffffff00;
            v94 = 0;
            v95 = (((v95 as u64) >> 8 & 0xffffff) << 8) as *mut [u8; 16];
            v8._8_8_ = 0;
            v8._0_8_ = v16._8_8_;
            v16._0_16_ = v8._0_16_ << 0x40;
            v101 = 0;
            v102 = 0;
            v98 = 0;
            v99 = 0;
            v100 = 0;
            v103._0_16_ = ZEXT216(v26);
            v104 = 0;
            v105 = 0xffffffff;
            v106 = 0;
            v96 = v34;
            __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtCshRqPpPxSssl_21unicode_normalization9recompose14RecompositionsNtNtNtBU_3str4iter5CharsEECs3D23YHuNlAj_7deltadb(&mut v26,v16);
            if CONCAT62(v71,v23) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,CONCAT62(v71,v23),1);
            }
            v5._2_6_ = v65;
            v5._0_2_ = v26;
            v5._8_2_ = v66;
            v5._10_6_ = v67;
            v107 = CONCAT62(v69,v68);
            v19 = v42;
            v21 = v50;
            if (v40 as i64) < 0 {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v55);
// label_105cce8f8:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v56);
              /* kuna: unstructured goto to label_105cce904 */ panic!("kuna: unstructured goto to label_105cce904");
            }
            if v40 != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut ();
              if v37 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v40);
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v50);
              }
              memcpy(v37,v51,v40 as u64);
              v55 = v37;
            }
            else {
              v37 = 0x1 as *mut ();
              v55 = 0x1 as *mut ();
            }
            v16._8_8_ = v37 as i64;
            v16._0_8_ = v40 as u64;
            v88 = SUB162(v52._0_16_,0xe);
            v87 = SUB162(v52._0_16_,0xc);
            v86 = SUB164(v52._0_16_,8);
            v90 = (v57 >> 0x20) as u32;
            v89 = v57 as u32;
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtBT_6string6StringETB21_jEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(&mut v23,v24,&mut v19,v16);
            v46 = CONCAT62(v71,v23);
            if (v46 != -1 && (v46 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v73,v72),v46,1);
            }
            v46 = *v25;
            *v25 = v46 + -1;
            LORelease();
            if v46 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v25);
            }
            if v61 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v61,1);
            }
          }
// label_105cce0dc:
          v46 = *v22;
          *v22 = v46 + -1;
          LORelease();
        }
        if v46 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v22);
        }
      }
    }
    /* kuna: unstructured goto to label_105ccda0c */ panic!("kuna: unstructured goto to label_105ccda0c");
  }
// label_105cce0f4:
  v62 = SUB168(v9._0_16_,8);
  v29 = SUB168(v9._0_16_,0);
  v64 = SUB168(v4._0_16_,8);
  v63 = SUB168(v4._0_16_,0);
  v25 = core::ptr::null_mut__;
  v60 = 8;
  v61 = core::ptr::null_mut__;
  v67 = SUB166(v9._0_16_,10);
  v66 = SUB162(v9._0_16_,8);
  v65 = SUB166(v9._0_16_,2);
  v26 = SUB162(v9._0_16_,0);
  v69 = SUB166(v4._0_16_,2);
  v68 = SUB162(v4._0_16_,0);
  v70 = v64; // branch-flip
  if v39 != 0 {
    if v43 != 0 {
// label_105cce904:
      v43 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105cce91c:
      v16._0_8_ = v43;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_winning_basename_came_from_a_valid_pathinternal_error__entered_unreachable_code__Equal_Delete_should_match_up_created_leaf_should_have_a_file_versioncreated_leaf_should_have_a_logical_pathguarded_above_,0x27,v16,0x109937c40,0x109938050);
      (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
      return;
    }
    v16._0_8_ = 0;
    v43 = a2 + 0x118;
  }
  else {
    v16._0_8_ = 1;
    if v43 == 0 {
      v16._0_8_ = 2;
    }
  }
  v89 = 0;
  v16._8_8_ = v43;
  v86 = v11;
  v87 = v12;
  v88 = v13;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(v16);
  memcpy(v17,v16,0x120);
// label_105cce164:
  loop {
    if v18[0] as u32 == 0 {
// label_105cce73c:
      *a0 = v25 as u64;
      a0[1] = v60;
      a0[2] = v61 as u64;
      a0[3] = v29;
      v4._8_8_ = v63;
      v4._0_8_ = v62;
      *(&mut a0[4] as *mut [u8; 16]) = v4._0_16_;
      a0[6] = v64;
      v43 = CONCAT62(v67,v66);
      if v43 != 0 {
        if v70 != 0 {
          v40 = CONCAT62(v65,v26) as *mut i64;
          v34 = &mut v40[1];
          v39 = *v40;
          v44 = CONCAT17(-(0 <= v39),CONCAT16(-(b'\0' <= (((v39 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v39 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v39 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v39 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v39 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v39 as u64) >> 8) as u8)),-(b'\0' <= (v39 as u8))))))))) & 0x8080808080808080;
          v39 = v70;
          loop {
            while v44 == 0 {
              v42 = &mut v34[1];
              v46 = *v34;
              v40 = &mut v40[-0x10];
              v44 = CONCAT17(-(0 <= v46),CONCAT16(-(b'\0' <= (((v46 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v46 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v46 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v46 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v46 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v46 as u64) >> 8) as u8)),-(b'\0' <= (v46 as u8))))))))) & 0x8080808080808080;
              v34 = v42;
            }
            v45 = (v44 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v44 >> 7 & 0xff00ff00ff00ff) << 8;
            v45 = (v45 & 0xffff0000ffff0000) >> 0x10 | (v45 & 0xffff0000ffff) << 0x10;
            v36 = (v40 as i64 + (LZCOUNT(v45 >> 0x20 | v45 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
            v42 = *v36 as *mut i64;
            v46 = *v42;
            *v42 = v46 + -1;
            LORelease();
            if v46 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v36);
            }
            v44 = v44 - 1 & v44;
            v39 -= 1;
            if !(v39 != 0) {
              break;
            }
          }
        }
        v39 = v43 * 0x11 + 0x19;
        if v39 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v65,v26) + v43 * -0x10 + -0x10,v39,8);
        }
      }
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtBV_6string6StringETB23_jEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v24);
      v54 = v20._8_8_;
      if v20._8_8_ != 0 {
        if v58._8_8_ != 0 {
          v34 = (v20._0_8_ + 8) as *mut i64;
          v43 = *(v20._0_8_ as *mut i64);
          v44 = CONCAT17(-(0 <= v43),CONCAT16(-(b'\0' <= (((v43 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v43 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v43 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v43 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v43 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v43 as u64) >> 8) as u8)),-(b'\0' <= (v43 as u8))))))))) & 0x8080808080808080;
          v40 = v20._0_8_ as *mut i64;
          v43 = v58._8_8_;
          loop {
            while v44 == 0 {
              v42 = &mut v34[1];
              v39 = *v34;
              v40 = &mut v40[-0x18];
              v44 = CONCAT17(-(0 <= v39),CONCAT16(-(b'\0' <= (((v39 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v39 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v39 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v39 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v39 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v39 as u64) >> 8) as u8)),-(b'\0' <= (v39 as u8))))))))) & 0x8080808080808080;
              v34 = v42;
            }
            v45 = (v44 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v44 >> 7 & 0xff00ff00ff00ff) << 8;
            v45 = (v45 & 0xffff0000ffff0000) >> 0x10 | (v45 & 0xffff0000ffff) << 0x10;
            v42 = v40[-(((LZCOUNT(v45 >> 0x20 | v45 << 0x20) as u64) >> 3) as i32) as i64 * 3 + -3] as *mut i64;
            v39 = *v42;
            *v42 = v39 + -1;
            LORelease();
            if v39 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v40[-(((LZCOUNT(v45 >> 0x20 | v45 << 0x20) as u64) >> 3) as i32) as i64 * 3 + -3]);
            }
            v44 = v44 - 1 & v44;
            v43 -= 1;
            if !(v43 != 0) {
              break;
            }
          }
        }
        v43 = v54 * 0x19 + 0x21;
        if v43 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20._0_8_ + v54 * -0x18 + -0x18,v43,8);
        return;
      }
      return;
    }
    v40 = *((v18 as i64 + (ZEXT48(v18[0] as u32) * 2 + -1) * 2 * 4) as *mut *mut i64);
    if (*v40 != 1 || (v44 = *((v18 as i64 + ZEXT48(v18[0] as u32) * 4 * 4) as *mut u64), *(&mut v40[99] as *mut u32) <= v44)) {
      /* kuna: unstructured goto to label_105cce73c */ panic!("kuna: unstructured goto to label_105cce73c");
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextB18_(v17);
    v45 = v40[v44 * 0xf + 0x69];
    v34 = v40[v44 * 0xf + 0x68] as *mut i64;
    if (v40[v44 * 0xf + 0x67] as u64) <= 1 {
      v45 = v40[v44 * 0xf + 0x67];
      v34 = &mut v40[v44 * 0xf + 0x68];
    }
    v43 = v45 * 0x58;
    v15 = &mut v34[-0xb] as *mut [u8; 16];
    loop {
      v49 = v15;
      if v43 == 0 {
        /* kuna: unstructured goto to label_105cce164 */ panic!("kuna: unstructured goto to label_105cce164");
      }
      v15 = (v49[5] as i64 + 8) as *mut [u8; 16];
      v43 -= 0x58;
      if !(*((v49[10] as i64 + 8) as *mut u8) != 0x1) {
        break;
      }
    }
    if *((v49[6] as i64 + 8) as *mut u8) != 0x2 {
      v54 = *((v49[6] as i64 + 9) as *mut u64);
      v53 = *((v49[7] as i64 + 1) as *mut u64);
      v9._0_16_ = *((v49[7] as i64 + 8) as *mut [u8; 16]);
      v94 = SUB164(v9._0_16_,0xc);
      v93 = SUB164(v9._0_16_,8);
      v92 = SUB164(v9._0_16_,4);
      v89._0_1_ = ((v54 as u64) >> 0x38) as u8;
      v88 = ((v54 as u64) >> 0x28) as u16;
      v87 = ((v54 as u64) >> 0x18) as u16;
      v86._1_3_ = v54 as [u8; 3];
      v91._1_3_ = SUB163(v9._0_16_,1);
      v91._0_1_ = ((v53 as u64) >> 0x38) as u8;
      v90 = ((v53 as u64) >> 0x18) as u32;
      v89._1_3_ = v53 as [u8; 3];
      v16._0_16_ = *v15;
      v86 = CONCAT31(v86._1_3_,*((v49[6] as i64 + 8) as *mut u8));
      v95 = v15;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v19,&mut v49[0xb],&mut v34[v45 * 0xb],v16);
      if v5[0] != 0x2 {
        v9._0_16_ = *((v108 + 8) as *mut [u8; 16]);
        v4._0_16_ = *((v108 + 0x18) as *mut [u8; 16]);
        v73 = SUB166(v9._0_16_,10);
        v72 = SUB162(v9._0_16_,8);
        v71 = SUB166(v9._0_16_,2);
        v23 = SUB162(v9._0_16_,0);
        v76 = SUB168(v4._0_16_,8);
        v75 = SUB166(v4._0_16_,2);
        v74 = SUB162(v4._0_16_,0);
        v77 = *((v108 + 0x28) as *mut u64);
        v43 = v40[v44 * 0xf + 100];
        v34 = v40[v44 * 0xf + 0x65] as *mut i64;
        v39 = *v34;
        *v34 = v39 + 1;
        if v43 != 0 { // branch-flip
          if v43 != 1 { // branch-flip
            if v39 < 0 {
              (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
              return;
            }
            v43 = v40[v44 * 0xf + 0x66];
            v79 = v43;
            v32 = v34;
            v78 = 2;
          }
          else {
            if v39 <= -1 {
              (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
              return;
            }
            v43 = v40[v44 * 0xf + 0x66];
            v79 = v43;
            v32 = v34;
            v78 = 0;
          }
        }
        else {
          if v39 < 0 {
            (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
            return;
          }
          v43 = v40[v44 * 0xf + 0x66];
          v79 = v43;
          v32 = v34;
          v78 = 1;
        }
        if v43 != 0 {
          v32 = v34;
          v9._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(&mut v34[2],v43);
          v44 = SUB168(v9._0_16_,8);
          v51 = SUB168(v9._0_16_,0);
          if v51 != core::ptr::null_mut__ {
            v9._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v34[2],v43);
            v43 = SUB168(v9._0_16_,0);
            v54 = 0; // branch-flip
            if v43 != 0 {
              v54 = SUB168(v9._0_16_,8);
            }
            else {
              v43 = 1;
            }
            v9._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(v43,v54);
            v80 = SUB168(v9._0_16_,8);
            v28 = SUB168(v9._0_16_,0);
            if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_ECs3D23YHuNlAj_7deltadb(&mut v26,&mut v28) & 1 != 0 { // branch-flip
              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v29,&mut v23);
              if v78 == 1 {
                v43 = *v32;
                *v32 = v43 + 1;
                if v43 < 0 {
                  (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
                  return;
                }
                __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(&mut v26,v32,v79);
              }
            }
            else {
              v34 = v80;
              v40 = v28;
              v43 = *v28;
              *v28 = v43 + 1;
              if v43 < 0 {
                (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
                return;
              }
              __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(&mut v30,v51,v44);
              v42 = v22;
              v97 = v22 as i64 + v109;
              v84 = 0;
              v83 = 0;
              v82 = 0;
              v81 = 0;
              v86 = 0;
              v87 = 0;
              v89 &= 0xffffff00;
              v90 = 0;
              v91 &= 0xffffff00;
              v92 = 0;
              v93 &= 0xffffff00;
              v94 = 0;
              v95 = (((v95 as u64) >> 8 & 0xffffff) << 8) as *mut [u8; 16];
              v96 = v22;
              v9._8_8_ = 0;
              v9._0_8_ = v16._8_8_;
              v16._0_16_ = v9._0_16_ << 0x40;
              v101 = 0;
              v102 = 0;
              v98 = 0;
              v99 = 0;
              v100 = 0;
              v103._0_16_ = ZEXT216(v27);
              v104 = 0;
              v105 = 0xffffffff;
              v106 = 0;
              __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtCshRqPpPxSssl_21unicode_normalization9recompose14RecompositionsNtNtNtBU_3str4iter5CharsEECs3D23YHuNlAj_7deltadb(&mut v27,v16);
              if v30 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v30,1);
              }
              v19 = v40;
              v21 = v34;
              v5._2_6_ = v81;
              v5._0_2_ = v27;
              v5._8_2_ = v82;
              v5._10_6_ = v83;
              v107 = CONCAT62(v85,v84);
              if v59._8_8_ != 0 {
                v35 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtB1V_6string6StringEECs3D23YHuNlAj_7deltadb(v31,&mut v19);
                v2 = v107;
                v34 = v21;
                v40 = v19;
                v43 = 0;
                v53 = v24._0_8_;
                v10 = v24._8_8_;
                v38 = (v35 >> 0x39) as u8;
                v14 = v5._8_8_;
                v35 &= v24._8_8_;
                v54 = *((v24._0_8_ + v35) as *mut u64);
                v45 = CONCAT17(-(((v54 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v54 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v54 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v54 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v54 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v54 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v54 as u64) >> 8) as u8 == v38),-(v54 as u8 == v38))))))));
                loop {
                  v45 &= 0x8080808080808080;
                  if v45 != 0 {
                    loop {
                      v3 = (v45 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v45 >> 7 & 0xff00ff00ff00ff) << 8;
                      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
                      v39 = v53 + (v35 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v10) * -0x48;
                      v42 = *((v39 + -0x48) as *mut *mut i64);
                      if v40 != v42 && v34 == *((v39 + -0x40) as *mut *mut i64) { // branch-flip
                        if memcmp(&mut v40[2],&mut v42[2],v34 as u64) == 0 {
// label_105cce4e4:
                          if (v2 == *((v39 + -0x28) as *mut u64) && (v37 = *((v39 + -0x30) as *mut *mut ()), memcmp(v14 as *mut (),v37,v2) == 0)) {
                            v43 = *v40;
                            *v40 = v43 + -1;
                            LORelease();
                            if v43 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v19);
                            }
                            if v5._0_8_ != 0 {
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
                            }
                            if (*((v39 + -0x10) as *mut u64) == v44 && (v37 = *((v39 + -0x18) as *mut *mut ()), memcmp(v37,v51,v44) == 0)) {
                              /* kuna: unstructured goto to label_105cce59c */ panic!("kuna: unstructured goto to label_105cce59c");
                            }
                            __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v19,&mut v28[2],v80);
                            v43 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v19,*((v39 + -0x18) as *mut u64),*((v39 + -0x10) as *mut u64));
                            if v43 != 0 {
                              /* kuna: unstructured goto to label_105cce91c */ panic!("kuna: unstructured goto to label_105cce91c");
                            }
                            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v29,&mut v23);
                            v43 = v79;
                            v40 = v32;
                            v39 = *v32;
                            *v32 = v39 + 1;
                            if v39 < 0 {
                              (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
                              return;
                            }
                            v16._8_8_ = v21 as i64;
                            v16._0_8_ = v19 as u64;
                            v88 = SUB162(v5._0_16_,6);
                            v87 = SUB162(v5._0_16_,4);
                            v86 = SUB164(v5._0_16_,0);
                            v9._0_16_ = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(v16);
                            v34 = v61;
                            if v61 == v25 {
                              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v25);
                            }
                            v42 = (v60 + v34 as i64 * 0x20) as *mut i64;
                            *v42 = v40 as i64;
                            v42[1] = v43;
                            v42[2] = SUB168(v9._0_16_,0);
                            v42[3] = SUB168(v9._0_16_,8);
                            v61 = (v34 as i64 + 1) as *mut i64;
                            if v78 == 1 {
                              v43 = *v32;
                              *v32 = v43 + 1;
                              if v43 < 0 {
                                (*(SoftwareBreakpoint(1,0x105cce948) as *mut *const ()))();
                                return;
                              }
                              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(&mut v26,v32,v79);
                            }
                            v43 = *v28;
                            *v28 = v43 + -1;
                            LORelease();
                            if v43 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v28);
                            }
                            /* kuna: unstructured goto to label_105cce5c8 */ panic!("kuna: unstructured goto to label_105cce5c8");
                          }
                        }
                      }
                      else if v40 == v42 && v34 == *((v39 + -0x40) as *mut *mut i64) {
                        /* kuna: unstructured goto to label_105cce4e4 */ panic!("kuna: unstructured goto to label_105cce4e4");
                      }
                      v45 = v45 - 1 & v45;
                      if !(v45 != 0) {
                        break;
                      }
                    }
                  }
                  if NEON_umaxv(CONCAT17(-(((v54 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v54 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v54 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v54 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v54 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v54 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v54 as u64) >> 8) as u8 == 0xff),-(v54 as u8 == 0xff)))))))),1) & 1 != 0 {
                    break;
                  }
                  v43 += 8;
                  v35 = v35 + v43 & v10;
                  v54 = *((v53 + v35) as *mut u64);
                  v45 = CONCAT17(-(((v54 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v54 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v54 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v54 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v54 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v54 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v54 as u64) >> 8) as u8 == v38),-(v54 as u8 == v38))))))));
                }
              }
              v43 = *v40;
              *v40 = v43 + -1;
              LORelease();
              if v43 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v19);
              }
              if v5._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
              }
            }
// label_105cce59c:
            v43 = *v28;
            *v28 = v43 + -1;
            LORelease();
            if v43 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v28);
            }
          }
        }
// label_105cce5c8:
        v43 = *v32;
        *v32 = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v32);
        }
      }
    }
  }
}
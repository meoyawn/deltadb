// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d8ece0; symbol: __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtB8_7storage16StorageAllocatorE19import_missing_fromB15_EB8_

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtB8_7storage16StorageAllocatorE19import_missing_fromB15_EB8_(mut a0: *mut *mut *mut *mut *mut *mut *mut i64, mut a1: *mut *mut *mut *mut *mut *mut *mut i64) -> *mut u64 // early-return
{
  let mut v1: *mut u16; // tmp
  let mut v2: *mut [u8; 16]; // x10 | x9
  let mut v3: u64; // x20 | x23
  let mut v4: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3f8 | stack - 0x818 | x22 | x27 | x8
  let mut v5: *mut [u8; 16]; // x11
  let mut v6: [u8; 8]; // stack - 0x220 | stack - 0x400 | stack - 0x430 | stack - 0x440 | stack - 0x7e0 | x24 | x8 | x9
  let mut v7: [u8; 8]; // stack - 0x220 | stack - 0x400 | stack - 0x438 | stack - 0x5e0 | x1 | x19 | x24 | x8
  let mut v8: [u8; 8]; // stack - 0x400 | x1 | x19
  let mut v9: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x3d8 | stack - 0x610 | stack - 0x678 | stack - 0x868 | x20 | x21 | x8
  let mut v10: u64; // x21 | x27 | x28 | x9
  let mut v11: u32; // w10
  let mut v12: u8; // stack - 0x218 | stack - 0x5d8 | w9
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x210 | stack - 0x5e0 | stack - 0x660 | stack - 0x691 | stack - 0x697 | stack - 0x698
  let mut v14: [u8; 16]; // q0 | stack - 0x400 | stack - 0x650 | stack - 0x691 | stack - 0x697 | stack - 0x698
  let mut v15: [u8; 16]; // q1 | stack - 0x3f0 | stack - 0x640 | stack - 0x688 | stack - 0x689 | stack - 0x690
  let mut v16: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3d8 | stack - 0x3f8 | stack - 0x600 | stack - 0x628 | stack - 0x800 | stack - 0x808 | x0 | x19 | x23 | x28 | x8
  let mut v17: [u8; 16]; // d1 | q0 | stack - 0x204 | stack - 0x208 | stack - 0x20f | stack - 0x210 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x768 | stack - 0x770 | x8
  let mut v18: [u8; 16]; // tmp
  let mut v19: [u8; 16]; // q0 | stack - 0x220 | stack - 0x3e8 | stack - 0x400 | stack - 0x670 | stack - 0x6a0 | x1:x0 | x9
  let mut v20: *mut (); // stack - 0x620 | x23 | x8
  let mut v21: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5e0 | stack - 0x850 | x8 | x9
  let mut v22: [u8; 8]; // stack - 0x400 | stack - 0x858 | stack - 0x870 | x8 | x9
  let mut v23: [u8; 8]; // stack - 0x3f0 | stack - 0x400 | stack - 0x810 | stack - 0x820 | x13 | x8 | x9
  let mut v24: u8; // stack - 0x218 | stack - 0x5d8
  let mut v25: [u8; 7]; // stack - 0x217
  let mut v26: [u8; 7]; // stack - 0x217 | stack - 0x5d7
  let mut v27: i64; // d0 | stack - 0x400 | stack - 0x7b8 | x8
  let mut v28: i64; // d0 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x718 | x9
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x790
  let mut v30: [u8; 8]; // q0 | stack - 0x400 | stack - 0x650 | stack - 0x7e0 | stack - 0x820 | stack - 0x858 | stack - 0x860 | stack - 0x870 | x19 | x20 | x8 | x9
  let mut v31: u64; // d1 | stack - 0x3b0 | stack - 0x768
  let mut v32: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x5c0 | stack - 0x5e0 | stack - 0x6a0 | stack - 0x850 | x1 | x10 | x12 | x20 | x21 | x8 | x9
  let mut v33: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x220 | stack - 0x5e0 | stack - 0x628 | x19 | x20 | x8
  let mut v34: [u64; 7]; // d0 | d1 | q0 | q1 | stack - 0x370 | stack - 0x378 | stack - 0x380 | stack - 0x388 | stack - 0x390 | stack - 0x398 | stack - 0x3a0 | stack - 0x728 | stack - 0x730 | stack - 0x738 | stack - 0x740 | stack - 0x748 | stack - 0x750 | stack - 0x758 | w8
  let mut v35: u64; // stack - 0x6c8 | stack - 0x6e8 | x11
  let mut v36: i64; // stack - 0x700 | x9
  let mut v37: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x217 | stack - 0x6a0
  let mut v38: *mut *mut *mut *mut i64; // q0 | stack - 0x3f8 | stack - 0x7b0 | x10
  let mut v39: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x610 | x19 | x20 | x27 | x8
  let mut v40: [u8; 8]; // q1 | stack - 0x3f0 | stack - 0x640 | stack - 0x7e0 | stack - 0x810 | x10 | x11 | x13 | x14 | x8 | x9
  let mut v41: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x628 | x19 | x8
  let mut v42: [u8; 17]; // stack - 0x71
  let mut v43: i64; // stack - 0x5f8 | stack - 0x858 | x21 | x8
  let mut v44: [u8; 16]; // q0 | stack - 0x5c0 | x8
  let mut v45: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x210 | stack - 0x3f0 | stack - 0x5b0 | stack - 0x5d0 | stack - 0x7d8 | x1 | x11 | x19 | x20 | x28 | x8 | x9
  let mut v46: [u8; 16]; // d0 | q0 | q1 | stack - 0x400 | stack - 0x740
  let mut v47: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3c8 | stack - 0x3e8 | stack - 0x710 | w8 | x10 | x8
  let mut v48: u32; // stack - 0x208 | stack - 0x5c8 | w8
  let mut v49: bool; // tmpzr | w9 | zr
  let mut v50: bool; // tmpzr | zr
  let mut v51: bool; // tmpzr | w19 | zr
  let mut v52: bool; // tmpzr | zr
  let mut v53: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5e0 | x1 | x21
  let mut v54: *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x5e0 | x0 | x10 | x21 | x8
  let mut v55: *mut i64; // x0 | x12 | x23 | x8
  let mut v56: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x218 | stack - 0x220 | stack - 0x3c8 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x400 | stack - 0x5b0 | stack - 0x5d0 | stack - 0x5d8 | stack - 0x5e0 | stack - 0x7c8 | x19 | x25 | x27 | x8 | x9
  let mut v57: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x3f8 | stack - 0x610 | stack - 0x618 | stack - 0x800 | stack - 0x828 | x0 | x19 | x21 | x27 | x8 | x9
  let mut v58: *mut u64; // x10 | x24 | x8
  let mut v59: i64; // x8
  let mut v60: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3f8 | stack - 0x5d8 | x10 | x11 | x8 | x9
  let mut v61: [u8; 8]; // stack - 0x3f0 | stack - 0x7e0 | x11 | x14 | x8 | x9
  let mut v62: u64; // stack - 0x3e8 | x21 | x22 | x28 | x8 | x9
  let mut v63: u64; // x10 | x20 | x22 | x23 | x27 | x8 | x9
  let mut v64: *mut *mut *mut *mut *mut i64; // x9
  let mut v65: *mut i64; // x9
  let mut v66: *mut *mut *mut *mut *mut *mut i64; // x9
  let mut v67: u64; // d1 | q0 | stack - 0x400 | stack - 0x698 | x1 | x10 | x21
  let mut v68: i32; // w20
  let mut v69: [u8; 8]; // stack - 0x3f0 | stack - 0x400 | stack - 0x860 | x11 | x20 | x8 | x9
  let mut v70: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x210 | stack - 0x3f0 | stack - 0x5d0 | stack - 0x5e0 | stack - 0x618 | stack - 0x7d8 | stack - 0x840 | x0 | x1 | x19 | x20 | x23 | x28 | x8 | x9
  let mut v71: i64; // stack - 0x3f8 | x0 | x10 | x21
  let mut v72: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x258 | stack - 0x5e0 | x0 | x1 | x21
  let mut v73: i64; // stack - 0x3f0 | stack - 0x400 | stack - 0x7f0 | tmp_ldxn | x0 | x10 | x11 | x19 | x21 | x22 | x26 | x8
  let mut v74: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x258 | stack - 0x3f8 | stack - 0x818 | x22 | x24 | x8 | x9
  let mut v75: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3f8 | stack - 0x5f0 | stack - 0x808 | x23 | x24 | x9
  let mut v76: [u8; 8]; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x400 | stack - 0x5e0 | x0 | x1 | x24 | x8
  let mut v77: *mut u64; // stack - 0x608 | stack - 0x7f8 | x12 | x24 | x28 | x8 | x9
  let mut v78: *mut *mut *mut *mut *mut *mut i64; // d1 | x25
  let mut v79: u64; // x11 | x20 | x23 | x26
  let mut v80: u64; // x27 | x8
  let mut v81: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3f0 | stack - 0x400 | x27 | x9
  let mut v82: u64; // x20 | x22 | x23 | x27 | x28 | x8
  let mut v83: *mut *mut *mut *mut *mut i64; // stack - 0x3e0 | stack - 0x7e0 | x0 | x22 | x23 | x28 | x8
  let mut v84: u64; // q1
  let mut v85: *mut *mut *mut *mut *mut *mut i64; // q1
  let mut v86: u64; // d2
  let mut v87: u64; // q2
  let mut v88: i64; // stack - 0x858 | x21 | x8
  let mut v89: u64; // stack - 0x5e8 | stack - 0x810 | x1 | x13 | x20 | x21
  let mut v90: *mut u64; // stack - 0x3f8 | stack - 0x800 | stack - 0x808 | x0 | x19 | x23 | x28 | x8
  let mut v91: *mut *mut *mut *mut *mut i64; // stack - 0x7e0 | x0 | x14 | x23 | x9
  let mut v92: u64; // d1 | stack - 0x3f0 | stack - 0x7a8
  let mut v93: u64; // q1 | stack - 0x3e8 | stack - 0x7a0
  let mut v94: *mut *mut *mut *mut *mut i64; // stack - 0x798 | x9
  let mut v95: [u8; 16]; // q1 | stack - 0x3d0 | stack - 0x788
  let mut v96: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x778
  let mut v97: u64; // q0 | stack - 0x3b8 | stack - 0x770
  let mut v98: u64; // q1 | stack - 0x760
  let mut v99: u64; // d0 | stack - 0x758
  let mut v100: u64; // q0 | stack - 0x750
  let mut v101: u64; // d1 | stack - 0x748
  let mut v102: [u8; 16]; // d1 | q0 | q1 | stack - 0x3f0 | stack - 0x730
  let mut v103: *mut *mut *mut *mut *mut i64; // q1 | stack - 0x3e0 | stack - 0x720 | x8
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x3e8 | stack - 0x710 | x10
  let mut v105: *mut *mut *mut *mut *mut *mut i64; // stack - 0x708 | x11 | x8
  let mut v106: u64; // stack - 0x6f8 | x10
  let mut v107: u64; // stack - 0x6f0 | x8
  let mut v108: i64; // stack - 0x6e0 | x8
  let mut v109: i64; // stack - 0x6d8 | stack - 0x700 | x8 | x9
  let mut v110: u64; // stack - 0x6d0 | stack - 0x6f8 | x10
  let mut v111: u64; // stack - 0x6c8 | stack - 0x6e8 | x11
  let mut v112: u64; // stack - 0x6c0
  let mut v113: i64; // stack - 0x6b8 | stack - 0x700 | x9
  let mut v114: u64; // stack - 0x6b0 | stack - 0x6f8 | x10
  let mut v115: u64; // stack - 0x6a8 | stack - 0x6f0 | x8
  let mut v116: u8; // stack - 0x698 | w8
  let mut v117: [u8; 6]; // stack - 0x697
  let mut v118: u8; // stack - 0x691
  let mut v119: [u8; 7]; // stack - 0x690
  let mut v120: u8; // stack - 0x689
  let mut v121: u64; // q1 | stack - 0x688
  let mut v122: u64; // stack - 0x680 | x3
  let mut v123: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3d8 | stack - 0x678 | stack - 0x868 | x21 | x8
  let mut v124: i64; // stack - 0x670 | x9
  let mut v125: u8; // stack - 0x668 | w9
  let mut v126: [u8; 7]; // stack - 0x667
  let mut v127: u8; // stack - 0x660
  let mut v128: i64; // stack - 0x65f | x10 | x11
  let mut v129: i32; // stack - 0x657 | w13
  let mut v130: [u8; 3]; // stack - 0x653
  let mut v131: *mut (); // stack - 0x620 | x23 | x8
  let mut v132: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x210 | stack - 0x618 | x19 | x21 | x8
  let mut v133: *mut u64; // stack - 0x608 | x28
  let mut v134: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x600 | x19
  let mut v135: *mut u64; // stack - 0x5f0 | x9
  let mut v136: u64; // stack - 0x5e8 | stack - 0x810 | x1 | x13 | x21
  let mut v137: u8; // stack - 0x218 | stack - 0x5d8 | stack - 0x698 | w10 | w8 | w9
  let mut v138: [u8; 7]; // stack - 0x217 | stack - 0x5d7
  let mut v139: u32; // stack - 0x204 | stack - 0x5c4
  let mut v140: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5b0 | stack - 0x5d0 | x9
  let mut v141: *mut *mut *mut *mut *mut *mut i64; // stack - 0x5a8 | stack - 0x5c8 | x10
  let mut v142: *mut *mut *mut *mut *mut *mut i64; // stack - 0x5a0 | x8
  let mut v143: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x440
  let mut v144: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x438
  let mut v145: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x430
  let mut v146: u64; // stack - 0x428
  let mut v147: u64; // stack - 0x418
  let mut v148: u64; // stack - 0x218 | stack - 0x3f8 | stack - 0x5d8 | stack - 0x7c8 | stack - 0x800 | stack - 0x808 | stack - 0x818 | x0 | x10 | x11 | x19 | x22 | x23 | x8 | x9
  let mut v149: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x3e0 | stack - 0x400 | stack - 0x798 | stack - 0x7e0 | x0 | x11 | x23 | x8 | x9
  let mut v150: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3d8 | stack - 0x600 | stack - 0x678 | stack - 0x790 | stack - 0x868 | x19 | x21 | x8
  let mut v151: i64; // stack - 0x3d0 | stack - 0x3f0 | stack - 0x718 | x22 | x9
  let mut v152: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x220 | stack - 0x3c8 | stack - 0x3e8 | stack - 0x710 | x10 | x25
  let mut v153: *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x3c0 | stack - 0x708 | stack - 0x778 | x11 | x21 | x8
  let mut v154: u64; // q1 | stack - 0x3a8 | stack - 0x760
  let mut v155: *mut *mut *mut *mut *mut i64; // q1 | stack - 0x368 | stack - 0x720
  let mut v156: i64; // d0 | stack - 0x360 | stack - 0x718
  let mut v157: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x358 | stack - 0x710
  let mut v158: *mut *mut *mut *mut *mut *mut i64; // stack - 0x350 | stack - 0x708 | x8
  let mut v159: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x610 | x19 | x27 | x8
  let mut v160: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x258 | stack - 0x5e0 | x0 | x1 | x21 | x24 | x8 | x9
  let mut v161: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x610 | x19 | x27 | x8
  let mut v162: u64; // stack - 0x248
  let mut v163: u64; // stack - 0x238
  let mut v164: u8; // stack - 0x218 | stack - 0x5d8 | w9
  let mut v165: [u8; 7]; // stack - 0x217 | stack - 0x5d7
  let mut v166: u8; // stack - 0x210
  let mut v167: [u8; 7]; // stack - 0x20f
  let mut v168: u32; // stack - 0x208
  let mut v169: u32; // stack - 0x204
  let mut v170: i64; // stack - 0x1e8 | x8
  let mut v171: u64; // stack - 0x1e0
  let mut v172: u64; // stack - 0x1d8
  let mut v173: u64; // stack - 0x1d0
  
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v27);
  if a0[0x16] != core::ptr::null_mut__ { // branch-flip
    if a0[0x14] == core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e68);
// label_105d907c0:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transactiontoo_many_temporary_files_existunexpected_tagVec_is_sized_conservativelyInvalid_UTF8_,0x1c,0x10994f468);
// label_105d907d8:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v91,v76);
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18); // return-dupe
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB2c_13worktree_text15InsertionExtentNtNtBe_5alloc6GlobalEB2c_(&mut v28,a0[0x14],a0[0x15]);
  }
  else {
    v28 = 0;
    v105 = core::ptr::null_mut__;
  }
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v29,&mut a0[5]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v30,&mut a0[0xf]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v31,&mut a0[10]);
  v153 = v105;
  v151 = v28;
  v46._0_16_ = v30._0_16_;
  v102._0_16_ = v40._0_16_;
  v103 = v149;
  v28 = 0;
  v105 = core::ptr::null_mut__;
  if v151 == 0 {
    v153 = core::ptr::null_mut__;
  }
  v149 = CONCAT71(0,v151 != 0) as *mut *mut *mut *mut *mut i64;
  v148 = core::ptr::null_mut__;
  v30._0_8_ = v149 as [u8; 8];
  v47 = v104;
  v40._0_8_ = v151 as [u8; 8];
  v150 = core::ptr::null_mut__;
  v152 = v104;
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v32,v30);
  v56 = v32;
  v12 = v137;
  loop {
    v32 = v56;
    if v56 == core::ptr::null_mut__ {
      break;
    }
    v60 = &mut v56[v45 as i64 * 4];
    v137 = *(&mut v60[1] as *mut u8);
    if v137 == 0x2 {
      break;
    }
    v32 = *v60 as *mut *mut *mut *mut *mut *mut *mut i64;
    v44._0_16_ = *(&mut v56[v45 as i64 * 2 + 0x2c] as *mut [u8; 16]);
    v45 = SUB168(*((v60 as i64 + 9) as *mut [u8; 16]),7);
    v138 = SUB167(*((v60 as i64 + 9) as *mut [u8; 16]),0);
    v139 = ((v60[3] as u64) >> 0x20) as u32;
    v48 = v60[3] as u32;
    __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB10_7storage16StorageAllocatorE6upsertB10_(&mut v33,&mut v29,&mut v32);
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v32,v30);
    v56 = v32;
    v12 = v137;
  }
  loop {
    v137 = v12;
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v32,v30);
    v12 = v137;
    if !(v32 != core::ptr::null_mut__) {
      break;
    }
  }
  v36 = 0;
  v107 = 0;
  v73 = *(*(&mut a1[0x14] as *mut [u8; 16]) as *mut i64);
  v56 = a1[0x15] as *mut *mut *mut *mut *mut *mut *mut i64;
  v19._0_16_ = *(&mut a1[0x14] as *mut [u8; 16]);
  v54 = a1[0x16];
  if v73 == 0 {
    v54 = core::ptr::null_mut__;
  }
  v69 = CONCAT71(0,v73 != 0) as *mut *mut *mut *mut *mut i64;
  v60 = a1[9] as *mut *mut *mut *mut *mut *mut *mut i64;
  if a1[6] == core::ptr::null_mut__ {
    v32 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
    if v60 == core::ptr::null_mut__ {
      v32 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
    }
// label_105d8eea0:
    v45 = &mut a1[5];
    v48 = 0;
    v138 = ((v60 as u64) >> 8) as [u8; 7];
    v137 = v60 as u8;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryuNtNtB17_7storage16StorageAllocatorE13seek_to_startB17_(&mut v32);
    memcpy(v17,&mut v32,0x120);
    v148 = core::ptr::null_mut__;
    v30._0_8_ = v69;
    v40._0_16_ = v19._0_16_;
    v149 = v69 as *mut *mut *mut *mut *mut i64;
    v150 = core::ptr::null_mut__;
    v151 = v73;
    v152 = v56;
    v153 = v54;
    loop {
      if v69 == 2 {
// label_105d8efec:
        if v17._0_8_ != -1 {
          if ((v34[0] as i32 != 0 && (v55 = v34[(v34[0] & 0xffffffff) * 2 + -1] as *mut i64, *v55 == 1)) && (v62 = v34[(v34[0] & 0xffffffff) * 2], v62 < *(&mut v55[0x83] as *mut u32))) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryuNtNtB17_7storage16StorageAllocatorE4nextB17_(v17);
            v73 = v55[v62 * 6 + 0x88];
            v71 = v55[v62 * 6 + 0x89];
            v56 = v55[v62 * 6 + 0x84] as *mut *mut *mut *mut *mut *mut *mut i64;
            v12 = *(&mut v55[v62 * 6 + 0x85] as *mut u8);
            v119 = ((v55[v62 * 6 + 0x87] as u64) >> 8) as [u8; 7];
            v37 = *((v55 as i64 + v62 * 0x30 + 0x429) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v67 = *((v55 as i64 + v62 * 0x30 + 0x431) as *mut u64);
            v118 = ((v67 as u64) >> 0x38) as u8;
            v117 = ((v67 as u64) >> 8) as [u8; 6];
            v116 = v67 as u8;
            if v12 != 0x2 {
              /* kuna: unstructured goto to label_105d8f060 */ panic!("kuna: unstructured goto to label_105d8f060");
            }
          }
        }
        v115 = v107;
        if v36 == 0 {
          v115 = 0;
        }
        v35 = (v36 != 0) as u64;
        v108 = 0;
        v109 = v36;
        v110 = v106;
        v112 = 0;
        v113 = v36;
        v114 = v106;
        v111 = v35;
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v30,&mut v35);
        if v30._0_8_ == 0 {
          /* kuna: unstructured goto to label_105d901d0 */ panic!("kuna: unstructured goto to label_105d901d0");
        }
        v54 = a1[1];
        v49 = v54 == core::ptr::null_mut__;
        v56 = a1[4] as *mut *mut *mut *mut *mut *mut *mut i64;
        if !v49 {
          v56 = &mut a1[1];
        }
        v50 = a1[4] as *mut *mut *mut *mut *mut *mut *mut i64 == core::ptr::null_mut__;
        v60 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
        if v50 {
          v60 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        v78 = *a1;
        if v54 != core::ptr::null_mut__ {
          v60 = core::ptr::null_mut__;
        }
        /* kuna: unstructured goto to label_105d8f184 */ panic!("kuna: unstructured goto to label_105d8f184");
      }
      if v153 == core::ptr::null_mut__ {
// label_105d8efe8:
        v30._0_8_ = 2;
        /* kuna: unstructured goto to label_105d8efec */ panic!("kuna: unstructured goto to label_105d8efec");
      }
      v153 = (v153 as i64 + -1) as *mut *mut *mut *mut *mut *mut i64;
      if v69 != 1 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
      }
      v69 = v40._0_8_; // branch-flip
      v56 = v47;
      if v148 != core::ptr::null_mut__ {
        v61 = v40._0_8_;
        v69 = v148 as [u8; 8];
        v60 = v148;
        v19._0_16_ = v30._0_16_;
        if v47 >= ((*((v148 as i64 + 0x21a) as *mut u16) as u64) as *mut *mut *mut *mut *mut *mut i64) {
// label_105d8ef84:
          loop {
            v30._0_16_ = v19._0_16_;
            v60 = *((v69 as i64 + 0x210) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            if v60 == core::ptr::null_mut__ {
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
            }
            v61 = (v61 as i64 + 1) as i64;
            v1 = (v69 as i64 + 0x218) as *mut u16;
            v56 = (*v1 as u64) as *mut *mut *mut *mut *mut *mut i64;
            v69 = v60 as [u8; 8];
            v19._0_16_ = v30._0_16_;
            if !(*((v60 as i64 + 0x21a) as *mut u16) <= *v1) {
              break;
            }
          }
        }
      }
      else {
        while v56 != core::ptr::null_mut__ {
          v56 = (v56 as i64 - 1) as *mut *mut *mut *mut *mut *mut i64;
          v69 = *((v69 as i64 + 0x220) as *mut i64) as [u8; 8];
        }
        v56 = core::ptr::null_mut__;
        v61 = 0;
        v30._0_16_ = ZEXT816(1);
        v19._0_16_ = v30._0_16_;
        v30._0_8_ = 1;
        v60 = v69 as *mut *mut *mut *mut *mut *mut *mut i64;
        if *((v69 as i64 + 0x21a) as *mut i16) == 0 {
          /* kuna: unstructured goto to label_105d8ef84 */ panic!("kuna: unstructured goto to label_105d8ef84");
        }
      }
      if v61 != 0 { // branch-flip
        v55 = (v60 as i64 + v56 as i64 * 8 + 0x228) as *mut i64;
        loop {
          v148 = *v55 as i64;
          v55 = (v148 as i64 + 0x220) as *mut i64;
          v61 = (v61 as i64 + -1) as i64;
          if !(v61 != 0) {
            break;
          }
        }
        v62 = 0;
      }
      else {
        v62 = v56 as i64 + 1;
        v148 = v60;
      }
      v77 = (v60 as i64 + v56 as i64 * 0x20) as *mut u64;
      v19._8_8_ = 0;
      v19._0_8_ = v62;
      v40._0_16_ = v19._0_16_ << 0x40;
      v12 = *(&mut v77[1] as *mut u8);
      if v12 == 0x2 {
        /* kuna: unstructured goto to label_105d8efe8 */ panic!("kuna: unstructured goto to label_105d8efe8");
      }
      v71 = v60 as i64 + v56 as i64 * 0x10;
      v56 = *v77 as *mut *mut *mut *mut *mut *mut *mut i64;
      v73 = *((v71 + 0x160) as *mut i64);
      v71 = *((v71 + 0x168) as *mut i64);
      v37 = *((v77 as i64 + 9) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
      v67 = *((v77 as i64 + 0x11) as *mut u64);
      v119 = (v77[3] >> 8) as [u8; 7];
      v118 = ((v67 as u64) >> 0x38) as u8;
      v117 = ((v67 as u64) >> 8) as [u8; 6];
      v116 = v67 as u8;
// label_105d8f060:
      v167 = CONCAT61(v117,v116);
      v166 = ((v37 as u64) >> 0x38) as u8;
      v165 = SUB87(v37,0);
      v169 = ((v119 as [u8; 7]) >> 0x18) as u32;
      v168 = CONCAT71(v119,v118) as u32;
      v45 = CONCAT71(v167,v166) as *mut *mut *mut *mut *mut *mut *mut i64;
      v138 = v165;
      v139 = v169;
      v48 = v168;
      v32 = v56;
      v137 = v12;
      v33 = v56;
      v164 = v12;
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE6insertB1b_(&mut v35,&mut v36,&mut v32,v73,v71);
      if (v35 & 1 != 0 && ((v108 != v73 || (v109 != v71)))) {
        /* kuna: unstructured goto to label_105d90768 */ panic!("kuna: unstructured goto to label_105d90768");
      }
      v69 = v30._0_8_;
    }
  }
  if v60 == core::ptr::null_mut__ {
    v32 = core::ptr::null_mut__;
    v60 = &mut a1[6];
    /* kuna: unstructured goto to label_105d8eea0 */ panic!("kuna: unstructured goto to label_105d8eea0");
  }
// label_105d90750:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105d90768:
  v32 = &mut v33 as *mut *mut *mut *mut *mut *mut *mut i64;
  v138 = 0x1062bf5;
  v137 = 0x14;
  v90 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff79,&mut v32) as *mut u64;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB18_13worktree_text15InsertionExtentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&mut v36);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v27);
  v16 = v90;
  v56 = v152;
// label_105d90230:
  v152 = v104;
  if v28 != 0 {
    v148 = core::ptr::null_mut__;
    v47 = v152;
    v40._0_8_ = v28 as [u8; 8];
    v150 = core::ptr::null_mut__;
    v153 = v105;
    v151 = v28;
  }
  else {
    v153 = core::ptr::null_mut__;
    v90 = v16;
    v152 = v56;
  }
  v149 = CONCAT71(0,v28 != 0) as u64;
  v30._0_8_ = v149 as [u8; 8];
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v32,v30);
    if !(v32 != core::ptr::null_mut__) {
      break;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB1t_7storage16StorageAllocatorEEB1t_(&mut v29);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB1t_7storage16StorageAllocatorEEB1t_(&mut v31);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB1t_7storage16StorageAllocatorEEB1t_(v46);
  return v90 as *mut u64;
// label_105d8f184:
  v2 = (v30._0_8_ as i64 + v40._0_8_ as i64 * 0x20) as *mut [u8; 16];
  v19._0_16_ = *v2;
  v121 = *(&mut v2[1][8] as *mut u64);
  v118 = SUB161(v19._0_16_,0xf);
  v117 = SUB166(v19._0_16_,9);
  v116 = SUB161(v19._0_16_,8);
  v37 = SUB168(v19._0_16_,0);
  v120 = ((*(v2[1] as *mut u64) as u64) >> 0x38) as u8;
  v119 = *(v2[1] as *mut u64) as [u8; 7];
  v73 = v30._0_8_ as i64 + v40._0_8_ as i64 * 0x10;
  v122 = *((v73 + 0x160) as *mut u64);
  v9 = *((v73 + 0x168) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
  v123 = v9;
  if v116 == 0x2 {
    /* kuna: unstructured goto to label_105d901d0 */ panic!("kuna: unstructured goto to label_105d901d0");
  }
  v19._0_16_ = *v2;
  v13._0_16_ = v2[1];
  v126 = SUB167(v19._0_16_,9);
  v125 = SUB161(v19._0_16_,8);
  v124 = SUB168(v19._0_16_,0);
  v130 = SUB163(v13._0_16_,0xd);
  v129 = SUB164(v13._0_16_,9);
  v128 = SUB168(v13._0_16_,1);
  v127 = SUB161(v13._0_16_,0);
  __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE24validated_insertion_runsB7_(v30,a1,&mut v37,v122,v9);
  v69 = v30._0_8_;
  v16 = v148;
  if v30._0_8_ == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_105d90200 */ panic!("kuna: unstructured goto to label_105d90200");
  }
  v61 = v40._0_8_;
  v91 = v40._0_8_ as *mut *mut *mut *mut *mut i64;
  v13[8] = v116;
  v13._0_8_ = v37 as u64;
  v13._9_6_ = v117;
  v13[0xf] = v118;
  v45 = CONCAT17(v120,v119) as *mut *mut *mut *mut *mut *mut *mut i64;
  v138 = SUB167(v13._0_16_,9);
  v137 = v116;
  v32 = v37;
  v139 = ((v121 as u64) >> 0x20) as u32;
  v48 = v121 as u32;
  v149 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut a1[10]) as *mut *mut *mut *mut *mut i64;
  v150 = core::ptr::null_mut__;
  v148._0_1_ = 2;
  v55 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB11_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v30,&mut v32) as *mut i64;
  if ((v55 != core::ptr::null_mut__ && (*v55 == v124)) && (*(&mut v55[1] as *mut u8) == v125)) {
    if *(&mut v55[1] as *mut u8) != b'\0' { // branch-flip
      v52 = *((v55 as i64 + 9) as *mut i64) == CONCAT17(v127,v126) && *((v55 as i64 + 0x11) as *mut i64) == v128;
    }
    else {
      v52 = 0;
      if *((v55 as i64 + 9) as *mut i64) == CONCAT17(v127,v126) && *((v55 as i64 + 0x11) as *mut i64) == v128 {
        v52 = *((v55 as i64 + 0x19) as *mut i32) == v129;
      }
    }
  }
  else {
    v52 = 0;
  }
  v14[8] = v116;
  v14._0_8_ = v37 as u64;
  v14._9_6_ = v117;
  v14[0xf] = v118;
  v15[7] = v120;
  v15._0_7_ = v119;
  v15._8_8_ = v121;
  v30._0_16_ = v14._0_16_;
  v40._0_16_ = v15._0_16_;
  __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE24checked_insertion_extentB7_(&mut v32,&mut v27,v30);
  v25 = v165;
  v12 = v164;
  v21 = v32;
  v90 = (CONCAT71(v138,v137) as *mut u64) as *mut *mut *mut *mut *mut *mut *mut i64;
  if v32 != 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
    v164 = v56 as u8;
    v24 = v164;
    v165 = ((v56 as u64) >> 8) as [u8; 7];
    v26 = v165;
    v164 = v12;
    v165 = v25;
    if v32 == 0x1 as *mut *mut *mut *mut *mut *mut *mut i64 {
      if v45 != v9 { // branch-flip
        v148 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as *mut *mut *mut *mut *mut *mut *mut i64;
        v30._0_8_ = v14 as [u8; 8];
        v90 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff4b,v30) as *mut u64;
      }
      else {
        __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE24validated_insertion_runsB7_(v30,&mut v27,v14,CONCAT71(v138,v137) as *mut u64,v9);
        v22 = v30._0_8_;
        v75 = v148;
        v90 = v148;
        if v30._0_8_ != 0xffffffffffffffff {
          v23 = v40._0_8_;
          v89 = v40._0_8_ as u64;
          v88 = v30._0_8_ as i64;
          if (v61 != 0 && (v40._0_8_ != 0)) {
            v62 = 0;
            v83 = core::ptr::null_mut__;
            loop {
              v77 = &mut v75[v62 * 3] as *mut u64;
              v63 = *v77;
              v58 = &mut v16[v83 as i64 * 3] as *mut u64;
              v80 = *v58;
              v3 = v77[2] + v63;
              v10 = v80;
              if v80 <= v63 {
                v10 = v63;
              }
              v82 = v58[2] + v80;
              v79 = v82;
              if v3 <= v82 {
                v79 = v3;
              }
              v73 = v79 - v10;
              if v10 <= v79 && v73 != 0 {
                v79 = v58[1];
                v57 = (v77[1] + (v10 - v63)) as *mut *mut *mut *mut *mut *mut *mut i64;
                v71 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v27,0x10994f468);
                __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,v71 + 0x18,*((v71 + 0x10) as *mut u32),1);
                v6 = v30._0_8_;
                if v57 <= (v30._0_8_ as u64) {
                  v6 = v57 as [u8; 8];
                }
                v33 = v6 as *mut *mut *mut *mut *mut *mut *mut i64; // branch-flip
                if v38 != core::ptr::null_mut__ {
                  if v94 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
                  }
                  v67 = 0;
                  v148 = &mut v38 as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                else {
                  v67 = 1;
                  if v94 == core::ptr::null_mut__ {
                    v67 = 2;
                  }
                  v148 = v94 as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                v4 = (v79 + (v10 - v80)) as *mut *mut *mut *mut *mut *mut *mut i64;
                v47._0_4_ = 0;
                v40._0_8_ = &mut v27 as [u8; 8];
                v7 = v30._0_8_;
                if ((v57 as i64 + v73) as *mut *mut *mut *mut *mut *mut *mut i64) <= (v30._0_8_ as u64) {
                  v7 = ((v57 as i64 + v73) as *mut *mut *mut *mut *mut *mut *mut i64) as [u8; 8];
                }
                v30._0_8_ = v67 as [u8; 8];
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v30,&mut v33,1);
                memcpy(&mut v32,v30,0x1a0);
                v146 = 0;
                v147 = 0;
                v143 = v6 as *mut *mut *mut *mut *mut *mut *mut i64;
                v144 = v7 as *mut *mut *mut *mut *mut *mut *mut i64;
                v145 = v6 as *mut *mut *mut *mut *mut *mut *mut i64;
                v71 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(a1,0x10994f468);
                __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(&mut v33,v71 + 0x18,*((v71 + 0x10) as *mut u32),1);
                v57 = v33;
                if v4 <= v33 {
                  v57 = v4;
                }
                v39 = v57;
                if !v50 && !v49 {
                  /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
                }
                v168 = 0;
                v74 = v33;
                if ((v4 as i64 + v73) as *mut *mut *mut *mut *mut *mut *mut i64) <= v33 {
                  v74 = (v4 as i64 + v73) as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                v167 = ((a1 as u64) >> 8) as [u8; 7];
                v166 = SUB81(a1,0);
                v33 = v60;
                v164 = v24;
                v165 = v26;
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(&mut v33,&mut v39,1);
                memcpy(v30,&mut v33,0x1a0);
                v162 = 0;
                v163 = 0;
                v159 = v57;
                v160 = v74;
                v161 = v57;
                if __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtCs3D23YHuNlAj_7deltadb4rope14RopeSliceBytesNtNtB14_7storage16StorageAllocatorEINtNtB8_6copied6CopiedINtNtNtBc_5slice4iter4IterhEENCINvNtB14_13worktree_text34ensure_matching_insertion_overlapsB1L_B1L_E0ENtNtNtBa_6traits8iterator8Iterator5eq_byIB4_BZ_B2k_NCB3b_s_0ENCINvYB3_B4k_2eqB4Y_E0EB14_(&mut v32,v30) == 0 {
                  v90 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_insertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_,0x2f) as *mut u64;
                  if v22 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v22 as i64 * 0x18,8);
                  }
                  /* kuna: unstructured goto to label_105d8f284 */ panic!("kuna: unstructured goto to label_105d8f284");
                }
              }
              if v3 <= v82 {
                v62 += 1;
              }
              if v82 <= v3 {
                v83 = (v83 as i64 + 1) as *mut *mut *mut *mut *mut i64;
              }
              if !(v62 < (v23 as u64) && v83 < (v61 as u64)) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_105d8f524 */ panic!("kuna: unstructured goto to label_105d8f524");
        }
      }
      /* kuna: unstructured goto to label_105d8f284 */ panic!("kuna: unstructured goto to label_105d8f284");
    }
    v88 = 0;
    v89 = 0;
    v75 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_105d8f524:
    v73 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(&mut v27,0x10994f468);
    __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,v73 + 0x18,*((v73 + 0x10) as *mut u32),1);
    v22 = v30._0_8_;
    v41 = core::ptr::null_mut__;
    v131 = 0x8 as *mut ();
    v132 = core::ptr::null_mut__;
    if v61 != 0 {
      v57 = v16;
      loop {
        v73 = 0;
        v3 = *v57 as u64;
        v10 = v57[1] as u64;
        v77 = &mut v57[2] as *mut u64;
        v57 = &mut v57[3];
        v62 = *v77 + v3;
        v30._0_16_ = ZEXT816(8) << 0x40;
        v18._8_8_ = 0;
        v18._0_8_ = v47 as u64;
        v40._0_16_ = v18._0_16_ << 0x40;
        v63 = v3;
        v77 = v75 as *mut u64;
        loop {
          v58 = v77;
          loop {
            if v58 as *mut *mut *mut *mut *mut *mut *mut i64 == &mut v75[v89 * 3] {
              /* kuna: unstructured goto to label_105d8f634 */ panic!("kuna: unstructured goto to label_105d8f634");
            }
            v77 = &mut v58[3];
            v82 = *v58;
            v80 = v58[2] + v82;
            v58 = v77;
            if !(v80 <= v63) {
              break;
            }
          }
          if v62 <= v82 {
// label_105d8f634:
            if v63 < v62 {
              if v73 as [u8; 8] == v30._0_8_ {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCsdQtyiBiqQeb_12unicode_bidi(v30);
              }
              v77 = (v148 as i64 + v73 * 0x10) as *mut u64;
              *v77 = v63;
              v77[1] = v62;
              v73 += 1;
            }
            break;
          }
          if v63 < v82 {
            if v73 as [u8; 8] == v30._0_8_ {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCsdQtyiBiqQeb_12unicode_bidi(v30);
            }
            v58 = (v148 as i64 + v73 * 0x10) as *mut u64;
            *v58 = v63;
            v58[1] = v82;
            v73 += 1;
            v40._0_8_ = v73 as [u8; 8];
          }
          v82 = v62;
          if v80 <= v62 {
            v82 = v80;
          }
          if v82 <= v63 {
            v82 = v63;
          }
          v63 = v82;
          if !(v82 != v62) {
            break;
          }
        }
        v23 = v30._0_8_;
        v4 = v148;
        if v73 != 0 {
          v77 = &mut v148[v73 * 2] as *mut u64;
          v55 = __RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64;
          v74 = v4;
          loop {
            v76 = 0x18;
            if *v55 == 0 {
              /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
            }
            v81 = *v74 as *mut *mut *mut *mut *mut *mut *mut i64;
            v70 = v74[1] as *mut *mut *mut *mut *mut *mut *mut i64;
            v73 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,&mut v27);
            if v73 != 0 {
// label_105d9061c:
              v30._0_8_ = v73 as [u8; 8];
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,v30,0x10994d4c0,0x10994d320);
// label_105d90644:
              v90 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_imported_insertion_range_splits_a_UTF_8_charactermerge_insertion_range_overflowedworktree_file_inserted_overlay_is_not_valid_UTF_8inserted_sparse_fragment_is_unbounded_,0x31) as *mut u64;
              if v23 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,(v23 as i64) << 4,8);
              }
              if v69 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v69 as i64 * 0x18,8);
              }
              if v41 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,v41 as i64 * 0x18,8);
              }
              /* kuna: unstructured goto to label_105d906a8 */ panic!("kuna: unstructured goto to label_105d906a8");
            }
            v62 = *((v27 + 0x10) as *mut u64);
            if 0x7fffffffffffffff <= v62 {
              /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
            }
            *((v27 + 0x10) as *mut u64) = v62 + 1;
            v73 = *((v27 + 0x28) as *mut i64);
            if v73 == 0 {
              /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
            }
            *((v27 + 0x10) as *mut u64) = v62;
            __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,v73 + 0x18,*((v73 + 0x10) as *mut u32),1);
            v6 = v30._0_8_;
            v91 = v30._0_8_ as *mut *mut *mut *mut *mut i64;
            v72 = (v81 as i64 + (v10 - v3)) as *mut *mut *mut *mut *mut *mut *mut i64;
            v62 = 0;
            if v81 <= v70 {
              v62 = v70 as i64 - v81 as i64;
            }
            v32 = v72;
            if *v55 == 0 {
              /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
            }
            v73 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,a1);
            if v73 != 0 {
              /* kuna: unstructured goto to label_105d9061c */ panic!("kuna: unstructured goto to label_105d9061c");
            }
            v83 = v78[2];
            if (0x7fffffffffffffff as *mut *mut *mut *mut *mut i64) <= v83 {
              /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
            }
            v78[2] = (v83 as i64 + 1) as *mut *mut *mut *mut *mut i64;
            v64 = v78[5];
            if v64 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
            }
            v78[2] = v83;
            __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,&mut v64[3],*(&mut v64[2] as *mut u32),1);
            if (v30._0_8_ as u64) <= v72 && v72 as [u8; 8] != v30._0_8_ {
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
            if v72 as [u8; 8] == v30._0_8_ {
              /* kuna: unstructured goto to label_105d8f828 */ panic!("kuna: unstructured goto to label_105d8f828");
            }
            if !v50 && !v49 {
              /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
            }
            v47._0_4_ = 0;
            v40._0_8_ = a1 as [u8; 8];
            v148 = v56;
            v30._0_8_ = v60 as [u8; 8];
            __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v30,&mut v32,1);
            if v47 as u32 == 0 {
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
            v65 = *(&mut v40[(v47 as u32) as u64 * 0x18 + -8] as *mut *mut i64);
            if (*v65 != 1 || (v63 = *(&mut v40[(v47 as u32) as u64 * 0x18] as *mut u64), *(&mut v65[0xe3] as *mut u32) <= v63)) {
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
            v80 = v72 as i64 - (&mut v47)[(v47 as u32) as u64 * 3] as i64;
            if v80 != 0 {
              v11 = *((v65 as i64 + v63 * 0x84 + 0x71c) as *mut u32);
              if v11 <= v80 { // branch-flip
                if v80 == v11 {
                  /* kuna: unstructured goto to label_105d8f828 */ panic!("kuna: unstructured goto to label_105d8f828");
                }
              }
              else if 0xbf < *((v65 as i64 + v80 + v63 * 0x84 + 0x720) as *mut u8) {
                /* kuna: unstructured goto to label_105d8f828 */ panic!("kuna: unstructured goto to label_105d8f828");
              }
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
// label_105d8f828:
            v70 = (v62 + v72 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
            v32 = v70;
            if *v55 == 0 {
              /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
            }
            v73 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,a1);
            if v73 != 0 {
              /* kuna: unstructured goto to label_105d9061c */ panic!("kuna: unstructured goto to label_105d9061c");
            }
            v83 = v78[2];
            if (0x7fffffffffffffff as *mut *mut *mut *mut *mut i64) <= v83 {
              /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
            }
            v78[2] = (v83 as i64 + 1) as *mut *mut *mut *mut *mut i64;
            v64 = v78[5];
            if v64 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
            }
            v78[2] = v83;
            __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,&mut v64[3],*(&mut v64[2] as *mut u32),1);
            if (v30._0_8_ as u64) <= v70 && v70 as [u8; 8] != v30._0_8_ {
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
            if v70 as [u8; 8] == v30._0_8_ {
              /* kuna: unstructured goto to label_105d8f924 */ panic!("kuna: unstructured goto to label_105d8f924");
            }
            if !v50 && !v49 {
              /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
            }
            v47._0_4_ = 0;
            v40._0_8_ = a1 as [u8; 8];
            v148 = v56;
            v30._0_8_ = v60 as [u8; 8];
            __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v30,&mut v32,1);
            if v47 as u32 == 0 {
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
            v65 = *(&mut v40[(v47 as u32) as u64 * 0x18 + -8] as *mut *mut i64);
            if (*v65 != 1 || (v63 = *(&mut v40[(v47 as u32) as u64 * 0x18] as *mut u64), *(&mut v65[0xe3] as *mut u32) <= v63)) {
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
            v80 = v70 as i64 - (&mut v47)[(v47 as u32) as u64 * 3] as i64;
            if v80 != 0 {
              v11 = *((v65 as i64 + v63 * 0x84 + 0x71c) as *mut u32);
              if v11 <= v80 { // branch-flip
                if v80 == v11 {
                  /* kuna: unstructured goto to label_105d8f924 */ panic!("kuna: unstructured goto to label_105d8f924");
                }
              }
              else if 0xbf < *((v65 as i64 + v80 + v63 * 0x84 + 0x720) as *mut u8) {
                /* kuna: unstructured goto to label_105d8f924 */ panic!("kuna: unstructured goto to label_105d8f924");
              }
              /* kuna: unstructured goto to label_105d90644 */ panic!("kuna: unstructured goto to label_105d90644");
            }
// label_105d8f924:
            if *v55 == 0 {
              /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
            }
            v73 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,a1);
            if v73 != 0 {
              /* kuna: unstructured goto to label_105d9061c */ panic!("kuna: unstructured goto to label_105d9061c");
            }
            v83 = v78[2];
            if (0x7fffffffffffffff as *mut *mut *mut *mut *mut i64) <= v83 {
              /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
            }
            v78[2] = (v83 as i64 + 1) as *mut *mut *mut *mut *mut i64;
            v64 = v78[5];
            if v64 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
            }
            v78[2] = v83;
            __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,&mut v64[3],*(&mut v64[2] as *mut u32),1);
            v76 = v30._0_8_;
            if v72 <= (v30._0_8_ as u64) {
              v76 = v72 as [u8; 8];
            }
            v7 = v30._0_8_;
            if v70 <= (v30._0_8_ as u64) {
              v7 = v70 as [u8; 8];
            }
            v72 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
            if (v76 as u64) <= (v7 as u64) {
              v72 = v7 as *mut *mut *mut *mut *mut *mut *mut i64;
            }
            v32 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
            if *v55 == 0 {
              /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
            }
            v32 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
            v73 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,a1);
            if v73 != 0 {
              /* kuna: unstructured goto to label_105d9061c */ panic!("kuna: unstructured goto to label_105d9061c");
            }
            v83 = v78[2];
            if (0x7fffffffffffffff as *mut *mut *mut *mut *mut i64) <= v83 {
              /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
            }
            v78[2] = (v83 as i64 + 1) as *mut *mut *mut *mut *mut i64;
            v64 = v78[5];
            if v64 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
            }
            v78[2] = v83;
            __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,&mut v64[3],*(&mut v64[2] as *mut u32),1);
            if (v76 as u64) <= (v30._0_8_ as u64) { // branch-flip
              if v76 != v30._0_8_ {
                if v50 || v49 {
                  v47._0_4_ = 0;
                  v40._0_8_ = a1 as [u8; 8];
                  v148 = v56;
                  v30._0_8_ = v60 as [u8; 8];
                  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v30,&mut v32,1);
                  if v47 as u32 != 0 {
                    v65 = *(&mut v40[(v47 as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                    if (*v65 == 1 && (v63 = *(&mut v40[(v47 as u32) as u64 * 0x18] as *mut u64), v63 < *(&mut v65[0xe3] as *mut u32))) {
                      v80 = v76 as i64 - (&mut v47)[(v47 as u32) as u64 * 3] as i64;
                      if v80 == 0 {
                        /* kuna: unstructured goto to label_105d8f9ec */ panic!("kuna: unstructured goto to label_105d8f9ec");
                      }
                      v11 = *((v65 as i64 + v63 * 0x84 + 0x71c) as *mut u32);
                      if v11 <= v80 { // branch-flip
                        v70 = ((v80 == v11) as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
                      }
                      else {
                        v70 = ((0xbf < *((v65 as i64 + v80 + v63 * 0x84 + 0x720) as *mut u8)) as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
                      }
                      /* kuna: unstructured goto to label_105d8f9f0 */ panic!("kuna: unstructured goto to label_105d8f9f0");
                    }
                  }
                  /* kuna: unstructured goto to label_105d8f9e0 */ panic!("kuna: unstructured goto to label_105d8f9e0");
                }
                /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
              }
// label_105d8f9ec:
              v70 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
            }
            else {
// label_105d8f9e0:
              v70 = core::ptr::null_mut__;
            }
// label_105d8f9f0:
            v32 = v72;
            if *v55 == 0 {
              /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
            }
            v73 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,a1);
            if v73 != 0 {
              /* kuna: unstructured goto to label_105d9061c */ panic!("kuna: unstructured goto to label_105d9061c");
            }
            v83 = v78[2];
            if (0x7fffffffffffffff as *mut *mut *mut *mut *mut i64) <= v83 {
              /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
            }
            v78[2] = (v83 as i64 + 1) as *mut *mut *mut *mut *mut i64;
            v64 = v78[5];
            if v64 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
            }
            v78[2] = v83;
            __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,&mut v64[3],*(&mut v64[2] as *mut u32),1);
            v68 = v70 as i32;
            v53 = v72;
            if (v30._0_8_ as u64) < v72 {
              if v68 == 0 {
                __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE17log_char_boundaryB7_(a1,v76,0x10993a7e0);
              }
              /* kuna: unstructured goto to label_105d8fc88 */ panic!("kuna: unstructured goto to label_105d8fc88");
            }
            if v72 as [u8; 8] != v30._0_8_ { // branch-flip
              if !v50 && !v49 {
                /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
              }
              v47._0_4_ = 0;
              v40._0_8_ = a1 as [u8; 8];
              v148 = v56;
              v30._0_8_ = v60 as [u8; 8];
              __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v30,&mut v32,1);
              if v47 as u32 != 0 { // branch-flip
                v65 = *(&mut v40[(v47 as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                if (*v65 != 1 || (v63 = *(&mut v40[(v47 as u32) as u64 * 0x18] as *mut u64), *(&mut v65[0xe3] as *mut u32) <= v63)) {
                  /* kuna: unstructured goto to label_105d8fad8 */ panic!("kuna: unstructured goto to label_105d8fad8");
                }
                v80 = v72 as i64 - (&mut v47)[(v47 as u32) as u64 * 3] as i64;
                if v80 != 0 { // branch-flip
                  v11 = *((v65 as i64 + v63 * 0x84 + 0x71c) as *mut u32);
                  v51 = v80 == v11;
                  if v80 < v11 {
                    v51 = 0xbf < *((v65 as i64 + v80 + v63 * 0x84 + 0x720) as *mut u8);
                  }
                }
                else {
                  v51 = 1;
                }
              }
              else {
// label_105d8fad8:
                v51 = 0;
              }
              if v68 != 0 { // branch-flip
                if v51 {
                  /* kuna: unstructured goto to label_105d8fae8 */ panic!("kuna: unstructured goto to label_105d8fae8");
                }
// label_105d8fc88:
                __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE17log_char_boundaryB7_(a1,v53,0x10993a7e0);
              }
              else {
                __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE17log_char_boundaryB7_(a1,v76,0x10993a7e0);
                if !v51 {
                  /* kuna: unstructured goto to label_105d8fc88 */ panic!("kuna: unstructured goto to label_105d8fc88");
                }
              }
              v73 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(a1,0x10994f468);
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v30,v73 + 0x18,*((v73 + 0x10) as *mut u32),1);
              v8 = v30._0_8_;
              v7 = v30._0_8_;
              if (v76 as u64) <= (v30._0_8_ as u64) {
                v7 = v76;
              }
              v76 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE18ceil_char_boundaryB7_(a1,v7) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v72 <= (v8 as u64) {
                v8 = v72 as [u8; 8];
              }
              v70 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE19floor_char_boundaryB7_(a1,v8) as *mut *mut *mut *mut *mut *mut *mut i64;
              v72 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
              if (v76 as u64) <= v70 {
                v72 = v70;
              }
              v33 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
              v70 = a1;
              if !v50 && !v49 {
                /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
              }
            }
            else {
              v53 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
              if v68 == 0 {
                /* kuna: unstructured goto to label_105d8fc88 */ panic!("kuna: unstructured goto to label_105d8fc88");
              }
// label_105d8fae8:
              v33 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
              if !v50 && !v49 {
                /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
              }
            }
            v48 = 0;
            v32 = v60;
            v137 = v24;
            v138 = v26;
            v45 = a1;
            v33 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
            __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(&mut v32,&mut v33,1);
            memcpy(v30,&mut v32,0x1a0);
            v159 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
            v160 = v72;
            v161 = v76 as *mut *mut *mut *mut *mut *mut *mut i64;
            v19._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtB7_7storage16StorageAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v30);
            v67 = SUB168(v19._0_16_,8);
            v76 = SUB168(v19._0_16_,0);
            if v76 != 0 {
              loop {
                if *v55 == 0 {
                  /* kuna: unstructured goto to label_105d907c0 */ panic!("kuna: unstructured goto to label_105d907c0");
                }
                v54 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v55,&mut v27) as *mut *mut *mut *mut *mut *mut i64;
                if v54 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105d90578 */ panic!("kuna: unstructured goto to label_105d90578");
                }
                v63 = *((v27 + 0x10) as *mut u64);
                if 0x7fffffffffffffff <= v63 {
                  /* kuna: unstructured goto to label_105d90560 */ panic!("kuna: unstructured goto to label_105d90560");
                }
                *((v27 + 0x10) as *mut u64) = v63 + 1;
                v73 = *((v27 + 0x28) as *mut i64);
                if v73 == 0 {
                  /* kuna: unstructured goto to label_105d9056c */ panic!("kuna: unstructured goto to label_105d9056c");
                }
                *((v27 + 0x10) as *mut u64) = v63;
                __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(&mut v32,v73 + 0x18,*((v73 + 0x10) as *mut u32),1);
                __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(&mut v27,v32,v32,v76,v67);
                v19._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtB7_7storage16StorageAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v30);
                v67 = SUB168(v19._0_16_,8);
                v76 = SUB168(v19._0_16_,0);
                if !(v76 != 0) {
                  break;
                }
              }
            }
            v70 = v132;
            if v132 == v41 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut v41);
            }
            v74 = &mut v74[2];
            v58 = (v131 as i64 + v70 as i64 * 0x18) as *mut u64;
            *v58 = v81 as u64;
            v58[1] = v6 as u64;
            v58[2] = v62;
            v132 = (v70 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
            if !(v74 != v77 as *mut *mut *mut *mut *mut *mut *mut i64) {
              break;
            }
          }
        }
        if v23 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,(v23 as i64) << 4,8);
        }
        if !(v57 != &mut v16[v61 as i64 * 3]) {
          break;
        }
      }
    }
    if v69 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v69 as i64 * 0x18,8);
    }
    v57 = v132;
    v20 = v131;
    v16 = v41;
    if v21 != 0x1 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
      v30._0_16_ = v14._0_16_;
      v40._0_16_ = v15._0_16_;
      v149 = v22 as *mut *mut *mut *mut *mut i64;
      v150 = v9;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB10_7storage16StorageAllocatorE6upsertB10_(&mut v32,&mut v29,v30);
      if !v52 {
// label_105d900c0:
        if v41 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,v41 as i64 * 0x18,8);
        }
      }
      else {
        v165 = ((v131 as u64) >> 8) as [u8; 7];
        v164 = v131 as u8;
        v33 = v41;
        v167 = ((v132 as u64) >> 8) as [u8; 7];
        v166 = SUB81(v132,0);
        __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(&mut v39,&mut v33);
        v77 = v133;
        v9 = v39;
        v90 = v133 as *mut *mut *mut *mut *mut *mut *mut i64;
        if v39 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
// label_105d906a8:
          if v88 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v88 * 0x18,8);
          }
// label_105d906c4:
          loop {
            __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v30,&mut v35);
            if !(v30._0_8_ != 0) {
              break;
            }
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v27);
          v16 = v90;
          v56 = v152;
          /* kuna: unstructured goto to label_105d90230 */ panic!("kuna: unstructured goto to label_105d90230");
        }
        v16 = v134;
        v62 = v134 as i64 * 0x18;
        v19._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v62);
        v76 = SUB168(v19._0_16_,8);
        v91 = SUB168(v19._0_16_,0);
        v83 = v91;
        if v76 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v76,v91) as *mut *mut *mut *mut *mut i64;
        }
        if v83 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105d907d8 */ panic!("kuna: unstructured goto to label_105d907d8");
        }
        *v83 = 0x1 as *mut *mut *mut *mut i64;
        v83[1] = 0x1 as *mut *mut *mut *mut i64;
        memcpy(&mut v83[2],v77,v62);
        if v9 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v9 as i64 * 0x18,8);
        }
        v30._0_16_ = v14._0_16_;
        v40._0_16_ = v15._0_16_;
        v150 = v16;
        v149 = v83;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB10_7storage16StorageAllocatorE6upsertB10_(&mut v32,&mut v31,v30);
        if v137 != 0x2 {
          v73 = *(v44._0_8_ as *mut i64);
          *(v44._0_8_ as *mut i64) = v73 + -1;
          LORelease();
          if v73 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(v44);
          }
        }
      }
      if v88 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v88 * 0x18,8);
      }
    }
    else {
      if v132 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105d900c0 */ panic!("kuna: unstructured goto to label_105d900c0");
      }
      v43 = v88;
      v135 = v75 as *mut u64;
      v136 = v89;
      if ((v88 - v89) as *mut *mut *mut *mut *mut *mut *mut i64) < v132 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v43,v89,v132,8,0x18);
        v89 = v136;
        v75 = v135 as *mut *mut *mut *mut *mut *mut *mut i64;
      }
      memcpy(&mut v75[v89 * 3],v20,v57 as i64 * 0x18);
      v89 += v57 as i64;
      v136 = v89;
      if v16 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v16 as i64 * 0x18,8);
      }
      v30._0_8_ = v42 as [u8; 8];
      if 2 <= v89 {
        if 0x15 <= v89 { // branch-flip
          __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunNCINvMB6_SBT_20sort_unstable_by_keyjNCINvMs7_BV_INtBV_14InsertionStoreNtNtBX_7storage16StorageAllocatorE21import_insertion_runsB2U_E0E0EBX_(v135,v89,v30);
        }
        else {
          __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunNCINvMB8_SB1m_20sort_unstable_by_keyjNCINvMs7_B1o_INtB1o_14InsertionStoreNtNtB1q_7storage16StorageAllocatorE21import_insertion_runsB3q_E0E0EB1q_(v135,v89,1,v30);
        }
      }
      __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(&mut v33,&mut v43);
      v9 = v33;
      v90 = CONCAT71(v165,v164) as *mut u64;
      if v33 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_105d906c4 */ panic!("kuna: unstructured goto to label_105d906c4");
      }
      v16 = CONCAT71(v167,v166) as *mut *mut *mut *mut *mut *mut *mut i64;
      v62 = v16 as i64 * 0x18;
      v19._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v62);
      v76 = SUB168(v19._0_16_,8);
      v91 = SUB168(v19._0_16_,0);
      v83 = v91;
      if v76 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v76,v91) as *mut *mut *mut *mut *mut i64;
      }
      if v83 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105d907d8 */ panic!("kuna: unstructured goto to label_105d907d8");
      }
      *v83 = 0x1 as *mut *mut *mut *mut i64;
      v83[1] = 0x1 as *mut *mut *mut *mut i64;
      memcpy(&mut v83[2],v90,v62);
      if v9 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v9 as i64 * 0x18,8);
      }
      v30._0_16_ = v14._0_16_;
      v40._0_16_ = v15._0_16_;
      v149 = v83;
      v150 = v16;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB10_7storage16StorageAllocatorE6upsertB10_(&mut v32,&mut v31,v30);
      if v137 != 0x2 {
        v73 = *(v44._0_8_ as *mut i64);
        *(v44._0_8_ as *mut i64) = v73 + -1;
        LORelease();
        if v73 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(v44);
        }
      }
    }
  }
  else {
// label_105d8f284:
    if v69 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v69 as i64 * 0x18,8);
    }
    if v90 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d906c4 */ panic!("kuna: unstructured goto to label_105d906c4");
    }
  }
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v30,&mut v35);
  if v30._0_8_ == 0 {
    /* kuna: unstructured goto to label_105d901d0 */ panic!("kuna: unstructured goto to label_105d901d0");
  }
  /* kuna: unstructured goto to label_105d8f184 */ panic!("kuna: unstructured goto to label_105d8f184");
// label_105d90200:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v30,&mut v35);
    if !(v30._0_8_ != 0) {
      break;
    }
  }
  if v16 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105d904b8 */ panic!("kuna: unstructured goto to label_105d904b8");
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&mut v27);
  v90 = v16;
  v56 = v152;
  /* kuna: unstructured goto to label_105d90230 */ panic!("kuna: unstructured goto to label_105d90230");
// label_105d901d0:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v30,&mut v35);
    if !(v30._0_8_ != 0) {
      break;
    }
  }
  v56 = a1[0x13] as *mut *mut *mut *mut *mut *mut *mut i64;
  if a1[0x10] != core::ptr::null_mut__ { // branch-flip
    if v56 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d90750 */ panic!("kuna: unstructured goto to label_105d90750");
    }
    v30._0_8_ = 0;
    v56 = &mut a1[0x10];
  }
  else {
    v30._0_8_ = 1;
    if v56 == core::ptr::null_mut__ {
      v30._0_8_ = 2;
    }
  }
  v47._0_4_ = 0;
  v40._0_8_ = &mut a1[0xf] as [u8; 8];
  v148 = v56;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryuNtNtB17_7storage16StorageAllocatorE13seek_to_startB17_(v30);
  memcpy(&mut v32,v30,0x120);
  if v48 != 0 {
    v70 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
    loop {
      v54 = (&mut v45)[v48 as u64 * 2] as *mut *mut *mut *mut *mut *mut i64;
      if (*v54 != 0x1 as *mut *mut *mut *mut *mut i64 || (v62 = *(&mut (&mut v48)[v48 as u64 * 4] as *mut u64), *(&mut v54[0x83] as *mut u32) <= v62)) {
        break;
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryuNtNtB17_7storage16StorageAllocatorE4nextB17_(&mut v32);
      v19._0_16_ = *(&mut v54[v62 * 0xb + 0x87] as *mut [u8; 16]);
      v13._0_16_ = *(&mut v54[v62 * 0xb + 0x89] as *mut [u8; 16]);
      v169 = SUB164(v13._0_16_,0xc);
      v168 = SUB164(v13._0_16_,8);
      v167 = SUB167(v13._0_16_,1);
      v166 = SUB161(v13._0_16_,0);
      v165 = SUB167(v19._0_16_,9);
      v164 = SUB161(v19._0_16_,8);
      v33 = SUB168(v19._0_16_,0);
      v149 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v46) as *mut *mut *mut *mut *mut i64;
      v150 = core::ptr::null_mut__;
      v148._0_1_ = 2;
      v73 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB11_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v30,&mut v33);
      if (v73 == 0 || ((*((v73 + 0x18) as *mut *mut *mut *mut *mut *mut i64) != v54[v62 * 0xb + 0x87] || (*((v73 + 0x20) as *mut u8) != *(&mut v54[v62 * 0xb + 0x88] as *mut u8))))) {
// label_105d9039c:
        v149 = v54[v62 * 0xb + 0x88];
        v47 = v54[v62 * 0xb + 0x87] as *mut *mut *mut *mut *mut *mut *mut i64;
        v151 = SUB168(*(&mut v54[v62 * 0xb + 0x89] as *mut [u8; 16]),8);
        v150 = SUB168(*(&mut v54[v62 * 0xb + 0x89] as *mut [u8; 16]),0);
        v81 = v54[v62 * 0xb + 0x86] as *mut *mut *mut *mut *mut *mut *mut i64;
        v73 = v81 as i64 * 0x38;
        if v81 <= (0x249249249249249 as *mut *mut *mut *mut *mut *mut *mut i64) {
          if v73 != 0 { // branch-flip
            v83 = v54[v62 * 0xb + 0x85];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v73,8);
            if v71 == 0 {
              /* kuna: unstructured goto to label_105d90554 */ panic!("kuna: unstructured goto to label_105d90554");
            }
            if v81 != core::ptr::null_mut__ {
              v59 = 0;
              v56 = v81;
              loop {
                if v73 == v59 {
                  break;
                }
                v2 = (v83 as i64 + v59) as *mut [u8; 16];
                v5 = (v71 + v59) as *mut [u8; 16];
                v19._0_16_ = *v2;
                v67 = *(v2[1] as *mut u64);
                v84 = *(&mut v2[1][8] as *mut u64);
                v86 = *(v2[2] as *mut u64);
                v87 = *(&mut v2[2][8] as *mut u64);
                *(v5[3] as *mut u64) = *(v2[3] as *mut u64);
                *(v5[1] as *mut u64) = v67;
                *(&mut v5[1][8] as *mut u64) = v84;
                *(v5[2] as *mut u64) = v86;
                *(&mut v5[2][8] as *mut u64) = v87;
                *v5 = v19._0_16_;
                v59 += 0x38;
                v56 = (v56 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
                if !(v56 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
          }
          else {
            v71 = 8;
          }
          v148 = v71 as *mut *mut *mut *mut *mut *mut *mut i64;
          v30._0_8_ = v81 as [u8; 8];
          v40._0_8_ = v81 as [u8; 8];
          (*(*v54[v62 * 0xb + 0x8b] as *mut *const ()))(&mut v33,&mut v54[v62 * 0xb + 0x8e],v54[v62 * 0xb + 0x8c],v54[v62 * 0xb + 0x8d]);
          v153 = CONCAT71(v165,v164) as *mut *mut *mut *mut *mut *mut i64;
          v152 = v33;
          v17._1_7_ = v167;
          v17[0] = v166;
          v17._8_4_ = v168;
          v17._12_4_ = v169;
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB10_7storage16StorageAllocatorE6upsertB10_(&mut v33,v46,v30);
          if v33 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
            if v33 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v165,v164),v33 as i64 * 0x38,8);
            }
            (**((v170 + 0x20) as *mut *mut *const ()))(v173,v171,v172);
          }
          /* kuna: unstructured goto to label_105d904ac */ panic!("kuna: unstructured goto to label_105d904ac");
        }
        v70 = core::ptr::null_mut__;
// label_105d90554:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v70,v73);
// label_105d90560:
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
// label_105d9056c:
        v54 = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10994d338) as *mut *mut *mut *mut *mut *mut i64;
// label_105d90578:
        v32 = v54 as *mut *mut *mut *mut *mut *mut *mut i64;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v32,0x10994d4c0,0x10994d320);
        v32 = v66 as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_105d905a0 */ panic!("kuna: unstructured goto to label_105d905a0");
      }
      if *((v73 + 0x20) as *mut u8) != b'\0' { // branch-flip
        if *((v73 + 0x29) as *mut i64) != *((v54 as i64 + v62 * 0x58 + 0x449) as *mut i64) || *((v73 + 0x21) as *mut i64) != *((v54 as i64 + v62 * 0x58 + 0x441) as *mut i64) {
          /* kuna: unstructured goto to label_105d9039c */ panic!("kuna: unstructured goto to label_105d9039c");
        }
      }
      else if (*((v73 + 0x21) as *mut i64) != *((v54 as i64 + v62 * 0x58 + 0x441) as *mut i64) || *((v73 + 0x29) as *mut i64) != *((v54 as i64 + v62 * 0x58 + 0x449) as *mut i64)) || *((v73 + 0x31) as *mut i32) != *((v54 as i64 + v62 * 0x58 + 0x451) as *mut i32) {
        /* kuna: unstructured goto to label_105d9039c */ panic!("kuna: unstructured goto to label_105d9039c");
      }
// label_105d904ac:
      if !(v48 != 0) {
        break;
      }
    }
  }
// label_105d904b8:
  v81 = &mut v37 as *mut *mut *mut *mut *mut *mut *mut i64;
  v34[4] = v46._8_8_;
  v34[5] = v102._0_8_;
  v34[6] = v102._8_8_;
  v155 = v103;
  v156 = v28;
  v157 = v104;
  v158 = v105;
  v153 = v96;
  v17._8_8_ = v31;
  v17._0_8_ = v97;
  v154 = v98;
  v34[0] = v99;
  v34[1] = v100;
  v34[2] = v101;
  v34[3] = v46._0_8_;
  v148 = v38 as *mut *mut *mut *mut *mut *mut *mut i64;
  v30._0_8_ = v27 as [u8; 8];
  v47 = v93 as *mut *mut *mut *mut *mut *mut *mut i64;
  v40._0_8_ = v92 as [u8; 8];
  v150 = v29;
  v149 = v94;
  v152 = SUB168(v95._0_16_,8);
  v151 = SUB168(v95._0_16_,0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(a0);
  v56 = a0[0x14] as *mut *mut *mut *mut *mut *mut *mut i64;
  v32 = core::ptr::null_mut__; // branch-flip
  v70 = a0;
  if v56 != core::ptr::null_mut__ {
    v141 = a0[0x15];
    v142 = a0[0x16];
    v138 = 0;
    v137 = b'\0';
    v139 = ((v141 as u64) >> 0x20) as u32;
    v48 = v141 as u32;
    v44._8_8_ = 0;
    v32 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
    v45 = v56;
    v140 = v56;
  }
  else {
// label_105d905a0:
    v142 = core::ptr::null_mut__;
  }
  v44._0_8_ = v32 as u64;
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v33,&mut v32);
    if !(v33 != core::ptr::null_mut__) {
      break;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB1t_7storage16StorageAllocatorEEB1t_(&mut v70[5]);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB1t_7storage16StorageAllocatorEEB1t_(&mut v70[10]);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB1t_7storage16StorageAllocatorEEB1t_(&mut v70[0xf]);
  v70[0x16] = v158;
  v54 = v81[0x65];
  v78 = v81[0x66];
  v85 = v81[0x67];
  v70[0x10] = v81[100];
  v70[0x11] = v54;
  v70[0x12] = v78;
  v70[0x13] = v85;
  v54 = v81[0x69];
  v70[0x14] = v81[0x68];
  v70[0x15] = v54;
  v54 = v81[0x5d];
  v78 = v81[0x5e];
  v85 = v81[0x5f];
  v70[8] = v81[0x5c];
  v70[9] = v54;
  v70[10] = v78;
  v70[0xb] = v85;
  v54 = v81[0x61];
  v78 = v81[0x62];
  v85 = v81[99];
  v70[0xc] = v81[0x60];
  v70[0xd] = v54;
  v70[0xe] = v78;
  v70[0xf] = v85;
  v54 = v81[0x55];
  v78 = v81[0x56];
  v85 = v81[0x57];
  *v70 = v81[0x54];
  v70[1] = v54;
  v70[2] = v78;
  v70[3] = v85;
  v54 = v81[0x59];
  v78 = v81[0x5a];
  v85 = v81[0x5b];
  v70[4] = v81[0x58];
  v70[5] = v54;
  v70[6] = v78;
  v70[7] = v85;
  return core::ptr::null_mut__;
}
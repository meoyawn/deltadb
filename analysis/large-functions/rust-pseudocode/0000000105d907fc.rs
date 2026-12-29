// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d907fc
// Symbol: __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromNtNtB8_7storage16StorageAllocatorEB8_
// Demangled: <deltadb::worktree_text::InsertionStore<delta_collections::allocator::ArcAllocator>>::import_missing_from::<deltadb::storage::StorageAllocator>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromNtNtB8_7storage16StorageAllocatorEB8_(mut a0: *mut i64, mut a1: *mut *mut *mut *mut *mut *mut *mut u64) -> *mut *mut *mut *mut *mut *mut *mut u64
{
  let mut v1: *mut u16; // tmp
  let mut v2: *mut [u8; 16]; // x10 | x9
  let mut v3: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x7e8 | x10 | x8
  let mut v4: *mut [u8; 16]; // x11
  let mut v5: *mut *mut *mut *mut *mut *mut *mut u64; // tmp
  let mut v6: [u8; 8]; // stack - 0x220 | stack - 0x400 | stack - 0x438 | stack - 0x5e0 | x1 | x19 | x24 | x8
  let mut v7: [u8; 8]; // stack - 0x400 | x1 | x19
  let mut v8: *mut *mut *mut *mut *mut *mut u64; // x19 | x21 | x24 | x27 | x9
  let mut v9: u32; // w10
  let mut v10: u8; // stack - 0x218 | stack - 0x5d8 | w9
  let mut v11: u64; // x8
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x210 | stack - 0x5e0 | stack - 0x660 | stack - 0x691 | stack - 0x697 | stack - 0x698
  let mut v13: [u8; 16]; // q0 | stack - 0x400 | stack - 0x650 | stack - 0x691 | stack - 0x697 | stack - 0x698
  let mut v14: [u8; 16]; // q1 | stack - 0x3f0 | stack - 0x640 | stack - 0x688 | stack - 0x689 | stack - 0x690
  let mut v15: [u8; 16]; // d1 | q0 | stack - 0x204 | stack - 0x208 | stack - 0x20f | stack - 0x210 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x768 | stack - 0x770 | x8
  let mut v16: [u8; 16]; // tmp
  let mut v17: [u8; 16]; // q0 | stack - 0x220 | stack - 0x3e8 | stack - 0x400 | stack - 0x670 | stack - 0x6a0 | x1:x0 | x9
  let mut v18: *mut (); // stack - 0x620 | x23 | x8
  let mut v19: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x5e0 | stack - 0x838 | x8 | x9
  let mut v20: [u8; 8]; // stack - 0x400 | stack - 0x850 | stack - 0x860 | x8 | x9
  let mut v21: [u8; 8]; // stack - 0x3f0 | stack - 0x400 | stack - 0x800 | stack - 0x810 | x8 | x9
  let mut v22: u8; // stack - 0x218 | stack - 0x5d8
  let mut v23: [u8; 7]; // stack - 0x217
  let mut v24: [u8; 7]; // stack - 0x217 | stack - 0x5d7
  let mut v25: i64; // d0 | stack - 0x400 | stack - 0x7b8 | x9
  let mut v26: i64; // d0 | stack - 0x3f0 | stack - 0x718 | x9
  let mut v27: i64; // stack - 0x790
  let mut v28: [u8; 8]; // d0 | q0 | stack - 0x400 | stack - 0x650 | stack - 0x810 | stack - 0x848 | stack - 0x850 | stack - 0x860 | x19 | x21 | x28 | x8 | x9
  let mut v29: i64; // d1 | stack - 0x3b0 | stack - 0x768
  let mut v30: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x5e0 | stack - 0x6a0 | stack - 0x838 | x1 | x10 | x12 | x19 | x22 | x8 | x9
  let mut v31: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x220 | stack - 0x5e0 | stack - 0x628 | x19 | x21 | x8
  let mut v32: [u64; 4]; // d0 | d1 | q0 | q1 | stack - 0x3a0 | stack - 0x740 | stack - 0x748 | stack - 0x750 | stack - 0x758 | w8
  let mut v33: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x217 | stack - 0x6a0
  let mut v34: u64; // stack - 0x6c8 | stack - 0x6e8 | x11
  let mut v35: i64; // stack - 0x700 | x9
  let mut v36: i64; // q0 | stack - 0x3f8 | stack - 0x7b0 | x10
  let mut v37: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x610 | x19 | x21 | x27 | x8
  let mut v38: [u8; 8]; // d1 | q1 | stack - 0x3f0 | stack - 0x640 | stack - 0x7f8 | stack - 0x800 | x10 | x11 | x28 | x8 | x9
  let mut v39: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x628 | x19 | x8
  let mut v40: [u8; 17]; // stack - 0x71
  let mut v41: i64; // stack - 0x5f8 | stack - 0x850 | x21 | x8
  let mut v42: [[u8; 16]; 24]; // q0 | stack - 0x5c0 | x8
  let mut v43: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x210 | stack - 0x3f0 | stack - 0x5d0 | x1 | x11 | x20 | x21 | x8 | x9
  let mut v44: [u8; 16]; // d0 | q0 | q1 | stack - 0x400 | stack - 0x740 | x8
  let mut v45: [*mut *mut *mut *mut *mut *mut *mut u64; 3]; // d0 | q0 | q1 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x400 | stack - 0x600 | stack - 0x678 | stack - 0x710 | stack - 0x7e0 | stack - 0x858 | w8 | x0 | x10 | x11 | x19 | x22 | x24 | x8
  let mut v46: u32; // stack - 0x208 | stack - 0x5c8 | w8
  let mut v47: bool; // tmpzr | w9 | zr
  let mut v48: bool; // tmpzr | zr
  let mut v49: bool; // tmpzr | w19 | zr
  let mut v50: bool; // tmpzr | w23 | zr
  let mut v51: bool; // tmpzr | zr
  let mut v52: [u8; 8]; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x400 | stack - 0x430 | stack - 0x440 | stack - 0x5e0 | x0 | x1 | x24 | x28 | x8
  let mut v53: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x5e0 | stack - 0x618 | x0 | x1 | x19 | x22
  let mut v54: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x258 | stack - 0x3d8 | stack - 0x3e8 | stack - 0x3f8 | stack - 0x5f0 | stack - 0x600 | stack - 0x628 | stack - 0x7e0 | stack - 0x808 | x0 | x10 | x11 | x12 | x19 | x26 | x8 | x9
  let mut v55: i64; // stack - 0x3f8 | stack - 0x400 | x0 | x23
  let mut v56: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x258 | stack - 0x3d8 | stack - 0x5e0 | stack - 0x608 | stack - 0x678 | stack - 0x858 | x0 | x1 | x22 | x26 | x8
  let mut v57: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x258 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3f8 | stack - 0x5e0 | stack - 0x608 | stack - 0x618 | stack - 0x678 | stack - 0x7e0 | stack - 0x7f0 | stack - 0x808 | stack - 0x858 | x0 | x1 | x22 | x23 | x24 | x26 | x8 | x9
  let mut v58: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x258 | stack - 0x3d8 | stack - 0x5e0 | stack - 0x608 | stack - 0x610 | stack - 0x678 | stack - 0x858 | x0 | x1 | x21 | x22 | x8 | x9
  let mut v59: *mut i64; // x0 | x12 | x8 | x9
  let mut v60: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x3f8 | stack - 0x5f0 | stack - 0x610 | stack - 0x7f8 | stack - 0x808 | x19 | x21 | x26 | x27 | x8
  let mut v61: *mut u64; // x12 | x8
  let mut v62: i64; // x8
  let mut v63: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x218 | stack - 0x220 | stack - 0x3e8 | stack - 0x3f8 | stack - 0x5d8 | stack - 0x5e0 | stack - 0x7c8 | x20 | x8 | x9
  let mut v64: [u8; 8]; // stack - 0x3f0 | stack - 0x7f8 | x11 | x28 | x9
  let mut v65: u64; // stack - 0x3e8 | x10 | x21 | x28 | x9
  let mut v66: *mut *mut *mut *mut *mut *mut u64; // x21 | x23 | x24 | x27 | x8 | x9
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3f8 | stack - 0x7f0 | stack - 0x818 | x10 | x23 | x27 | x8 | x9
  let mut v68: *mut *mut *mut *mut *mut u64; // stack - 0x3f0 | stack - 0x400 | x27 | x9
  let mut v69: *mut *mut *mut *mut *mut *mut u64; // x10 | x23 | x8
  let mut v70: *mut *mut *mut *mut *mut *mut u64; // stack - 0x7e8 | x10 | x11 | x13 | x23 | x24
  let mut v71: u64; // q0 | stack - 0x400 | stack - 0x698 | x1 | x10 | x20 | x24
  let mut v72: [u8; 8]; // stack - 0x3f0 | stack - 0x400 | stack - 0x848 | x11 | x21 | x8 | x9
  let mut v73: i64; // stack - 0x3f0 | tmp_ldxn | x0 | x10 | x19 | x21 | x25 | x27 | x8
  let mut v74: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3f8 | stack - 0x7f8 | x21 | x8
  let mut v75: *mut i64; // x0 | x1 | x23
  let mut v76: *mut *mut *mut *mut *mut *mut u64; // x25
  let mut v77: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3e8 | stack - 0x3f8 | stack - 0x5e0 | stack - 0x5f0 | stack - 0x7e0 | stack - 0x808 | x11 | x12 | x26 | x8
  let mut v78: *mut *mut *mut *mut *mut *mut u64; // x27
  let mut v79: *mut *mut *mut *mut *mut u64; // stack - 0x3f0 | stack - 0x400 | x27 | x8 | x9
  let mut v80: [u8; 8]; // stack - 0x400 | x0 | x24 | x28
  let mut v81: *mut *mut *mut *mut *mut *mut u64; // x21 | x23 | x24 | x27 | x28 | x8
  let mut v82: *mut *mut *mut *mut *mut u64; // x28 | x9
  let mut v83: u64; // d1
  let mut v84: u64; // q1
  let mut v85: u64; // d2
  let mut v86: u64; // q2
  let mut v87: i64; // stack - 0x850 | x19 | x21 | x8
  let mut v88: i64; // stack - 0x848 | x8
  let mut v89: i64; // stack - 0x810 | x8
  let mut v90: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3f8 | stack - 0x5f0 | stack - 0x808 | x26
  let mut v91: u64; // stack - 0x5e8 | stack - 0x800 | x20 | x24 | x8 | x9
  let mut v92: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3f8 | stack - 0x7f8 | x21 | x28 | x8
  let mut v93: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3f8 | stack - 0x7f0 | x23 | x8 | x9
  let mut v94: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x7e0 | x0 | x11 | x12 | x24 | x26 | x8 | x9
  let mut v95: i64; // d1 | stack - 0x3f0 | stack - 0x7a8
  let mut v96: *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x3e8 | stack - 0x7a0
  let mut v97: *mut i64; // stack - 0x798 | x9
  let mut v98: [u8; 16]; // q1 | stack - 0x3d0 | stack - 0x788
  let mut v99: i64; // d0 | stack - 0x778
  let mut v100: i64; // q0 | stack - 0x3b8 | stack - 0x770
  let mut v101: i64; // q1 | stack - 0x760
  let mut v102: u64; // d0 | stack - 0x758
  let mut v103: i64; // q0 | stack - 0x750
  let mut v104: i64; // d1 | stack - 0x748
  let mut v105: [u8; 16]; // d1 | q0 | q1 | stack - 0x3f0 | stack - 0x730
  let mut v106: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x3e0 | stack - 0x720 | x8
  let mut v107: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x3e8 | stack - 0x710 | x10
  let mut v108: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x708 | x11 | x8
  let mut v109: u64; // stack - 0x6f8 | x10
  let mut v110: u64; // stack - 0x6f0 | x8
  let mut v111: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x6e0 | x8
  let mut v112: i64; // stack - 0x6d8 | stack - 0x700 | x8 | x9
  let mut v113: u64; // stack - 0x6d0 | stack - 0x6f8 | x10
  let mut v114: u64; // stack - 0x6c8 | stack - 0x6e8 | x11
  let mut v115: u64; // stack - 0x6c0
  let mut v116: i64; // stack - 0x6b8 | stack - 0x700 | x9
  let mut v117: u64; // stack - 0x6b0 | stack - 0x6f8 | x10
  let mut v118: u64; // stack - 0x6a8 | stack - 0x6f0 | x8
  let mut v119: u8; // stack - 0x698 | w8
  let mut v120: [u8; 6]; // stack - 0x697
  let mut v121: u8; // stack - 0x691
  let mut v122: [u8; 7]; // stack - 0x690
  let mut v123: u8; // stack - 0x689
  let mut v124: u64; // q1 | stack - 0x688
  let mut v125: u64; // stack - 0x680 | x3
  let mut v126: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3d8 | stack - 0x678 | stack - 0x858 | x22 | x8
  let mut v127: i64; // stack - 0x670 | x9
  let mut v128: u8; // stack - 0x668 | w9
  let mut v129: [u8; 7]; // stack - 0x667
  let mut v130: u8; // stack - 0x660
  let mut v131: i64; // stack - 0x65f | x10 | x11
  let mut v132: i32; // stack - 0x657 | w13
  let mut v133: [u8; 3]; // stack - 0x653
  let mut v134: *mut (); // stack - 0x620 | x23 | x8
  let mut v135: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x210 | stack - 0x618 | x19 | x24 | x8
  let mut v136: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x608 | x22
  let mut v137: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x600 | x19
  let mut v138: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x3f8 | stack - 0x5f0 | stack - 0x808 | x26
  let mut v139: u64; // stack - 0x5e8 | stack - 0x800 | x24 | x8 | x9
  let mut v140: u8; // stack - 0x218 | stack - 0x5d8 | stack - 0x698 | w10 | w8 | w9
  let mut v141: [u8; 7]; // stack - 0x217 | stack - 0x5d7
  let mut v142: u32; // stack - 0x204 | stack - 0x5c4
  let mut v143: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x440
  let mut v144: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x438
  let mut v145: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x430
  let mut v146: u64; // stack - 0x428
  let mut v147: u64; // stack - 0x418
  let mut v148: u64; // q0 | stack - 0x218 | stack - 0x3f8 | stack - 0x5d8 | stack - 0x7c8 | stack - 0x7f0 | stack - 0x7f8 | stack - 0x808 | x10 | x11 | x20 | x21 | x23 | x26 | x8 | x9
  let mut v149: i64; // d1 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x718 | x25 | x9
  let mut v150: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q1 | stack - 0x220 | stack - 0x3c8 | stack - 0x3e8 | stack - 0x710 | x10 | x26
  let mut v151: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x3c0 | stack - 0x708 | x11 | x22 | x8
  let mut v152: i64; // q1 | stack - 0x3a8 | stack - 0x760
  let mut v153: i64; // d0 | stack - 0x380 | stack - 0x738
  let mut v154: i64; // q0 | stack - 0x378 | stack - 0x730
  let mut v155: i64; // d1 | stack - 0x370 | stack - 0x728
  let mut v156: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x368 | stack - 0x720
  let mut v157: i64; // d0 | stack - 0x360 | stack - 0x718
  let mut v158: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x358 | stack - 0x710
  let mut v159: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x350 | stack - 0x708 | x8
  let mut v160: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x610 | x19 | x27 | x8
  let mut v161: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x258 | stack - 0x5e0 | x0 | x1 | x22 | x26 | x8 | x9
  let mut v162: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x220 | stack - 0x250 | stack - 0x260 | stack - 0x610 | x19 | x27 | x8
  let mut v163: u64; // stack - 0x248
  let mut v164: u64; // stack - 0x238
  let mut v165: u8; // stack - 0x218 | stack - 0x5d8 | w9
  let mut v166: [u8; 7]; // stack - 0x217 | stack - 0x5d7
  let mut v167: u8; // stack - 0x210
  let mut v168: [u8; 7]; // stack - 0x20f
  let mut v169: u32; // stack - 0x208
  let mut v170: u32; // stack - 0x204
  let mut v171: i64; // stack - 0x1e8 | x8
  let mut v172: u64; // stack - 0x1e0
  let mut v173: u64; // stack - 0x1d8
  let mut v174: u64; // stack - 0x1d0
  
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v25,a0);
  if a0[0x16] != 0 { // branch-flip
    if a0[0x14] == 0 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e68);
// label_105d9212c:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transactiontoo_many_temporary_files_existunexpected_tagVec_is_sized_conservativelyInvalid_UTF8_,0x1c,0x10994f468);
// label_105d92144:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v80,v75);
// label_105d92150:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v94,v75);
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18); // return-dupe
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB2c_13worktree_text15InsertionExtentNtNtBe_5alloc6GlobalEB2c_(&mut v26,a0[0x14],a0[0x15]);
  }
  else {
    v26 = 0;
    v108 = core::ptr::null_mut__;
  }
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v27,&mut a0[5]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v28,&mut a0[0xf]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v29,&mut a0[10]);
  v151 = v108;
  v149 = v26;
  v44._0_16_ = v28._0_16_;
  v105._0_16_ = v38._0_16_;
  v106 = v45[1];
  v26 = 0;
  v108 = core::ptr::null_mut__;
  if v149 == 0 {
    v151 = core::ptr::null_mut__;
  }
  v45[1] = CONCAT71(0,v149 != 0) as *mut *mut *mut *mut *mut *mut *mut u64;
  v148 = core::ptr::null_mut__;
  v28._0_8_ = v45[1] as [u8; 8];
  v45[0] = v107;
  v38._0_8_ = v149 as [u8; 8];
  v45[2] = core::ptr::null_mut__;
  v150 = v107;
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v30,v28);
  v77 = v30;
  v10 = v140;
  loop {
    v30 = v77;
    if v77 == core::ptr::null_mut__ {
      break;
    }
    v58 = &mut v77[v43 as i64 * 4];
    v140 = *(&mut v58[1] as *mut u8);
    if v140 == 0x2 {
      break;
    }
    v30 = *v58 as *mut *mut *mut *mut *mut *mut *mut u64;
    v42[0]._0_16_ = *(&mut v77[v43 as i64 * 2 + 0x2c] as *mut [u8; 16]);
    v43 = SUB168(*((v58 as i64 + 9) as *mut [u8; 16]),7);
    v141 = SUB167(*((v58 as i64 + 9) as *mut [u8; 16]),0);
    v142 = ((v58[3] as u64) >> 0x20) as u32;
    v46 = v58[3] as u32;
    __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorE6upsertB10_(&mut v31,&mut v27,&mut v30);
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v30,v28);
    v77 = v30;
    v10 = v140;
  }
  loop {
    v140 = v10;
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(&mut v30,v28);
    v10 = v140;
    if !(v30 != core::ptr::null_mut__) {
      break;
    }
  }
  v35 = 0;
  v110 = 0;
  v73 = *(*(&mut a1[0x14] as *mut [u8; 16]) as *mut i64);
  v77 = a1[0x15] as *mut *mut *mut *mut *mut *mut *mut u64;
  v17._0_16_ = *(&mut a1[0x14] as *mut [u8; 16]);
  v58 = a1[0x16] as *mut *mut *mut *mut *mut *mut *mut u64;
  if v73 == 0 {
    v58 = core::ptr::null_mut__;
  }
  v72 = CONCAT71(0,v73 != 0) as *mut *mut *mut *mut *mut *mut *mut u64;
  v63 = a1[9] as *mut *mut *mut *mut *mut *mut *mut u64;
  if a1[6] == core::ptr::null_mut__ {
    v30 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
    if v63 == core::ptr::null_mut__ {
      v30 = 0x2 as *mut *mut *mut *mut *mut *mut *mut u64;
    }
// label_105d909b8:
    v43 = &mut a1[5];
    v46 = 0;
    v141 = ((v63 as u64) >> 8) as [u8; 7];
    v140 = v63 as u8;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryuNtNtB17_7storage16StorageAllocatorE13seek_to_startB17_(&mut v30);
    memcpy(v15,&mut v30,0x120);
    v148 = core::ptr::null_mut__;
    v28._0_8_ = v72;
    v38._0_16_ = v17._0_16_;
    v45[1] = v72 as *mut *mut *mut *mut *mut *mut *mut u64;
    v45[2] = core::ptr::null_mut__;
    v149 = v73;
    v150 = v77;
    v151 = v58;
    loop {
      if v72 == 2 {
// label_105d90b04:
        if v15._0_8_ != -1 {
          if ((v32[0] as i32 != 0 && (v59 = v32[(v32[0] & 0xffffffff) * 2 + -1] as *mut i64, *v59 == 1)) && (v65 = v32[(v32[0] & 0xffffffff) * 2], v65 < *(&mut v59[0x83] as *mut u32))) {
            v77 = &mut v33 as *mut *mut *mut *mut *mut *mut *mut u64;
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryuNtNtB17_7storage16StorageAllocatorE4nextB17_(v15);
            v58 = v59[v65 * 6 + 0x88] as *mut *mut *mut *mut *mut *mut *mut u64;
            v73 = v59[v65 * 6 + 0x89];
            v63 = v59[v65 * 6 + 0x84] as *mut *mut *mut *mut *mut *mut *mut u64;
            v10 = *(&mut v59[v65 * 6 + 0x85] as *mut u8);
            v122 = ((v59[v65 * 6 + 0x87] as u64) >> 8) as [u8; 7];
            v33 = *((v59 as i64 + v65 * 0x30 + 0x429) as *mut *mut *mut *mut *mut *mut *mut *mut u64);
            v71 = *((v59 as i64 + v65 * 0x30 + 0x431) as *mut u64);
            v121 = ((v71 as u64) >> 0x38) as u8;
            v120 = ((v71 as u64) >> 8) as [u8; 6];
            v119 = v71 as u8;
            if v10 != 0x2 {
              /* kuna: unstructured goto to label_105d90b7c */ panic!("kuna: unstructured goto to label_105d90b7c");
            }
          }
        }
        v118 = v110;
        if v35 == 0 {
          v118 = 0;
        }
        v34 = (v35 != 0) as u64;
        v111 = core::ptr::null_mut__;
        v112 = v35;
        v113 = v109;
        v115 = 0;
        v116 = v35;
        v117 = v109;
        v114 = v34;
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v28,&mut v34);
        if v28._0_8_ == 0 {
          /* kuna: unstructured goto to label_105d91c5c */ panic!("kuna: unstructured goto to label_105d91c5c");
        }
        v69 = a1[1];
        v47 = v69 == core::ptr::null_mut__;
        v63 = a1[4] as *mut *mut *mut *mut *mut *mut *mut u64;
        if !v47 {
          v63 = &mut a1[1];
        }
        v48 = a1[4] as *mut *mut *mut *mut *mut *mut *mut u64 == core::ptr::null_mut__;
        v5 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
        if v48 {
          v5 = 0x2 as *mut *mut *mut *mut *mut *mut *mut u64;
        }
        v76 = *a1;
        if v69 != core::ptr::null_mut__ {
          v5 = core::ptr::null_mut__;
        }
        /* kuna: unstructured goto to label_105d90c8c */ panic!("kuna: unstructured goto to label_105d90c8c");
      }
      if v151 == core::ptr::null_mut__ {
// label_105d90afc:
        v28._0_8_ = 2;
        /* kuna: unstructured goto to label_105d90b04 */ panic!("kuna: unstructured goto to label_105d90b04");
      }
      v151 = (v151 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u64;
      if v72 != 1 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
      }
      v72 = v38._0_8_; // branch-flip
      v63 = v45[0];
      if v148 != core::ptr::null_mut__ {
        v64 = v38._0_8_;
        v72 = v148 as [u8; 8];
        v54 = v148;
        v17._0_16_ = v28._0_16_;
        if v45[0] >= ((*((v148 as i64 + 0x21a) as *mut u16) as u64) as *mut *mut *mut *mut *mut *mut u64) {
// label_105d90a98:
          loop {
            v28._0_16_ = v17._0_16_;
            v54 = *((v72 as i64 + 0x210) as *mut *mut *mut *mut *mut *mut *mut *mut u64);
            if v54 == core::ptr::null_mut__ {
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
            }
            v64 = (v64 as i64 + 1) as i64;
            v1 = (v72 as i64 + 0x218) as *mut u16;
            v63 = (*v1 as u64) as *mut *mut *mut *mut *mut *mut u64;
            v72 = v54 as [u8; 8];
            v17._0_16_ = v28._0_16_;
            if !(*((v54 as i64 + 0x21a) as *mut u16) <= *v1) {
              break;
            }
          }
        }
      }
      else {
        while v63 != core::ptr::null_mut__ {
          v63 = (v63 as i64 - 1) as *mut *mut *mut *mut *mut *mut u64;
          v72 = *((v72 as i64 + 0x220) as *mut i64) as [u8; 8];
        }
        v63 = core::ptr::null_mut__;
        v64 = 0;
        v28._0_16_ = ZEXT816(1);
        v17._0_16_ = v28._0_16_;
        v28._0_8_ = 1;
        v54 = v72 as *mut *mut *mut *mut *mut *mut *mut u64;
        if *((v72 as i64 + 0x21a) as *mut i16) == 0 {
          /* kuna: unstructured goto to label_105d90a98 */ panic!("kuna: unstructured goto to label_105d90a98");
        }
      }
      if v64 != 0 { // branch-flip
        v59 = (v54 as i64 + v63 as i64 * 8 + 0x228) as *mut i64;
        loop {
          v148 = *v59 as i64;
          v59 = (v148 as i64 + 0x220) as *mut i64;
          v64 = (v64 as i64 + -1) as i64;
          if !(v64 != 0) {
            break;
          }
        }
        v65 = 0;
      }
      else {
        v65 = v63 as i64 + 1;
        v148 = v54;
      }
      v61 = (v54 as i64 + v63 as i64 * 0x20) as *mut u64;
      v17._8_8_ = 0;
      v17._0_8_ = v65;
      v38._0_16_ = v17._0_16_ << 0x40;
      v10 = *(&mut v61[1] as *mut u8);
      if v10 == 0x2 {
        /* kuna: unstructured goto to label_105d90afc */ panic!("kuna: unstructured goto to label_105d90afc");
      }
      v73 = v54 as i64 + v63 as i64 * 0x10;
      v63 = *v61 as *mut *mut *mut *mut *mut *mut *mut u64;
      v58 = *((v73 + 0x160) as *mut *mut *mut *mut *mut *mut *mut *mut u64);
      v73 = *((v73 + 0x168) as *mut i64);
      v33 = *((v61 as i64 + 9) as *mut *mut *mut *mut *mut *mut *mut *mut u64);
      v71 = *((v61 as i64 + 0x11) as *mut u64);
      v122 = ((v61[3] as u64) >> 8) as [u8; 7];
      v121 = ((v71 as u64) >> 0x38) as u8;
      v120 = ((v71 as u64) >> 8) as [u8; 6];
      v119 = v71 as u8;
// label_105d90b7c:
      v168 = CONCAT61(v120,v119);
      v167 = ((v33 as u64) >> 0x38) as u8;
      v166 = SUB87(v33,0);
      v170 = ((v122 as [u8; 7]) >> 0x18) as u32;
      v169 = CONCAT71(v122,v121) as u32;
      v43 = CONCAT71(v168,v167) as *mut *mut *mut *mut *mut *mut *mut u64;
      v141 = v166;
      v142 = v170;
      v46 = v169;
      v30 = v63;
      v140 = v10;
      v31 = v63;
      v165 = v10;
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE6insertB1b_(&mut v34,&mut v35,&mut v30,v58,v73);
      if (v34 & 1 != 0 && ((v111 != v58 || (v112 != v73)))) {
        /* kuna: unstructured goto to label_105d920ec */ panic!("kuna: unstructured goto to label_105d920ec");
      }
      v72 = v28._0_8_;
    }
  }
  v54 = v77;
  if v63 == core::ptr::null_mut__ {
    v30 = core::ptr::null_mut__;
    v63 = &mut a1[6];
    /* kuna: unstructured goto to label_105d909b8 */ panic!("kuna: unstructured goto to label_105d909b8");
  }
// label_105d920c8:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
  v56 = v58;
  v77 = v54;
// label_105d92068:
  if v87 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v87 * 0x18,8);
  }
// label_105d92080:
  v57 = v56;
// label_105d92084:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v28,&mut v34);
    if !(v28._0_8_ != 0) {
      break;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v25); // return-dupe
  return v57;
// label_105d91c8c:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v28,&mut v34);
    if !(v28._0_8_ != 0) {
      break;
    }
  }
  if v57 != core::ptr::null_mut__ {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v25);
    return v57;
  }
  /* kuna: unstructured goto to label_105d91f08 */ panic!("kuna: unstructured goto to label_105d91f08");
// label_105d920ec:
  v30 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut u64;
  v141 = 0x1062bf5;
  v140 = 0x14;
  v57 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff79,&mut v30) as *mut *mut *mut *mut *mut *mut *mut u64;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB18_13worktree_text15InsertionExtentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&mut v35);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v25);
  return v57;
// label_105d90c8c:
  loop {
    v2 = (v28._0_8_ as i64 + v38._0_8_ as i64 * 0x20) as *mut [u8; 16];
    v17._0_16_ = *v2;
    v124 = *(&mut v2[1][8] as *mut u64);
    v121 = SUB161(v17._0_16_,0xf);
    v120 = SUB166(v17._0_16_,9);
    v119 = SUB161(v17._0_16_,8);
    v33 = SUB168(v17._0_16_,0);
    v123 = ((*(v2[1] as *mut u64) as u64) >> 0x38) as u8;
    v122 = *(v2[1] as *mut u64) as [u8; 7];
    v73 = v28._0_8_ as i64 + v38._0_8_ as i64 * 0x10;
    v125 = *((v73 + 0x160) as *mut u64);
    v56 = *((v73 + 0x168) as *mut *mut *mut *mut *mut *mut *mut *mut u64);
    v58 = v56;
    v126 = v56;
    if v119 == 0x2 {
      break;
    }
    v17._0_16_ = *v2;
    v12._0_16_ = v2[1];
    v129 = SUB167(v17._0_16_,9);
    v128 = SUB161(v17._0_16_,8);
    v127 = SUB168(v17._0_16_,0);
    v133 = SUB163(v12._0_16_,0xd);
    v132 = SUB164(v12._0_16_,9);
    v131 = SUB168(v12._0_16_,1);
    v130 = SUB161(v12._0_16_,0);
    __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE24validated_insertion_runsB7_(v28,a1,&mut v33,v125,v56);
    v72 = v28._0_8_;
    v57 = v148;
    if v28._0_8_ == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_105d91c8c */ panic!("kuna: unstructured goto to label_105d91c8c");
    }
    v64 = v38._0_8_;
    v12[8] = v119;
    v12._0_8_ = v33 as u64;
    v12._9_6_ = v120;
    v12[0xf] = v121;
    v43 = CONCAT17(v123,v122) as *mut *mut *mut *mut *mut *mut *mut u64;
    v141 = SUB167(v12._0_16_,9);
    v140 = v119;
    v30 = v33;
    v142 = ((v124 as u64) >> 0x20) as u32;
    v46 = v124 as u32;
    v45[1] = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut a1[10]) as *mut *mut *mut *mut *mut *mut *mut u64;
    v45[2] = core::ptr::null_mut__;
    v148._0_1_ = 2;
    v59 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB11_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v28,&mut v30) as *mut i64;
    if ((v59 != core::ptr::null_mut__ && (*v59 == v127)) && (*(&mut v59[1] as *mut u8) == v128)) {
      if *(&mut v59[1] as *mut u8) != b'\0' { // branch-flip
        v51 = *((v59 as i64 + 9) as *mut i64) == CONCAT17(v130,v129) && *((v59 as i64 + 0x11) as *mut i64) == v131;
      }
      else {
        v51 = 0;
        if *((v59 as i64 + 9) as *mut i64) == CONCAT17(v130,v129) && *((v59 as i64 + 0x11) as *mut i64) == v131 {
          v51 = *((v59 as i64 + 0x19) as *mut i32) == v132;
        }
      }
    }
    else {
      v51 = 0;
    }
    v13[8] = v119;
    v13._0_8_ = v33 as u64;
    v13._9_6_ = v120;
    v13[0xf] = v121;
    v14[7] = v123;
    v14._0_7_ = v122;
    v14._8_8_ = v124;
    v28._0_16_ = v13._0_16_;
    v38._0_16_ = v14._0_16_;
    __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24checked_insertion_extentB7_(&mut v30,&mut v25,v28);
    v23 = v166;
    v10 = v165;
    v19 = v30;
    v54 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v30 != 0x2 as *mut *mut *mut *mut *mut *mut *mut u64 { // branch-flip
      v93 = v57;
      v165 = v63 as u8;
      v22 = v165;
      v166 = ((v63 as u64) >> 8) as [u8; 7];
      v24 = v166;
      v165 = v10;
      v166 = v23;
      if v30 == 0x1 as *mut *mut *mut *mut *mut *mut *mut u64 {
        if v43 != v56 { // branch-flip
          v148 = __RNvXsk_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_7DeltaIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as *mut *mut *mut *mut *mut *mut *mut u64;
          v28._0_8_ = v13 as [u8; 8];
          v54 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff4b,v28) as *mut *mut *mut *mut *mut *mut *mut u64;
        }
        else {
          __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24validated_insertion_runsB7_(v28,&mut v25,v13,CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut u64,v56);
          v20 = v28._0_8_;
          v77 = v148;
          v54 = v148;
          if v28._0_8_ != 0xffffffffffffffff {
            v21 = v38._0_8_;
            v91 = v38._0_8_ as u64;
            v87 = v28._0_8_ as i64;
            if v64 != 0 {
              if v38._0_8_ != 0 {
                v65 = 0;
                v58 = core::ptr::null_mut__;
                v90 = v148;
                v92 = v64 as *mut *mut *mut *mut *mut *mut *mut u64;
                loop {
                  v88 = v72 as i64;
                  v54 = &mut v77[v65 * 3];
                  v66 = *v54;
                  v67 = &mut v57[v58 as i64 * 3];
                  v78 = *v67;
                  v69 = (v54[2] as i64 + v66 as i64) as *mut *mut *mut *mut *mut *mut u64;
                  v8 = v78;
                  if v78 <= v66 {
                    v8 = v66;
                  }
                  v81 = (v67[2] as i64 + v78 as i64) as *mut *mut *mut *mut *mut *mut u64;
                  v70 = v81;
                  if v69 <= v81 {
                    v70 = v69;
                  }
                  v94 = (v70 as i64 - v8 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
                  if v8 <= v70 && v94 != core::ptr::null_mut__ {
                    v70 = v67[1];
                    v54 = (v54[1] as i64 + (v8 as i64 - v66 as i64)) as *mut *mut *mut *mut *mut *mut *mut u64;
                    __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,v25 + 0x28,*((v25 + 0x20) as *mut u32),1);
                    v52 = v28._0_8_;
                    if v54 <= (v28._0_8_ as u64) {
                      v52 = v54 as [u8; 8];
                    }
                    v31 = v52 as *mut *mut *mut *mut *mut *mut *mut u64; // branch-flip
                    if v36 != 0 {
                      if v97 != core::ptr::null_mut__ {
                        /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                      }
                      v71 = 0;
                      v148 = &mut v36 as *mut *mut *mut *mut *mut *mut *mut u64;
                    }
                    else {
                      v71 = 1;
                      if v97 == core::ptr::null_mut__ {
                        v71 = 2;
                      }
                      v148 = v97 as *mut *mut *mut *mut *mut *mut *mut u64;
                    }
                    v67 = (v70 as i64 + (v8 as i64 - v78 as i64)) as *mut *mut *mut *mut *mut *mut *mut u64;
                    v45[0]._0_4_ = 0;
                    v38._0_8_ = &mut v25 as [u8; 8];
                    v6 = v28._0_8_;
                    if ((v54 as i64 + v94 as i64) as *mut *mut *mut *mut *mut *mut *mut u64) <= (v28._0_8_ as u64) {
                      v6 = ((v54 as i64 + v94 as i64) as *mut *mut *mut *mut *mut *mut *mut u64) as [u8; 8];
                    }
                    v28._0_8_ = v71 as [u8; 8];
                    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjEB18_(v28,&mut v31,1);
                    memcpy(&mut v30,v28,0x1a0);
                    v146 = 0;
                    v147 = 0;
                    v143 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
                    v144 = v6 as *mut *mut *mut *mut *mut *mut *mut u64;
                    v145 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
                    v73 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(a1,0x10994f468);
                    __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(&mut v31,v73 + 0x18,*((v73 + 0x10) as *mut u32),1);
                    v60 = v31;
                    if v67 <= v31 {
                      v60 = v67;
                    }
                    v54 = v94;
                    v37 = v60;
                    if !v48 && !v47 {
                      /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                    }
                    v169 = 0;
                    v54 = v31;
                    if ((v67 as i64 + v94 as i64) as *mut *mut *mut *mut *mut *mut *mut u64) <= v31 {
                      v54 = (v67 as i64 + v94 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
                    }
                    v168 = ((a1 as u64) >> 8) as [u8; 7];
                    v167 = SUB81(a1,0);
                    v31 = v5;
                    v165 = v22;
                    v166 = v24;
                    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(&mut v31,&mut v37,1);
                    memcpy(v28,&mut v31,0x1a0);
                    v163 = 0;
                    v164 = 0;
                    v160 = v60;
                    v161 = v54;
                    v162 = v60;
                    if __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtCs3D23YHuNlAj_7deltadb4rope14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEINtNtB8_6copied6CopiedINtNtNtBc_5slice4iter4IterhEENCINvNtB14_13worktree_text34ensure_matching_insertion_overlapsB1L_NtNtB14_7storage16StorageAllocatorE0ENtNtNtBa_6traits8iterator8Iterator5eq_byIB4_IB10_B4E_EB2L_NCB3C_s_0ENCINvYB3_B5f_2eqB5T_E0EB14_(&mut v30,v28) == 0 {
                      v54 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_insertion_payloads_differ_for_the_same_delta_idstream_did_not_contain_valid_UTF_8_,0x2f) as *mut *mut *mut *mut *mut *mut *mut u64;
                      if v20 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v20 as i64 * 0x18,8);
                      }
                      v56 = v58;
                      /* kuna: unstructured goto to label_105d90d84 */ panic!("kuna: unstructured goto to label_105d90d84");
                    }
                  }
                  if v69 <= v81 {
                    v65 += 1;
                  }
                  if v81 <= v69 {
                    v58 = (v58 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u64;
                  }
                  if !(v65 < (v21 as u64) && v58 < (v64 as u64)) {
                    break;
                  }
                }
              }
            }
            /* kuna: unstructured goto to label_105d91018 */ panic!("kuna: unstructured goto to label_105d91018");
          }
        }
        /* kuna: unstructured goto to label_105d90d84 */ panic!("kuna: unstructured goto to label_105d90d84");
      }
      v87 = 0;
      v91 = 0;
      v77 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u64;
// label_105d91018:
      v88 = v72 as i64;
      __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,v25 + 0x28,*((v25 + 0x20) as *mut u32),1);
      v20 = v28._0_8_;
      v39 = core::ptr::null_mut__;
      v134 = 0x8 as *mut ();
      v135 = core::ptr::null_mut__;
      if v64 != 0 {
        v67 = v57;
        loop {
          v73 = 0;
          v8 = *v67;
          v58 = v67[1] as *mut *mut *mut *mut *mut *mut *mut u64;
          v54 = &mut v67[2];
          v67 = &mut v67[3];
          v69 = (*v54 as i64 + v8 as i64) as *mut *mut *mut *mut *mut *mut u64;
          v28._0_16_ = ZEXT816(8) << 0x40;
          v16._8_8_ = 0;
          v16._0_8_ = v45[0] as u64;
          v38._0_16_ = v16._0_16_ << 0x40;
          v66 = v8;
          v54 = v77;
          loop {
            v60 = v54;
            loop {
              if v60 == &mut v77[v91 * 3] {
                /* kuna: unstructured goto to label_105d91130 */ panic!("kuna: unstructured goto to label_105d91130");
              }
              v54 = &mut v60[3];
              v81 = *v60;
              v78 = (v60[2] as i64 + v81 as i64) as *mut *mut *mut *mut *mut *mut u64;
              v60 = v54;
              if !(v78 <= v66) {
                break;
              }
            }
            if v69 <= v81 {
// label_105d91130:
              if v66 < v69 {
                if v73 as [u8; 8] == v28._0_8_ {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCsdQtyiBiqQeb_12unicode_bidi(v28);
                }
                v61 = (v148 as i64 + v73 * 0x10) as *mut u64;
                *v61 = v66 as u64;
                v61[1] = v69 as u64;
                v73 += 1;
              }
              break;
            }
            if v66 < v81 {
              if v73 as [u8; 8] == v28._0_8_ {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCsdQtyiBiqQeb_12unicode_bidi(v28);
              }
              v61 = (v148 as i64 + v73 * 0x10) as *mut u64;
              *v61 = v66 as u64;
              v61[1] = v81 as u64;
              v73 += 1;
              v38._0_8_ = v73 as [u8; 8];
            }
            v81 = v69;
            if v78 <= v69 {
              v81 = v78;
            }
            if v81 <= v66 {
              v81 = v66;
            }
            v66 = v81;
            if !(v81 != v69) {
              break;
            }
          }
          v21 = v28._0_8_;
          v89 = v28._0_8_ as i64;
          v60 = v148;
          v92 = v148;
          v90 = v77;
          if v73 != 0 {
            v3 = &mut v148[v73 * 2];
            v94 = (v58 as i64 - v8 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v74 = v148;
            loop {
              v54 = *v74 as *mut *mut *mut *mut *mut *mut *mut u64;
              v53 = v74[1] as *mut *mut *mut *mut *mut *mut *mut u64;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,v25 + 0x28,*((v25 + 0x20) as *mut u32),1);
              v80 = v28._0_8_;
              v58 = (v54 as i64 + v94 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
              v73 = 0;
              if v54 <= v53 {
                v73 = v53 as i64 - v54 as i64;
              }
              v30 = v58;
              v75 = __RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64;
              if *v75 == 0 {
                /* kuna: unstructured goto to label_105d9212c */ panic!("kuna: unstructured goto to label_105d9212c");
              }
              v55 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v75,a1);
              if v55 != 0 {
                /* kuna: unstructured goto to label_105d91fc0 */ panic!("kuna: unstructured goto to label_105d91fc0");
              }
              v79 = v76[2];
              if (0x7fffffffffffffff as *mut *mut *mut *mut *mut u64) <= v79 {
                /* kuna: unstructured goto to label_105d91fe8 */ panic!("kuna: unstructured goto to label_105d91fe8");
              }
              v76[2] = (v79 as i64 + 1) as *mut *mut *mut *mut *mut u64;
              v82 = v76[5];
              if v82 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105d91ff4 */ panic!("kuna: unstructured goto to label_105d91ff4");
              }
              v76[2] = v79;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,&mut v82[3],*(&mut v82[2] as *mut u32),1);
              if (v28._0_8_ as u64) < v58 {
                /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
              }
              if v58 as [u8; 8] != v28._0_8_ {
                if !v48 && !v47 {
                  /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                }
                v45[0]._0_4_ = 0;
                v38._0_8_ = a1 as [u8; 8];
                v148 = v63;
                v28._0_8_ = v5 as [u8; 8];
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v28,&mut v30,1);
                if v45[0] as u32 == 0 {
                  /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                }
                v59 = *(&mut v38[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                if (*v59 != 1 || (v65 = *(&mut v38[(v45[0] as u32) as u64 * 0x18] as *mut u64), *(&mut v59[0xe3] as *mut u32) <= v65)) {
                  /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                }
                v11 = v58 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
                if v11 != 0 {
                  v9 = *((v59 as i64 + v65 * 0x84 + 0x71c) as *mut u32);
                  if v9 <= v11 { // branch-flip
                    if v11 != v9 {
                      /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                    }
                  }
                  else if *((v59 as i64 + v11 + v65 * 0x84 + 0x720) as *mut u8) <= 0xbf {
                    /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                  }
                }
              }
              v53 = (v73 + v58 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
              v30 = v53;
              if *v75 == 0 {
                /* kuna: unstructured goto to label_105d9212c */ panic!("kuna: unstructured goto to label_105d9212c");
              }
              v55 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v75,a1);
              if v55 != 0 {
                /* kuna: unstructured goto to label_105d91fc0 */ panic!("kuna: unstructured goto to label_105d91fc0");
              }
              v79 = v76[2];
              if (0x7fffffffffffffff as *mut *mut *mut *mut *mut u64) <= v79 {
                /* kuna: unstructured goto to label_105d91fe8 */ panic!("kuna: unstructured goto to label_105d91fe8");
              }
              v76[2] = (v79 as i64 + 1) as *mut *mut *mut *mut *mut u64;
              v82 = v76[5];
              if v82 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105d91ff4 */ panic!("kuna: unstructured goto to label_105d91ff4");
              }
              v76[2] = v79;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,&mut v82[3],*(&mut v82[2] as *mut u32),1);
              if (v28._0_8_ as u64) < v53 {
                /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
              }
              if v53 as [u8; 8] != v28._0_8_ {
                if !v48 && !v47 {
                  /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                }
                v45[0]._0_4_ = 0;
                v38._0_8_ = a1 as [u8; 8];
                v148 = v63;
                v28._0_8_ = v5 as [u8; 8];
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v28,&mut v30,1);
                if v45[0] as u32 == 0 {
                  /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                }
                v59 = *(&mut v38[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                if (*v59 != 1 || (v65 = *(&mut v38[(v45[0] as u32) as u64 * 0x18] as *mut u64), *(&mut v59[0xe3] as *mut u32) <= v65)) {
                  /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                }
                v11 = v53 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
                if v11 != 0 {
                  v9 = *((v59 as i64 + v65 * 0x84 + 0x71c) as *mut u32);
                  if v9 <= v11 { // branch-flip
                    if v11 != v9 {
                      /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                    }
                  }
                  else if *((v59 as i64 + v11 + v65 * 0x84 + 0x720) as *mut u8) <= 0xbf {
                    /* kuna: unstructured goto to label_105d92000 */ panic!("kuna: unstructured goto to label_105d92000");
                  }
                }
              }
              if *v75 == 0 {
                /* kuna: unstructured goto to label_105d9212c */ panic!("kuna: unstructured goto to label_105d9212c");
              }
              v55 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v75,a1);
              if v55 != 0 {
                /* kuna: unstructured goto to label_105d91fc0 */ panic!("kuna: unstructured goto to label_105d91fc0");
              }
              v79 = v76[2];
              if (0x7fffffffffffffff as *mut *mut *mut *mut *mut u64) <= v79 {
                /* kuna: unstructured goto to label_105d91fe8 */ panic!("kuna: unstructured goto to label_105d91fe8");
              }
              v76[2] = (v79 as i64 + 1) as *mut *mut *mut *mut *mut u64;
              v82 = v76[5];
              if v82 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105d91ff4 */ panic!("kuna: unstructured goto to label_105d91ff4");
              }
              v76[2] = v79;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,&mut v82[3],*(&mut v82[2] as *mut u32),1);
              v52 = v28._0_8_;
              if v58 <= (v28._0_8_ as u64) {
                v52 = v58 as [u8; 8];
              }
              v6 = v28._0_8_;
              if v53 <= (v28._0_8_ as u64) {
                v6 = v53 as [u8; 8];
              }
              v58 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
              if (v52 as u64) <= (v6 as u64) {
                v58 = v6 as *mut *mut *mut *mut *mut *mut *mut u64;
              }
              v30 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
              if *v75 == 0 {
                /* kuna: unstructured goto to label_105d9212c */ panic!("kuna: unstructured goto to label_105d9212c");
              }
              v55 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v75,a1);
              if v55 != 0 {
                /* kuna: unstructured goto to label_105d91fc0 */ panic!("kuna: unstructured goto to label_105d91fc0");
              }
              v79 = v76[2];
              if (0x7fffffffffffffff as *mut *mut *mut *mut *mut u64) <= v79 {
                /* kuna: unstructured goto to label_105d91fe8 */ panic!("kuna: unstructured goto to label_105d91fe8");
              }
              v76[2] = (v79 as i64 + 1) as *mut *mut *mut *mut *mut u64;
              v82 = v76[5];
              if v82 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105d91ff4 */ panic!("kuna: unstructured goto to label_105d91ff4");
              }
              v76[2] = v79;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,&mut v82[3],*(&mut v82[2] as *mut u32),1);
              if (v52 as u64) <= (v28._0_8_ as u64) { // branch-flip
                if v52 != v28._0_8_ {
                  if v48 || v47 {
                    v45[0]._0_4_ = 0;
                    v38._0_8_ = a1 as [u8; 8];
                    v148 = v63;
                    v28._0_8_ = v5 as [u8; 8];
                    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v28,&mut v30,1);
                    if v45[0] as u32 != 0 {
                      v59 = *(&mut v38[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                      if (*v59 == 1 && (v65 = *(&mut v38[(v45[0] as u32) as u64 * 0x18] as *mut u64), v65 < *(&mut v59[0xe3] as *mut u32))) {
                        v11 = v52 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
                        if v11 == 0 {
                          /* kuna: unstructured goto to label_105d914c0 */ panic!("kuna: unstructured goto to label_105d914c0");
                        }
                        v9 = *((v59 as i64 + v65 * 0x84 + 0x71c) as *mut u32);
                        v49 = v11 == v9;
                        if v11 < v9 {
                          v49 = 0xbf < *((v59 as i64 + v11 + v65 * 0x84 + 0x720) as *mut u8);
                        }
                        /* kuna: unstructured goto to label_105d914c4 */ panic!("kuna: unstructured goto to label_105d914c4");
                      }
                    }
                    /* kuna: unstructured goto to label_105d914b4 */ panic!("kuna: unstructured goto to label_105d914b4");
                  }
                  /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                }
// label_105d914c0:
                v49 = 1;
              }
              else {
// label_105d914b4:
                v49 = 0;
              }
// label_105d914c4:
              v30 = v58;
              if *v75 == 0 {
                /* kuna: unstructured goto to label_105d9212c */ panic!("kuna: unstructured goto to label_105d9212c");
              }
              v55 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*v75,a1);
              if v55 != 0 {
                /* kuna: unstructured goto to label_105d91fc0 */ panic!("kuna: unstructured goto to label_105d91fc0");
              }
              v79 = v76[2];
              if (0x7fffffffffffffff as *mut *mut *mut *mut *mut u64) <= v79 {
                /* kuna: unstructured goto to label_105d91fe8 */ panic!("kuna: unstructured goto to label_105d91fe8");
              }
              v76[2] = (v79 as i64 + 1) as *mut *mut *mut *mut *mut u64;
              v82 = v76[5];
              if v82 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105d91ff4 */ panic!("kuna: unstructured goto to label_105d91ff4");
              }
              v76[2] = v79;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,&mut v82[3],*(&mut v82[2] as *mut u32),1);
              v53 = v58;
              if (v28._0_8_ as u64) < v58 {
                if !v49 {
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE17log_char_boundaryB7_(a1,v52,0x10993a7e0);
                }
                /* kuna: unstructured goto to label_105d91728 */ panic!("kuna: unstructured goto to label_105d91728");
              }
              if v58 as [u8; 8] != v28._0_8_ { // branch-flip
                if !v48 && !v47 {
                  /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                }
                v45[0]._0_4_ = 0;
                v38._0_8_ = a1 as [u8; 8];
                v148 = v63;
                v28._0_8_ = v5 as [u8; 8];
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(v28,&mut v30,1);
                if v45[0] as u32 != 0 { // branch-flip
                  v59 = *(&mut v38[(v45[0] as u32) as u64 * 0x18 + -8] as *mut *mut i64);
                  if (*v59 != 1 || (v65 = *(&mut v38[(v45[0] as u32) as u64 * 0x18] as *mut u64), *(&mut v59[0xe3] as *mut u32) <= v65)) {
                    /* kuna: unstructured goto to label_105d915b0 */ panic!("kuna: unstructured goto to label_105d915b0");
                  }
                  v11 = v58 as i64 - v45[(v45[0] as u32) as u64 * 3] as i64;
                  if v11 != 0 { // branch-flip
                    v9 = *((v59 as i64 + v65 * 0x84 + 0x71c) as *mut u32);
                    v50 = v11 == v9;
                    if v11 < v9 {
                      v50 = 0xbf < *((v59 as i64 + v11 + v65 * 0x84 + 0x720) as *mut u8);
                    }
                  }
                  else {
                    v50 = 1;
                  }
                }
                else {
// label_105d915b0:
                  v50 = 0;
                }
                if v49 {
                  if v50 {
                    /* kuna: unstructured goto to label_105d915c0 */ panic!("kuna: unstructured goto to label_105d915c0");
                  }
// label_105d91728:
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE17log_char_boundaryB7_(a1,v53,0x10993a7e0);
                }
                else {
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE17log_char_boundaryB7_(a1,v52,0x10993a7e0);
                  if !v50 {
                    /* kuna: unstructured goto to label_105d91728 */ panic!("kuna: unstructured goto to label_105d91728");
                  }
                }
                v55 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionRINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB4_5chunk9RopeChunkNtB2_16StorageAllocatorENCNvXss_B2_INtB2_11StorageNodeBY_ENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5deref0EB4_(a1,0x10994f468);
                __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(v28,v55 + 0x18,*((v55 + 0x10) as *mut u32),1);
                v7 = v28._0_8_;
                v6 = v28._0_8_;
                if (v52 as u64) <= (v28._0_8_ as u64) {
                  v6 = v52;
                }
                v52 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE18ceil_char_boundaryB7_(a1,v6) as *mut *mut *mut *mut *mut *mut *mut u64;
                if v58 <= (v7 as u64) {
                  v7 = v58 as [u8; 8];
                }
                v53 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE19floor_char_boundaryB7_(a1,v7) as *mut *mut *mut *mut *mut *mut *mut u64;
                v58 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
                if (v52 as u64) <= v53 {
                  v58 = v53;
                }
                v31 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
                if !v48 && !v47 {
                  /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                }
              }
              else {
                v53 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
                if !v49 {
                  /* kuna: unstructured goto to label_105d91728 */ panic!("kuna: unstructured goto to label_105d91728");
                }
// label_105d915c0:
                v31 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
                if !v48 && !v47 {
                  /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
                }
              }
              v46 = 0;
              v30 = v5;
              v140 = v22;
              v141 = v24;
              v43 = a1;
              v31 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
              __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB18_7storage16StorageAllocatorE12seek_forwardjEB18_(&mut v30,&mut v31,1);
              memcpy(v28,&mut v30,0x1a0);
              v160 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
              v161 = v58;
              v162 = v52 as *mut *mut *mut *mut *mut *mut *mut u64;
              v17._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtB7_7storage16StorageAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v28);
              v71 = SUB168(v17._0_16_,8);
              v55 = SUB168(v17._0_16_,0);
              if v55 != 0 {
                loop {
                  __RNvYNtNtCs3D23YHuNlAj_7deltadb4rope12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary20from_child_summariesB6_(&mut v30,v25 + 0x28,*((v25 + 0x20) as *mut u32),1);
                  __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceB7_(&mut v25,v30,v30,v55,v71);
                  v17._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtB7_7storage16StorageAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v28);
                  v71 = SUB168(v17._0_16_,8);
                  v55 = SUB168(v17._0_16_,0);
                  if !(v55 != 0) {
                    break;
                  }
                }
              }
              v53 = v135;
              if v135 == v39 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut v39);
              }
              v74 = &mut v74[2];
              v61 = (v134 as i64 + v53 as i64 * 0x18) as *mut u64;
              *v61 = v54 as u64;
              v61[1] = v80;
              v61[2] = v73;
              v135 = (v53 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u64;
              if !(v74 != v3) {
                break;
              }
            }
          }
          if v21 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,(v21 as i64) << 4,8);
          }
          if !(v67 != &mut v57[v64 as i64 * 3]) {
            break;
          }
        }
      }
      if v72 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v72 as i64 * 0x18,8);
      }
      v57 = v135;
      v18 = v134;
      v54 = v39;
      if v19 != 0x1 as *mut *mut *mut *mut *mut *mut *mut u64 { // branch-flip
        v28._0_16_ = v13._0_16_;
        v38._0_16_ = v14._0_16_;
        v45[1] = v20 as *mut *mut *mut *mut *mut *mut *mut u64;
        v45[2] = v56;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorE6upsertB10_(&mut v30,&mut v27,v28);
        if !v51 {
// label_105d91aa8:
          v56 = v58;
          if v39 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134,v39 as i64 * 0x18,8);
          }
        }
        else {
          v166 = ((v134 as u64) >> 8) as [u8; 7];
          v165 = v134 as u8;
          v31 = v39;
          v168 = ((v135 as u64) >> 8) as [u8; 7];
          v167 = SUB81(v135,0);
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(&mut v37,&mut v31);
          v56 = v136;
          v58 = v37;
          if v37 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
            /* kuna: unstructured goto to label_105d92068 */ panic!("kuna: unstructured goto to label_105d92068");
          }
          v54 = v137;
          v65 = v137 as i64 * 0x18;
          v17._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v65);
          v75 = SUB168(v17._0_16_,8);
          v94 = SUB168(v17._0_16_,0);
          v57 = v94;
          if v75 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v75,v94) as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          if v57 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105d92150 */ panic!("kuna: unstructured goto to label_105d92150");
          }
          *v57 = 0x1 as *mut *mut *mut *mut *mut *mut u64;
          v57[1] = 0x1 as *mut *mut *mut *mut *mut *mut u64;
          memcpy(&mut v57[2],v56,v65);
          if v58 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v58 as i64 * 0x18,8);
          }
          v28._0_16_ = v13._0_16_;
          v38._0_16_ = v14._0_16_;
          v45[2] = v54;
          v45[1] = v57;
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB7_9allocator12ArcAllocatorE6upsertB10_(&mut v30,&mut v29,v28);
          if v140 != 0x2 {
            v73 = *(v42[0]._0_8_ as *mut i64);
            *(v42[0]._0_8_ as *mut i64) = v73 + -1;
            LORelease();
            if v73 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(v42);
            }
          }
        }
        if v87 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v87 * 0x18,8);
        }
      }
      else {
        if v135 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105d91aa8 */ panic!("kuna: unstructured goto to label_105d91aa8");
        }
        v41 = v87;
        v139 = v91;
        v138 = v77;
        if ((v87 - v91) as *mut *mut *mut *mut *mut *mut *mut u64) < v135 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v41,v91,v135,8,0x18);
          v91 = v139;
          v77 = v138;
        }
        memcpy(&mut v77[v91 * 3],v18,v57 as i64 * 0x18);
        v91 += v57 as i64;
        v139 = v91;
        if v54 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v54 as i64 * 0x18,8);
        }
        v28._0_8_ = v40 as [u8; 8];
        if 2 <= v91 {
          if 0x15 <= v91 { // branch-flip
            __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunNCINvMB6_SBT_20sort_unstable_by_keyjNCINvMs7_BV_INtBV_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE21import_insertion_runsNtNtBX_7storage16StorageAllocatorE0E0EBX_(v138,v91,v28);
          }
          else {
            __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunNCINvMB8_SB1m_20sort_unstable_by_keyjNCINvMs7_B1o_INtB1o_14InsertionStoreNtNtB1q_7storage16StorageAllocatorE21import_insertion_runsB3q_E0E0EB1q_(v138,v91,1,v28);
          }
        }
        __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(&mut v31,&mut v41);
        v58 = v31;
        v56 = CONCAT71(v166,v165) as *mut *mut *mut *mut *mut *mut *mut u64;
        if v31 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
          /* kuna: unstructured goto to label_105d92080 */ panic!("kuna: unstructured goto to label_105d92080");
        }
        v54 = CONCAT71(v168,v167) as *mut *mut *mut *mut *mut *mut *mut u64;
        v77 = (v54 as i64 * 0x18) as *mut *mut *mut *mut *mut *mut *mut u64;
        v17._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v77);
        v75 = SUB168(v17._0_16_,8);
        v80 = SUB168(v17._0_16_,0);
        v57 = v80 as *mut *mut *mut *mut *mut *mut *mut u64;
        if v75 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v75,v80) as *mut *mut *mut *mut *mut *mut *mut u64;
        }
        if v57 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105d92144 */ panic!("kuna: unstructured goto to label_105d92144");
        }
        *v57 = 0x1 as *mut *mut *mut *mut *mut *mut u64;
        v57[1] = 0x1 as *mut *mut *mut *mut *mut *mut u64;
        memcpy(&mut v57[2],v56,v77 as u64);
        if v58 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v58 as i64 * 0x18,8);
        }
        v28._0_16_ = v13._0_16_;
        v38._0_16_ = v14._0_16_;
        v45[1] = v57;
        v45[2] = v54;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB7_9allocator12ArcAllocatorE6upsertB10_(&mut v30,&mut v29,v28);
        if v140 != 0x2 {
          v73 = *(v42[0]._0_8_ as *mut i64);
          *(v42[0]._0_8_ as *mut i64) = v73 + -1;
          LORelease();
          if v73 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(v42);
          }
        }
      }
    }
    else {
// label_105d90d84:
      if v72 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v72 as i64 * 0x18,8);
      }
      v77 = core::ptr::null_mut__;
      v57 = v54;
      if v54 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105d92084 */ panic!("kuna: unstructured goto to label_105d92084");
      }
    }
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v28,&mut v34);
    v58 = v56;
    if !(v28._0_8_ != 0) {
      break;
    }
  }
// label_105d91c5c:
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB1b_13worktree_text15InsertionExtentE10dying_nextB1b_(v28,&mut v34);
    if !(v28._0_8_ != 0) {
      break;
    }
  }
  v63 = a1[0x13] as *mut *mut *mut *mut *mut *mut *mut u64;
  if a1[0x10] != core::ptr::null_mut__ { // branch-flip
    v54 = v77;
    if v63 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105d920c8 */ panic!("kuna: unstructured goto to label_105d920c8");
    }
    v28._0_8_ = 0;
    v63 = &mut a1[0x10];
  }
  else {
    v28._0_8_ = 1;
    if v63 == core::ptr::null_mut__ {
      v28._0_8_ = 2;
    }
  }
  v45[0]._0_4_ = 0;
  v38._0_8_ = &mut a1[0xf] as [u8; 8];
  v148 = v63;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryuNtNtB17_7storage16StorageAllocatorE13seek_to_startB17_(v28);
  memcpy(&mut v30,v28,0x120);
  if v46 != 0 {
    v71 = 8;
    loop {
      v69 = (&mut v43)[v46 as u64 * 2] as *mut *mut *mut *mut *mut *mut u64;
      if (*v69 != 0x1 as *mut *mut *mut *mut *mut u64 || (v65 = *(&mut (&mut v46)[v46 as u64 * 4] as *mut u64), *(&mut v69[0x83] as *mut u32) <= v65)) {
        break;
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryuNtNtB17_7storage16StorageAllocatorE4nextB17_(&mut v30);
      v17._0_16_ = *(&mut v69[v65 * 0xb + 0x87] as *mut [u8; 16]);
      v12._0_16_ = *(&mut v69[v65 * 0xb + 0x89] as *mut [u8; 16]);
      v170 = SUB164(v12._0_16_,0xc);
      v169 = SUB164(v12._0_16_,8);
      v168 = SUB167(v12._0_16_,1);
      v167 = SUB161(v12._0_16_,0);
      v166 = SUB167(v17._0_16_,9);
      v165 = SUB161(v17._0_16_,8);
      v31 = SUB168(v17._0_16_,0);
      v45[1] = (v44._0_8_ + 0x10) as *mut *mut *mut *mut *mut *mut *mut u64;
      v45[2] = core::ptr::null_mut__;
      v148._0_1_ = 2;
      v73 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v28,&mut v31);
      if (v73 == 0 || ((*((v73 + 0x18) as *mut *mut *mut *mut *mut *mut u64) != v69[v65 * 0xb + 0x87] || (*((v73 + 0x20) as *mut u8) != *(&mut v69[v65 * 0xb + 0x88] as *mut u8))))) {
// label_105d91dec:
        v45[1] = v69[v65 * 0xb + 0x88] as *mut *mut *mut *mut *mut *mut *mut u64;
        v45[0] = v69[v65 * 0xb + 0x87] as *mut *mut *mut *mut *mut *mut *mut u64;
        v149 = SUB168(*(&mut v69[v65 * 0xb + 0x89] as *mut [u8; 16]),8);
        v45[2] = SUB168(*(&mut v69[v65 * 0xb + 0x89] as *mut [u8; 16]),0);
        v79 = v69[v65 * 0xb + 0x86];
        v73 = v79 as i64 * 0x38;
        if v79 <= (0x249249249249249 as *mut *mut *mut *mut *mut u64) {
          if v73 != 0 { // branch-flip
            v82 = v69[v65 * 0xb + 0x85];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v73,8);
            if v55 == 0 {
              /* kuna: unstructured goto to label_105d91fb4 */ panic!("kuna: unstructured goto to label_105d91fb4");
            }
            if v79 != core::ptr::null_mut__ {
              v62 = 0;
              v68 = v79;
              loop {
                if v73 == v62 {
                  break;
                }
                v2 = (v82 as i64 + v62) as *mut [u8; 16];
                v4 = (v55 + v62) as *mut [u8; 16];
                v17._0_16_ = *v2;
                v83 = *(v2[1] as *mut u64);
                v84 = *(&mut v2[1][8] as *mut u64);
                v85 = *(v2[2] as *mut u64);
                v86 = *(&mut v2[2][8] as *mut u64);
                *(v4[3] as *mut u64) = *(v2[3] as *mut u64);
                *(v4[1] as *mut u64) = v83;
                *(&mut v4[1][8] as *mut u64) = v84;
                *(v4[2] as *mut u64) = v85;
                *(&mut v4[2][8] as *mut u64) = v86;
                *v4 = v17._0_16_;
                v62 += 0x38;
                v68 = (v68 as i64 + -1) as *mut *mut *mut *mut *mut u64;
                if !(v68 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
          }
          else {
            v55 = 8;
          }
          v148 = v55 as *mut *mut *mut *mut *mut *mut *mut u64;
          v28._0_8_ = v79 as [u8; 8];
          v38._0_8_ = v79 as [u8; 8];
          (*(*v69[v65 * 0xb + 0x8b] as *mut *const ()))(&mut v31,&mut v69[v65 * 0xb + 0x8e],v69[v65 * 0xb + 0x8c],v69[v65 * 0xb + 0x8d]);
          v151 = CONCAT71(v166,v165) as *mut *mut *mut *mut *mut *mut *mut u64;
          v150 = v31;
          v15._1_7_ = v168;
          v15[0] = v167;
          v15._8_4_ = v169;
          v15._12_4_ = v170;
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB7_9allocator12ArcAllocatorE6upsertB10_(&mut v31,v44,v28);
          if v31 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
            if v31 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v166,v165),v31 as i64 * 0x38,8);
            }
            (**((v171 + 0x20) as *mut *mut *const ()))(v174,v172,v173);
          }
          /* kuna: unstructured goto to label_105d91efc */ panic!("kuna: unstructured goto to label_105d91efc");
        }
        v71 = 0;
// label_105d91fb4:
        v55 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v71,v73);
// label_105d91fc0:
        v28._0_8_ = v55 as [u8; 8];
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,v28,0x10994d4c0,0x10994d320);
// label_105d91fe8:
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
// label_105d91ff4:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10994d338);
// label_105d92000:
        v56 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_imported_insertion_range_splits_a_UTF_8_charactermerge_insertion_range_overflowedworktree_file_inserted_overlay_is_not_valid_UTF_8inserted_sparse_fragment_is_unbounded_,0x31) as *mut *mut *mut *mut *mut *mut *mut u64;
        if v89 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v89 << 4,8);
        }
        if v88 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v93,v88 * 0x18,8);
        }
        v77 = v90;
        if v39 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134,v39 as i64 * 0x18,8);
        }
        /* kuna: unstructured goto to label_105d92068 */ panic!("kuna: unstructured goto to label_105d92068");
      }
      if *((v73 + 0x20) as *mut u8) != b'\0' { // branch-flip
        if *((v73 + 0x29) as *mut i64) != *((v69 as i64 + v65 * 0x58 + 0x449) as *mut i64) || *((v73 + 0x21) as *mut i64) != *((v69 as i64 + v65 * 0x58 + 0x441) as *mut i64) {
          /* kuna: unstructured goto to label_105d91dec */ panic!("kuna: unstructured goto to label_105d91dec");
        }
      }
      else if (*((v73 + 0x21) as *mut i64) != *((v69 as i64 + v65 * 0x58 + 0x441) as *mut i64) || *((v73 + 0x29) as *mut i64) != *((v69 as i64 + v65 * 0x58 + 0x449) as *mut i64)) || *((v73 + 0x31) as *mut i32) != *((v69 as i64 + v65 * 0x58 + 0x451) as *mut i32) {
        /* kuna: unstructured goto to label_105d91dec */ panic!("kuna: unstructured goto to label_105d91dec");
      }
// label_105d91efc:
      if !(v46 != 0) {
        break;
      }
    }
  }
// label_105d91f08:
  v153 = v44._8_8_;
  v154 = v105._0_8_;
  v155 = v105._8_8_;
  v156 = v106;
  v157 = v26;
  v158 = v107;
  v159 = v108;
  v151 = v99 as *mut *mut *mut *mut *mut *mut *mut u64;
  v15._0_8_ = v100;
  v15._8_8_ = v29;
  v152 = v101;
  v32[0] = v102;
  v32[1] = v103;
  v32[2] = v104;
  v32[3] = v44._0_8_;
  v28._0_8_ = v25 as [u8; 8];
  v148 = v36 as *mut *mut *mut *mut *mut *mut *mut u64;
  v38._0_8_ = v95 as [u8; 8];
  v45[0] = v96 as *mut *mut *mut *mut *mut *mut *mut u64;
  v45[2] = v27 as *mut *mut *mut *mut *mut *mut *mut u64;
  v45[1] = v97 as *mut *mut *mut *mut *mut *mut *mut u64;
  v150 = SUB168(v98._0_16_,8);
  v149 = SUB168(v98._0_16_,0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0);
  a0[0x16] = v159 as i64;
  a0[0x10] = v153;
  a0[0x11] = v154;
  a0[0x12] = v155;
  a0[0x13] = v156 as i64;
  a0[0x14] = v157;
  a0[0x15] = v158 as i64;
  a0[8] = v151 as i64;
  a0[9] = v15._0_8_;
  a0[10] = v15._8_8_;
  a0[0xb] = v152;
  a0[0xc] = v32[0];
  a0[0xd] = v32[1];
  a0[0xe] = v32[2];
  a0[0xf] = v32[3];
  *a0 = v28._0_8_ as i64;
  a0[1] = v148 as i64;
  a0[2] = v38._0_8_ as i64;
  a0[3] = v45[0] as i64;
  a0[4] = v45[1] as i64;
  a0[5] = v45[2] as i64;
  a0[6] = v149;
  a0[7] = v150 as i64;
  return 0 as *mut *mut *mut *mut *mut *mut *mut u64;
}
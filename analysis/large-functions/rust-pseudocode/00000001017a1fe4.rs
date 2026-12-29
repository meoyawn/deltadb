// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1017a1fe4
// Symbol: __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE6insertCs6GMvA002GQE_4pane
// Demangled: <deltadb::rope::Rope<delta_collections::allocator::ArcAllocator>>::insert

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE6insertCs6GMvA002GQE_4pane(mut a0: *mut *mut *mut *mut *mut *mut *mut u64, mut a1: *mut *mut *mut *mut *mut *mut *mut u64, mut a2: *mut *mut *mut *mut *mut *mut *mut u64, mut a3: *mut *mut *mut *mut *mut *mut *mut u64) // return-dupe x2
{
  let mut v1: *mut u32; // x19 | x9
  let mut v2: u64; // x8 | x9
  let mut v3: u64; // x8
  let mut v4: bool; // tmp
  let mut v5: [u8; 16]; // d0 | d1 | q1 | stack - 0x100 | stack - 0x188 | stack - 0x190 | stack - 0x220 | stack - 0x260 | stack - 0x328 | stack - 0x32c | stack - 0x330 | stack - 0x430 | stack - 0xf8 | w22 | w8 | w9 | x0 | x1 | x21 | x23 | x8 | x9
  let mut v6: [u8; 16]; // q0 | stack - 0x190 | stack - 0x3b4 | stack - 0x528 | x1:x0
  let mut v7: u32; // stack - 0x190
  let mut v8: [u8; 16]; // q0 | stack - 0x510 | stack - 0x520 | stack - 0x530
  let mut v9: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x538 | stack - 0x540 | x1 | x21
  let mut v10: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x538 | stack - 0x540 | x1 | x21
  let mut v11: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x330 | stack - 0x438
  let mut v12: [*mut *mut *mut *mut *mut *mut u64; 16]; // stack - 0x4d0
  let mut v13: *mut u8; // d0 | d1 | stack - 0x100 | stack - 0x220 | x0 | x9
  let mut v14: [u8; 16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x190 | stack - 0x3b4 | w8 | x0 | x8
  let mut v15: [u8; 16]; // q0 | stack - 0x190 | stack - 0x3b4
  let mut v16: u32; // stack - 0x330 | w22 | w8 | w9
  let mut v17: u64; // d0 | d1 | stack - 0x100 | stack - 0x2a0
  let mut v18: *mut (); // d1 | stack - 0x100 | stack - 0x260 | x1
  let mut v19: bool; // cy | tmpcy | tmpzr | zr
  let mut v20: *mut *mut *mut *mut *mut *mut u64; // x0
  let mut v21: *mut *mut *mut *mut *mut *mut u64; // x1
  let mut v22: *mut *mut *mut *mut *mut *mut *mut u64; // x1
  let mut v23: *mut *mut *mut *mut *mut *mut *mut u64; // x1
  let mut v24: *mut u8; // d1 | stack - 0x100 | stack - 0x220 | x0 | x1
  let mut v25: *mut *mut *mut *mut *mut *mut *mut u64; // x1
  let mut v26: *mut (); // stack - 0x100 | x1
  let mut v27: *mut u8; // x1
  let mut v28: *mut (); // x1
  let mut v29: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x188 | stack - 0x218 | stack - 0x258 | stack - 0x4e8 | stack - 0x568 | stack - 0xf8 | x1 | x10 | x15 | x20 | x21 | x24 | x26 | x8
  let mut v30: i64; // stack - 0xf8 | x0 | x8 | x9
  let mut v31: i64; // x8 | x9
  let mut v32: *mut *mut *mut *mut *mut *mut *mut u64; // d1 | q0 | stack - 0x188 | stack - 0x208 | stack - 0x210 | stack - 0x218 | stack - 0x450 | stack - 0x4e0 | stack - 0x558 | stack - 0x570 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | x0 | x1 | x10 | x13 | x15 | x20 | x22 | x23 | x24 | x25 | x28 | x8
  let mut v33: u64; // x8
  let mut v34: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x208 | stack - 0xe8 | x23 | x27 | x9
  let mut v35: *mut *mut *mut *mut *mut *mut u64; // x9
  let mut v36: *mut *mut *mut *mut *mut *mut u64; // x10 | x11 | x9
  let mut v37: u64; // d0 | stack - 0x250 | stack - 0x290 | stack - 0xf0 | x10 | x12 | x17 | x28 | x8 | x9
  let mut v38: *mut *mut *mut *mut *mut *mut *mut u64; // x13
  let mut v39: *mut *mut *mut *mut *mut *mut *mut u64; // x13
  let mut v40: u64; // x14
  let mut v41: u64; // d0 | q0 | stack - 0x248 | stack - 0x250 | stack - 0x288 | stack - 0xe8 | stack - 0xf0 | x12 | x14 | x27 | x8
  let mut v42: *mut *mut *mut *mut *mut *mut *mut u64; // x15
  let mut v43: *mut *mut *mut *mut *mut *mut *mut u64; // x15
  let mut v44: *mut *mut *mut *mut *mut *mut *mut u64; // x16
  let mut v45: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x218 | stack - 0x298 | stack - 0x550 | stack - 0xf8 | x10 | x19 | x20 | x22 | x24 | x25 | x3 | x8 | x9
  let mut v46: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x218 | stack - 0x258 | stack - 0x4e0 | stack - 0x548 | stack - 0x550 | stack - 0x558 | stack - 0xf8 | x1 | x10 | x11 | x15 | x20 | x21 | x25 | x9
  let mut v47: u32; // w12 | w13 | w20 | w22 | w23 | w8
  let mut v48: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x208 | stack - 0x218 | stack - 0x550 | stack - 0x558 | stack - 0xe8 | stack - 0xf8 | x1 | x10 | x13 | x16 | x22 | x25 | x28 | x8 | x9
  let mut v49: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x548 | stack - 0xf8 | x23 | x8
  let mut v50: u64; // stack - 0x560 | stack - 0xf0 | x10 | x12 | x14 | x15 | x23 | x8 | x9
  let mut v51: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x210 | stack - 0x218 | stack - 0x450 | stack - 0x558 | stack - 0xf0 | stack - 0xf8 | x1 | x13 | x15 | x20 | x22 | x24 | x25 | x8
  let mut v52: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q1 | stack - 0x100 | stack - 0x210 | stack - 0x298 | stack - 0x450 | stack - 0x4e0 | stack - 0x548 | stack - 0x550 | stack - 0x558 | stack - 0x560 | stack - 0xf0 | stack - 0xf8 | x10 | x15 | x19 | x2 | x20 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v53: u64; // q1 | stack - 0x288 | stack - 0xe8 | stack - 0xf8 | x10 | x11 | x12 | x21 | x25 | x8 | x9
  let mut v54: u64; // x26
  let mut v55: u64; // q0 | stack - 0x248 | stack - 0xe8 | x10 | x12 | x26 | x9
  let mut v56: u64; // q0 | stack - 0x248 | stack - 0xe8 | x26 | x8 | x9
  let mut v57: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x100 | stack - 0x208 | x27
  let mut v58: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x208 | stack - 0x210 | stack - 0x560 | stack - 0xe8 | x13 | x16 | x25 | x28 | x8
  let mut v59: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x560 | x28 | x8
  let mut v60: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x218 | stack - 0x450 | stack - 0x558 | stack - 0xf8 | x1 | x13 | x15 | x22 | x24 | x25
  let mut v61: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x188 | stack - 0x218 | stack - 0x550 | x10 | x22 | x25 | x8 | x9
  let mut v62: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x218 | stack - 0x548 | stack - 0xf8 | x1 | x23 | x8 | x9
  let mut v63: [u8; 16]; // q0 | stack - 0x510 | stack - 0x520 | stack - 0x530
  let mut v64: [u8; 16]; // q0 | stack - 0x510 | stack - 0x520 | stack - 0x530
  let mut v65: u32; // stack - 0x500
  let mut v66: u64; // stack - 0x4f0 | x9
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e8 | x10 | x8
  let mut v68: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e0 | x0 | x10 | x11 | x22 | x9
  let mut v69: u32; // stack - 0x4d8 | w8
  let mut v70: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x450 | stack - 0x558 | x10 | x24 | x8
  let mut v71: u64; // stack - 0x448
  let mut v72: u64; // q1 | stack - 0x430
  let mut v73: u64; // d0 | stack - 0x428
  let mut v74: u64; // q0 | stack - 0x420
  let mut v75: u64; // d0 | stack - 0x418
  let mut v76: u64; // q0 | stack - 0x410
  let mut v77: u64; // d1 | stack - 0x408
  let mut v78: u64; // q1 | stack - 0x400
  let mut v79: u64; // d1 | stack - 0x3f8
  let mut v80: u64; // q1 | stack - 0x3f0
  let mut v81: u64; // d0 | stack - 0x3e8
  let mut v82: u64; // q0 | stack - 0x3e0
  let mut v83: u64; // d0 | stack - 0x3d8
  let mut v84: u64; // q0 | stack - 0x3d0
  let mut v85: u64; // d1 | stack - 0x3c8
  let mut v86: u64; // q1 | stack - 0x3c0
  let mut v87: u32; // stack - 0x3b8 | w8
  let mut v88: [u8; 16]; // q1 | stack - 0x3a4
  let mut v89: u64; // d2 | stack - 0x170 | stack - 0x394
  let mut v90: u64; // q2 | stack - 0x168 | stack - 0x38c
  let mut v91: [u8; 16]; // q3 | stack - 0x384
  let mut v92: [u8; 16]; // q2 | stack - 0x374
  let mut v93: u64; // d0 | stack - 0x364
  let mut v94: u64; // q0 | stack - 0x35c
  let mut v95: u64; // d1 | stack - 0x354
  let mut v96: u64; // q1 | stack - 0x34c
  let mut v97: u64; // d2 | stack - 0x344
  let mut v98: u64; // q2 | stack - 0x33c
  let mut v99: u32; // stack - 0x334 | w8
  let mut v100: u32; // stack - 0x32c
  let mut v101: u64; // q1 | stack - 0x328 | stack - 0x430
  let mut v102: u64; // d0 | stack - 0x320 | stack - 0x428
  let mut v103: u64; // q0 | stack - 0x318 | stack - 0x420
  let mut v104: u64; // d0 | stack - 0x310 | stack - 0x418 | stack - 0xe0
  let mut v105: u64; // q0 | stack - 0x308 | stack - 0x410 | stack - 0xd8
  let mut v106: u64; // d1 | stack - 0x300 | stack - 0x408 | stack - 0xd0
  let mut v107: u64; // q1 | stack - 0x2f8 | stack - 0x400 | stack - 0xc8
  let mut v108: u64; // d1 | stack - 0x2f0 | stack - 0x3f8
  let mut v109: u64; // q1 | stack - 0x2e8 | stack - 0x3f0
  let mut v110: u64; // d0 | stack - 0x2e0 | stack - 0x3e8
  let mut v111: u64; // q0 | stack - 0x2d8 | stack - 0x3e0
  let mut v112: u64; // d0 | stack - 0x2d0 | stack - 0x3d8
  let mut v113: u64; // q0 | stack - 0x2c8 | stack - 0x3d0
  let mut v114: u64; // d1 | stack - 0x2c0 | stack - 0x3c8
  let mut v115: u64; // q1 | stack - 0x2b8 | stack - 0x3c0
  let mut v116: u32; // stack - 0x2b0 | stack - 0x3b8 | w8
  let mut v117: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | q1 | stack - 0x298 | stack - 0xf8 | x19 | x24
  let mut v118: u64; // d0 | d1 | stack - 0x290 | stack - 0xf0 | x22 | x28 | x9
  let mut v119: u64; // q0 | q1 | stack - 0x288 | stack - 0xe8 | stack - 0xf8 | x21 | x27 | x8
  let mut v120: [u8; 16]; // q0 | stack - 0x280 | stack - 0xe0
  let mut v121: u64; // d1 | stack - 0x270 | stack - 0xd0
  let mut v122: u64; // q1 | stack - 0x268 | stack - 0xc8
  let mut v123: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x258 | stack - 0xf8 | x19 | x20 | x21
  let mut v124: u64; // d0 | stack - 0x250 | stack - 0xf0 | x10 | x27 | x28
  let mut v125: u64; // q0 | stack - 0x248 | stack - 0xe8 | x26 | x27 | x8
  let mut v126: [u8; 16]; // q0 | stack - 0x240
  let mut v127: u64; // d1 | stack - 0x230 | stack - 0xd0
  let mut v128: u64; // q1 | stack - 0x228 | stack - 0xc8
  let mut v129: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | q1 | stack - 0x218 | stack - 0x558 | stack - 0xf8 | x1 | x22 | x25 | x8
  let mut v130: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x210 | stack - 0xf0 | x13 | x15 | x22 | x24 | x28
  let mut v131: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | q1 | stack - 0x208 | stack - 0xe8 | x13 | x15 | x16 | x23 | x27
  let mut v132: u64; // d0 | stack - 0x200 | stack - 0xe0 | x10 | x9
  let mut v133: u64; // q0 | stack - 0x1f8 | stack - 0xd8 | x9
  let mut v134: u64; // d1 | stack - 0x1f0 | stack - 0xd0 | x10 | x12 | x9
  let mut v135: u64; // q1 | stack - 0x1e8 | stack - 0xc8 | x10 | x11
  let mut v136: u64; // d1 | stack - 0x1e0
  let mut v137: u64; // q1 | stack - 0x1d8
  let mut v138: u64; // d0 | stack - 0x1d0
  let mut v139: u64; // q0 | stack - 0x1c8
  let mut v140: u64; // d0 | stack - 0x1c0
  let mut v141: u64; // q0 | stack - 0x1b8
  let mut v142: u64; // d1 | stack - 0x1b0
  let mut v143: u64; // q1 | stack - 0x1a8
  let mut v144: u32; // stack - 0x1a0 | w8
  let mut v145: [u8; 16]; // q0 | q1 | stack - 0x160 | stack - 0x170 | stack - 0x178 | stack - 0x180 | stack - 0x3a4 | x12 | x13 | x14
  let mut v146: [u8; 16]; // d2 | q0 | q2 | stack - 0x160 | stack - 0x168 | stack - 0x170 | stack - 0x180 | stack - 0x38c | stack - 0x394 | x8 | x9
  let mut v147: [u8; 16]; // q0 | q3 | stack - 0x158 | stack - 0x160 | stack - 0x170 | stack - 0x180 | stack - 0x384 | x10 | x11 | x8 | x9
  let mut v148: [u8; 16]; // q2 | stack - 0x150 | stack - 0x374
  let mut v149: u64; // d0 | stack - 0x140 | stack - 0x364
  let mut v150: u64; // q0 | stack - 0x138 | stack - 0x35c
  let mut v151: u64; // d1 | stack - 0x130 | stack - 0x354
  let mut v152: u64; // q1 | stack - 0x128 | stack - 0x34c
  let mut v153: u64; // d2 | stack - 0x120 | stack - 0x344
  let mut v154: u64; // q2 | stack - 0x118 | stack - 0x33c
  let mut v155: u32; // stack - 0x110 | stack - 0x334 | w8
  let mut v156: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x180 | stack - 0x248 | stack - 0x250 | stack - 0x288 | stack - 0x290 | stack - 0x318 | stack - 0x320 | stack - 0x420 | stack - 0x428 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | stack - 0xf0 | x10 | x13 | x14 | x15 | x21 | x22 | x26 | x27 | x28 | x8 | x9
  let mut v157: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0x1f8 | stack - 0x200 | stack - 0x240 | stack - 0x280 | stack - 0x308 | stack - 0x310 | stack - 0x410 | stack - 0x418 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | stack - 0xf0 | x10 | x8 | x9
  let mut v158: [u8; 16]; // d1 | q0 | q1 | stack - 0x160 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x228 | stack - 0x230 | stack - 0x268 | stack - 0x270 | stack - 0x2f8 | stack - 0x300 | stack - 0x400 | stack - 0x408 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x10 | x11 | x12 | x9
  let mut v159: u64; // d1 | stack - 0x150 | stack - 0x1e0 | stack - 0x2f0 | stack - 0x3f8 | stack - 0xc0
  let mut v160: u64; // q1 | stack - 0x148 | stack - 0x1d8 | stack - 0x2e8 | stack - 0x3f0 | stack - 0xb8
  let mut v161: u64; // d0 | stack - 0x140 | stack - 0x1d0 | stack - 0x2e0 | stack - 0x3e8 | stack - 0xb0
  let mut v162: u64; // q0 | stack - 0x138 | stack - 0x1c8 | stack - 0x2d8 | stack - 0x3e0 | stack - 0xa8
  let mut v163: u64; // d0 | stack - 0x130 | stack - 0x1c0 | stack - 0x2d0 | stack - 0x3d8 | stack - 0xa0
  let mut v164: u64; // q0 | stack - 0x128 | stack - 0x1b8 | stack - 0x2c8 | stack - 0x3d0 | stack - 0x98
  let mut v165: u64; // d1 | stack - 0x120 | stack - 0x1b0 | stack - 0x2c0 | stack - 0x3c8 | stack - 0x90
  let mut v166: u64; // q1 | stack - 0x118 | stack - 0x1a8 | stack - 0x2b8 | stack - 0x3c0 | stack - 0x88
  let mut v167: u32; // stack - 0x110 | stack - 0x1a0 | stack - 0x2b0 | stack - 0x3b8 | stack - 0x80 | w8
  
  if a3 == core::ptr::null_mut__ {
    return;
  }
  v47 = *(&mut (*a0)[4] as *mut u32);
  v65 = 0;
  v8._0_16_ = ZEXT816(0);
  v9 = a1;
  v10 = a1;
  v63._0_16_ = v8._0_16_;
  v64._0_16_ = v8._0_16_;
  if v47 != 0 {
    v49 = (v47 as u64 * 0x38) as *mut *mut *mut *mut *mut *mut *mut u64;
    v29 = &mut (*a0)[5] as *mut *mut *mut *mut *mut *mut *mut u64;
    loop {
      v51 = &mut v29[7];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v8,v29,1);
      v49 = &mut v49[-7];
      v29 = v51;
      if !(v49 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v29 = a0[4] as *mut *mut *mut *mut *mut *mut *mut u64;
  if a0[1] != core::ptr::null_mut__ { // branch-flip
    if v29 != core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodescalled__Result::unwrap____on_an__Err__valueBTreeCursor::start_called_before_initializationinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndicescapacity_overflow_,0x5b,s_1095b3620);
      v29 = v22;
      v32 = v38;
      /* kuna: unstructured goto to label_1017a2720 */ panic!("kuna: unstructured goto to label_1017a2720");
    }
    v66 = 0;
    v29 = &mut a0[1];
  }
  else {
    v66 = 1;
    if v29 == core::ptr::null_mut__ {
      v66 = 2;
    }
  }
  v69 = 0;
  v70 = core::ptr::null_mut__;
  v71 = 0;
  v6._8_8_ = 0;
  v6._0_8_ = v8._8_8_;
  v8._0_16_ = v6._0_16_ << 0x40;
  v32 = v8 as *mut *mut *mut *mut *mut *mut *mut u64;
  v67 = v29;
  v68 = a0;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE4seekjECs6GMvA002GQE_4pane(v8,&mut v9,0);
  if v69 != 0 {
    v52 = v70;
    v57 = &mut v10 as *mut *mut *mut *mut *mut *mut *mut u64;
    v29 = &mut v11;
    v45 = v12;
    v30 = (v69 as u64) << 3;
    v48 = v45;
    v46 = v68;
    loop {
      v36 = *v46;
      v34 = &mut v48[1];
      v20 = *v48;
      if *(&mut v36[2] as *mut u32) & 1 != 0 {
        v59 = v58;
        if v20 < ((*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64) {
          v47 = *((v36 as i64 + v20 as i64 * 0x84 + 0x72c) as *mut u32);
          v49 = (v47 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
          v59 = (v70 as i64 + v49 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
          v51 = v52;
          if v47 <= 0x3f || a1 != v59 {
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v13,v36 as i64 + v20 as i64 * 0x84 + 0x730,v49);
            a0 = (a1 as i64 - v52 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v62 = CONCAT44(v62._4_4_,(v52 <= a1 && a0 != core::ptr::null_mut__) as u32) as *mut *mut *mut *mut *mut *mut *mut u64;
            if v52 > a1 || a0 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1017a2260 */ panic!("kuna: unstructured goto to label_1017a2260");
            }
            v59 = (v52 as i64 + v49 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v60 = v52;
            v5._8_8_ = v129 as u64;
            v5._0_8_ = v13;
            v156._8_8_ = v131 as u64;
            v156._0_8_ = v130 as u64;
            v157._8_8_ = v133;
            v157._0_8_ = v132;
            v158._8_8_ = v135;
            v158._0_8_ = v134;
            v50 = -1 << (a0 as u64 & 0x3f);
            v19 = a0 as u64 & 0x40 == 0;
            v53 = v50;
            if v19 {
              v53 = v50 | 0x7fffffffffffffff >> (!(a0 as u32) as u64 & 0x3f);
            }
            v37 = 0;
            if v19 {
              v37 = v50;
            }
            v46 = (a0 as u64 & 0xffffff80) as *mut *mut *mut *mut *mut *mut *mut u64;
            v54 = 0xffffffffffffffff;
            if v46 == core::ptr::null_mut__ {
              v54 = !v37;
            }
            v58 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
            if v46 == core::ptr::null_mut__ {
              v58 = !v53 as *mut *mut *mut *mut *mut *mut *mut u64;
            }
            v61 = v45;
            v29 = v129;
            v51 = v130;
            v32 = v131;
            if (v130 as u64 & 1 == 0 && (v129 != core::ptr::null_mut__)) {
              /* kuna: unstructured goto to label_1017a2760 */ panic!("kuna: unstructured goto to label_1017a2760");
            }
            /* kuna: unstructured goto to label_1017a21bc */ panic!("kuna: unstructured goto to label_1017a21bc");
          }
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE4nextCs6GMvA002GQE_4pane(v8);
        }
        v49 = core::ptr::null_mut__;
        v58 = v59;
        /* kuna: unstructured goto to label_1017a22c4 */ panic!("kuna: unstructured goto to label_1017a22c4");
      }
      v21 = (*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64;
      if v21 <= v20 {
        /* kuna: unstructured goto to label_1017a3460 */ panic!("kuna: unstructured goto to label_1017a3460");
      }
      v46 = &mut v36[v20 as i64 + 0xe6] as *mut *mut *mut *mut *mut *mut *mut u64;
      v30 -= 8;
      v48 = v34;
      if !(v30 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1017a2d44 */ panic!("kuna: unstructured goto to label_1017a2d44");
// label_1017a21bc:
  if v46 != core::ptr::null_mut__ { // branch-flip
// label_1017a21e4:
    if a0 == v29 {
      /* kuna: unstructured goto to label_1017a21ec */ panic!("kuna: unstructured goto to label_1017a21ec");
    }
// label_1017a2720:
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a0);
    v19 = a0 == v29;
    v30 = v5._0_8_ as i64;
    v46 = v61;
    if a0 <= v29 {
      /* kuna: unstructured goto to label_1017a21fc */ panic!("kuna: unstructured goto to label_1017a21fc");
    }
  }
  else {
    v53 = (v32 as u64) >> (a0 as u64 & 0x3f);
    if a0 as u64 & 0x40 == 0 {
      v53 = ((v32 as i64) << 1) << (!(a0 as u32 & 0x7f) as u64 & 0x3f) | (v51 as u64) >> (a0 as u64 & 0x3f);
    }
    if v53 & 1 == 0 {
      /* kuna: unstructured goto to label_1017a21e4 */ panic!("kuna: unstructured goto to label_1017a21e4");
    }
// label_1017a21ec:
    v19 = a0 == v29;
    v30 = v5._0_8_ as i64;
    v46 = v61;
    if a0 <= v29 {
// label_1017a21fc:
      if v19 {
        /* kuna: unstructured goto to label_1017a2214 */ panic!("kuna: unstructured goto to label_1017a2214");
      }
      v30 = v5._0_8_ as i64;
      v46 = v61;
      if 0xc0 <= *((v5._0_8_ as i64 + a0 as i64) as *mut u8) {
        /* kuna: unstructured goto to label_1017a2214 */ panic!("kuna: unstructured goto to label_1017a2214");
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v29,0,a0,0x1095b82d8);
  v29 = v23;
  v32 = v39;
// label_1017a2760:
  __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,0);
  /* kuna: unstructured goto to label_1017a21bc */ panic!("kuna: unstructured goto to label_1017a21bc");
// label_1017a2214:
  v145._8_8_ = v32 as u64 & v58 as u64;
  v145._0_8_ = v51 as u64 & v54;
  v146._8_8_ = v157._8_8_ & v58 as u64;
  v146._0_8_ = v157._0_8_ & v54;
  v147._8_8_ = v158._8_8_ & v58 as u64;
  v147._0_8_ = v158._0_8_ & v54;
  v14._8_8_ = a0 as u64;
  v14._0_8_ = v5._0_8_;
  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(&mut v11,v14);
  v51 = v60;
  v45 = v61;
// label_1017a2260:
  if a1 < v59 {
    v58 = (v49 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u64;
    v50 = -1 << (v49 as u64 & 0x3f);
    v47 = v49 as u32;
    v19 = v49 as u64 & 0x40 == 0;
    v53 = v50;
    if v19 {
      v53 = v50 | 0x7fffffffffffffff >> (!v47 as u64 & 0x3f);
    }
    v37 = 0;
    if v19 {
      v37 = v50;
    }
    v29 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
    if v47 <= 0x7f {
      v29 = !v53 as *mut *mut *mut *mut *mut *mut *mut u64;
    }
    v57 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
    if v47 <= 0x7f {
      v57 = !v37 as *mut *mut *mut *mut *mut *mut *mut u64;
    }
    if a0 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u64 {
      v32 = (a0 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u64;
      v50 = 1 << (a0 as u64 & 0x3f);
      v19 = a0 as u64 & 0x40 == 0;
      v53 = v50;
      if v19 {
        v53 = 0;
      }
      v37 = 0;
      if v19 {
        v37 = v50;
      }
      if a0 as u64 & 0xffffff80 != 0 {
        v37 = 0;
        v53 = 0;
      }
      v46 = v129;
      v52 = v130;
      v48 = v131;
      v60 = v51;
      if (v130 as u64 & v37 == 0 && v131 as u64 & v53 == 0 && (a0 != v129)) {
        /* kuna: unstructured goto to label_1017a3484 */ panic!("kuna: unstructured goto to label_1017a3484");
      }
      if 0x7f < v47 {
        /* kuna: unstructured goto to label_1017a25d8 */ panic!("kuna: unstructured goto to label_1017a25d8");
      }
      /* kuna: unstructured goto to label_1017a25b4 */ panic!("kuna: unstructured goto to label_1017a25b4");
    }
    v30 = 0;
    v156._0_16_ = ZEXT816(0);
    v5._0_8_ = 0x1 as *mut u8;
    v157._0_16_ = v156._0_16_;
    v158._0_16_ = v156._0_16_;
    /* kuna: unstructured goto to label_1017a26c0 */ panic!("kuna: unstructured goto to label_1017a26c0");
  }
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v5,v8);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v8,v5,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v8);
  v49 = (v62 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u64;
  v32 = a0;
  v58 = v59;
// label_1017a22c4:
  if v69 != 0 {
    v29 = &mut v11;
    v31 = (v69 as u64) << 3;
    v30 = v31;
    v52 = v45;
    v46 = v68;
    loop {
      v36 = *v46;
      v48 = &mut v52[1];
      v20 = *v52;
      if *(&mut v36[2] as *mut u32) & 1 != 0 {
        if v20 < ((*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64) && v70 < a1 {
          v5._0_8_ = v57 as *mut u8;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11remove_withINtNvMsr_B6_IBM_pppE6remove14UnitSeekTargetjEECs6GMvA002GQE_4pane(v8,v5,1,1);
          if v69 == 0 {
            break;
          }
          v31 = (v69 as u64) << 3;
        }
        v52 = v45;
        v46 = v68;
        /* kuna: unstructured goto to label_1017a2394 */ panic!("kuna: unstructured goto to label_1017a2394");
      }
      v21 = (*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64;
      if v21 <= v20 {
        /* kuna: unstructured goto to label_1017a3460 */ panic!("kuna: unstructured goto to label_1017a3460");
      }
      v46 = &mut v36[v20 as i64 + 0xe6] as *mut *mut *mut *mut *mut *mut *mut u64;
      v30 -= 8;
      v52 = v48;
      if !(v30 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1017a2d44 */ panic!("kuna: unstructured goto to label_1017a2d44");
// label_1017a3460:
  v30 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v20,v21,s_1095b4618);
  a0 = v32;
  v32 = v51;
// label_1017a346c:
  loop {
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v49,a1,a0,0x1095b82d8);
    v46 = v25;
    v52 = v43;
    v48 = v44;
// label_1017a3484:
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(&mut v13,a0);
    v61 = v45;
    v62 = v46;
    if (v49 as u32) < 0x80 {
      break;
    }
// label_1017a25d8:
    if v46 == v49 {
      /* kuna: unstructured goto to label_1017a25e0 */ panic!("kuna: unstructured goto to label_1017a25e0");
    }
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(&mut v13,v49);
    v30 = v49 as i64 - a0 as i64;
    v24 = v13;
    v51 = v32;
    v58 = v48;
    v61 = v45;
    v62 = v46;
    if a0 <= v49 {
      /* kuna: unstructured goto to label_1017a25ec */ panic!("kuna: unstructured goto to label_1017a25ec");
    }
// label_1017a27b0:
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v46,a0,v49,0x1095b82d8);
    v50 = v40;
    v46 = v42;
    v52 = v49;
// label_1017a27c4:
    __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a1);
    v37 = a1 as u64 & 0x7f;
    v60 = v46; // branch-flip
    if 0x80 <= (a0 as u32) {
// label_1017a27e4:
      if v52 != a0 {
// label_1017a2544:
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a0);
        v37 = a1 as u64 & 0x7f;
        v60 = v46;
      }
    }
    else {
// label_1017a2514:
      v53 = (v46 as u64) >> (v29 as u64 & 0x3f);
      if v29 as u64 & 0x40 == 0 {
        v53 = ((v46 as i64) << 1) << (!(v29 as u32) as u64 & 0x3f) | v50 >> (v29 as u64 & 0x3f);
      }
      if (v53 & 1 == 0 && (v52 != a0)) {
        /* kuna: unstructured goto to label_1017a2544 */ panic!("kuna: unstructured goto to label_1017a2544");
      }
    }
    v29 = &mut v11;
    v30 = v5._0_8_ as i64;
    v49 = v52;
    v32 = v51;
    if a0 <= v52 {
      /* kuna: unstructured goto to label_1017a27fc */ panic!("kuna: unstructured goto to label_1017a27fc");
    }
  }
// label_1017a25b4:
  v53 = (v48 as u64) >> (v58 as u64 & 0x3f);
  if v58 as u64 & 0x40 == 0 {
    v53 = ((v48 as i64) << 1) << (!(v58 as u32) as u64 & 0x3f) | (v52 as u64) >> (v58 as u64 & 0x3f);
  }
  if v53 & 1 == 0 {
    /* kuna: unstructured goto to label_1017a25d8 */ panic!("kuna: unstructured goto to label_1017a25d8");
  }
// label_1017a25e0:
  v30 = v49 as i64 - a0 as i64;
  v24 = v13;
  v51 = v32;
  if v49 < a0 {
    /* kuna: unstructured goto to label_1017a27b0 */ panic!("kuna: unstructured goto to label_1017a27b0");
  }
// label_1017a25ec:
  v24 = v13;
  v51 = v32;
  if v46 < v49 {
    /* kuna: unstructured goto to label_1017a27b0 */ panic!("kuna: unstructured goto to label_1017a27b0");
  }
  if a0 != v46 {
    if a1 != v60 {
      if (v13[a0 as i64] as u8) <= 0xbf {
        /* kuna: unstructured goto to label_1017a27b0 */ panic!("kuna: unstructured goto to label_1017a27b0");
      }
    }
    if v46 != v49 {
      if (v13[v49 as i64] as u8) <= 0xbf {
        /* kuna: unstructured goto to label_1017a27b0 */ panic!("kuna: unstructured goto to label_1017a27b0");
      }
    }
  }
  v47 = !(v32 as u32);
  v19 = v32 as u64 & 0x40 == 0;
  v53 = (v133 & v29 as u64) >> (v32 as u64 & 0x3f);
  v157._0_8_ = v53;
  if v19 {
    v157._0_8_ = ((v133 & v29 as u64) << 1) << (v47 as u64 & 0x3f) | (v132 & v57 as u64) >> (v32 as u64 & 0x3f);
  }
  v50 = (v48 as u64 & v29 as u64) >> (v32 as u64 & 0x3f);
  v156._0_8_ = v50;
  if v19 {
    v156._0_8_ = ((v48 as u64 & v29 as u64) << 1) << (v47 as u64 & 0x3f) | (v52 as u64 & v57 as u64) >> (v32 as u64 & 0x3f);
  }
  v156._8_8_ = 0;
  if v19 {
    v156._8_8_ = v50;
  }
  v157._8_8_ = 0;
  if v19 {
    v157._8_8_ = v53;
  }
  v53 = (v135 & v29 as u64) >> (v32 as u64 & 0x3f);
  v158._0_8_ = v53;
  if v19 {
    v158._0_8_ = ((v135 & v29 as u64) << 1) << (v47 as u64 & 0x3f) | (v134 & v57 as u64) >> (v32 as u64 & 0x3f);
  }
  v158._8_8_ = 0;
  if v19 {
    v158._8_8_ = v53;
  }
  v5._0_8_ = &mut v13[a0 as i64];
  v51 = v60;
// label_1017a26c0:
  v5._8_8_ = v30;
  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v15,v5);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v5,v8);
  v57 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v8,v5,1);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v8);
  if v51 >= a1 {
    /* kuna: unstructured goto to label_1017a28fc */ panic!("kuna: unstructured goto to label_1017a28fc");
  }
  /* kuna: unstructured goto to label_1017a2494 */ panic!("kuna: unstructured goto to label_1017a2494");
// label_1017a27fc:
  if ((a1 == core::ptr::null_mut__ || (0xc0 <= *((v5._0_8_ as i64 + a1 as i64) as *mut u8))) && ((v52 == a0 || (0xc0 <= *((v5._0_8_ as i64 + a0 as i64) as *mut u8))))) {
    v47 = !(v37 as u32);
    v19 = v37 & 0x40 == 0;
    v53 = (v157._8_8_ & v51 as u64) >> (v37 & 0x3f);
    v146._0_8_ = v53;
    if v19 {
      v146._0_8_ = ((v157._8_8_ & v51 as u64) << 1) << (v47 as u64 & 0x3f) | (v157._0_8_ & v58 as u64) >> (v37 & 0x3f);
    }
    v41 = (v46 as u64 & v51 as u64) >> (v37 & 0x3f);
    v145._0_8_ = v41;
    if v19 {
      v145._0_8_ = ((v46 as u64 & v51 as u64) << 1) << (v47 as u64 & 0x3f) | (v50 & v58 as u64) >> (v37 & 0x3f);
    }
    v145._8_8_ = 0;
    if v19 {
      v145._8_8_ = v41;
    }
    v146._8_8_ = 0;
    if v19 {
      v146._8_8_ = v53;
    }
    v53 = (v158._8_8_ & v51 as u64) >> (v37 & 0x3f);
    v147._0_8_ = v53;
    if v19 {
      v147._0_8_ = ((v158._8_8_ & v51 as u64) << 1) << (v47 as u64 & 0x3f) | (v158._0_8_ & v58 as u64) >> (v37 & 0x3f);
    }
    v147._8_8_ = 0;
    if v19 {
      v147._8_8_ = v53;
    }
    v14._0_8_ = (v5._0_8_ as i64 + a1 as i64) as *mut u8;
    v49 = (v62 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u64;
// label_1017a28c0:
    v14._8_8_ = v61 as u64;
    __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v15,v14);
// label_1017a28d4:
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v5,v8);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v8,v5,1);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v8);
    if v49 as u64 & 1 != 0 { // branch-flip
// label_1017a2494:
      v112 = v83;
      v113 = v84;
      v114 = v85;
      v115 = v86;
      v116 = v87;
      v104 = v75;
      v105 = v76;
      v106 = v77;
      v107 = v78;
      v108 = v79;
      v109 = v80;
      v110 = v81;
      v111 = v82;
      v100 = ((v11 as u64) >> 0x20) as u32;
      v16 = v11 as u32;
      v101 = v72;
      v102 = v73;
      v103 = v74;
      v32 = (v11 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u64;
      v46 = v45;
    }
    else {
// label_1017a28fc:
      v32 = core::ptr::null_mut__;
      v16 = 0;
      v46 = v45;
    }
    v29 = &mut v11;
    v62 = (&mut v16 as u64 | 4) as *mut *mut *mut *mut *mut *mut *mut u64;
    a1 = 0x80 as *mut *mut *mut *mut *mut *mut *mut u64;
    v52 = a2;
// label_1017a2914:
    v49 = v32;
    loop {
      if v49 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u64 {
        v32 = (0x80 - v49 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v45 = v32;
        if a3 <= v32 {
          v45 = a3;
        }
        loop {
          if a3 <= v45 {
            if v32 < v45 {
// label_1017a35cc:
              v5._8_8_ = v45 as u64;
              v5._0_8_ = v52 as *mut u8;
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueArc_counter_overflowrepository_blob_load_failedblob_loader_stoppedblob_unexpectedblob_missingblob_content_mismatchworktree_creation_failedcontent_too_largeinvalid_headerhistory_sync_stoppedtoo_largedownload_failednot_foundinvalid_contentunsupported_formatunsupported_responsearchive_base_unreachableunavailablerange_too_largeinvalid_rangeconnect_timed_outremote_offlineremote_signed_outremote_protocol_mismatchremote_not_configuredremote_unavailablehistory_not_foundhistory_unavailablerepository_identity_mismatchshared_repository_open_failedhistory_missing_locallyhistory_timeline_emptyhistory_version_unavailablehistory_resethistory_load_failedhistory_newer_versionhistory_older_versionhistory_requires_reloadhistory_unreadablehistory_reclaiminghistory_version_movedhistory_not_publishedio_not_foundio_permission_deniedio_connection_refusedio_connection_resetio_connection_abortedio_timed_outio_unexpected_eofimage_decode_failedfile_inode_missingbinary_filelink_no_matching_pathlink_search_failedpath_not_foundpath_is_filepath_is_directorysymlink_too_many_hopssymlink_escapes_worktreepath_invalid_componentsymlink_metadata_missinganchor_unavailablebuffer_changedfile_became_directorytimed_out_,0x2b,v5,0x1095bfd10,0x1095b8290);
              v24 = v27;
              /* kuna: unstructured goto to label_1017a35f4 */ panic!("kuna: unstructured goto to label_1017a35f4");
            }
            memcpy((v62 as i64 + v49 as i64) as *mut u8,v52,v45 as u64);
            v16 = v49 as i32 + v45 as i32;
            v48 = (v16 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
            a2 = v52;
            v32 = v48;
            if v57 as u64 & 1 == 0 {
              /* kuna: unstructured goto to label_1017a2cfc */ panic!("kuna: unstructured goto to label_1017a2cfc");
            }
// label_1017a29fc:
            v151 = v95;
            v152 = v96;
            v153 = v97;
            v154 = v98;
            v155 = v99;
            v145._0_16_ = v88._0_16_;
            v146._8_8_ = v90;
            v146._0_8_ = v89;
            v147._0_16_ = v91._0_16_;
            v149 = v93;
            v150 = v94;
            v148._0_16_ = v92._0_16_;
            v14._0_16_ = v15._0_16_;
            v6._0_16_ = v14._0_16_;
            v14._0_4_ = SUB164(v15._0_16_,0);
            v7 = v14._0_4_;
            v14._0_16_ = v6._0_16_;
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v13,v14 as u64 | 4,v7);
            v45 = v129;
            a2 = v52;
            v32 = v48;
            if v129 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1017a2cfc */ panic!("kuna: unstructured goto to label_1017a2cfc");
            }
            v57 = v131;
            v58 = v130;
            a1 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
            a3 = core::ptr::null_mut__;
            v52 = v48;
            /* kuna: unstructured goto to label_1017a2c64 */ panic!("kuna: unstructured goto to label_1017a2c64");
          }
          if 0xbf < *((v52 as i64 + v45 as i64) as *mut u8) {
            if v32 < v45 {
              /* kuna: unstructured goto to label_1017a35cc */ panic!("kuna: unstructured goto to label_1017a35cc");
            }
            a2 = (v52 as i64 + v45 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
            memcpy((v62 as i64 + v49 as i64) as *mut u8,v52,v45 as u64);
            v32 = (((v49 as i64 + v45 as i64) as *mut u8) as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut *mut u64;
            v16 = ((v49 as i64 + v45 as i64) as *mut u8) as u32;
            a3 = (a3 as i64 - v45 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v52 = a2;
            v51 = a2;
            if a3 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1017a2914 */ panic!("kuna: unstructured goto to label_1017a2914");
            }
            v48 = (((v49 as i32 + v45 as i32) as u32) as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v32 = v48;
            if v57 as u64 & 1 != 0 {
              /* kuna: unstructured goto to label_1017a29fc */ panic!("kuna: unstructured goto to label_1017a29fc");
            }
            /* kuna: unstructured goto to label_1017a2cfc */ panic!("kuna: unstructured goto to label_1017a2cfc");
          }
          v45 = (v45 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u64;
          if !(v45 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      v163 = v112;
      v164 = v113;
      v165 = v114;
      v166 = v115;
      v167 = v116;
      v157._8_8_ = v105;
      v157._0_8_ = v104;
      v158._8_8_ = v107;
      v158._0_8_ = v106;
      v159 = v108;
      v160 = v109;
      v161 = v110;
      v162 = v111;
      v5._4_4_ = v100;
      v5._0_4_ = v16;
      v5._8_8_ = v101;
      v156._8_8_ = v103;
      v156._0_8_ = v102;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v5,1);
      v49 = core::ptr::null_mut__;
      v16 = 0;
    }
  }
  /* kuna: unstructured goto to label_1017a346c */ panic!("kuna: unstructured goto to label_1017a346c");
// label_1017a2c64:
  loop {
    v49 = 0x80 as *mut *mut *mut *mut *mut *mut *mut u64;
    v51 = v48;
    if v48 as i32 == 0x80 {
      v163 = v112;
      v164 = v113;
      v165 = v114;
      v166 = v115;
      v167 = v116;
      v157._8_8_ = v105;
      v157._0_8_ = v104;
      v158._8_8_ = v107;
      v158._0_8_ = v106;
      v159 = v108;
      v160 = v109;
      v161 = v110;
      v162 = v111;
      v5._4_4_ = v100;
      v5._0_4_ = v16;
      v5._8_8_ = v101;
      v156._8_8_ = v103;
      v156._0_8_ = v102;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v5,1);
      v52 = core::ptr::null_mut__;
      v51 = core::ptr::null_mut__;
      v16 = 0;
    }
    v34 = v131;
    v32 = v130;
    v48 = v129;
    v29 = (0x80 - v51 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
    a2 = v29;
    if ((v45 as i64 - a3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64) <= v29 {
      a2 = (v45 as i64 - a3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
    }
    a2 = (a2 as i64 + a3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
    if a2 <= a3 { // branch-flip
// label_1017a2b48:
      if a2 != a3 {
        v5._8_8_ = v129 as u64;
        v5._0_8_ = v13;
        v156._8_8_ = v131 as u64;
        v156._0_8_ = v130 as u64;
        v157._8_8_ = v133;
        v157._0_8_ = v132;
        v158._8_8_ = v135;
        v158._0_8_ = v134;
        if a3 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u64 { // branch-flip
          v50 = 1 << (a3 as u64 & 0x3f);
          v19 = a3 as u64 & 0x40 == 0;
          v53 = v50;
          if v19 {
            v53 = 0;
          }
          v37 = 0;
          if v19 {
            v37 = v50;
          }
          if a3 as u64 & 0xffffff80 != 0 {
            v37 = 0;
            v53 = 0;
          }
          if (v130 as u64 & v37 != 0 || v131 as u64 & v53 != 0 || (a3 == v129)) {
            if a2 as u64 & 0xffffff80 != 0 {
              /* kuna: unstructured goto to label_1017a2be4 */ panic!("kuna: unstructured goto to label_1017a2be4");
            }
// label_1017a2bbc:
            v53 = (v34 as u64) >> (a2 as u64 & 0x3f);
            if a2 as u64 & 0x40 == 0 {
              v53 = ((v34 as i64) << 1) << (!(a2 as u32 & 0x7f) as u64 & 0x3f) | (v32 as u64) >> (a2 as u64 & 0x3f);
            }
            if v53 & 1 == 0 {
              /* kuna: unstructured goto to label_1017a2be4 */ panic!("kuna: unstructured goto to label_1017a2be4");
            }
// label_1017a2bec:
          }
          else {
            v60 = v129;
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a3);
            if a2 as u64 & 0xffffff80 == 0 {
              /* kuna: unstructured goto to label_1017a2bbc */ panic!("kuna: unstructured goto to label_1017a2bbc");
            }
// label_1017a2be4:
            if a2 == v48 {
              /* kuna: unstructured goto to label_1017a2bec */ panic!("kuna: unstructured goto to label_1017a2bec");
            }
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a2);
            v32 = v48;
          }
          v49 = (a2 as i64 - a3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
          if ((a2 < a3 || (v48 < a2)) || ((a3 != v48 && (((a3 != core::ptr::null_mut__ && (*((v5._0_8_ as i64 + a3 as i64) as *mut u8) <= 0xbf)) || ((a2 != v48 && (*((v5._0_8_ as i64 + a2 as i64) as *mut u8) <= 0xbf)))))))) {
            v6._0_16_ = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v5._0_8_,v48,a3,a2,0x1095b82d8);
            v21 = SUB168(v6._0_16_,8);
            v20 = SUB168(v6._0_16_,0);
            /* kuna: unstructured goto to label_1017a3460 */ panic!("kuna: unstructured goto to label_1017a3460");
          }
          v24 = (v5._0_8_ as i64 + a3 as i64) as *mut u8;
          if v29 < v49 {
// label_1017a35f4:
            v5._8_8_ = v49 as u64;
            v5._0_8_ = v24;
            /* kuna: unstructured goto to label_1017a35f8 */ panic!("kuna: unstructured goto to label_1017a35f8");
          }
        }
        else {
          v49 = core::ptr::null_mut__;
          v24 = 0x1 as *mut u8;
        }
        memcpy((v62 as i64 + v51 as i64) as *mut u8,v24,v49 as u64);
        v16 = v51 as i32 + v49 as i32;
        v48 = (v16 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v49 = 0x80 as *mut *mut *mut *mut *mut *mut *mut u64;
        a3 = a2;
        v52 = v48;
        v32 = v48;
        if a2 >= v45 {
          break;
        }
        /* kuna: unstructured goto to label_1017a2c64 */ panic!("kuna: unstructured goto to label_1017a2c64");
      }
    }
    else {
      loop {
        v50 = 1 << (a2 as u64 & 0x3f);
        v19 = a2 as u64 & 0x40 == 0;
        v53 = v50;
        if v19 {
          v53 = 0;
        }
        v37 = 0;
        if v19 {
          v37 = v50;
        }
        if a2 as u64 & 0xffffff80 != 0 {
          v37 = 0;
          v53 = 0;
        }
        if (v45 == a2 || (v37 & v58 as u64 != 0 || v53 & v57 as u64 != 0)) {
          /* kuna: unstructured goto to label_1017a2b48 */ panic!("kuna: unstructured goto to label_1017a2b48");
        }
        a2 = (a2 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u64;
        if !(a3 < a2) {
          break;
        }
      }
    }
    if v51 as i32 != 0 {
      v163 = v112;
      v164 = v113;
      v165 = v114;
      v166 = v115;
      v167 = v116;
      v157._8_8_ = v105;
      v157._0_8_ = v104;
      v158._8_8_ = v107;
      v158._0_8_ = v106;
      v159 = v108;
      v160 = v109;
      v161 = v110;
      v162 = v111;
      v5._4_4_ = v100;
      v5._0_4_ = v16;
      v5._8_8_ = v101;
      v156._8_8_ = v103;
      v156._0_8_ = v102;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v5,1);
      v52 = core::ptr::null_mut__;
      v16 = 0;
    }
    v48 = core::ptr::null_mut__;
    v32 = v52;
    if !(v45 > a3) {
      break;
    }
  }
// label_1017a2cfc:
  if v32 as u32 == 0 {
    return;
  }
  if 0x40 <= (v32 as u32) {
    /* kuna: unstructured goto to label_1017a2dc8 */ panic!("kuna: unstructured goto to label_1017a2dc8");
  }
  if v69 == 0 {
    /* kuna: unstructured goto to label_1017a2d44 */ panic!("kuna: unstructured goto to label_1017a2d44");
  }
  v30 = (v69 as u64) << 3;
  v52 = v68;
  loop {
    v36 = *v52;
    v45 = &mut v46[1];
    v20 = *v46;
    if *(&mut v36[2] as *mut u32) & 1 != 0 {
      /* kuna: unstructured goto to label_1017a2d5c */ panic!("kuna: unstructured goto to label_1017a2d5c");
    }
    v21 = (*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64;
    if v21 <= v20 {
      break;
    }
    v52 = &mut v36[v20 as i64 + 0xe6] as *mut *mut *mut *mut *mut *mut *mut u64;
    v30 -= 8;
    v46 = v45;
    if v30 == 0 {
      /* kuna: unstructured goto to label_1017a2d44 */ panic!("kuna: unstructured goto to label_1017a2d44");
    }
  }
  /* kuna: unstructured goto to label_1017a3460 */ panic!("kuna: unstructured goto to label_1017a3460");
// label_1017a3370:
  v5._0_8_ = (v5._0_8_ as i64 + v29 as i64) as *mut u8;
  if 0x81 <= v53 {
    v5._8_8_ = v53;
    a3 = v117;
    /* kuna: unstructured goto to label_1017a35f8 */ panic!("kuna: unstructured goto to label_1017a35f8");
  }
  /* kuna: unstructured goto to label_1017a337c */ panic!("kuna: unstructured goto to label_1017a337c");
  loop {
    v46 = &mut v36[v20 as i64 + 0xe6] as *mut *mut *mut *mut *mut *mut *mut u64;
    v31 -= 8;
    v52 = v48;
    if v31 == 0 {
      break;
    }
// label_1017a2394:
    v36 = *v46;
    v48 = &mut v52[1];
    v20 = *v52;
    if *(&mut v36[2] as *mut u32) & 1 != 0 {
      if v20 >= ((*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64) {
// label_1017a248c:
        v57 = core::ptr::null_mut__;
        if v49 as i32 == 0 {
          /* kuna: unstructured goto to label_1017a28fc */ panic!("kuna: unstructured goto to label_1017a28fc");
        }
        /* kuna: unstructured goto to label_1017a2494 */ panic!("kuna: unstructured goto to label_1017a2494");
      }
      v1 = (v36 as i64 + v20 as i64 * 0x84 + 0x72c) as *mut u32;
      v19 = v70 <= a1;
      a1 = (a1 as i64 - v70 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
      if v19 && a1 != core::ptr::null_mut__ { // branch-flip
        a0 = (*v1 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v61 = (a0 as i64 - a1 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v57 = ((a1 <= a0 && v61 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        if a1 > a0 || v61 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1017a28d4 */ panic!("kuna: unstructured goto to label_1017a28d4");
        }
      }
      else {
        v47 = *v1;
        if 0x3f < v47 {
          /* kuna: unstructured goto to label_1017a248c */ panic!("kuna: unstructured goto to label_1017a248c");
        }
        a1 = core::ptr::null_mut__;
        v61 = (v47 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v57 = ((v61 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        a0 = v61;
        if v61 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1017a28d4 */ panic!("kuna: unstructured goto to label_1017a28d4");
        }
      }
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v5,v36 as i64 + v20 as i64 * 0x84 + 0x730,a0);
      v29 = (a0 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u64;
      v50 = -1 << (a0 as u64 & 0x3f);
      v47 = a0 as u32;
      v19 = a0 as u64 & 0x40 == 0;
      v53 = v50;
      if v19 {
        v53 = v50 | 0x7fffffffffffffff >> (!v47 as u64 & 0x3f);
      }
      v37 = 0;
      if v19 {
        v37 = v50;
      }
      v51 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
      if v47 <= 0x7f {
        v51 = !v53 as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      v58 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
      if v47 <= 0x7f {
        v58 = !v37 as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      if a1 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u64 {
        v37 = a1 as u64 & 0x7f;
        v50 = 1 << (a1 as u64 & 0x3f);
        v19 = a1 as u64 & 0x40 == 0;
        v53 = v50;
        if v19 {
          v53 = 0;
        }
        v41 = 0;
        if v19 {
          v41 = v50;
        }
        if a1 as u64 & 0xffffff80 != 0 {
          v41 = 0;
          v53 = 0;
        }
        v50 = v156._0_8_;
        v46 = v156._8_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
        v52 = v5._8_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
        v62 = v49;
        if (v156._0_8_ & v41 == 0 && v156._8_8_ & v53 == 0 && (a1 != v5._8_8_ as *mut *mut *mut *mut *mut *mut *mut u64)) {
          /* kuna: unstructured goto to label_1017a27c4 */ panic!("kuna: unstructured goto to label_1017a27c4");
        }
        if 0x7f < v47 {
          /* kuna: unstructured goto to label_1017a27e4 */ panic!("kuna: unstructured goto to label_1017a27e4");
        }
        /* kuna: unstructured goto to label_1017a2514 */ panic!("kuna: unstructured goto to label_1017a2514");
      }
      v61 = core::ptr::null_mut__;
      v145._0_16_ = ZEXT816(0);
      v14._0_8_ = 0x1 as *mut u8;
      v146._0_16_ = v145._0_16_;
      v147._0_16_ = v145._0_16_;
      /* kuna: unstructured goto to label_1017a28c0 */ panic!("kuna: unstructured goto to label_1017a28c0");
    }
    v21 = (*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64;
    if v21 <= v20 {
      /* kuna: unstructured goto to label_1017a3460 */ panic!("kuna: unstructured goto to label_1017a3460");
    }
  }
// label_1017a2d44:
  v20 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodescalled__Result::unwrap____on_an__Err__valueBTreeCursor::start_called_before_initializationinternal_error__entered_unreachable_code__depth_alignment_should_have_synced_internal_leaf_stateinternal_error__entered_unreachable_code__loop_above_ensures_top_is_a_leaf_with_itemsinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndicescapacity_overflow_,0x28,s_1095b4630) as *mut *mut *mut *mut *mut *mut u64;
  v36 = v35;
// label_1017a2d5c:
  if v20 < ((*(&mut v36[0xe5] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut u64) {
    v1 = (v36 as i64 + v20 as i64 * 0x84 + 0x72c) as *mut u32;
    v50 = v32 as u64 & 0xffffffff;
    v47 = *v1;
    v53 = v47 + v50;
    if 0x81 <= v53 {
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v17,v62,v50);
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(&mut v18,v36 as i64 + v20 as i64 * 0x84 + 0x730,*v1);
      v41 = v119;
      v37 = v118;
      v45 = v117;
      v29 = (v53 >> 1) as *mut *mut *mut *mut *mut *mut *mut u64;
      a3 = (v29 as i64 - v117 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
      if v117 <= v29 && a3 != core::ptr::null_mut__ {
        loop {
          v37 = 1 << (a3 as u64 & 0x3f);
          v19 = a3 as u64 & 0x40 == 0;
          v53 = v37;
          if v19 {
            v53 = 0;
          }
          v41 = 0;
          if v19 {
            v41 = v37;
          }
          if a3 as u64 & 0xffffff80 != 0 {
            v41 = 0;
            v53 = 0;
          }
          v19 = v41 & v124 == 0;
          v4 = v53 & v125 == 0;
          v53 = ((v19 && v4) && v123 != a3) as u64;
          if !(((v19 && v4) && v123 != a3 && (a3 = (a3 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u64, a3 != core::ptr::null_mut__))) {
            break;
          }
        }
        v5._8_8_ = v123 as u64;
        v5._0_8_ = v18;
        v156._8_8_ = v125;
        v156._0_8_ = v124;
        v157._0_16_ = v126._0_16_;
        v158._8_8_ = v128;
        v158._0_8_ = v127;
        v55 = a3 as u64 & 0xffffff80;
        v52 = (a3 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u64;
        v37 = v124;
        v41 = v125;
        v46 = v123;
        v29 = v123;
        if (v124 & 1 == 0 && (v123 != core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_1017a3548 */ panic!("kuna: unstructured goto to label_1017a3548");
        }
        if v55 != 0 {
          /* kuna: unstructured goto to label_1017a2ef4 */ panic!("kuna: unstructured goto to label_1017a2ef4");
        }
        /* kuna: unstructured goto to label_1017a2ed0 */ panic!("kuna: unstructured goto to label_1017a2ed0");
      }
      loop {
        v50 = 1 << (v29 as u64 & 0x3f);
        v19 = v29 as u64 & 0x40 == 0;
        v53 = v50;
        if v19 {
          v53 = 0;
        }
        v55 = 0;
        if v19 {
          v55 = v50;
        }
        if v29 as u64 & 0xffffff80 != 0 {
          v55 = 0;
          v53 = 0;
        }
        v19 = v55 & v118 == 0;
        v4 = v53 & v119 == 0;
        v50 = (v117 != v29 && (v19 && v4)) as u64;
        if !((v117 != v29 && (v19 && v4) && (v29 = (v29 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u64, v29 != core::ptr::null_mut__))) {
          break;
        }
      }
      v5._8_8_ = v117 as u64;
      v5._0_8_ = v17 as *mut u8;
      v156._8_8_ = v119;
      v156._0_8_ = v118;
      v158._8_8_ = v122;
      v158._0_8_ = v121;
      v157._0_16_ = v120._0_16_;
      v46 = (v29 as u64 & 0x7f) as *mut *mut *mut *mut *mut *mut *mut u64;
      v53 = -1 << (v29 as u64 & 0x3f);
      v19 = v29 as u64 & 0x40 == 0;
      v55 = v53;
      if v19 {
        v55 = v53 | 0x7fffffffffffffff >> (!(v29 as u32) as u64 & 0x3f);
      }
      v56 = 0;
      if v19 {
        v56 = v53;
      }
      v32 = (v29 as u64 & 0xffffff80) as *mut *mut *mut *mut *mut *mut *mut u64;
      v53 = 0xffffffffffffffff;
      if v32 == core::ptr::null_mut__ {
        v53 = !v55;
      }
      v55 = 0xffffffffffffffff;
      if v32 == core::ptr::null_mut__ {
        v55 = !v56;
      }
      v52 = v45;
      if (v118 & 1 != 0 || (v117 == core::ptr::null_mut__)) {
        if v32 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1017a321c */ panic!("kuna: unstructured goto to label_1017a321c");
        }
// label_1017a31f8:
        v56 = v41 >> (v29 as u64 & 0x3f);
        if v29 as u64 & 0x40 == 0 {
          v56 = (v41 << 1) << (!(v46 as u32) as u64 & 0x3f) | v37 >> (v29 as u64 & 0x3f);
        }
        if v56 & 1 == 0 {
          /* kuna: unstructured goto to label_1017a321c */ panic!("kuna: unstructured goto to label_1017a321c");
        }
      }
      else {
        __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,0);
        if v32 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1017a31f8 */ panic!("kuna: unstructured goto to label_1017a31f8");
        }
// label_1017a321c:
        if v29 != v45 {
          /* kuna: unstructured goto to label_1017a34e8 */ panic!("kuna: unstructured goto to label_1017a34e8");
        }
      }
      v30 = v5._0_8_ as i64;
      if v45 < v29 {
        /* kuna: unstructured goto to label_1017a3500 */ panic!("kuna: unstructured goto to label_1017a3500");
      }
      loop {
        if (v45 == core::ptr::null_mut__ || (v29 == v45)) {
          break;
        }
        v30 = v5._0_8_ as i64;
        if 0xc0 <= *((v5._0_8_ as i64 + v29 as i64) as *mut u8) {
          break;
        }
// label_1017a3500:
        loop {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v45,0,v29,0x1095b82d8);
// label_1017a3518:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,v29);
          v48 = (v29 as i64 - v45 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
          v30 = v5._0_8_ as i64;
          a3 = v45;
          if v45 <= v29 {
            /* kuna: unstructured goto to label_1017a3008 */ panic!("kuna: unstructured goto to label_1017a3008");
          }
// label_1017a3530:
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v30,v46,a3,v29,0x1095b82d8);
// label_1017a3548:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,0);
          if v55 == 0 {
// label_1017a2ed0:
            v56 = v41 >> (v52 as u64 & 0x3f);
            if v52 as u64 & 0x40 == 0 {
              v56 = (v41 << 1) << (!(v52 as u32) as u64 & 0x3f) | v37 >> (v52 as u64 & 0x3f);
            }
            if v56 & 1 == 0 {
              /* kuna: unstructured goto to label_1017a2ef4 */ panic!("kuna: unstructured goto to label_1017a2ef4");
            }
// label_1017a2efc:
            v26 = v5._0_8_;
            v45 = a3;
            v56 = v55;
            if v46 < a3 {
              /* kuna: unstructured goto to label_1017a34cc */ panic!("kuna: unstructured goto to label_1017a34cc");
            }
// label_1017a2f08:
            v45 = a3;
            if (v46 != core::ptr::null_mut__ && (a3 != v46)) {
              v26 = v5._0_8_;
              v55 = v56;
              if *((v5._0_8_ as i64 + a3 as i64) as *mut u8) <= 0xbf {
                /* kuna: unstructured goto to label_1017a34cc */ panic!("kuna: unstructured goto to label_1017a34cc");
              }
            }
            if ((0x80 - v50) as *mut *mut *mut *mut *mut *mut *mut u64) < a3 {
              /* kuna: unstructured goto to label_1017a361c */ panic!("kuna: unstructured goto to label_1017a361c");
            }
            memcpy((v62 as i64 + v50) as *mut u8,v5._0_8_,a3 as u64);
            v55 = v125;
            v41 = v124;
            v46 = v123;
            v16 = v32 as i32 + a3 as i32;
            v5._8_8_ = v123 as u64;
            v5._0_8_ = v18;
            v156._8_8_ = v125;
            v156._0_8_ = v124;
            v158._8_8_ = v128;
            v158._0_8_ = v127;
            v157._0_16_ = v126._0_16_;
            v37 = -1 << (v29 as u64 & 0x3f);
            v19 = v29 as u64 & 0x40 == 0;
            v50 = v37;
            if v19 {
              v50 = v37 | 0x7fffffffffffffff >> (!(v29 as u32) as u64 & 0x3f);
            }
            v2 = 0;
            if v19 {
              v2 = v37;
            }
            v37 = v29 as u64 & 0xffffff80;
            v32 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
            if v37 == 0 {
              v32 = !v50 as *mut *mut *mut *mut *mut *mut *mut u64;
            }
            v50 = 0xffffffffffffffff;
            if v37 == 0 {
              v50 = !v2;
            }
            v33 = 1 << (v52 as u64 & 0x3f);
            v19 = v52 as u64 & 0x40 == 0;
            v2 = v33;
            if v19 {
              v2 = 0;
            }
            v3 = 0;
            if v19 {
              v3 = v33;
            }
            if v56 != 0 {
              v3 = 0;
              v2 = 0;
            }
            if (v124 & v3 != 0 || v125 & v2 != 0 || (a3 == v123)) {
              if v37 != 0 {
                /* kuna: unstructured goto to label_1017a2ff4 */ panic!("kuna: unstructured goto to label_1017a2ff4");
              }
// label_1017a2fd0:
              v56 = v55 >> (v29 as u64 & 0x3f);
              if v29 as u64 & 0x40 == 0 {
                v56 = (v55 << 1) << (!(v29 as u32 & 0x7f) as u64 & 0x3f) | v41 >> (v29 as u64 & 0x3f);
              }
              if v56 & 1 == 0 {
                /* kuna: unstructured goto to label_1017a2ff4 */ panic!("kuna: unstructured goto to label_1017a2ff4");
              }
            }
            else {
              __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a3);
              if v37 == 0 {
                /* kuna: unstructured goto to label_1017a2fd0 */ panic!("kuna: unstructured goto to label_1017a2fd0");
              }
// label_1017a2ff4:
              if v29 != v46 {
                /* kuna: unstructured goto to label_1017a3518 */ panic!("kuna: unstructured goto to label_1017a3518");
              }
            }
            v48 = (v29 as i64 - a3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v30 = v5._0_8_ as i64;
            if a3 <= v29 {
// label_1017a3008:
              v30 = v5._0_8_ as i64;
              a3 = v45;
              if v29 <= v46 {
                if (v45 == v46 || (((v53 as i32 != 0 || (0xc0 <= *((v5._0_8_ as i64 + v45 as i64) as *mut u8))) && ((v29 == v46 || (0xc0 <= *((v5._0_8_ as i64 + v29 as i64) as *mut u8))))))) {
                  v47 = !(v52 as u32);
                  v19 = v52 as u64 & 0x40 == 0;
                  v53 = (v157._8_8_ & v32 as u64) >> (v52 as u64 & 0x3f);
                  v132 = v53;
                  if v19 {
                    v132 = ((v157._8_8_ & v32 as u64) << 1) << (v47 as u64 & 0x3f) | (v157._0_8_ & v50) >> (v52 as u64 & 0x3f);
                  }
                  v133 = 0;
                  if v19 {
                    v133 = v53;
                  }
                  v29 = ((v55 & v32 as u64) >> (v52 as u64 & 0x3f)) as *mut *mut *mut *mut *mut *mut *mut u64;
                  v130 = v29;
                  if v19 {
                    v130 = (((v55 & v32 as u64) << 1) << (v47 as u64 & 0x3f) | (v41 & v50) >> (v52 as u64 & 0x3f)) as *mut *mut *mut *mut *mut *mut *mut u64;
                  }
                  v131 = core::ptr::null_mut__;
                  if v19 {
                    v131 = v29;
                  }
                  v53 = (v158._8_8_ & v32 as u64) >> (v52 as u64 & 0x3f);
                  v134 = v53;
                  if v19 {
                    v134 = ((v158._8_8_ & v32 as u64) << 1) << (v47 as u64 & 0x3f) | (v158._0_8_ & v50) >> (v52 as u64 & 0x3f);
                  }
                  v135 = 0;
                  if v19 {
                    v135 = v53;
                  }
                  v13 = (v5._0_8_ as i64 + v45 as i64) as *mut u8;
                  v129 = v48;
                  __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(v14,&mut v13);
                  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v5,v8);
                  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v8,v5,1);
                  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v8);
                  v163 = v112;
                  v164 = v113;
                  v165 = v114;
                  v166 = v115;
                  v167 = v116;
                  v157._8_8_ = v105;
                  v157._0_8_ = v104;
                  v158._8_8_ = v107;
                  v158._0_8_ = v106;
                  v159 = v108;
                  v160 = v109;
                  v161 = v110;
                  v162 = v111;
                  v5._4_4_ = v100;
                  v5._0_4_ = v16;
                  v5._8_8_ = v101;
                  v156._8_8_ = v103;
                  v156._0_8_ = v102;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v5,1);
                  v24 = v14;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v24,1); // return-dupe
                  return;
                }
              }
            }
            /* kuna: unstructured goto to label_1017a3530 */ panic!("kuna: unstructured goto to label_1017a3530");
          }
// label_1017a2ef4:
          if a3 == v46 {
            /* kuna: unstructured goto to label_1017a2efc */ panic!("kuna: unstructured goto to label_1017a2efc");
          }
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,a3);
          v26 = v5._0_8_;
          v45 = a3;
          v56 = v55;
          if a3 <= v46 {
            /* kuna: unstructured goto to label_1017a2f08 */ panic!("kuna: unstructured goto to label_1017a2f08");
          }
// label_1017a34cc:
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v26,v46,0,v45,0x1095b82d8);
// label_1017a34e8:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,v29);
          v30 = v5._0_8_ as i64;
          if !(v45 < v29) {
            break;
          }
        }
      }
      v145._8_8_ = v41 & v53;
      v145._0_8_ = v37 & v55;
      v146._8_8_ = v157._8_8_ & v53;
      v146._0_8_ = v157._0_8_ & v55;
      v147._8_8_ = v158._8_8_ & v53;
      v147._0_8_ = v158._0_8_ & v55;
      v14._8_8_ = v29 as u64;
      v14._0_8_ = v5._0_8_;
      __RNvXs_NtCs3D23YHuNlAj_7deltadb5chunkNtB4_10ChunkSliceINtNtCs8Mbv00yxnRz_4core7convert4IntoNtB4_9RopeChunkE4into(&mut v13,v14);
      v5._8_8_ = v117 as u64;
      v5._0_8_ = v17 as *mut u8;
      v156._8_8_ = v119;
      v156._0_8_ = v118;
      v157._0_16_ = v120._0_16_;
      v158._8_8_ = v122;
      v158._0_8_ = v121;
      if v29 != 0x80 as *mut *mut *mut *mut *mut *mut *mut u64 {
        v37 = 1 << (v46 as u64 & 0x3f);
        v19 = v46 as u64 & 0x40 == 0;
        v53 = v37;
        if v19 {
          v53 = 0;
        }
        v41 = 0;
        if v19 {
          v41 = v37;
        }
        if v32 != core::ptr::null_mut__ {
          v41 = 0;
          v53 = 0;
        }
        if (v118 & v41 == 0 && v119 & v53 == 0 && (v53 = v119, v29 != v117)) {
          /* kuna: unstructured goto to label_1017a35b8 */ panic!("kuna: unstructured goto to label_1017a35b8");
        }
        loop {
          if v52 as u64 & 0xffffff80 != 0 { // branch-flip
// label_1017a3328:
            if v52 == v117 {
              /* kuna: unstructured goto to label_1017a3330 */ panic!("kuna: unstructured goto to label_1017a3330");
            }
            __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,v52);
          }
          else {
            v53 = v119 >> (v52 as u64 & 0x3f);
            if v52 as u64 & 0x40 == 0 {
              v53 = (v119 << 1) << (!(v52 as u32 & 0x7f) as u64 & 0x3f) | v118 >> (v52 as u64 & 0x3f);
            }
            if v53 & 1 == 0 {
              /* kuna: unstructured goto to label_1017a3328 */ panic!("kuna: unstructured goto to label_1017a3328");
            }
// label_1017a3330:
          }
          v53 = v52 as i64 - v29 as i64;
          if ((v29 <= v52 && (v52 <= v117)) && ((v29 == v117 || (((v50 as i32 != 0 || (0xc0 <= *((v5._0_8_ as i64 + v29 as i64) as *mut u8))) && ((v52 == v117 || (0xc0 <= *((v5._0_8_ as i64 + v52 as i64) as *mut u8))))))))) {
            /* kuna: unstructured goto to label_1017a3370 */ panic!("kuna: unstructured goto to label_1017a3370");
          }
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v5._0_8_,v117,v29,v52,0x1095b82d8);
// label_1017a35b8:
          __RNvNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB7_10ChunkSlice20assert_char_boundary19panic_char_boundary(v5,v29);
          v119 = v53;
        }
      }
      v53 = 0;
      v5._0_8_ = 0x1 as *mut u8;
// label_1017a337c:
      memcpy(&mut v14[4],v5._0_8_,v53);
      v5._0_8_ = v18;
      a3 = v123;
      if ((0x80 - v53) as *mut *mut *mut *mut *mut *mut *mut u64) < v123 {
// label_1017a361c:
        loop {
          v5._8_8_ = a3 as u64;
// label_1017a35f8:
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueArc_counter_overflowrepository_blob_load_failedblob_loader_stoppedblob_unexpectedblob_missingblob_content_mismatchworktree_creation_failedcontent_too_largeinvalid_headerhistory_sync_stoppedtoo_largedownload_failednot_foundinvalid_contentunsupported_formatunsupported_responsearchive_base_unreachableunavailablerange_too_largeinvalid_rangeconnect_timed_outremote_offlineremote_signed_outremote_protocol_mismatchremote_not_configuredremote_unavailablehistory_not_foundhistory_unavailablerepository_identity_mismatchshared_repository_open_failedhistory_missing_locallyhistory_timeline_emptyhistory_version_unavailablehistory_resethistory_load_failedhistory_newer_versionhistory_older_versionhistory_requires_reloadhistory_unreadablehistory_reclaiminghistory_version_movedhistory_not_publishedio_not_foundio_permission_deniedio_connection_refusedio_connection_resetio_connection_abortedio_timed_outio_unexpected_eofimage_decode_failedfile_inode_missingbinary_filelink_no_matching_pathlink_search_failedpath_not_foundpath_is_filepath_is_directorysymlink_too_many_hopssymlink_escapes_worktreepath_invalid_componentsymlink_metadata_missinganchor_unavailablebuffer_changedfile_became_directorytimed_out_,0x2b,v5,0x1095bfd10,0x1095b8278);
          v5._0_8_ = v28;
        }
      }
      memcpy(&mut (&mut v14[4])[v53],v18,v123 as u64);
      v14._0_4_ = v123 as i32 + v53 as i32;
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v5,v8);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v8,v5,1);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v8);
      v163 = v140;
      v164 = v141;
      v165 = v142;
      v166 = v143;
      v167 = v144;
      v159 = v136;
      v160 = v137;
      v161 = v138;
      v162 = v139;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v5,1);
      v163 = v151;
      v164 = v152;
      v165 = v153;
      v166 = v154;
      v167 = v155;
      v157._0_16_ = v146._0_16_;
      v158._0_16_ = v147._0_16_;
      v161 = v149;
      v162 = v150;
      v159 = v148._0_8_;
      v160 = v148._8_8_;
      v156._0_16_ = v145._0_16_;
      v5._0_8_ = v14._0_8_;
      v5._8_8_ = v14._8_8_;
      /* kuna: unstructured goto to label_1017a2dec */ panic!("kuna: unstructured goto to label_1017a2dec");
    }
    memcpy((v62 as i64 + v50) as *mut u8,(v36 as i64 + v20 as i64 * 0x84 + 0x730) as *mut (),v47 as u64);
    v16 = v47 + v32 as i32;
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE23advance_deletion_cursorB1a_(v5,v8);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE21remove_deletion_rangeB1a_(v8,v5,1);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE22collapse_deletion_rootB1a_(v8);
  }
// label_1017a2dc8:
  v163 = v112;
  v164 = v113;
  v165 = v114;
  v166 = v115;
  v167 = v116;
  v157._8_8_ = v105;
  v157._0_8_ = v104;
  v158._8_8_ = v107;
  v158._0_8_ = v106;
  v159 = v108;
  v160 = v109;
  v161 = v110;
  v162 = v111;
  v156._8_8_ = v103;
  v156._0_8_ = v102;
  v5._0_8_ = CONCAT44(v100,v16) as *mut u8;
  v5._8_8_ = v101;
// label_1017a2dec:
  v24 = v5;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs6GMvA002GQE_4pane(v8,v24,1);
  return;
}
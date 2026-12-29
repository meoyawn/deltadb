// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1009356e8
// Symbol: __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18prepare_text_mergeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app
// Demangled: deltadb::worktree_text::prepare_text_merge::<delta_collections::allocator::ArcAllocator>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18prepare_text_mergeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: i64, mut a3: i64, mut a4: i64) // return-dupe x2, warn: iteboolean: re-rolled 1 0/1 select diamond(s) to a boolean assignment in __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18prepare_text_mergeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app
{
  let mut v1: i64; // tmp
  let mut v2: *mut u8; // tmp
  let mut v3: *mut [u8; 16]; // x20
  let mut v4: i32; // stack - 0x4c0 | w21 | w23 | w27 | w8
  let mut v5: i32; // stack - 0x4c8 | w20 | w21 | w8
  let mut v6: *mut u8; // x25
  let mut v7: *mut u8; // stack - 0x530 | x8
  let mut v8: *mut u64; // stack - 0x508 | x10 | x27 | x8
  let mut v9: *mut u64; // stack - 0x510 | x8 | x9
  let mut v10: *mut u64; // stack - 0x508 | x10 | x20 | x25 | x27 | x8
  let mut v11: i32; // stack - 0x4e0 | w19 | w24 | w8 | w9
  let mut v12: i32; // w23
  let mut v13: u32; // w8
  let mut v14: i32; // stack - 0x508 | w8
  let mut v15: u8; // stack - 0x3e0 | w24
  let mut v16: [u8; 16]; // q1 | stack - 0x3c8 | stack - 0x3ef | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8 | stack - 0x90 | stack - 0xf0 | x8
  let mut v17: [u8; 16]; // q0 | q2 | stack - 0x3d4 | stack - 0x3d8 | stack - 0x3db | stack - 0x3df | stack - 0x3e3 | stack - 0x3e7 | stack - 0x3e8 | stack - 0x80 | stack - 0xe0 | w8
  let mut v18: [u8; 16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | stack - 0x158 | stack - 0x160 | stack - 0xc8 | stack - 0xd0 | x10 | x12 | x8
  let mut v19: [u8; 16]; // d1 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x150 | stack - 0xb8 | stack - 0xc0
  let mut v20: [u8; 16]; // d1 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x150 | stack - 0xb8 | stack - 0xc0
  let mut v21: [u8; 16]; // q0 | stack - 0x108 | stack - 0x110 | stack - 0x138 | stack - 0xa7 | stack - 0xa8 | stack - 0xb0 | w8
  let mut v22: [u8; 16]; // stack - 0x88
  let mut v23: [u8; 16]; // stack - 0x88
  let mut v24: [u8; 16]; // q0
  let mut v25: [u8; 16]; // tmp
  let mut v26: [u8; 8]; // stack - 0x380 | stack - 0x430 | x23
  let mut v27: i32; // stack - 0x4b8 | w25 | w8
  let mut v28: *mut *mut u8; // stack - 0x410 | x21
  let mut v29: u8; // stack - 0x108 | stack - 0xa8 | w8
  let mut v30: [u8; 8]; // d0 | q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x428 | stack - 0x460 | stack - 0x470 | stack - 0x480 | stack - 0x530 | stack - 0x568 | stack - 0x570 | x19 | x20 | x21 | x22 | x23 | x24 | x3 | x8 | x9
  let mut v31: *mut u8; // d0 | stack - 0x100 | stack - 0x3b0 | stack - 0x408 | x10
  let mut v32: i64; // d0 | stack - 0xd0 | w9 | x8
  let mut v33: [u8; 16]; // q0 | stack - 0x100 | stack - 0x378 | stack - 0x4a0 | stack - 0x4d0 | stack - 0x4d8 | stack - 0x520 | stack - 0x98 | stack - 0xa0 | stack - 0xc8 | x0 | x1 | x12 | x19 | x20 | x21 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v34: i64; // d0 | stack - 0x130 | stack - 0x160 | stack - 0xd0 | x10 | x12
  let mut v35: [u8; 16]; // d1 | q0 | stack - 0x100 | stack - 0x3d0 | stack - 0x400 | stack - 0x578 | stack - 0x598 | stack - 0xa0 | stack - 0xf8 | x10 | x8 | x9
  let mut v36: *mut *mut u8; // stack - 0x420 | x8 | x9
  let mut v37: [u8; 16]; // q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480
  let mut v38: [u8; 16]; // stack - 0x380 | stack - 0x448 | stack - 0x450 | x19 | x20
  let mut v39: [u8; 16]; // q0 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4d8 | stack - 0xa0 | x19 | x23 | x25 | x8 | x9
  let mut v40: i64; // stack - 0x498 | x22
  let mut v41: [u8; 16]; // d1 | q0 | q1 | stack - 0x360 | stack - 0x364 | stack - 0x368 | stack - 0x370 | stack - 0x378 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480 | stack - 0x4f8 | stack - 0x500 | stack - 0x528 | w19 | w20 | w8 | x0 | x1 | x13 | x19 | x20 | x22 | x26 | x3 | x8 | x9
  let mut v42: bool; // stack - 0x4c8 | tmpzr | w20 | w8 | zr
  let mut v43: bool; // tmpzr | w21 | w22 | zr
  let mut v44: bool; // tmpzr | w27 | zr
  let mut v45: u64; // stack - 0x370 | stack - 0x378 | stack - 0x4d8 | stack - 0x528 | stack - 0xa0 | x0 | x1 | x12 | x13 | x23 | x26 | x8
  let mut v46: u64; // x0
  let mut v47: [u8; 8]; // stack - 0x380 | x3
  let mut v48: u8; // w22 | w24 | w8
  let mut v49: i64; // stack - 0x378 | stack - 0x490 | stack - 0x4a0 | stack - 0x4c0 | stack - 0x90 | stack - 0xa0 | x1 | x10 | x11 | x19 | x20 | x21 | x23 | x24 | x25 | x8 | x9
  let mut v50: *mut [u8; 16]; // stack - 0x5a0 | x8 | x9
  let mut v51: *mut u8; // stack - 0x4c8 | x1 | x20 | x21 | x22 | x23 | x8
  let mut v52: *mut u64; // stack - 0x508 | x10 | x25 | x27 | x8
  let mut v53: *mut *mut u8; // x8
  let mut v54: i64; // stack - 0x4a8 | stack - 0x4b8 | stack - 0x98 | x0 | x1 | x10 | x11 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v55: i64; // stack - 0x378 | stack - 0x488 | stack - 0x4e0 | stack - 0x90 | x1 | x20 | x21 | x22 | x23 | x24 | x25 | x28 | x8 | x9
  let mut v56: *mut i64; // x9
  let mut v57: u64; // stack - 0x538 | stack - 0xc0 | x10 | x12 | x26 | x28 | x8 | x9
  let mut v58: u64; // d0 | stack - 0x4d0 | stack - 0x518 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x0 | x1 | x10 | x11 | x19 | x20 | x21 | x23 | x24 | x28 | x8 | x9
  let mut v59: *mut *mut u8; // stack - 0x378 | stack - 0x410 | stack - 0x4b8 | stack - 0x528 | stack - 0x550 | stack - 0x5d8 | x10 | x11 | x20 | x21 | x22 | x23 | x28 | x8 | x9
  let mut v60: *mut u64; // stack - 0x508 | x10 | x27 | x8 | x9
  let mut v61: i64; // stack - 0x4a0 | stack - 0x540 | x10 | x21 | x27 | x8
  let mut v62: *mut *mut u8; // stack - 0x4d0 | x10 | x8
  let mut v63: *mut [u8; 16]; // stack - 0x418 | stack - 0x580 | stack - 0x588 | stack - 0x590 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x8
  let mut v64: *mut u8; // stack - 0x4e8 | x10 | x25
  let mut v65: i64; // stack - 0x4d8 | x11 | x8
  let mut v66: u64; // stack - 0x4c8 | stack - 0x518 | stack - 0x90 | x10 | x11 | x15 | x19 | x21 | x23 | x28 | x8
  let mut v67: u64; // stack - 0x378 | stack - 0x4d8 | stack - 0xa0 | x1 | x11 | x12 | x13 | x20 | x22 | x23 | x26 | x28 | x9
  let mut v68: u64; // stack - 0x370 | stack - 0x4c8 | stack - 0x528 | x10 | x11 | x12 | x13 | x23 | x26 | x8 | x9
  let mut v69: i32; // stack - 0x368 | stack - 0x378 | w19 | w20
  let mut v70: *mut [u8; 16]; // stack - 0x418 | stack - 0x580 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x22 | x8
  let mut v71: [u8; 8]; // stack - 0x380 | stack - 0x450 | stack - 0x530 | stack - 0x568 | x19 | x8 | x9
  let mut v72: *mut *mut u8; // stack - 0x378 | stack - 0x410 | stack - 0x528 | stack - 0x5d8 | x10 | x20 | x21 | x23 | x8 | x9
  let mut v73: *mut [u8; 16]; // stack - 0x418 | stack - 0x588 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x22 | x8
  let mut v74: u64; // d0 | q0 | stack - 0x370 | stack - 0x378 | stack - 0x4d8 | stack - 0x528 | stack - 0xa0 | x0 | x1 | x10 | x12 | x13 | x19 | x20 | x23 | x26 | x8 | x9
  let mut v75: [u8; 8]; // stack - 0x380 | stack - 0x448 | stack - 0x570 | x20 | x8
  let mut v76: u8; // w21 | w9
  let mut v77: u64; // stack - 0x4c8 | stack - 0x4d0 | stack - 0x98 | stack - 0xa0 | x10 | x11 | x12 | x19 | x20 | x21 | x23 | x24 | x28 | x9
  let mut v78: [u8; 8]; // stack - 0x380 | stack - 0x438 | x22
  let mut v79: *mut [u8; 16]; // stack - 0x418 | stack - 0x5a8 | x0 | x11 | x12 | x19 | x20 | x22 | x8 | x9
  let mut v80: u64; // d0 | q0 | stack - 0x370 | stack - 0x378 | stack - 0x4d8 | stack - 0x520 | stack - 0x528 | stack - 0x538 | stack - 0xa0 | stack - 0xc0 | stack - 0xc8 | x0 | x1 | x10 | x12 | x13 | x19 | x21 | x22 | x23 | x26 | x4 | x8 | x9
  let mut v81: u64; // q0 | stack - 0x4d0 | stack - 0x518 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x24 | x26 | x28 | x8 | x9
  let mut v82: *mut *mut u8; // stack - 0x378 | stack - 0x410 | stack - 0x4b8 | stack - 0x558 | stack - 0x5d8 | x10 | x20 | x21 | x22 | x23 | x28 | x8 | x9
  let mut v83: u64; // stack - 0x4d0 | stack - 0x518 | stack - 0x520 | stack - 0x538 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | stack - 0xc0 | stack - 0xc8 | x0 | x1 | x11 | x14 | x19 | x20 | x21 | x24 | x26 | x28 | x8 | x9
  let mut v84: [u8; 8]; // stack - 0x380 | stack - 0x440 | x21 | x24
  let mut v85: i64; // stack - 0x498 | stack - 0x548 | x10 | x19 | x20 | x21 | x22 | x25 | x8
  let mut v86: *mut u64; // stack - 0x508 | x10 | x25 | x27 | x8
  let mut v87: *mut [u8; 16]; // stack - 0x560 | x26 | x27
  let mut v88: *mut u8; // x1 | x20 | x22 | x23 | x26
  let mut v89: u64; // stack - 0x520 | stack - 0xa0 | stack - 0xc8 | x1 | x13 | x19 | x21 | x22 | x26 | x28
  let mut v90: *mut [u8; 16]; // stack - 0x418 | stack - 0x560 | stack - 0x580 | stack - 0x588 | stack - 0x590 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x26 | x27 | x8
  let mut v91: *mut u64; // x11 | x12 | x14 | x28
  let mut v92: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v93: [u8; 16]; // b0 | q0
  let mut v94: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v95: [u8; 16]; // b0 | q0
  let mut v96: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v97: [u8; 16]; // b0 | q0
  let mut v98: u64; // q1 | stack - 0x100 | stack - 0x380 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x518 | stack - 0x598 | x23 | x8 | x9
  let mut v99: u64; // d2 | stack - 0x380 | stack - 0x4a8 | stack - 0x4d8 | stack - 0x520 | stack - 0x578 | stack - 0xf8 | x10 | x25 | x8 | x9
  let mut v100: u64; // q0 | q2 | stack - 0x108 | stack - 0x138 | stack - 0x370 | x19
  let mut v101: *mut *mut u8; // stack - 0x420 | stack - 0x5e0 | x8 | x9
  let mut v102: i64; // stack - 0x5c0 | x8
  let mut v103: i64; // stack - 0x5b8 | x9
  let mut v104: i64; // stack - 0x5b0 | x8
  let mut v105: *mut [u8; 16]; // stack - 0x418 | stack - 0x5a8 | x0 | x11 | x12 | x14 | x19 | x20 | x22 | x8 | x9
  let mut v106: u64; // stack - 0x510 | x11 | x13 | x8 | x9
  let mut v107: i64; // stack - 0x4a0 | stack - 0x90 | stack - 0xa0 | x20 | x21 | x25 | x8
  let mut v108: i64; // stack - 0x490 | x20
  let mut v109: i64; // stack - 0x488 | x24
  let mut v110: [u8; 16]; // q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480
  let mut v111: [u8; 16]; // q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480
  let mut v112: u64; // stack - 0x380 | stack - 0x440 | x21
  let mut v113: u64; // stack - 0x380 | stack - 0x438 | x22
  let mut v114: u64; // stack - 0x380 | stack - 0x430 | x23
  let mut v115: u64; // stack - 0x380 | stack - 0x428 | x8
  let mut v116: *mut [u8; 16]; // stack - 0x418 | stack - 0x5a8 | x0 | x11 | x19 | x20 | x22 | x8
  let mut v117: *mut *mut u8; // stack - 0x410 | stack - 0x5d8 | x10 | x20 | x21 | x23 | x8
  let mut v118: u64; // d1 | q0 | stack - 0x3d0 | stack - 0x400 | stack - 0xf8 | x9
  let mut v119: u8; // stack - 0x3a0 | stack - 0x3f8 | w9
  let mut v120: [u8; 7]; // stack - 0x3f7
  let mut v121: u8; // stack - 0x3f0
  let mut v122: [u8; 7]; // stack - 0x3ef
  let mut v123: u8; // stack - 0x390 | stack - 0x3e8
  let mut v124: i32; // stack - 0x38f | stack - 0x3e7 | w13
  let mut v125: u32; // stack - 0x3e3
  let mut v126: u32; // stack - 0x3d8 | stack - 0x3df | w8
  let mut v127: [u8; 3]; // stack - 0x3d4 | stack - 0x3db
  let mut v128: u32; // stack - 0x3d8 | stack - 0x3df | w8
  let mut v129: [u8; 3]; // stack - 0x3d4 | stack - 0x3db
  let mut v130: [u8; 16]; // d1 | q0 | q1 | stack - 0x3d0 | stack - 0x3f8 | stack - 0x400 | stack - 0xf8
  let mut v131: *mut u8; // d0 | d1 | stack - 0x3c0 | stack - 0x3f0
  let mut v132: *mut u8; // q0 | q1 | stack - 0x3b8 | stack - 0x3e8
  let mut v133: *mut u8; // d0 | stack - 0x100 | stack - 0x3b0 | stack - 0x408 | x10 | x11
  let mut v134: u64; // d1 | q0 | stack - 0x3a8 | stack - 0x3d0 | stack - 0x400 | stack - 0xf8 | x9
  let mut v135: u8; // stack - 0x3a0 | stack - 0x3f8 | w9
  let mut v136: i64; // stack - 0x39f | x10 | x9
  let mut v137: [u8; 7]; // stack - 0x397 | stack - 0x3ef
  let mut v138: u8; // stack - 0x390 | stack - 0x3e8
  let mut v139: i32; // stack - 0x38f | stack - 0x3e7 | w13
  let mut v140: u32; // stack - 0x38b | stack - 0x3e3 | w9
  let mut v141: [u8; 7]; // stack - 0x387 | stack - 0x3d4 | stack - 0x3d8 | stack - 0x3db | stack - 0x3df | w8
  let mut v142: *mut *mut u8; // q0 | stack - 0x378 | stack - 0x528 | stack - 0x550 | stack - 0x558 | w19 | w20 | x11 | x20 | x8 | x9
  let mut v143: [u8; 16]; // q0 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480 | x8
  let mut v144: u32; // stack - 0x350
  let mut v145: u32; // stack - 0x34c
  let mut v146: u64; // stack - 0x348 | x11
  let mut v147: u8; // stack - 0x150 | w8
  let mut v148: i64; // stack - 0x14f | x8
  let mut v149: [u8; 7]; // stack - 0x147
  let mut v150: u8; // stack - 0x140
  let mut v151: i32; // stack - 0x13f | w12
  let mut v152: [u8; 3]; // stack - 0x13b
  let mut v153: u64; // q0 | stack - 0x108 | stack - 0x138 | w8
  let mut v154: u64; // q0 | stack - 0x128 | stack - 0x158 | stack - 0xc8 | x8
  let mut v155: u64; // d1 | stack - 0x120 | stack - 0xc0
  let mut v156: u64; // q1 | stack - 0x118 | stack - 0xb8
  let mut v157: u64; // q0 | stack - 0x520 | stack - 0xa0 | stack - 0xc8 | x1 | x19 | x21 | x26
  let mut v158: u64; // d1 | stack - 0x538 | stack - 0xc0 | x8 | x9
  let mut v159: u64; // q1 | stack - 0xb8
  let mut v160: u64; // stack - 0xb0
  let mut v161: u8; // stack - 0x108 | stack - 0xa8 | w8
  let mut v162: [u8; 7]; // stack - 0xa7
  let mut v163: [u8; 16]; // q1 | stack - 0x518 | stack - 0x90 | stack - 0xf0 | x11 | x21 | x28 | x8
  let mut v164: [u8; 16]; // q2 | stack - 0x80 | stack - 0xe0
  
  v101 = core::ptr::null_mut__;
  v39._0_16_ = ZEXT816(8) << 0x40;
  v107 = 0;
  v40 = 0;
  v108 = 8;
  v109 = 0;
  v37._0_16_ = ZEXT816(0);
  v61 = *((a2 + 0x118) as *mut i64);
  v144 = 0;
  v110._0_16_ = v37._0_16_; // branch-flip
  v111._0_16_ = v37._0_16_;
  if *((v61 + 0x20) as *mut u32) != 0 {
    v85 = *((v61 + 0x20) as *mut u32) as u64 * 0x38;
    v49 = v61 + 0x28;
    v30._0_16_ = v37._0_16_;
    v41._0_16_ = v37._0_16_;
    v143._0_16_ = v37._0_16_;
    loop {
      v54 = v49 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v49,1);
      v85 -= 0x38;
      v49 = v54;
      if !(v85 != 0) {
        break;
      }
    }
    v71 = v30._0_8_;
    v144 = 0;
    v41._0_16_ = ZEXT816(0);
    if *((v61 + 0x20) as *mut u32) != 0 {
      v85 = *((v61 + 0x20) as *mut u32) as u64 * 0x38;
      v49 = v61 + 0x28;
      v30._0_16_ = v41._0_16_;
      v143._0_16_ = v41._0_16_;
      loop {
        v54 = v49 + 0x38;
        __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v49,1);
        v85 -= 0x38;
        v49 = v54;
        if !(v85 != 0) {
          break;
        }
      }
      v75 = v30._0_8_;
      /* kuna: unstructured goto to label_1009357d0 */ panic!("kuna: unstructured goto to label_1009357d0");
    }
  }
  else {
    v30._0_8_ = 0;
  }
  v75 = 0;
  v71 = v30._0_8_;
// label_1009357d0:
  v87 = *((a3 + 0x118) as *mut *mut [u8; 16]);
  v144 = 0;
  v30._0_16_ = ZEXT816(0);
  if *(v87[2] as *mut u32) != 0 { // branch-flip
    v85 = *(v87[2] as *mut u32) as u64 * 0x38;
    v51 = &mut v87[2][8];
    v41._0_16_ = v30._0_16_;
    v143._0_16_ = v30._0_16_;
    loop {
      v88 = &mut v51[0x38];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
      v85 -= 0x38;
      v51 = v88;
      if !(v85 != 0) {
        break;
      }
    }
    v13 = *(v87[2] as *mut u32);
    v84 = v30._0_8_;
  }
  else {
    v13 = *(v87[2] as *mut u32);
    v84 = 0 as [u8; 8];
  }
  if v13 != 0 { // branch-flip
    v143._0_16_ = ZEXT816(0);
    v41._0_16_ = ZEXT816(0);
    v30._0_16_ = ZEXT816(0);
    v144 = 0;
    v85 = v13 as u64 * 0x38;
    v51 = &mut v87[2][8];
    loop {
      v88 = &mut v51[0x38];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
      v85 -= 0x38;
      v51 = v88;
      if !(v85 != 0) {
        break;
      }
    }
    v78 = v30._0_8_;
  }
  else {
    v78 = 0;
  }
  v85 = *((a4 + 0x118) as *mut i64);
  v144 = 0;
  v30._0_16_ = ZEXT816(0);
  if *((v85 + 0x20) as *mut u32) != 0 { // branch-flip
    v49 = *((v85 + 0x20) as *mut u32) as u64 * 0x38;
    v54 = v85 + 0x28;
    v41._0_16_ = v30._0_16_;
    v143._0_16_ = v30._0_16_;
    loop {
      v55 = v54 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
      v49 -= 0x38;
      v54 = v55;
      if !(v49 != 0) {
        break;
      }
    }
    v13 = *((v85 + 0x20) as *mut u32);
    v26 = v30._0_8_;
  }
  else {
    v13 = *((v85 + 0x20) as *mut u32);
    v26 = 0 as [u8; 8];
  }
  if v13 != 0 { // branch-flip
    v143._0_16_ = ZEXT816(0);
    v41._0_16_ = ZEXT816(0);
    v30._0_16_ = ZEXT816(0);
    v144 = 0;
    v49 = v13 as u64 * 0x38;
    v54 = v85 + 0x28;
    loop {
      v55 = v54 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
      v49 -= 0x38;
      v54 = v55;
      if !(v49 != 0) {
        break;
      }
    }
  }
  else {
    v30._0_8_ = 0;
  }
  v36 = core::ptr::null_mut__;
  v116 = 0x8 as *mut [u8; 16];
  v117 = core::ptr::null_mut__;
  v144 = 0;
  v41._0_16_ = ZEXT816(0);
  v38._0_8_ = v71; // branch-flip
  v38._8_8_ = v75;
  v112 = v84;
  v113 = v78;
  v114 = v26;
  v115 = v30._0_8_;
  v30._0_16_ = v41._0_16_;
  v143._0_16_ = v41._0_16_;
  if *(v87[2] as *mut u32) != 0 {
    v49 = *(v87[2] as *mut u32) as u64 * 0x38;
    v51 = &mut v87[2][8];
    loop {
      v88 = &mut v51[0x38];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
      v49 -= 0x38;
      v51 = v88;
      if !(v49 != 0) {
        break;
      }
    }
    v47 = v30._0_8_;
  }
  else {
    v47 = 0;
  }
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE32visible_fragment_ranges_in_rangeCs8hsSsqM5tuH_9delta_app(v30,a3,0,v47);
  v59 = v142;
  v71 = v30._0_8_;
  if v41._0_8_ != 0 {
    v79 = core::ptr::null_mut__;
    v82 = &mut v31;
    v62 = &mut v142[v41._0_8_ * 7];
    v54 = *((a4 + 8) as *mut i64);
    v49 = *((a4 + 0x20) as *mut i64);
    v98 = 1;
    if v49 == 0 {
      v98 = 2;
    }
    v65 = *((a2 + 8) as *mut i64);
    v55 = *((a2 + 0x20) as *mut i64);
    v99 = 1;
    if v55 == 0 {
      v99 = 2;
    }
    v72 = v142;
    loop {
      v15 = *(&mut v72[6] as *mut u8);
      if v15 == 0x2 {
        break;
      }
      v70 = *v72 as *mut [u8; 16];
      v51 = v72[1];
      v130._0_16_ = *(&mut v72[2] as *mut [u8; 16]);
      v131 = v72[4];
      v132 = v72[5];
      v129 = ((*((v72 as i64 + 0x34) as *mut u32) as u32) >> 8) as [u8; 3];
      v128._0_3_ = *((v72 as i64 + 0x31) as *mut u32) as [u8; 3];
      v128._3_1_ = *((v72 as i64 + 0x34) as *mut u32) as u8;
      if v70 != core::ptr::null_mut__ {
        v90 = core::ptr::null_mut__;
        loop {
          v31 = &mut (*v90)[v51 as i64];
          v122 = ((v131 as u64) >> 8) as [u8; 7];
          v121 = SUB81(v131,0);
          v125._0_3_ = ((v132 as u64) >> 0x28) as [u8; 3];
          v124 = ((v132 as u64) >> 8) as i32;
          v123 = SUB81(v132,0);
          v118 = v130._0_8_;
          v120 = SUB167(v130._0_16_,9);
          v119 = SUB161(v130._0_16_,8);
          v125 = CONCAT13(v15,v125 as [u8; 3]);
          v127 = v129;
          v126 = v128;
          v134 = v130._0_8_;
          v137 = v122;
          v136 = CONCAT17(v121,v120);
          v141._4_3_ = v129;
          v141._0_4_ = v128;
          v140 = v125;
          v133 = v31;
          v135 = v119;
          v138 = v123;
          v139 = v124;
          if v54 == 0 {
            break;
          }
          if v49 != 0 {
// label_1009373fc:
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
            v59 = v53;
            /* kuna: unstructured goto to label_100937414 */ panic!("kuna: unstructured goto to label_100937414");
          }
          v41._8_4_ = 0;
          v41._0_8_ = a4;
          v24._8_8_ = 0;
          v24._0_8_ = ((a4 + 8) as *mut i64) as u64;
          v30._0_16_ = v24._0_16_ << 0x40;
          v35._8_8_ = v130._0_8_;
          v35._0_8_ = v31 as u64;
          v16[8] = v121;
          v16._0_8_ = v130._8_8_;
          v16._9_7_ = v122;
          v17._5_4_ = v125;
          v17._0_5_ = v132 as [u8; 5];
          v17._9_4_ = v128;
          v17._13_3_ = v129;
          v33._0_16_ = v35._0_16_;
          v163._0_16_ = v16._0_16_;
          v164._0_16_ = v17._0_16_;
          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24fragment_id_at_or_beforeCs8hsSsqM5tuH_9delta_app(&mut v32,a4,v33);
          if v161 != 0x2 { // branch-flip
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(v30,&mut v32);
          }
          else {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE11seek_to_endCs8hsSsqM5tuH_9delta_app(v30);
          }
          v34 = v32;
          v154 = v157;
          v155 = v158;
          v156 = v159;
          v21[8] = v161;
          v21._0_8_ = v160;
          v21._9_7_ = v162;
          if v161 == 0x2 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
// label_100935be8:
          v88 = &mut (*v90)[v51 as i64];
          v152 = SUB163(v21._0_16_,5);
          v151 = SUB164(v21._0_16_,1);
          v150 = SUB161(v21._0_16_,0);
          v153 = v21._8_8_;
          v100 = v153;
          v18._8_8_ = v154;
          v18._0_8_ = v34;
          v19._8_8_ = v156;
          v19._0_8_ = v155;
          v149 = ((v156 as u64) >> 8) as [u8; 7];
          v148 = SUB168(v19._0_16_,1);
          v147 = v155 as u8;
          v153._0_1_ = SUB161(v21._0_16_,8);
          v42 = v153 as u8 != v140._3_1_;
          v153 = v100;
          if ((v42 || (v154 != v134)) || (v147 != v135)) {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          if v155 & 1 != 0 { // branch-flip
            if CONCAT17(v150,v149) != CONCAT17(v138,v137) || v148 != v136 {
              /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
            }
          }
          else if (v148 != v136 || CONCAT17(v150,v149) != CONCAT17(v138,v137)) || v151 != v139 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          if v41._8_4_ == 0 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v1 = (v41._8_4_ as u32) as u64 * 0x20;
          v56 = *(&mut v41[v1] as *mut *mut i64);
          if *v56 != 1 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v57 = *(&mut v41[v1 + 8] as *mut u64);
          if (*(&mut v56[0x43] as *mut u32) <= v57 || (*(&mut v56[v57 * 0xd + 0x44] as *mut u32) & 1 != 0)) {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v67 = v133 as i64 - v34;
          v66 = v56[v57 * 0xd + 0x45] - v67;
          if (v56[v57 * 0xd + 0x45] as u64) < v67 || v66 == 0 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v68 = v56[v57 * 0xd + 0x4d];
          if (v56[v57 * 0xd + 0x50] as u64) <= 1 {
            v68 = v56[v57 * 0xd + 0x50];
          }
          if (v68 != 0 || (*(&mut v30[v1] as *mut u32) & 1 != 0)) {
            v76 = 0;
            if v65 != 0 {
              /* kuna: unstructured goto to label_100935d0c */ panic!("kuna: unstructured goto to label_100935d0c");
            }
// label_100935da8:
            v41._8_4_ = 0;
            v41._0_8_ = a2;
            v142 = v55 as *mut *mut u8;
            v30._0_8_ = v99 as [u8; 8];
            v16._1_7_ = v120;
            v16[0] = v119;
            v16[8] = v121;
            v16._9_7_ = v122;
            v35._8_8_ = v118;
            v35._0_8_ = v31 as u64;
            v17._1_4_ = v124;
            v17[0] = v123;
            v17._5_4_ = v125;
            v17._9_4_ = v126;
            v17._13_3_ = v127;
            if v55 == 0 {
              __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_fragment_indexes_require_parent_trackinglocate_fragment_id_positioned_the_cursorstored_seal_intervals_must_resolve_while_rebuilding_effective_seal_runsrebuilt_effective_seal_runs_must_be_uniquecaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagesplit_prefixes_are_boundedinternal_error__entered_unreachable_code__empty_internal_node_,0x28,0x10953c580); // return-dupe
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE25seek_to_item_at_or_beforeCs8hsSsqM5tuH_9delta_app(&mut v34,v30,v35);
            v28 = v117;
            v29 = v21[8];
          }
          else {
            v106 = *(&mut v41[v1 + -8] as *mut i64) + v67;
            v76 = 1;
            if v65 == 0 {
              /* kuna: unstructured goto to label_100935da8 */ panic!("kuna: unstructured goto to label_100935da8");
            }
// label_100935d0c:
            if v55 != 0 {
              /* kuna: unstructured goto to label_1009373fc */ panic!("kuna: unstructured goto to label_1009373fc");
            }
            v41._8_4_ = 0;
            v41._0_8_ = a2;
            v25._8_8_ = 0;
            v25._0_8_ = ((a2 + 8) as *mut i64) as u64;
            v30._0_16_ = v25._0_16_ << 0x40;
            v35._8_8_ = v118;
            v35._0_8_ = v31 as u64;
            v16._1_7_ = v120;
            v16[0] = v119;
            v16[8] = v121;
            v16._9_7_ = v122;
            v17._1_4_ = v124;
            v17[0] = v123;
            v17._5_4_ = v125;
            v17._9_4_ = v126;
            v17._13_3_ = v127;
            v33._0_16_ = v35._0_16_;
            v163._0_16_ = v16._0_16_;
            v164._0_16_ = v17._0_16_;
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24fragment_id_at_or_beforeCs8hsSsqM5tuH_9delta_app(&mut v32,a2,v33);
            if v161 != 0x2 { // branch-flip
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(v30,&mut v32);
            }
            else {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE11seek_to_endCs8hsSsqM5tuH_9delta_app(v30);
            }
            v34 = v32;
            v154 = v157;
            v155 = v158;
            v156 = v159;
            v21[8] = v161;
            v21._0_8_ = v160;
            v21._9_7_ = v162;
            v28 = v117;
            v29 = v161;
          }
          v117 = v28;
          if v29 == 0x2 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v152 = SUB163(v21._0_16_,5);
          v151 = SUB164(v21._0_16_,1);
          v150 = SUB161(v21._0_16_,0);
          v153 = v21._8_8_;
          v100 = v153;
          v18._8_8_ = v154;
          v18._0_8_ = v34;
          v20._8_8_ = v156;
          v20._0_8_ = v155;
          v149 = ((v156 as u64) >> 8) as [u8; 7];
          v148 = SUB168(v20._0_16_,1);
          v147 = v155 as u8;
          v153._0_1_ = SUB161(v21._0_16_,8);
          v42 = v153 as u8 != v15;
          v153 = v100;
          if ((v42 || (v154 != v118)) || (v147 != v119)) {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          if v155 & 1 != 0 { // branch-flip
            if CONCAT17(v150,v149) != CONCAT17(v123,v122) || v148 != CONCAT17(v121,v120) {
              /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
            }
          }
          else if (v148 != CONCAT17(v121,v120) || CONCAT17(v150,v149) != CONCAT17(v123,v122)) || v151 != v124 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          if v41._8_4_ == 0 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v1 = (v41._8_4_ as u32) as u64 * 0x20;
          v56 = *(&mut v41[v1] as *mut *mut i64);
          if ((*v56 != 1 || (v57 = *(&mut v41[v1 + 8] as *mut u64), *(&mut v56[0x43] as *mut u32) <= v57)) || (*(&mut v56[v57 * 0xd + 0x44] as *mut u32) & 1 != 0)) {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v68 = v88 as i64 - v34;
          v67 = v56[v57 * 0xd + 0x45] - v68;
          if (v56[v57 * 0xd + 0x45] as u64) < v68 || v67 == 0 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
          v77 = v56[v57 * 0xd + 0x4d];
          if (v56[v57 * 0xd + 0x50] as u64) <= 1 {
            v77 = v56[v57 * 0xd + 0x50];
          }
          if (v77 != 0 || (*(&mut v30[v1] as *mut u32) & 1 != 0)) {
            v48 = 0;
          }
          else {
            v88 = (*(&mut v41[v1 + -8] as *mut i64) + v68) as *mut u8;
            v48 = 1;
          }
          if v66 <= v67 {
            v67 = v66;
          }
          v57 = v70 as i64 - v90 as i64;
          if v67 <= ((v70 as i64 - v90 as i64) as u64) {
            v57 = v67;
          }
          if (v76 & v48) as bool {
            v6 = &mut (*v79)[*v90 as i64];
            if v28 != core::ptr::null_mut__ { // branch-flip
              if (*(&mut v116[v28 as i64 * 3 + -1][8] as *mut u64) <= v106 && (*(&mut v116[v28 as i64 * 3 + -3][8] as *mut *mut u8) <= v88)) {
                if (*(&mut v116[v28 as i64 * 3 + -1][8] as *mut u64) != v106 || ((*(&mut v116[v28 as i64 * 3 + -2][8] as *mut *mut u8) != v6 || (*(&mut v116[v28 as i64 * 3 + -3][8] as *mut *mut u8) != v88)))) {
                  /* kuna: unstructured goto to label_100935f94 */ panic!("kuna: unstructured goto to label_100935f94");
                }
                *(&mut v116[v28 as i64 * 3 + -2][8] as *mut *mut u8) = &mut v6[v57];
                *(&mut v116[v28 as i64 * 3 + -1][8] as *mut u64) = v57 + v106;
                *(&mut v116[v28 as i64 * 3 + -3][8] as *mut *mut u8) = &mut v88[v57];
              }
            }
            else {
// label_100935f94:
              if v28 == v36 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtCsd3o7nXBhynO_6thread16LanguageModelKeyyEE8grow_oneB1S_(&mut v36);
              }
              v73 = &mut v116[v28 as i64 * 3];
              *(*v73 as *mut *mut u8) = v88;
              *(&mut (*v73)[8] as *mut *mut u8) = &mut v88[v57];
              *(v73[1] as *mut *mut u8) = v6;
              *(&mut v73[1][8] as *mut *mut u8) = &mut v6[v57];
              *(v73[2] as *mut u64) = v106;
              *(&mut v73[2][8] as *mut u64) = v57 + v106;
              v117 = (v28 as i64 + 1) as *mut *mut u8;
            }
          }
          v90 = &mut (*v90)[v57] as *mut [u8; 16];
          if v70 <= v90 {
            /* kuna: unstructured goto to label_100935a40 */ panic!("kuna: unstructured goto to label_100935a40");
          }
        }
        v41._8_4_ = 0;
        v41._0_8_ = a4;
        v142 = v49 as *mut *mut u8;
        v30._0_8_ = v98 as [u8; 8];
        v16[8] = v121;
        v16._0_8_ = v130._8_8_;
        v16._9_7_ = v122;
        v35._8_8_ = v130._0_8_;
        v35._0_8_ = v31 as u64;
        v17._5_4_ = v125;
        v17._0_5_ = v132 as [u8; 5];
        v17._9_4_ = v128;
        v17._13_3_ = v129;
        if v49 == 0 {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_fragment_indexes_require_parent_trackinglocate_fragment_id_positioned_the_cursorstored_seal_intervals_must_resolve_while_rebuilding_effective_seal_runsrebuilt_effective_seal_runs_must_be_uniquecaptured_payload_would_replace_existing_inline_backingcaptured_payload_would_replace_existing_merge_backingretained_insertion_source_range_overflowedretained_insertion_stored_range_overflowedretained_insertion_stored_range_splits_a_UTF_8_characterretained_insertion_stored_range_exceeds_its_byte_storageretained_insertion_source_range_exceeds_its_logical_extentretained_insertion_runs_must_be_ordered_and_disjointretained_insertion_run_must_not_be_emptyselected_insertion_backing_is_unboundedinsertion_extent_overflowedinsertion_extent_splits_a_UTF_8_characterinsertion_extent_exceeds_its_byte_storagesplit_prefixes_are_boundedinternal_error__entered_unreachable_code__empty_internal_node_,0x28,0x10953c580);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
        }
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE25seek_to_item_at_or_beforeCs8hsSsqM5tuH_9delta_app(&mut v34,v30,v35);
        if v21[8] != 0x2 {
          /* kuna: unstructured goto to label_100935be8 */ panic!("kuna: unstructured goto to label_100935be8");
        }
      }
// label_100935a40:
      v72 = &mut v72[7];
      v79 = &mut (*v79)[*v70 as i64] as *mut [u8; 16];
      if !(v72 != v62) {
        break;
      }
    }
  }
  v103 = a2 + 0x118;
  v104 = a3 + 0x118;
  v102 = a4 + 0x118;
  if v71 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v71 as i64 * 0x38,8);
  }
  v72 = v117;
  v79 = v116;
  v101 = v36;
  v50 = &mut v116[v117 as i64 * 3];
  v105 = v116;
  v70 = &mut v38;
  v90 = &mut v37;
  v73 = v116;
// label_100936018:
  if (v73 != core::ptr::null_mut__ && (v73 != v50)) {
    v3 = &mut v73[3];
    v63 = v73;
    v73 = v3;
  }
  else {
    if v70 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100936ad8 */ panic!("kuna: unstructured goto to label_100936ad8");
    }
    v73 = core::ptr::null_mut__;
    v63 = v70;
    v70 = core::ptr::null_mut__;
  }
  v89 = *(&mut (*v90)[8] as *mut u64);
  v57 = *(*v63 as *mut u64);
  v77 = *(&mut v90[1][8] as *mut u64);
  v66 = *(v63[1] as *mut u64);
  v67 = *(&mut v90[2][8] as *mut u64);
  v68 = *(v63[2] as *mut u64);
  v90 = v63;
  if (v89 < v57 || v77 < v66) || v67 < v68 {
    v32 = a2 + 0x118;
    v33._8_8_ = v77;
    v33._0_8_ = a3 + 0x118;
    v163._0_8_ = v66;
    v142 = v67 as *mut *mut u8;
    v30._0_8_ = (a4 + 0x118) as [u8; 8];
    v41._0_8_ = v68;
    v157 = v89;
    v158 = v57;
    __RINvNtCs3D23YHuNlAj_7deltadb4diff11diff3_hunksINtB2_14RopeLineTokensNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v35,&mut v32,v33,v30);
    v98 = v35._0_8_;
    v99 = v35._8_8_;
    if v16._0_8_ != 0 {
      v27 = 0;
      v4 = 0;
      v5 = 0;
      v7 = (v35._8_8_ + v16._0_8_ * 0x10) as *mut u8;
      v64 = v35._8_8_ as *mut u8;
      loop {
        v76 = *v64;
        if v76 == 0xff {
          break;
        }
        v48 = v64[1];
        v11 = *(&mut v64[4] as *mut i32);
        v12 = *(&mut v64[8] as *mut i32);
        v14 = *(&mut v64[0xc] as *mut i32);
        v83 = v89;
        if v27 != 0 {
          v33._0_8_ = v89;
          v144 = 0;
          v30._0_16_ = ZEXT816(0);
          v41._0_16_ = v30._0_16_; // branch-flip
          v143._0_16_ = v30._0_16_;
          if *((v61 + 0x20) as *mut u32) != 0 {
            v49 = *((v61 + 0x20) as *mut u32) as u64 * 0x38;
            v54 = v61 + 0x28;
            loop {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
              if !(v49 != 0) {
                break;
              }
            }
            if (v30._0_8_ as u64) <= v89 { // branch-flip
              v69 = v41._8_4_;
            }
            else {
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB8_9allocator12ArcAllocatorE4seekTjNtNtB11_5point5PointEjECs8hsSsqM5tuH_9delta_app(v30,a2 + 0x118,v33,0);
              v69 = v142 as i32;
              if v41._0_8_ as *mut u32 != core::ptr::null_mut__ {
                v74 = v89 - v30._0_8_ as i64;
                __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v30,(v41._0_8_ + 4) as *mut u32,*(v41._0_8_ as *mut u32));
                v58 = -1 << (v74 & 0x3f);
                v42 = v74 & 0x40 == 0;
                v83 = 0;
                if v42 {
                  v83 = v58;
                }
                if v42 {
                  v58 |= 0x7fffffffffffffff >> (!(v74 as u32) as u64 & 0x3f);
                }
                v42 = v74 & 0xffffff80 == 0;
                v74 = 0xffffffffffffffff;
                if v42 {
                  v74 = !v58;
                }
                v58 = 0xffffffffffffffff;
                if v42 {
                  v58 = !v83;
                }
                v58 = CONCAT44(v145,v144) & v58;
                v74 = v146 & v74;
                if v58 != 0 || v74 != 0 {
                  v92[0] = POPCOUNT(v58 as u8);
                  v92[1] = POPCOUNT((v58 >> 8) as u8);
                  v92[2] = POPCOUNT((v58 >> 0x10) as u8);
                  v92[3] = POPCOUNT((v58 >> 0x18) as u8);
                  v92[4] = POPCOUNT((v58 >> 0x20) as u8);
                  v92[5] = POPCOUNT((v58 >> 0x28) as u8);
                  v92[6] = POPCOUNT((v58 >> 0x30) as u8);
                  v92[7] = POPCOUNT((v58 >> 0x38) as u8);
                  v92[8] = POPCOUNT(v74 as u8);
                  v92[9] = POPCOUNT((v74 >> 8) as u8);
                  v92[10] = POPCOUNT((v74 >> 0x10) as u8);
                  v92[0xb] = POPCOUNT((v74 >> 0x18) as u8);
                  v92[0xc] = POPCOUNT((v74 >> 0x20) as u8);
                  v92[0xd] = POPCOUNT((v74 >> 0x28) as u8);
                  v92[0xe] = POPCOUNT((v74 >> 0x30) as u8);
                  v92[0xf] = POPCOUNT((v74 >> 0x38) as u8);
                  v93._1_15_ = SUB1615(v92._0_16_,1);
                  v93[0] = v92[0] + v92[1] + v92[2] + v92[3] + v92[4] + v92[5] + v92[6] + v92[7] + v92[8] + v92[9] + v92[10] + v92[0xb] + v92[0xc] + v92[0xd] + v92[0xe] + v92[0xf];
                  v69 += SUB164(v93._0_16_,0);
                }
              }
            }
          }
          else {
            v69 = 0;
          }
          v58 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a2 + 0x118,v69 + v27,0);
          v83 = v57;
          if v58 <= v57 {
            v83 = v58;
          }
        }
        v58 = v77;
        if v4 != 0 {
          v33._0_8_ = v77;
          v144 = 0;
          v30._0_16_ = ZEXT816(0);
          v41._0_16_ = v30._0_16_; // branch-flip
          v143._0_16_ = v30._0_16_;
          if *(v87[2] as *mut u32) != 0 {
            v49 = *(v87[2] as *mut u32) as u64 * 0x38;
            v51 = &mut v87[2][8];
            loop {
              v88 = &mut v51[0x38];
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
              v49 -= 0x38;
              v51 = v88;
              if !(v49 != 0) {
                break;
              }
            }
            if (v30._0_8_ as u64) <= v77 { // branch-flip
              v69 = v41._8_4_;
            }
            else {
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB8_9allocator12ArcAllocatorE4seekTjNtNtB11_5point5PointEjECs8hsSsqM5tuH_9delta_app(v30,a3 + 0x118,v33,0);
              v69 = v142 as i32;
              if v41._0_8_ as *mut u32 != core::ptr::null_mut__ {
                v80 = v77 - v30._0_8_ as i64;
                __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v30,(v41._0_8_ + 4) as *mut u32,*(v41._0_8_ as *mut u32));
                v74 = -1 << (v80 & 0x3f);
                v42 = v80 & 0x40 == 0;
                v58 = 0;
                if v42 {
                  v58 = v74;
                }
                if v42 {
                  v74 |= 0x7fffffffffffffff >> (!(v80 as u32) as u64 & 0x3f);
                }
                v42 = v80 & 0xffffff80 == 0;
                v80 = 0xffffffffffffffff;
                if v42 {
                  v80 = !v74;
                }
                v74 = 0xffffffffffffffff;
                if v42 {
                  v74 = !v58;
                }
                v74 = CONCAT44(v145,v144) & v74;
                v80 = v146 & v80;
                if v74 != 0 || v80 != 0 {
                  v94[0] = POPCOUNT(v74 as u8);
                  v94[1] = POPCOUNT((v74 >> 8) as u8);
                  v94[2] = POPCOUNT((v74 >> 0x10) as u8);
                  v94[3] = POPCOUNT((v74 >> 0x18) as u8);
                  v94[4] = POPCOUNT((v74 >> 0x20) as u8);
                  v94[5] = POPCOUNT((v74 >> 0x28) as u8);
                  v94[6] = POPCOUNT((v74 >> 0x30) as u8);
                  v94[7] = POPCOUNT((v74 >> 0x38) as u8);
                  v94[8] = POPCOUNT(v80 as u8);
                  v94[9] = POPCOUNT((v80 >> 8) as u8);
                  v94[10] = POPCOUNT((v80 >> 0x10) as u8);
                  v94[0xb] = POPCOUNT((v80 >> 0x18) as u8);
                  v94[0xc] = POPCOUNT((v80 >> 0x20) as u8);
                  v94[0xd] = POPCOUNT((v80 >> 0x28) as u8);
                  v94[0xe] = POPCOUNT((v80 >> 0x30) as u8);
                  v94[0xf] = POPCOUNT((v80 >> 0x38) as u8);
                  v95._1_15_ = SUB1615(v94._0_16_,1);
                  v95[0] = v94[0] + v94[1] + v94[2] + v94[3] + v94[4] + v94[5] + v94[6] + v94[7] + v94[8] + v94[9] + v94[10] + v94[0xb] + v94[0xc] + v94[0xd] + v94[0xe] + v94[0xf];
                  v69 += SUB164(v95._0_16_,0);
                }
              }
            }
          }
          else {
            v69 = 0;
          }
          v74 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v69 + v4,0);
          v58 = v66;
          if v74 <= v66 {
            v58 = v74;
          }
        }
        v74 = v67;
        if v5 != 0 {
          v33._0_8_ = v67;
          v144 = 0;
          v30._0_16_ = ZEXT816(0);
          v41._0_16_ = v30._0_16_; // branch-flip
          v143._0_16_ = v30._0_16_;
          if *((v85 + 0x20) as *mut u32) != 0 {
            v49 = *((v85 + 0x20) as *mut u32) as u64 * 0x38;
            v54 = v85 + 0x28;
            loop {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
              if !(v49 != 0) {
                break;
              }
            }
            if (v30._0_8_ as u64) <= v67 { // branch-flip
              v69 = v41._8_4_;
            }
            else {
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB8_9allocator12ArcAllocatorE4seekTjNtNtB11_5point5PointEjECs8hsSsqM5tuH_9delta_app(v30,a4 + 0x118,v33,0);
              v69 = v142 as i32;
              if v41._0_8_ as *mut u32 != core::ptr::null_mut__ {
                v81 = v67 - v30._0_8_ as i64;
                __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v30,(v41._0_8_ + 4) as *mut u32,*(v41._0_8_ as *mut u32));
                v80 = -1 << (v81 & 0x3f);
                v42 = v81 & 0x40 == 0;
                v74 = 0;
                if v42 {
                  v74 = v80;
                }
                if v42 {
                  v80 |= 0x7fffffffffffffff >> (!(v81 as u32) as u64 & 0x3f);
                }
                v42 = v81 & 0xffffff80 == 0;
                v81 = 0xffffffffffffffff;
                if v42 {
                  v81 = !v80;
                }
                v80 = 0xffffffffffffffff;
                if v42 {
                  v80 = !v74;
                }
                v80 = CONCAT44(v145,v144) & v80;
                v81 = v146 & v81;
                if v80 != 0 || v81 != 0 {
                  v96[0] = POPCOUNT(v80 as u8);
                  v96[1] = POPCOUNT((v80 >> 8) as u8);
                  v96[2] = POPCOUNT((v80 >> 0x10) as u8);
                  v96[3] = POPCOUNT((v80 >> 0x18) as u8);
                  v96[4] = POPCOUNT((v80 >> 0x20) as u8);
                  v96[5] = POPCOUNT((v80 >> 0x28) as u8);
                  v96[6] = POPCOUNT((v80 >> 0x30) as u8);
                  v96[7] = POPCOUNT((v80 >> 0x38) as u8);
                  v96[8] = POPCOUNT(v81 as u8);
                  v96[9] = POPCOUNT((v81 >> 8) as u8);
                  v96[10] = POPCOUNT((v81 >> 0x10) as u8);
                  v96[0xb] = POPCOUNT((v81 >> 0x18) as u8);
                  v96[0xc] = POPCOUNT((v81 >> 0x20) as u8);
                  v96[0xd] = POPCOUNT((v81 >> 0x28) as u8);
                  v96[0xe] = POPCOUNT((v81 >> 0x30) as u8);
                  v96[0xf] = POPCOUNT((v81 >> 0x38) as u8);
                  v97._1_15_ = SUB1615(v96._0_16_,1);
                  v97[0] = v96[0] + v96[1] + v96[2] + v96[3] + v96[4] + v96[5] + v96[6] + v96[7] + v96[8] + v96[9] + v96[10] + v96[0xb] + v96[0xc] + v96[0xd] + v96[0xe] + v96[0xf];
                  v69 += SUB164(v97._0_16_,0);
                }
              }
            }
          }
          else {
            v69 = 0;
          }
          v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v69 + v5,0);
          v74 = v68;
          if v80 <= v68 {
            v74 = v80;
          }
        }
        if 2 <= v76 { // branch-flip
          if v76 != 2 { // branch-flip
            v80 = v89;
            if v11 + v27 != 0 {
              v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a2 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a2 + 0x118,v89) + v11 + v27,0);
              v80 = v57;
              if v81 <= v57 {
                v80 = v81;
              }
            }
            v4 = v12 + v4;
            v81 = v77;
            if v4 != 0 {
              v45 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
              v81 = v66;
              if v45 <= v66 {
                v81 = v45;
              }
            }
            v5 = v14 + v5;
            v45 = v67;
            if v5 != 0 {
              v46 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v5,0);
              v45 = v68;
              if v46 <= v68 {
                v45 = v46;
              }
            }
            if v81 <= v58 { // branch-flip
              v42 = 0;
              if v80 > v83 {
                /* kuna: unstructured goto to label_100936a54 */ panic!("kuna: unstructured goto to label_100936a54");
              }
// label_1009369e8:
              v43 = 0;
              if v74 >= v45 {
                /* kuna: unstructured goto to label_1009369fc */ panic!("kuna: unstructured goto to label_1009369fc");
              }
// label_100936a7c:
              v44 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v45),8) != 0;
              if v107 == v39._0_8_ {
// label_10093610c:
                v49 = v107;
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v39);
                v107 = v49;
              }
            }
            else {
              v42 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v81),8) != 0;
              if v83 >= v80 {
                /* kuna: unstructured goto to label_1009369e8 */ panic!("kuna: unstructured goto to label_1009369e8");
              }
// label_100936a54:
              v43 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a2 + 0x118,v80),8) != 0;
              if v45 > v74 {
                /* kuna: unstructured goto to label_100936a7c */ panic!("kuna: unstructured goto to label_100936a7c");
              }
// label_1009369fc:
              v44 = 0;
              if v107 == v39._0_8_ {
                /* kuna: unstructured goto to label_10093610c */ panic!("kuna: unstructured goto to label_10093610c");
              }
            }
            v51 = (v39._8_8_ + v107 * 0x38) as *mut u8;
            *v51 = 1;
            v51[1] = v42;
            v51[2] = v43;
            v51[3] = v44;
            *(&mut v51[8] as *mut u64) = v58;
            *(&mut v51[0x10] as *mut u64) = v81;
            *(&mut v51[0x18] as *mut u64) = v83;
            *(&mut v51[0x20] as *mut u64) = v80;
            *(&mut v51[0x28] as *mut u64) = v74;
            *(&mut v51[0x30] as *mut u64) = v45;
            v107 += 1;
          }
          else {
            v4 = v12 + v4;
            v83 = v77;
            if v4 != 0 {
              v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
              v83 = v66;
              if v80 <= v66 {
                v83 = v80;
              }
            }
            v80 = v67;
            if v12 + v5 != 0 {
              v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v12 + v5,0);
              v80 = v68;
              if v81 <= v68 {
                v80 = v81;
              }
            }
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text31record_worktree_text_merge_copy(&mut v40,v58,v83,v74,v80);
// label_1009368e0:
            v5 = v12 + v5;
          }
        }
        else if v76 != 0 { // branch-flip
          if v48 & 1 != 0 {
            v4 = v11 + v4;
            v83 = v77;
            if v4 != 0 {
              v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
              v83 = v66;
              if v80 <= v66 {
                v83 = v80;
              }
            }
            v80 = v67;
            if v12 + v5 != 0 {
              v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v12 + v5,0);
              v80 = v68;
              if v81 <= v68 {
                v80 = v81;
              }
            }
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text18push_incoming_hunk(v39,v58,v83,v74,v80);
            /* kuna: unstructured goto to label_1009368e0 */ panic!("kuna: unstructured goto to label_1009368e0");
          }
          v4 = v12 + v4;
          v5 = v11 + v5;
        }
        else {
          v4 = v11 + v4;
          v83 = v77;
          if v4 != 0 {
            v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
            v83 = v66;
            if v80 <= v66 {
              v83 = v80;
            }
          }
          v5 = v11 + v5;
          v80 = v67;
          if v5 != 0 {
            v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v5,0);
            v80 = v68;
            if v81 <= v68 {
              v80 = v81;
            }
          }
          __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18base_visible_spansNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(v30,a2,a3,v58,v83);
          v100 = v41._0_8_;
          v59 = v142;
          v71 = v30._0_8_;
          __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18base_visible_spansNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(v30,a2,a4,v74,v80);
          v82 = v142;
          v75 = v30._0_8_;
          if (v100 != 0 && (v41._0_8_ != 0)) {
            v8 = &mut v59[v100 * 2] as *mut u64;
            v76 = *(&mut v59[1] as *mut u8);
            v60 = &mut v59[2] as *mut u64;
            v91 = &mut v142[2] as *mut u64;
            v83 = *v142 as u64;
            v48 = *(&mut v142[1] as *mut u8);
            v9 = &mut v142[v41._0_8_ * 2] as *mut u64;
            v86 = *v59 as *mut u64;
// label_100936680:
            loop {
              v10 = v83 as *mut u64;
              if v86 <= v83 {
                v10 = v86;
              }
              v80 = v10 as i64 + v58;
              v81 = v10 as i64 + v74;
              if v76 & 1 != 0 { // branch-flip
                if v48 & 1 != 0 { // branch-flip
// label_1009366b4:
                  __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text31record_worktree_text_merge_copy(&mut v40,v58,v80,v74,v81);
                }
                else {
                  __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text18push_incoming_hunk(v39,v58,v80,v74,v81);
                }
              }
              else if v48 & 1 == 0 {
                /* kuna: unstructured goto to label_1009366b4 */ panic!("kuna: unstructured goto to label_1009366b4");
              }
              v74 = v81;
              v58 = v80;
              if v86 <= v83 {
                if v60 == v8 {
                  v76 = 2;
                  v52 = v8;
                  v60 = v8;
                  /* kuna: unstructured goto to label_1009366d8 */ panic!("kuna: unstructured goto to label_1009366d8");
                }
                v52 = *v60 as *mut u64;
                v76 = *(&mut v60[1] as *mut u8);
                v60 = &mut v60[2];
                if v83 > v86 {
                  /* kuna: unstructured goto to label_100936664 */ panic!("kuna: unstructured goto to label_100936664");
                }
// label_100936714:
                if v91 == v9 {
                  break;
                }
                v83 = *v91;
                v48 = *(&mut v91[1] as *mut u8);
                v91 = &mut v91[2];
                v86 = v52;
                if v76 == 2 {
                  break;
                }
                /* kuna: unstructured goto to label_100936680 */ panic!("kuna: unstructured goto to label_100936680");
              }
              v52 = (v86 as i64 - v10 as i64) as *mut u64;
// label_1009366d8:
              if v86 >= v83 {
                /* kuna: unstructured goto to label_100936714 */ panic!("kuna: unstructured goto to label_100936714");
              }
// label_100936664:
              v83 -= v10 as i64;
              v86 = v52;
              if !(v76 != 2) {
                break;
              }
            }
          }
          if v75 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,(v75 as i64) << 4,8);
          }
          if v71 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,(v71 as i64) << 4,8);
          }
        }
        v27 = v11 + v27;
        v64 = &mut v64[0x10];
        if !(v64 != v7) {
          break;
        }
      }
    }
    if v98 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v98 << 4,4);
    }
  }
  /* kuna: unstructured goto to label_100936018 */ panic!("kuna: unstructured goto to label_100936018");
// label_100937414:
  if v59 < v72 {
    v49 = !(v82 as u64) + v72 as i64;
    loop {
      v73 = &mut v70[3];
      if __RNCINvNtCs3D23YHuNlAj_7deltadb13worktree_text10merge_textNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEs_0Cs8hsSsqM5tuH_9delta_app(v30,v73) != 0 {
        v50 = &mut v79[v82 as i64 * 3];
        v24._0_16_ = *v73;
        v98 = *(&mut v70[4][8] as *mut u64);
        v99 = *(v70[5] as *mut u64);
        v100 = *(&mut v70[5][8] as *mut u64);
        *(v50[1] as *mut u64) = *(v70[4] as *mut u64);
        *(&mut v50[1][8] as *mut u64) = v98;
        *(v50[2] as *mut u64) = v99;
        *(&mut v50[2][8] as *mut u64) = v100;
        *v50 = v24._0_16_;
        v82 = (v82 as i64 + 1) as *mut *mut u8;
      }
      v49 -= 1;
      v70 = v73;
      if !(v49 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_100936b54 */ panic!("kuna: unstructured goto to label_100936b54");
// label_100936ad8:
  v49 = 0;
  loop {
    v54 = v39._8_8_;
    if v107 * 0x38 == v49 {
      /* kuna: unstructured goto to label_100937320 */ panic!("kuna: unstructured goto to label_100937320");
    }
    v2 = (v39._8_8_ + v49) as *mut u8;
    v49 += 0x38;
    if !(*v2 != 0x1) {
      break;
    }
  }
  v142 = a2 as *mut *mut u8;
  v30._0_8_ = a3 as [u8; 8];
  v41._0_8_ = a4;
  v82 = core::ptr::null_mut__;
  v90 = v87;
  if v72 != core::ptr::null_mut__ {
    v70 = v79;
    loop {
      v59 = (v82 as i64 + 1) as *mut *mut u8;
      if __RNCINvNtCs3D23YHuNlAj_7deltadb13worktree_text10merge_textNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEs_0Cs8hsSsqM5tuH_9delta_app(v30,v70) & 1 == 0 {
        /* kuna: unstructured goto to label_100937414 */ panic!("kuna: unstructured goto to label_100937414");
      }
      v70 = &mut v70[3];
      v82 = v59;
      if !(v72 != v59) {
        break;
      }
    }
    v82 = v72;
  }
// label_100936b54:
  v49 = v107;
  v98 = v39._0_8_;
  v99 = v39._8_8_;
  if v107 != 0 { // branch-flip
    v70 = (v107 * 0x38) as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v70,8);
    if v54 == 0 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
    }
    v55 = 0;
    v33._8_8_ = v54;
    v33._0_8_ = v49;
    v22._8_8_ = 0;
    v22._0_8_ = v163._8_8_;
    v163._0_16_ = v22._0_16_ << 0x40;
    v64 = v99 as *mut u8;
    loop {
      if *v64 == 2 {
        break;
      }
      v57 = *(&mut v64[8] as *mut u64);
      v71 = *(&mut v64[0x10] as *mut [u8; 8]);
      v66 = *(&mut v64[0x18] as *mut u64);
      v75 = *(&mut v64[0x20] as *mut [u8; 8]);
      v67 = *(&mut v64[0x28] as *mut u64);
      v84 = *(&mut v64[0x30] as *mut [u8; 8]);
      v32._0_3_ = *(&mut v64[1] as *mut u32) as [u8; 3];
      v32._0_7_ = CONCAT43(*(&mut v64[4] as *mut u32),v32 as [u8; 3]);
      if *v64 & 1 != 0 { // branch-flip
        if (SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v104,v57),8) != 0 || (SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v103,v66),8) != 0)) {
// label_100936c08:
          v68 = 0;
          v77 = 0;
          v89 = 0;
          if v82 != core::ptr::null_mut__ {
            if v82 != 0x1 as *mut *mut u8 { // branch-flip
              v49 = 0;
              v59 = v82;
              loop {
                v54 = ((v59 as u64) >> 1) + v49;
                if ((*(&mut v105[v54 * 3 + 1][8] as *mut u64) <= v57 && (*(&mut v105[v54 * 3][8] as *mut u64) <= v66)) && (*(&mut v105[v54 * 3 + 2][8] as *mut u64) <= v67)) {
                  v49 = v54;
                }
                v59 = (v59 as i64 - ((v59 as u64) >> 1)) as *mut *mut u8;
                if !((0x2 as *mut *mut u8) <= v59) {
                  break;
                }
              }
            }
            else {
              v49 = 0;
            }
            if (*(&mut v105[v49 * 3 + 1][8] as *mut u64) <= v57 && (*(&mut v105[v49 * 3][8] as *mut u64) <= v66)) {
              v49 = (*(&mut v105[v49 * 3 + 2][8] as *mut u64) <= v67) as u64 + v49;
            }
            if v49 != 0 { // branch-flip
              v68 = *(&mut v105[v49 * 3 + -2][8] as *mut u64);
              v77 = *(&mut v105[v49 * 3 + -3][8] as *mut u64);
              v89 = *(&mut v105[v49 * 3 + -1][8] as *mut u64);
            }
            else {
              v68 = 0;
              v77 = 0;
              v89 = 0;
            }
          }
        }
        else {
          v68 = v57;
          v77 = v66;
          v89 = v67;
          if SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v102,v67),8) != 0 {
            /* kuna: unstructured goto to label_100936c08 */ panic!("kuna: unstructured goto to label_100936c08");
          }
        }
        v67 = v89;
        v144 = 0;
        v30._0_16_ = ZEXT816(0);
        v41._0_16_ = v30._0_16_; // branch-flip
        v143._0_16_ = v30._0_16_;
        if *(v90[2] as *mut u32) != 0 {
          v49 = *(v90[2] as *mut u32) as u64 * 0x38;
          v51 = &mut v90[2][8];
          loop {
            v88 = &mut v51[0x38];
            __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
            v49 -= 0x38;
            v51 = v88;
            if !(v49 != 0) {
              break;
            }
          }
          if v71 == v30._0_8_ {
            /* kuna: unstructured goto to label_100936ddc */ panic!("kuna: unstructured goto to label_100936ddc");
          }
// label_100936dcc:
          if SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v104,v71),8) == 0 {
            /* kuna: unstructured goto to label_100936ddc */ panic!("kuna: unstructured goto to label_100936ddc");
          }
// label_100936ec4:
          v59 = core::ptr::null_mut__;
          if v82 != core::ptr::null_mut__ {
            if v82 != 0x1 as *mut *mut u8 { // branch-flip
              v59 = v82;
              v49 = 0;
              loop {
                v54 = ((v59 as u64) >> 1) + v49;
                v79 = &mut v105[v54 * 3];
                if (((v71 as u64) <= *(v79[1] as *mut u64) && ((v75 as u64) <= *(*v79 as *mut u64))) && ((v84 as u64) <= *(v79[2] as *mut u64))) {
                  v54 = v49;
                }
                v59 = (v59 as i64 - ((v59 as u64) >> 1)) as *mut *mut u8;
                v49 = v54;
                if !((0x2 as *mut *mut u8) <= v59) {
                  break;
                }
              }
            }
            else {
              v54 = 0;
            }
            v79 = &mut v105[v54 * 3];
            v49 = !(((v71 as u64) <= *(v79[1] as *mut u64) && ((v75 as u64) <= *(*v79 as *mut u64))) && ((v84 as u64) <= *(v79[2] as *mut u64)));
            v59 = (v49 + v54) as *mut *mut u8;
          }
          v144 = 0;
          v30._0_16_ = ZEXT816(0);
          if *(v90[2] as *mut u32) != 0 { // branch-flip
            v49 = *(v90[2] as *mut u32) as u64 * 0x38;
            v51 = &mut v90[2][8];
            v41._0_16_ = v30._0_16_;
            v143._0_16_ = v30._0_16_;
            loop {
              v88 = &mut v51[0x38];
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
              v49 -= 0x38;
              v51 = v88;
              if !(v49 != 0) {
                break;
              }
            }
            v71 = v30._0_8_;
          }
          else {
            v71 = 0 as [u8; 8];
          }
          if v82 <= v59 { // branch-flip
            v144 = 0;
            v30._0_16_ = ZEXT816(0);
            if *((v61 + 0x20) as *mut u32) != 0 { // branch-flip
              v49 = *((v61 + 0x20) as *mut u32) as u64 * 0x38;
              v54 = v61 + 0x28;
              v41._0_16_ = v30._0_16_;
              v143._0_16_ = v30._0_16_;
              loop {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
                if !(v49 != 0) {
                  break;
                }
              }
              v75 = v30._0_8_;
            }
            else {
              v75 = 0;
            }
            v144 = 0;
            v30._0_16_ = ZEXT816(0);
            v41._0_16_ = v30._0_16_;
            v143._0_16_ = v30._0_16_;
            if *((v85 + 0x20) as *mut u32) != 0 {
              v49 = *((v85 + 0x20) as *mut u32) as u64 * 0x38;
              v54 = v85 + 0x28;
              loop {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
                if !(v49 != 0) {
                  break;
                }
              }
              v84 = v30._0_8_;
              /* kuna: unstructured goto to label_1009371f8 */ panic!("kuna: unstructured goto to label_1009371f8");
            }
            v84 = 0;
            v49 = v163._0_8_;
          }
          else {
            v79 = &mut v105[v59 as i64 * 3];
            v71 = *(v79[1] as *mut [u8; 8]);
            v144 = 0;
            v30._0_16_ = ZEXT816(0);
            if *((v61 + 0x20) as *mut u32) != 0 {
              v49 = *((v61 + 0x20) as *mut u32) as u64 * 0x38;
              v54 = v61 + 0x28;
              v41._0_16_ = v30._0_16_;
              v143._0_16_ = v30._0_16_;
              loop {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
                if !(v49 != 0) {
                  break;
                }
              }
            }
            v75 = *(*v79 as *mut [u8; 8]);
            v144 = 0;
            v30._0_16_ = ZEXT816(0);
            v41._0_16_ = v30._0_16_;
            v143._0_16_ = v30._0_16_;
            if *((v85 + 0x20) as *mut u32) != 0 {
              v49 = *((v85 + 0x20) as *mut u32) as u64 * 0x38;
              v54 = v85 + 0x28;
              loop {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
                if !(v49 != 0) {
                  break;
                }
              }
            }
            v84 = *(v79[2] as *mut [u8; 8]);
            v49 = v163._0_8_;
          }
          if v49 != 0 {
// label_100937200:
            v60 = (v33._8_8_ + v49 * 0x38 + -0x18) as *mut u64;
            loop {
              v91 = &mut v60[1];
              if *(&mut v60[-4] as *mut u8) == 0 {
                v91 = &mut v60[-1];
              }
              v57 = v60[-3];
              if ((v71 as u64) <= v57 || (v66 = v60[-2], v66 <= v68)) {
                v89 = *v91;
                if ((v84 as u64) <= v89 || (v83 = v91[1], v83 <= v67)) {
                  break;
                }
                v66 = v60[-2];
              }
              else {
                v89 = *v91;
                v83 = v91[1];
              }
              if v68 <= v57 {
                v57 = v68;
              }
              if v66 <= (v71 as u64) {
                v66 = v71 as u64;
              }
              if v67 <= v89 {
                v89 = v67;
              }
              if v83 <= (v84 as u64) {
                v83 = v84 as u64;
              }
              v67 = v75 as u64;
              v68 = v77;
              if (&mut v60[-1] != core::ptr::null_mut__ && (*(&mut v60[-4] as *mut u8) & 1 != 0)) {
                v68 = v60[-1];
                if v77 <= v60[-1] {
                  v68 = v77;
                }
                v67 = *v60;
                if *v60 <= (v75 as u64) {
                  v67 = v75 as u64;
                }
              }
              v60 = &mut v60[-7];
              v49 -= 1;
              v163._0_8_ = v49;
              v71 = v66 as [u8; 8];
              v75 = v67 as [u8; 8];
              v67 = v89;
              v77 = v68;
              v84 = v83 as [u8; 8];
              v68 = v57;
              if !(v49 != 0) {
                break;
              }
            }
          }
        }
        else {
          if v71 != 0 {
            /* kuna: unstructured goto to label_100936dcc */ panic!("kuna: unstructured goto to label_100936dcc");
          }
// label_100936ddc:
          v144 = 0;
          v30._0_16_ = ZEXT816(0);
          v41._0_16_ = v30._0_16_; // branch-flip
          v143._0_16_ = v30._0_16_;
          if *((v61 + 0x20) as *mut u32) != 0 {
            v49 = *((v61 + 0x20) as *mut u32) as u64 * 0x38;
            v54 = v61 + 0x28;
            loop {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
              if !(v49 != 0) {
                break;
              }
            }
            if v75 != v30._0_8_ {
// label_100936e40:
              if SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v103,v75),8) != 0 {
                /* kuna: unstructured goto to label_100936ec4 */ panic!("kuna: unstructured goto to label_100936ec4");
              }
            }
          }
          else if v75 != 0 {
            /* kuna: unstructured goto to label_100936e40 */ panic!("kuna: unstructured goto to label_100936e40");
          }
          v144 = 0;
          v30._0_16_ = ZEXT816(0);
          v41._0_16_ = v30._0_16_; // branch-flip
          v143._0_16_ = v30._0_16_;
          if *((v85 + 0x20) as *mut u32) != 0 {
            v49 = *((v85 + 0x20) as *mut u32) as u64 * 0x38;
            v54 = v85 + 0x28;
            loop {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
              if !(v49 != 0) {
                break;
              }
            }
            if v84 != v30._0_8_ {
// label_100936eb4:
              if SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v102,v84),8) != 0 {
                /* kuna: unstructured goto to label_100936ec4 */ panic!("kuna: unstructured goto to label_100936ec4");
              }
            }
          }
          else if v84 != 0 {
            /* kuna: unstructured goto to label_100936eb4 */ panic!("kuna: unstructured goto to label_100936eb4");
          }
// label_1009371f8:
          v49 = v163._0_8_;
          if v163._0_8_ != 0 {
            /* kuna: unstructured goto to label_100937200 */ panic!("kuna: unstructured goto to label_100937200");
          }
        }
        if (v71 as u64) <= v68 { // branch-flip
          v42 = 0;
          if (v75 as u64) > v77 {
            /* kuna: unstructured goto to label_100937064 */ panic!("kuna: unstructured goto to label_100937064");
          }
// label_100937034:
          v43 = 0;
          if v67 >= (v84 as u64) {
            /* kuna: unstructured goto to label_100937040 */ panic!("kuna: unstructured goto to label_100937040");
          }
// label_100937080:
          v44 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v102,v84),8) != 0;
          v55 = v163._0_8_;
          if v163._0_8_ == v33._0_8_ {
// label_1009370a4:
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v33);
          }
        }
        else {
          v42 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v104,v71),8) != 0;
          if v77 >= (v75 as u64) {
            /* kuna: unstructured goto to label_100937034 */ panic!("kuna: unstructured goto to label_100937034");
          }
// label_100937064:
          v43 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v103,v75),8) != 0;
          if (v84 as u64) > v67 {
            /* kuna: unstructured goto to label_100937080 */ panic!("kuna: unstructured goto to label_100937080");
          }
// label_100937040:
          v44 = 0;
          v55 = v163._0_8_;
          if v163._0_8_ == v33._0_8_ {
            /* kuna: unstructured goto to label_1009370a4 */ panic!("kuna: unstructured goto to label_1009370a4");
          }
        }
        v51 = (v33._8_8_ + v55 * 0x38) as *mut u8;
        *v51 = 1;
        v51[1] = v42;
        v51[2] = v43;
        v51[3] = v44;
        v66 = v77;
        v57 = v68;
        v90 = v87;
// label_1009370d8:
        *(&mut v51[8] as *mut u64) = v57;
        *(&mut v51[0x10] as *mut [u8; 8]) = v71;
        *(&mut v51[0x18] as *mut u64) = v66;
        *(&mut v51[0x20] as *mut [u8; 8]) = v75;
        *(&mut v51[0x28] as *mut u64) = v67;
        *(&mut v51[0x30] as *mut [u8; 8]) = v84;
        v55 += 1;
        v163._0_8_ = v55;
      }
      else {
        if v55 == 0 {
// label_100936cb4:
          if v55 == v33._0_8_ {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v33);
          }
          v51 = (v33._8_8_ + v55 * 0x38) as *mut u8;
          *v51 = 0;
          *(&mut v51[1] as *mut u32) = v32 as u32;
          *(&mut v51[4] as *mut u32) = v32._3_4_;
          /* kuna: unstructured goto to label_1009370d8 */ panic!("kuna: unstructured goto to label_1009370d8");
        }
        v49 = v33._8_8_ + v55 * 0x38;
        if (*((v49 + -0x38) as *mut u8) & 1 == 0 || ((((v71 as u64) <= *((v49 + -0x30) as *mut u64) || (*((v49 + -0x28) as *mut u64) <= v57)) && (((v75 as u64) <= *((v49 + -0x10) as *mut u64) || (*((v49 + -8) as *mut u64) <= v66)))))) {
          /* kuna: unstructured goto to label_100936cb4 */ panic!("kuna: unstructured goto to label_100936cb4");
        }
      }
      v64 = &mut v64[0x38];
      if !(v64 != (v99 + v70 as i64) as *mut u8) {
        break;
      }
    }
  }
  else {
    v33._0_16_ = ZEXT816(8) << 0x40;
    v23._8_8_ = 0;
    v23._0_8_ = v163._8_8_;
    v163._0_16_ = v23._0_16_ << 0x40;
  }
  if v98 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v98 * 0x38,8);
  }
  v39._0_16_ = v33._0_16_;
  v107 = v163._0_8_;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history21WorktreeTextMergeCopyE6retainNCINvNtBJ_13worktree_text10merge_textNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEs0_0ECs8hsSsqM5tuH_9delta_app(&mut v40,v39);
  v54 = v39._8_8_;
// label_100937320:
  v55 = v109;
  v49 = v108;
  v85 = v40;
  v61 = v107;
  v98 = v39._0_8_;
  if v101 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,v101 as i64 * 0x30,8);
  }
  if v61 != 0 { // branch-flip
    v30._0_16_ = *a1;
    v41._0_16_ = a1[1];
    v143._0_8_ = *(a1[2] as *mut i64);
  }
  else {
    v30._0_16_ = *a1;
    v41._0_16_ = a1[1];
    v143._0_8_ = *(a1[2] as *mut i64);
    if v55 == 0 {
      *a0 = -1;
      if v98 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v98 * 0x38,8);
      }
      if v85 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v85 << 5,8);
        return;
      }
      return;
    }
  }
  *a0 = v98;
  a0[1] = v54;
  a0[2] = v61;
  a0[3] = v85;
  a0[4] = v49;
  a0[5] = v55;
  a0[6] = v30._0_8_ as i64;
  a0[7] = v142 as i64;
  a0[8] = v41._0_8_;
  a0[9] = v41._8_8_;
  a0[10] = v143._0_8_;
  *(&mut a0[0xb] as *mut u8) = 2;
  return;
}
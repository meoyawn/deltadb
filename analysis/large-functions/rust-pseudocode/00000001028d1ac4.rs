// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1028d1ac4
// Symbol: __RNvNtCs8IpwkmZUuEM_11thread_view7summary32summarize_transcript_inside_turn
// Demangled: thread_view::summary::summarize_transcript_inside_turn

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view7summary32summarize_transcript_inside_turn(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u8, mut a3: u64, mut a4: u64, mut a5: *mut u8, mut a6: u64, mut a7: *mut *const (), mut a8: *mut *const (), mut a9: u64, mut a10: u64) // return-dupe
{
  let mut v1: *mut u8; // x8
  let mut v2: *mut (); // x1 | x20
  let mut v3: u8; // stack - 0x6f00 | w21
  let mut v4: [u8; 16]; // q0 | ram 0x107e4d6af | ram 0x107e4d6b0 | ram 0x107e4d6b1 | ram 0x107e4d6b2 | ram 0x107e4d6b3 | ram 0x107e4d6b4 | ram 0x107e4d6b5 | ram 0x107e4d6b6 | ram 0x107e4d6b7 | ram 0x107e4d6b8 | ram 0x107e4d6b9 | ram 0x107e4d6ba | ram 0x107e4d6bb | ram 0x107e4d6bc | ram 0x107e4d6bd | ram 0x107e4d6be | x1:x0
  let mut v5: [u8; 16]; // q0 | ram 0x107e4d6cf | ram 0x107e4d6d0 | ram 0x107e4d6d1 | ram 0x107e4d6d2 | ram 0x107e4d6d3 | ram 0x107e4d6d4 | ram 0x107e4d6d5 | ram 0x107e4d6d6 | ram 0x107e4d6d7 | ram 0x107e4d6d8 | ram 0x107e4d6d9 | ram 0x107e4d6da | ram 0x107e4d6db | ram 0x107e4d6dc | ram 0x107e4d6dd | ram 0x107e4d6de
  let mut v6: [u8; 16]; // q1 | ram 0x107e4d701 | ram 0x107e4d702 | ram 0x107e4d703 | ram 0x107e4d704 | ram 0x107e4d705 | ram 0x107e4d706 | ram 0x107e4d707 | ram 0x107e4d708 | ram 0x107e4d709 | ram 0x107e4d70a | ram 0x107e4d70b | ram 0x107e4d70c | ram 0x107e4d70d | ram 0x107e4d70e | ram 0x107e4d70f | ram 0x107e4d710
  let mut v7: [u8; 16]; // q0 | ram 0x107e4d70d | ram 0x107e4d70e | ram 0x107e4d70f | ram 0x107e4d710 | ram 0x107e4d711 | ram 0x107e4d712 | ram 0x107e4d713 | ram 0x107e4d714 | ram 0x107e4d715 | ram 0x107e4d716 | ram 0x107e4d717 | ram 0x107e4d718 | ram 0x107e4d719 | ram 0x107e4d71a | ram 0x107e4d71b | ram 0x107e4d71c
  let mut v8: [u8; 16]; // q0 | stack - 0x3878 | x26
  let mut v9: [u8; 16]; // q0 | stack - 0x138 | stack - 0x13f | stack - 0x140 | stack - 0x200 | stack - 0x6ee0
  let mut v10: [u8; 16]; // d1 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x1f0 | stack - 0x1f8 | stack - 0x6ed0
  let mut v11: u8; // stack - 0x7430 | w8 | w9
  let mut v12: *mut *const (); // stack - 0x270 | stack - 0x7410 | stack - 0xe0 | x11 | x22 | x9
  let mut v13: u64; // q0 | stack - 0x178 | stack - 0x240 | stack - 0x7478 | x9
  let mut v14: *mut u64; // q1 | stack - 0x220 | stack - 0x7470 | x8 | x9
  let mut v15: u64; // d0 | stack - 0x218 | stack - 0x7480 | x0 | x8
  let mut v16: i64; // stack - 0x73f8 | x1
  let mut v17: [u8; 896]; // stack - 0x73e0
  let mut v18: i64; // stack - 0x6f90 | x8
  let mut v19: i64; // stack - 0x6f60 | x8
  let mut v20: *mut *const (); // stack - 0x6f78 | stack - 0x6f88 | x28
  let mut v21: i64; // stack - 0x6f48 | x1
  let mut v22: i64; // stack - 0x6f30 | x1 | x21
  let mut v23: i64; // stack - 0x6e78 | x23 | x8
  let mut v24: i64; // stack - 0x3878 | x21 | x26 | x8
  let mut v25: *mut *const (); // stack - 0x278 | x22
  let mut v26: *mut *const (); // stack - 0x6f78 | stack - 0x6f88 | stack - 0x7440 | stack - 0xd8 | x21 | x26 | x28 | x8 | x9
  let mut v27: u64; // q1 | stack - 0x168 | stack - 0x230 | stack - 0x7468 | x0 | x8
  let mut v28: *mut u64; // q0 | q1 | stack - 0x158 | stack - 0x220 | stack - 0x6ef8 | stack - 0x7470 | x8 | x9
  let mut v29: *mut u64; // q0 | q1 | stack - 0x158 | stack - 0x220 | stack - 0x6ef8 | stack - 0x7470 | x8 | x9
  let mut v30: u64; // d0 | d1 | stack - 0x160 | stack - 0x228 | stack - 0x6f00 | w8 | w9
  let mut v31: i64; // stack - 0x6f18 | x8
  let mut v32: u64; // stack - 0x1a0 | stack - 0x268 | x10
  let mut v33: *mut *const (); // stack - 0x198 | stack - 0x260 | stack - 0xd8 | x8
  let mut v34: bool; // cy | tmpcy
  let mut v35: u32; // w0
  let mut v36: *mut u8; // stack - 0x88 | stack - 0xc0 | x0 | x20 | x23 | x25
  let mut v37: u64; // d0 | q1 | stack - 0x218 | stack - 0x230 | stack - 0x7468 | stack - 0x7480 | x0 | x8
  let mut v38: *mut i64; // x0
  let mut v39: *mut u8; // stack - 0x3870 | stack - 0x6f28 | stack - 0xa0 | x0 | x20 | x21
  let mut v40: *mut *const (); // stack - 0x278 | stack - 0x7438 | stack - 0xc8 | x1 | x19 | x20 | x22 | x27 | x3 | x4 | x6
  let mut v41: u64; // stack - 0x268 | stack - 0x3868 | stack - 0x7418 | x1 | x10 | x21 | x24 | x25 | x8
  let mut v42: *mut *const (); // stack - 0x188 | stack - 0x250 | stack - 0x278 | stack - 0x7420 | stack - 0x7460 | stack - 0x74a0 | stack - 0xd0 | x11 | x13 | x2 | x21 | x22 | x23 | x27 | x8 | x9
  let mut v43: *mut *const (); // stack - 0x7400 | stack - 0x7410 | stack - 0xc8 | x1 | x20 | x22 | x27 | x28 | x4 | x7 | x8 | x9
  let mut v44: u32; // w0 | w8
  let mut v45: *mut *const (); // x9
  let mut v46: *mut *const (); // x12
  let mut v47: *mut *const (); // stack - 0x270 | stack - 0x7400 | stack - 0x7410 | stack - 0x7428 | stack - 0x74c0 | stack - 0xd8 | x11 | x12 | x19 | x2 | x20 | x21 | x22 | x26 | x3 | x7 | x8 | x9
  let mut v48: *mut *const (); // x13
  let mut v49: *mut *const (); // stack - 0x7490 | x19 | x24
  let mut v50: i64; // stack - 0x3878 | stack - 0x6e68 | stack - 0x6e78 | stack - 0x6f30 | stack - 0x6f50 | stack - 0x6f70 | stack - 0x6f80 | stack - 0x90 | x1 | x19 | x21 | x23 | x26 | x27 | x8
  let mut v51: i64; // stack - 0x3878 | stack - 0x6e70 | stack - 0x6f08 | stack - 0x6f58 | x19 | x20 | x24 | x26
  let mut v52: u64; // x21 | x8
  let mut v53: *mut u64; // d1 | q1 | stack - 0x170 | stack - 0x220 | stack - 0x238 | stack - 0x7448 | stack - 0x7470 | x22 | x24 | x8 | x9
  let mut v54: u64; // stack + 0x8 | stack - 0x3868 | stack - 0x6f20 | stack - 0x74b0 | x1 | x21 | x22 | x26 | x8
  let mut v55: *mut u64; // d0 | stack - 0x180 | stack - 0x248 | stack - 0x7458 | x22 | x23 | x8
  let mut v56: u64; // stack - 0x98 | x24
  let mut v57: u64; // x22 | x25
  let mut v58: i64; // stack - 0x6f50 | x23 | x25 | x9
  let mut v59: *mut u8; // stack - 0x3870 | x25 | x8 | x9
  let mut v60: bool; // w26
  let mut v61: *mut *const (); // stack - 0x188 | stack - 0x250 | stack - 0x7460 | x11 | x21 | x23 | x27 | x8 | x9
  let mut v62: *mut *const (); // stack - 0x188 | stack - 0x250 | stack - 0x7460 | x11 | x21 | x23 | x27 | x8 | x9
  let mut v63: *mut *const (); // stack - 0x6f78 | stack - 0x6f88 | x20 | x21 | x26 | x28
  let mut v64: *mut *const (); // stack - 0x278 | stack - 0x6f78 | stack - 0x6f88 | stack - 0x7488 | stack - 0x74b8 | x21 | x22 | x26 | x28 | x8
  let mut v65: *mut *const (); // stack - 0x278 | stack - 0x7488 | stack - 0x74b8 | x22 | x8
  let mut v66: *mut *const (); // stack - 0x7420 | stack - 0x74a0 | stack - 0xd0 | x1 | x13 | x2 | x21 | x25 | x27 | x8
  let mut v67: *mut *const (); // stack - 0x148 | stack - 0x1a8 | stack - 0x278 | stack - 0x7408 | stack - 0x7488 | stack - 0x74b8 | x21 | x22 | x8
  let mut v68: *mut *const (); // stack - 0x6f78 | stack - 0x6f88 | stack - 0x7440 | stack - 0xd8 | x21 | x26 | x28 | x9
  let mut v69: *mut *const (); // stack - 0x7428 | stack - 0x7438 | stack - 0x74c0 | stack - 0xd8 | x12 | x19 | x20 | x21 | x22 | x26 | x3 | x6 | x8 | x9
  let mut v70: *mut *const (); // stack - 0x7420 | stack - 0x74a0 | stack - 0xd0 | x13 | x2 | x21 | x25 | x27 | x8
  let mut v71: *mut *const (); // stack - 0x148 | stack - 0x1a8 | stack - 0x278 | stack - 0x7408 | stack - 0x7488 | stack - 0x74b8 | stack - 0xe0 | x21 | x22 | x8 | x9
  let mut v72: *mut (); // stack - 0x73f0 | x19
  let mut v73: u64; // stack - 0x73e8 | x23
  let mut v74: u64; // stack - 0x7060
  let mut v75: *mut *const (); // stack - 0x6f88 | x20 | x28
  let mut v76: i64; // stack - 0x6f80 | x21 | x27
  let mut v77: i64; // stack - 0x6f70 | stack - 0x6f80 | x27
  let mut v78: u8; // stack - 0x6f68 | stack - 0x744c | w1 | w10 | w20 | w8
  let mut v79: u8; // stack - 0x6f67
  let mut v80: i64; // stack - 0x6f58 | x20 | x24
  let mut v81: i64; // stack - 0x6f50 | x21 | x25
  let mut v82: *mut (); // stack - 0x6f40 | x23
  let mut v83: u64; // stack - 0x6f38 | x24
  let mut v84: *mut u8; // stack - 0x6f28 | x20
  let mut v85: u64; // stack - 0x6f20 | x22
  let mut v86: i64; // stack - 0x6f10 | x10 | x8
  let mut v87: i64; // stack - 0x6f08 | x19 | x9
  let mut v88: u64; // d0 | d1 | stack - 0x160 | stack - 0x228 | stack - 0x6f00 | w21 | w8
  let mut v89: u64; // d0 | d1 | stack - 0x150 | stack - 0x218 | stack - 0x6ef0 | stack - 0x7480 | x0 | x8
  let mut v90: *mut *const (); // q0 | q1 | stack - 0x148 | stack - 0x210 | stack - 0x6ee8
  let mut v91: u64; // d0 | d1 | stack - 0x120 | stack - 0x1e8 | stack - 0x6ec0
  let mut v92: u64; // q0 | q1 | stack - 0x118 | stack - 0x1e0 | stack - 0x6eb8
  let mut v93: i64; // d0 | d1 | stack - 0x110 | stack - 0x1d8 | stack - 0x6eb0 | x8 | x9
  let mut v94: i64; // q0 | q1 | stack - 0x108 | stack - 0x1d0 | stack - 0x6ea8 | x8 | x9
  let mut v95: u8; // stack - 0x100 | stack - 0x6ea0 | w8 | w9
  let mut v96: [u8; 7]; // stack - 0x6e9f | stack - 0xff
  let mut v97: u8; // stack - 0x6e98 | stack - 0xf8
  let mut v98: [u8; 7]; // stack - 0x6e97 | stack - 0xf7
  let mut v99: u8; // stack - 0x6e90 | stack - 0xf0
  let mut v100: i32; // stack - 0x6e8f | stack - 0xef | w12 | w13
  let mut v101: [u8; 3]; // stack - 0x6e8b | stack - 0xeb
  let mut v102: u64; // q1 | stack - 0x1b0 | stack - 0x6e88 | stack - 0xe8 | w8
  let mut v103: i64; // stack - 0x6e70 | x19 | x8
  let mut v104: i64; // stack - 0x6e68 | x19 | x8
  let mut v105: *mut u8; // stack - 0x3870 | x0 | x20 | x25 | x8
  let mut v106: u64; // stack - 0x3868 | x1 | x22 | x24 | x25 | x8
  let mut v107: *mut *const (); // stack - 0x270 | stack - 0x7410 | x11 | x9
  let mut v108: u64; // stack - 0x268 | x10
  let mut v109: *mut *const (); // stack - 0x260
  let mut v110: *mut *const (); // stack - 0x258 | x9
  let mut v111: *mut *const (); // stack - 0x188 | stack - 0x250 | stack - 0x7460 | x21 | x23 | x27 | x8 | x9
  let mut v112: *mut u64; // d0 | stack - 0x180 | stack - 0x248 | stack - 0x7458 | x8
  let mut v113: u64; // q0 | stack - 0x178 | stack - 0x240 | stack - 0x7478 | x9
  let mut v114: *mut u64; // d1 | stack - 0x170 | stack - 0x238 | stack - 0x7448 | x8 | x9
  let mut v115: u64; // q1 | stack - 0x230 | stack - 0x7468 | x0 | x8
  let mut v116: u64; // d1 | stack - 0x228
  let mut v117: *mut u64; // d1 | q1 | stack - 0x170 | stack - 0x220 | stack - 0x238 | stack - 0x7448 | stack - 0x7470 | x8 | x9
  let mut v118: u64; // d0 | q1 | stack - 0x218 | stack - 0x230 | stack - 0x7468 | stack - 0x7480 | x0 | x8
  let mut v119: *mut *const (); // q0 | stack - 0x210
  let mut v120: u64; // d0 | stack - 0x140 | stack - 0x208
  let mut v121: u64; // q0 | stack - 0x200
  let mut v122: u64; // d1 | stack - 0x1f8
  let mut v123: u64; // q1 | stack - 0x1f0
  let mut v124: u64; // d1 | stack - 0x1e8
  let mut v125: u64; // q1 | stack - 0x1e0
  let mut v126: i64; // d0 | stack - 0x1d8
  let mut v127: i64; // q0 | stack - 0x1d0
  let mut v128: u64; // d0 | stack - 0x100 | stack - 0x1c8
  let mut v129: u64; // q0 | stack - 0x1c0 | stack - 0xf8
  let mut v130: u64; // d1 | stack - 0x1b8 | stack - 0xf0
  let mut v131: u64; // q1 | stack - 0x1b0
  let mut v132: *mut *const (); // stack - 0x1a8 | x8
  let mut v133: *mut *const (); // stack - 0x190 | stack - 0x258 | stack - 0xd0 | x9
  let mut v134: *mut *const (); // stack - 0x188 | stack - 0x250 | stack - 0x7460 | stack - 0xc8 | x21 | x23 | x27 | x8 | x9
  let mut v135: *mut u64; // d0 | stack - 0x180 | stack - 0x248 | stack - 0x7458 | x8
  let mut v136: u64; // q0 | stack - 0x178 | stack - 0x240 | stack - 0x7478 | x9
  let mut v137: *mut u64; // d1 | stack - 0x170 | stack - 0x238 | stack - 0x7448 | x8 | x9
  let mut v138: u64; // d0 | d1 | stack - 0x150 | stack - 0x218 | stack - 0x6ef0 | stack - 0x7480 | x0 | x8
  let mut v139: *mut *const (); // q0 | q1 | stack - 0x148 | stack - 0x1a8 | stack - 0x210 | stack - 0x278 | stack - 0x6ee8 | stack - 0x7408 | stack - 0x7488 | stack - 0x74b8 | x21 | x22 | x8
  let mut v140: u8; // stack - 0x140
  let mut v141: [u8; 7]; // stack - 0x13f
  let mut v142: u64; // q0 | stack - 0x138 | stack - 0x200
  let mut v143: u64; // d1 | stack - 0x130 | stack - 0x1f8
  let mut v144: u64; // q1 | stack - 0x128 | stack - 0x1f0
  let mut v145: u64; // d0 | d1 | stack - 0x120 | stack - 0x1e8 | stack - 0x6ec0
  let mut v146: u64; // q0 | q1 | stack - 0x118 | stack - 0x1e0 | stack - 0x6eb8
  let mut v147: i64; // d0 | d1 | stack - 0x110 | stack - 0x1d8 | stack - 0x6eb0 | x9
  let mut v148: i64; // q0 | q1 | stack - 0x108 | stack - 0x1d0 | stack - 0x6ea8 | x9
  let mut v149: u8; // stack - 0x100 | stack - 0x6ea0 | w9
  let mut v150: [u8; 7]; // stack - 0x6e9f | stack - 0xff
  let mut v151: u8; // stack - 0x6e98 | stack - 0xf8
  let mut v152: [u8; 7]; // stack - 0x6e97 | stack - 0xf7
  let mut v153: u8; // stack - 0x6e90 | stack - 0xf0
  let mut v154: i32; // stack - 0x6e8f | stack - 0xef | w13
  let mut v155: [u8; 3]; // stack - 0x6e8b | stack - 0xeb
  let mut v156: u64; // q1 | stack - 0x1b0 | stack - 0x6e88 | stack - 0xe8 | w9
  let mut v157: *mut *const (); // stack - 0x1a8 | stack - 0xe0 | x22 | x8
  let mut v158: *mut *const (); // stack - 0xd0 | x0 | x8
  let mut v159: *mut *const (); // stack - 0xc8 | x1 | x20 | x8
  let mut v160: *mut u8; // stack - 0xc0 | x25 | x9
  let mut v161: u64; // stack - 0xb8
  let mut v162: *mut u8; // stack - 0xa0 | x21
  let mut v163: u64; // stack - 0x98 | x24
  let mut v164: i64; // stack - 0x90 | x26
  let mut v165: *mut u8; // stack - 0x88 | stack - 0xc0 | x0 | x20 | x23 | x25
  let mut v166: *mut *const (); // stack - 0x80 | stack - 0xe0 | x22
  let mut v167: u8; // stack - 0x78
  
  v54 = a10;
  v74 = 0;
  __RNvNtCs8IpwkmZUuEM_11thread_view7summary33summarize_thread_transcript_range(&mut v16);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v17,a1);
  if a2 != 0x2 { // branch-flip
    v50 = 0;
    v63 = 0x8 as *mut *const ();
    v18 = 0;
    v75 = 0x8 as *mut *const ();
    v76 = 0;
  }
  else {
    __RNvNtCs5yj3heXl1W2_12delta_common13action_groups24transcript_action_groups(&mut v18,a1,v17);
    v50 = v76;
    v63 = v75;
  }
  v79 = 1;
  v20 = v63;
  v77 = v50;
  v78 = a2;
  __RNvMNtCsd3o7nXBhynO_6thread10transcriptNtB4_6Thread28numbered_transcript_messages(&mut v19,a1);
  v58 = v81;
  v51 = v80;
  __RNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshot(&mut v21,a1,v17,a5,a6,v80,v81,0xffffffffffffffff,&mut v20);
  v69 = a7;
  v43 = a8;
  __RNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshot(&mut v22,a1,v17,a7,a8,v51,v58,0xffffffffffffffff,&mut v20);
  if v85 <= v54 { // branch-flip
    v39 = v84;
    v50 = v22;
    v54 = v85;
  }
  else {
    if 0x2f <= v54 {
      v31 = 0;
      v86 = 8;
      v87 = 0;
      v88 = CONCAT71(v88._1_7_,0xff);
      __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17items_from_offset(&mut v23,v17,a7);
      v42 = 0x3600 as *mut *const ();
      memcpy(&mut v24,&mut v23,0x3600);
      v4._0_16_ = __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v25,&mut v24);
      v40 = SUB168(v4._0_16_,8);
      v36 = SUB168(v4._0_16_,0);
      if v108 != 0xffffffffffffffff {
        v60 = 0;
        v11 = 0;
        v49 = &mut v63[v50 * 0x28];
        v61 = 0xffffffffffffffff as *mut *const ();
        v47 = v46;
        v66 = v48;
// label_1028d1d3c:
        v41 = v108;
        v62 = v61;
        v64 = v63;
        v70 = v42;
        loop {
          v15 = v118;
          v14 = v117;
          v37 = v115;
          v53 = v114;
          v13 = v113;
          v55 = v112;
          v61 = v111;
          v12 = v107;
          v42 = v25;
          v52 = 2;
          if 2 <= v41 {
            v52 = v41 - 2;
          }
          if a8 <= v25 {
            if v52 != 2 { // branch-flip
              if v52 != 1 { // branch-flip
                if ((v52 != 0 || (v112 == 0x2 as *mut u64)) || (v117 == core::ptr::null_mut__)) {
// label_1028d27f4:
                  v70 = v66;
                  /* kuna: unstructured goto to label_1028d2800 */ panic!("kuna: unstructured goto to label_1028d2800");
                }
              }
              else {
                if v114 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1028d27f4 */ panic!("kuna: unstructured goto to label_1028d27f4");
                }
                v118 = v115;
                v117 = v114;
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v118,v117 as i64 * 0x15,1);
            }
            else {
              if v111 <= (0x1 as *mut *const ()) {
                /* kuna: unstructured goto to label_1028d27f4 */ panic!("kuna: unstructured goto to label_1028d27f4");
              }
              (*(v112[4] as *mut *const ()))(v115,v113,v114);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v24);
            v69 = v47;
            /* kuna: unstructured goto to label_1028d29ec */ panic!("kuna: unstructured goto to label_1028d29ec");
          }
          v63 = v64;
          if v52 == 6 {
            if (*(v110 as *mut i64) == -1 || (*(v110 as *mut i64) <= -1)) {
              /* kuna: unstructured goto to label_1028d1e14 */ panic!("kuna: unstructured goto to label_1028d1e14");
            }
            if v62 != 0x1 as *mut *const () {
              v67 = v25;
            }
            if v62 == 0x2 as *mut *const () {
              (**(&mut v47[0x20] as *mut *mut *const ()))(a5,v66,v43);
            }
            v140 = v11 ^ 1 | (v71 != v67);
            v32 = 1;
            v33 = 0x107e4c6a7 as *mut *const ();
            v133 = 0x11 as *mut *const ();
            v135 = 0xffffffffffffffff as *mut u64;
            v27 = 0x107e4c6b8;
            v30 = 5;
            v29 = core::ptr::null_mut__;
            v139 = v67;
            __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_turn_progress0B5_(&mut v31,&mut v32);
            v11 = 1;
            v71 = v67;
// label_1028d2674:
            v42 = 0x1 as *mut *const ();
            v63 = v64;
// label_1028d268c:
            if 2 > v41 {
              /* kuna: unstructured goto to label_1028d2758 */ panic!("kuna: unstructured goto to label_1028d2758");
            }
            /* kuna: unstructured goto to label_1028d26b0 */ panic!("kuna: unstructured goto to label_1028d26b0");
          }
          if v52 == 1 {
            v52 = 0xf;
            if 0xf <= *v117 {
              v52 = *v117 - 0xf;
            }
            v42 = 0xffffffffffffffff as *mut *const ();
            if v52 <= 0xd {
              if 1 << (v52 & 0x3f) & 0x2c01 != 0 { // branch-flip
                v42 = core::ptr::null_mut__;
                v65 = v25;
              }
              else {
                v64 = v25;
                if v52 != 1 {
                  v64 = v65;
                }
                v42 = 0xffffffffffffffff as *mut *const ();
                v65 = v64;
                if v52 == 1 {
                  v42 = 0x1 as *mut *const ();
                }
              }
            }
            if v62 == 0x2 as *mut *const () {
              (**(&mut v47[0x20] as *mut *mut *const ()))(a5,v66,v43);
            }
            v67 = v65;
            if v41 > 1 {
              /* kuna: unstructured goto to label_1028d26b0 */ panic!("kuna: unstructured goto to label_1028d26b0");
            }
            /* kuna: unstructured goto to label_1028d2758 */ panic!("kuna: unstructured goto to label_1028d2758");
          }
// label_1028d1e14:
          if !v60 {
            if v64 == v49 {
// label_1028d1ed4:
              v68 = core::ptr::null_mut__;
              v63 = v64;
              /* kuna: unstructured goto to label_1028d1ee0 */ panic!("kuna: unstructured goto to label_1028d1ee0");
            }
            v63 = &mut v64[0x28];
            v45 = *(&mut v64[0x20] as *mut *mut *const ());
            v68 = v64;
            if v45 > v25 {
              /* kuna: unstructured goto to label_1028d1e30 */ panic!("kuna: unstructured goto to label_1028d1e30");
            }
// label_1028d1e64:
            loop {
              v68 = v63;
              v64 = v68;
              if v68 == v49 {
                /* kuna: unstructured goto to label_1028d1ed4 */ panic!("kuna: unstructured goto to label_1028d1ed4");
              }
              v63 = &mut v68[0x28];
              v45 = *(&mut v68[0x20] as *mut *mut *const ());
              if !(v45 <= v25) {
                break;
              }
            }
            if a2 != 0x2 {
              /* kuna: unstructured goto to label_1028d1ee0 */ panic!("kuna: unstructured goto to label_1028d1ee0");
            }
// label_1028d1e94:
            if ((v45 < v107 || v25 < *(&mut v68[0x18] as *mut *mut *const ())) || 0xc <= v52) || 1 << (v52 & 0x3f) & 0x818 == 0 {
              /* kuna: unstructured goto to label_1028d1ee0 */ panic!("kuna: unstructured goto to label_1028d1ee0");
            }
            if (*(&mut v68[0x18] as *mut *mut *const ()) == v25 && (v62 == 0x1 as *mut *const ())) {
              v158 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              v26 = v68;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,0x10939ab6f,&mut v26,v109);
              v32 = 2;
              v135 = 0xffffffffffffffff as *mut u64;
              v140 = ((v71 != v67) | v11 ^ 0xff) & 1;
              v27 = 0x107e4c6b8;
              v30 = 5;
              v29 = core::ptr::null_mut__;
              v139 = v67;
              __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_turn_progress0B5_(&mut v31,&mut v32);
              v62 = 0x1 as *mut *const ();
              v71 = v67;
              v11 = 1;
            }
// label_1028d269c:
            v60 = 1;
            v42 = v62;
            /* kuna: unstructured goto to label_1028d268c */ panic!("kuna: unstructured goto to label_1028d268c");
          }
          if v68 != core::ptr::null_mut__ {
            v45 = *(&mut v68[0x20] as *mut *mut *const ());
            if v25 >= v45 {
              /* kuna: unstructured goto to label_1028d1e64 */ panic!("kuna: unstructured goto to label_1028d1e64");
            }
// label_1028d1e30:
            if a2 == 0x2 {
              /* kuna: unstructured goto to label_1028d1e94 */ panic!("kuna: unstructured goto to label_1028d1e94");
            }
          }
// label_1028d1ee0:
          v64 = v63;
          if v52 != 2 {
            if ((v52 == 4 && (a2 != b'\0')) && (v62 == 0x1 as *mut *const ())) {
              __RNvNtCs8IpwkmZUuEM_11thread_view7summary19tool_summary_header(&mut v26,v17,v109,a7,a8);
              if v26 != 0xffffffffffffffff as *mut *const () {
                v133 = v158;
                v33 = v26;
                v134 = v159;
                v140 = ((v71 != v67) | v11 ^ 0xff) & 1;
                v32 = 2;
                v135 = 0xffffffffffffffff as *mut u64;
                v27 = 0x107e4c6b8;
                v30 = 5;
                v29 = core::ptr::null_mut__;
                v139 = v67;
                __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_turn_progress0B5_(&mut v31,&mut v32);
                v71 = v67;
                v11 = 1;
              }
              v60 = 1;
              /* kuna: unstructured goto to label_1028d2674 */ panic!("kuna: unstructured goto to label_1028d2674");
            }
            /* kuna: unstructured goto to label_1028d269c */ panic!("kuna: unstructured goto to label_1028d269c");
          }
          v150 = ((v128 as u64) >> 8) as [u8; 7];
          v149 = v128 as u8;
          v152 = ((v129 as u64) >> 8) as [u8; 7];
          v151 = v129 as u8;
          v155 = ((v130 as u64) >> 0x28) as [u8; 3];
          v154 = ((v130 as u64) >> 8) as i32;
          v153 = v130 as u8;
          v156 = v131;
          v157 = v132;
          v141 = ((v120 as u64) >> 8) as [u8; 7];
          v140 = v120 as u8;
          v142 = v121;
          v143 = v122;
          v144 = v123;
          v145 = v124;
          v146 = v125;
          v147 = v126;
          v148 = v127;
          v135 = v112;
          v136 = v113;
          v137 = v114;
          v27 = v115;
          v30 = v116;
          v29 = v117;
          v138 = v118;
          v139 = v119;
          v33 = v109;
          v32 = v108;
          v134 = v111;
          v133 = v110;
          v67 = v132;
          if v111 != 0x2 as *mut *const () { // branch-flip
            if v62 != 0x2 as *mut *const () {
              /* kuna: unstructured goto to label_1028d1fa4 */ panic!("kuna: unstructured goto to label_1028d1fa4");
            }
// label_1028d1ff4:
            (**(&mut v47[0x20] as *mut *mut *const ()))(a5,v66,v43);
            v43 = v40;
            a5 = v36;
            v3 = v88 as u8;
            if v88 as u8 == 0xff {
              /* kuna: unstructured goto to label_1028d1fb4 */ panic!("kuna: unstructured goto to label_1028d1fb4");
            }
// label_1028d2018:
            if v3 != v30 as u8 {
              /* kuna: unstructured goto to label_1028d211c */ panic!("kuna: unstructured goto to label_1028d211c");
            }
            v35 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v28,&mut v29);
            v44 = 0; // branch-flip
            if v3 != 0x2 {
              v44 = v35;
            }
            else if v35 != 0 {
              if ((v102 as u8 == v156 as u8 && (v94 == v148)) && (v95 == v149)) {
                if v95 != b'\0' { // branch-flip
                  if CONCAT17(v99,v98) == CONCAT17(v153,v152) && CONCAT17(v97,v96) == CONCAT17(v151,v150) {
// label_1028d20f0:
                    if v93 == v147 {
                      v44 = (v88._1_1_ == v30._1_1_) as u32;
                      /* kuna: unstructured goto to label_1028d2120 */ panic!("kuna: unstructured goto to label_1028d2120");
                    }
                  }
                }
                else if (CONCAT17(v97,v96) == CONCAT17(v151,v150) && CONCAT17(v99,v98) == CONCAT17(v153,v152)) && v100 == v154 {
                  /* kuna: unstructured goto to label_1028d20f0 */ panic!("kuna: unstructured goto to label_1028d20f0");
                }
              }
// label_1028d211c:
              v44 = 0;
            }
// label_1028d2120:
            v91 = v145;
            v92 = v146;
            v93 = v147;
            v94 = v148;
            v96 = v150;
            v95 = v149;
            v98 = v152;
            v97 = v151;
            v101 = v155;
            v100 = v154;
            v99 = v153;
            v102 = v156;
            v88 = v30;
            v28 = v29;
            v89 = v138;
            v90 = v139;
            v9._1_7_ = v141;
            v9[0] = v140;
            v9._8_8_ = v142;
            v10._8_8_ = v144;
            v10._0_8_ = v143;
            if v134 != core::ptr::null_mut__ {
              if v134 == 0x1 as *mut *const () {
                /* kuna: unstructured goto to label_1028d2154 */ panic!("kuna: unstructured goto to label_1028d2154");
              }
              /* kuna: unstructured goto to label_1028d243c */ panic!("kuna: unstructured goto to label_1028d243c");
            }
            if v44 & 1 != 0 { // branch-flip
// label_1028d21d0:
              v50 = 0;
              v39 = _User_;
              v56 = 4;
              v36 = a5;
            }
            else {
// label_1028d2180:
              v88 = v30;
              v28 = v29;
              v89 = v138;
              v90 = v139;
              v91 = v145;
              v92 = v146;
              v93 = v147;
              v94 = v148;
              v95 = v149;
              v96 = v150;
              v97 = v151;
              v98 = v152;
              v99 = v153;
              v100 = v154;
              v101 = v155;
              v102 = v156;
              v38 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(v17,&mut v30) as *mut i64;
              if ((v38 == core::ptr::null_mut__ || (*v38 != 0xf)) || (v38[3] == -1)) {
                /* kuna: unstructured goto to label_1028d21d0 */ panic!("kuna: unstructured goto to label_1028d21d0");
              }
              v50 = v38[4];
              v39 = _User_;
              v56 = 4;
              v36 = v38[5] as *mut u8;
            }
          }
          else {
            (*(*v112 as *mut *const ()))(&mut v26,&mut v27,v113,v114);
            v69 = v26;
            v70 = v158;
            v40 = v159;
            v36 = v160;
            if v62 == 0x2 as *mut *const () {
              /* kuna: unstructured goto to label_1028d1ff4 */ panic!("kuna: unstructured goto to label_1028d1ff4");
            }
// label_1028d1fa4:
            v43 = v40;
            a5 = v36;
            v3 = v88 as u8;
            if v88 as u8 != 0xff {
              /* kuna: unstructured goto to label_1028d2018 */ panic!("kuna: unstructured goto to label_1028d2018");
            }
// label_1028d1fb4:
            v91 = v145;
            v92 = v146;
            v93 = v147;
            v94 = v148;
            v96 = v150;
            v95 = v149;
            v98 = v152;
            v97 = v151;
            v101 = v155;
            v100 = v154;
            v99 = v153;
            v102 = v156;
            v88 = v30;
            v28 = v29;
            v89 = v138;
            v90 = v139;
            v9._1_7_ = v141;
            v9[0] = v140;
            v9._8_8_ = v142;
            v10._8_8_ = v144;
            v10._0_8_ = v143;
            if v134 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1028d2180 */ panic!("kuna: unstructured goto to label_1028d2180");
            }
            if v134 != 0x1 as *mut *const () {
              /* kuna: unstructured goto to label_1028d243c */ panic!("kuna: unstructured goto to label_1028d243c");
            }
// label_1028d2154:
            v50 = 0;
            v39 = 0x107e4c6b8 as *mut u8;
            v56 = 5;
            v36 = a5;
            v88 = v30;
            v28 = v29;
            v89 = v138;
            v90 = v139;
            v91 = v145;
            v92 = v146;
            v93 = v147;
            v94 = v148;
            v95 = v149;
            v96 = v150;
            v97 = v151;
            v98 = v152;
            v99 = v153;
            v100 = v154;
            v101 = v155;
            v102 = v156;
          }
          v40 = a7;
          if a7 <= v42 {
            v40 = v42;
          }
          v47 = a8;
          if v12 <= a8 {
            v47 = v12;
          }
          v4._0_16_ = __RNvNtCs8IpwkmZUuEM_11thread_view7summary18trim_summary_range(v17,v40,v47,v50 == 0);
          v12 = v157;
          if (v50 == 0 || v42 < a7 && (SUB168(v4._0_16_,8) <= SUB168(v4._0_16_,0))) {
            /* kuna: unstructured goto to label_1028d2418 */ panic!("kuna: unstructured goto to label_1028d2418");
          }
          v167 = ((v71 != v157) | v11 ^ 0xff) & 1;
          v26 = core::ptr::null_mut__;
          v160 = v17;
          v161 = 0xffffffffffffffff;
          v166 = v157;
          v158 = SUB168(v4._0_16_,0);
          v159 = SUB168(v4._0_16_,8);
          v162 = v39;
          v163 = v56;
          v164 = v50;
          v165 = v36;
          __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_turn_progress0B5_(&mut v31,&mut v26);
          if (0x2 as *mut *const ()) <= v134 {
            (*(v135[4] as *mut *const ()))(v27,v136,v137);
          }
          if 2 <= v41 {
            if v41 != 4 { // branch-flip
              if v41 != 3 { // branch-flip
                if ((v41 == 2 && (v55 != 0x2 as *mut u64)) && (v14 != core::ptr::null_mut__)) {
                  v37 = v15;
                  v53 = v14;
// label_1028d1d50:
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v53 as i64 * 0x15,1);
                }
              }
              else if v53 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1028d1d50 */ panic!("kuna: unstructured goto to label_1028d1d50");
              }
            }
            else if (0x2 as *mut *const ()) <= v61 {
              (*(v55[4] as *mut *const ()))(v37,v13,v53);
            }
          }
          __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v25,&mut v24);
          v60 = 1;
          v11 = 1;
          v41 = v108;
          v47 = v69;
          v66 = v70;
          v40 = v43;
          v71 = v12;
          v36 = a5;
          v62 = v61;
          if v108 == 0xffffffffffffffff {
            /* kuna: unstructured goto to label_1028d2800 */ panic!("kuna: unstructured goto to label_1028d2800");
          }
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v24);
      /* kuna: unstructured goto to label_1028d282c */ panic!("kuna: unstructured goto to label_1028d282c");
    }
    if v22 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v22,1);
      v39 = 0x1 as *mut u8;
      v50 = 0;
      v54 = 0;
    }
    else {
      v39 = 0x1 as *mut u8;
      v50 = 0;
      v54 = 0;
    }
  }
  /* kuna: unstructured goto to label_1028d2ae0 */ panic!("kuna: unstructured goto to label_1028d2ae0");
// label_1028d2418:
  if (0x2 as *mut *const ()) <= v134 {
// label_1028d243c:
    (*(v135[4] as *mut *const ()))(v27,v136,v137);
  }
  v60 = 1;
  v66 = v70;
  v40 = v43;
  v47 = v69;
  v36 = a5;
  v42 = v61;
  if 2 <= v41 {
// label_1028d26b0:
    if v41 != 4 { // branch-flip
      v61 = v42;
      if v41 != 3 { // branch-flip
        if v41 != 2 {
          /* kuna: unstructured goto to label_1028d1cf8 */ panic!("kuna: unstructured goto to label_1028d1cf8");
        }
        if v55 == 0x2 as *mut u64 {
          /* kuna: unstructured goto to label_1028d1cf8 */ panic!("kuna: unstructured goto to label_1028d1cf8");
        }
        if v14 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1028d1cf8 */ panic!("kuna: unstructured goto to label_1028d1cf8");
        }
        v37 = v15;
        v53 = v14;
      }
      else if v53 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1028d1cf8 */ panic!("kuna: unstructured goto to label_1028d1cf8");
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v53 as i64 * 0x15,1);
    }
    else {
// label_1028d2758:
      v34 = (0x2 as *mut *const ()) <= v61;
      v61 = v42;
      if v34 {
        (*(v55[4] as *mut *const ()))(v37,v13,v53);
      }
    }
  }
// label_1028d1cf8:
  v42 = v70;
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v25,&mut v24);
  v70 = v66;
  v62 = v61;
  if v108 == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_1028d2800 */ panic!("kuna: unstructured goto to label_1028d2800");
  }
  /* kuna: unstructured goto to label_1028d1d3c */ panic!("kuna: unstructured goto to label_1028d1d3c");
// label_1028d2800:
  v69 = v47;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v24);
  v66 = v70;
// label_1028d29ec:
  if v62 == 0x2 as *mut *const () {
    (**(&mut v69[0x20] as *mut *mut *const ()))(a5,v66,v43);
  }
// label_1028d282c:
  v23 = 0;
  v103 = 8;
  v104 = 0;
  if v87 != 0 {
    v50 = 0;
    v53 = (v86 + v87 * 0x18 + -0x10) as *mut u64;
    v58 = v87 * -0x18;
    v51 = 8;
    v41 = 0;
    loop {
      v52 = v53[1];
      if v54 - 0x2f < v52 + v41 {
        v57 = *v53;
        if (v41 - v54) + v52 == -0x2f {
          /* kuna: unstructured goto to label_1028d2920 */ panic!("kuna: unstructured goto to label_1028d2920");
        }
        v54 = (v41 - v54) + 0x2f;
        v58 = v54 + v57;
        /* kuna: unstructured goto to label_1028d28f8 */ panic!("kuna: unstructured goto to label_1028d28f8");
      }
      v57 = *v53;
      if v50 == v23 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&mut v23);
      }
      v50 += 1;
      ((v103 + v51) as *mut u64)[-1] = v57;
      *((v103 + v51) as *mut u64) = v52;
      v51 += 0x10;
      v53 = &mut v53[-3];
      v58 += 0x18;
      v41 = v52 + v41;
      v104 = v50;
      if !(v58 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1028d2948 */ panic!("kuna: unstructured goto to label_1028d2948");
// label_1028d28f8:
  loop {
    if CARRY8(v52,v54) {
      if 0xc0 <= *((v58 + v52) as *mut u8) {
        v54 = v52 + v54;
        /* kuna: unstructured goto to label_1028d2918 */ panic!("kuna: unstructured goto to label_1028d2918");
      }
    }
    else if v54 == 0 {
      v54 = v52;
// label_1028d2918:
      v52 -= v54;
      v57 += v54;
      break;
    }
    v54 += 1;
    v58 += 1;
    if !(v52 + v54 != 0) {
      break;
    }
  }
// label_1028d2920:
  if v23 == v50 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&mut v23);
  }
  ((v103 + v51) as *mut u64)[-1] = v57;
  *((v103 + v51) as *mut u64) = v52;
  v104 = v50 + 1;
// label_1028d2948:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2f,1) as *mut u8;
  if v39 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v51 = v103;
  v50 = v23;
  *(v39 as *mut u64) = s_107e4d59e._4_8_;
  *(&mut v39[8] as *mut u64) = s_107e4d59e._12_8_;
  *(&mut v39[0x10] as *mut u64) = s_107e4d59e._20_8_;
  *(&mut v39[0x18] as *mut u64) = CONCAT17(s_107e4d59e[0x23],s_107e4d59e._28_7_);
  *(&mut v39[0x1f] as *mut u64) = CONCAT71(s_107e4d59e._36_7_,s_107e4d59e[0x23]);
  *(&mut v39[0x27] as *mut u64) = s_107e4d59e._43_8_;
  v54 = 0x2f;
  v24 = 0x2f;
  v105 = v39;
  v106 = 0x2f;
  if v104 != 0 {
    v53 = (v104 * 0x10 + v103 + -8) as *mut u64;
    v58 = v104 * -0x10;
    v54 = 0x2f;
    loop {
      v2 = v53[-1] as *mut ();
      v41 = *v53;
      if v41 <= v24 - v54 { // branch-flip
        if v41 != 0 {
          /* kuna: unstructured goto to label_1028d2a20 */ panic!("kuna: unstructured goto to label_1028d2a20");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v54,v41,1,1);
        v39 = v105;
        v54 = v106;
// label_1028d2a20:
        memcpy(&mut v39[v54],v2,v41);
      }
      v53 = &mut v53[-2];
      v54 += v41;
      v58 += 0x10;
      v106 = v54;
      if !(v58 != 0) {
        break;
      }
    }
  }
  if v50 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v50 << 4,8);
  }
  v39 = v105;
  v50 = v24;
  if v87 != 0 {
    v55 = (v86 + 8) as *mut u64;
    v51 = v87;
    loop {
      if v55[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v55,v55[-1],1);
      }
      v55 = &mut v55[3];
      v51 -= 1;
      if !(v51 != 0) {
        break;
      }
    }
  }
  if v31 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v31 * 0x18,8);
  }
  if v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v22,1);
  }
// label_1028d2ae0:
  v24 = 0;
  v105 = 0x1 as *mut u8;
  v106 = 0;
  v41 = 0;
  if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(v72,v73),8) != 0 { // branch-flip
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,0,0x17,1,1);
    v4[0xf] = s_107e4d59e[0x120];
    v4[0] = s_107e4d59e[0x111];
    v4[1] = s_107e4d59e[0x112];
    v4[2] = s_107e4d59e[0x113];
    v4[3] = s_107e4d59e[0x114];
    v4[4] = s_107e4d59e[0x115];
    v4[5] = s_107e4d59e[0x116];
    v4[6] = s_107e4d59e[0x117];
    v4[7] = s_107e4d59e[0x118];
    v4[8] = s_107e4d59e[0x119];
    v4[9] = s_107e4d59e[0x11a];
    v4[10] = s_107e4d59e[0x11b];
    v4[0xb] = s_107e4d59e[0x11c];
    v4[0xc] = s_107e4d59e[0x11d];
    v4[0xd] = s_107e4d59e[0x11e];
    v4[0xe] = s_107e4d59e[0x11f];
    *((v105 as i64 + v106) as *mut [u8; 16]) = v4._0_16_;
    *(&mut (*((v105 as i64 + v106) as *mut [u8; 16]))[0xf] as *mut u64) = CONCAT71(s_107e4d59e._289_7_,s_107e4d59e[0x120]);
    v41 = v106 + 0x17;
    v106 = v41; // branch-flip
    if v73 <= v24 - v41 {
      v59 = v105;
      v51 = v24;
      if v73 != 0 {
        /* kuna: unstructured goto to label_1028d2da8 */ panic!("kuna: unstructured goto to label_1028d2da8");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v41,v73,1,1);
      v41 = v106;
// label_1028d2da8:
      v59 = v105;
      v51 = v24;
      memcpy((v105 as i64 + v41) as *mut (),v72,v73);
    }
    v106 = v41 + v73;
    if ((v51 - v106) as u64) < 0x19 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v106,0x19,1,1);
      v59 = v105;
      v51 = v24;
    }
    v1 = (v59 as i64 + v106) as *mut u8;
    *(v1 as *mut u64) = s_107e4d59e._296_8_;
    *(&mut v1[8] as *mut u64) = CONCAT71(s_107e4d59e._305_7_,s_107e4d59e[0x130]);
    v5[7] = s_107e4d59e[0x138];
    v5[8] = s_107e4d59e[0x139];
    v5[9] = s_107e4d59e[0x13a];
    v5[10] = s_107e4d59e[0x13b];
    v5[0xb] = s_107e4d59e[0x13c];
    v5[0xc] = s_107e4d59e[0x13d];
    v5[0xd] = s_107e4d59e[0x13e];
    v5[0xe] = s_107e4d59e[0x13f];
    v5[0xf] = s_107e4d59e[0x140];
    v5[0] = s_107e4d59e[0x131];
    v5[1] = s_107e4d59e[0x132];
    v5[2] = s_107e4d59e[0x133];
    v5[3] = s_107e4d59e[0x134];
    v5[4] = s_107e4d59e[0x135];
    v5[5] = s_107e4d59e[0x136];
    v5[6] = s_107e4d59e[0x137];
    *(&mut v1[9] as *mut [u8; 16]) = v5._0_16_;
    v41 = v106 + 0x19;
    v106 = v41;
    if ((v51 - v41) as u64) <= 0x11 {
      /* kuna: unstructured goto to label_1028d2dfc */ panic!("kuna: unstructured goto to label_1028d2dfc");
    }
  }
  else {
// label_1028d2dfc:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v41,0x12,1,1);
    v41 = v106;
    v59 = v105;
  }
  v59 = (v59 as i64 + v41) as *mut u8;
  *(v59 as *mut [u8; 16]) = s_107e4d59e._321_16_;
  v59[0x10] = b'>';
  v59[0x11] = b'\n';
  v41 += 0x12;
  v106 = v41; // branch-flip
  if v83 <= v24 - v41 {
    v51 = v24;
    if v83 != 0 {
      /* kuna: unstructured goto to label_1028d2b5c */ panic!("kuna: unstructured goto to label_1028d2b5c");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v41,v83,1,1);
    v41 = v106;
// label_1028d2b5c:
    v51 = v24;
    memcpy((v105 as i64 + v41) as *mut (),v82,v83);
  }
  v106 = v41 + v83;
  if ((v51 - v106) as u64) < 0x2c {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v106,0x2c,1,1);
    v51 = v24;
  }
  v59 = (v105 as i64 + v106) as *mut u8;
  v6[0xc] = s_107e4d59e[0x16f];
  v6[0xd] = s_107e4d59e[0x170];
  v6[0xe] = s_107e4d59e[0x171];
  v6[0xf] = s_107e4d59e[0x172];
  v6[0] = s_107e4d59e[0x163];
  v6[1] = s_107e4d59e[0x164];
  v6[2] = s_107e4d59e[0x165];
  v6[3] = s_107e4d59e[0x166];
  v6[4] = s_107e4d59e[0x167];
  v6[5] = s_107e4d59e[0x168];
  v6[6] = s_107e4d59e[0x169];
  v6[7] = s_107e4d59e[0x16a];
  v6[8] = s_107e4d59e[0x16b];
  v6[9] = s_107e4d59e[0x16c];
  v6[10] = s_107e4d59e[0x16d];
  v6[0xb] = s_107e4d59e[0x16e];
  *(v59 as *mut u64) = s_107e4d59e._339_8_;
  *(&mut v59[8] as *mut u64) = s_107e4d59e._347_8_;
  *(&mut v59[0x10] as *mut [u8; 16]) = v6._0_16_;
  v7[4] = s_107e4d59e[0x173];
  v7[5] = s_107e4d59e[0x174];
  v7[6] = s_107e4d59e[0x175];
  v7[7] = s_107e4d59e[0x176];
  v7[8] = s_107e4d59e[0x177];
  v7[9] = s_107e4d59e[0x178];
  v7[10] = s_107e4d59e[0x179];
  v7[0xb] = s_107e4d59e[0x17a];
  v7[0xc] = s_107e4d59e[0x17b];
  v7[0xd] = s_107e4d59e[0x17c];
  v7[0xe] = s_107e4d59e[0x17d];
  v7[0xf] = s_107e4d59e[0x17e];
  v7[0] = s_107e4d59e[0x16f];
  v7[1] = s_107e4d59e[0x170];
  v7[2] = s_107e4d59e[0x171];
  v7[3] = s_107e4d59e[0x172];
  *(&mut v59[0x1c] as *mut [u8; 16]) = v7._0_16_;
  v41 = v106 + 0x2c;
  v106 = v41; // branch-flip
  if v54 <= v51 - v41 {
    v59 = v105;
    if v54 == 0 {
      /* kuna: unstructured goto to label_1028d2bcc */ panic!("kuna: unstructured goto to label_1028d2bcc");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v41,v54,1,1);
    v41 = v106;
    v51 = v24;
  }
  v59 = v105;
  memcpy((v105 as i64 + v41) as *mut (),v39,v54);
// label_1028d2bcc:
  v106 = v41 + v54;
  v54 = v106;
  if ((v51 - v106) as u64) < 0xa1 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v24,v106,0xa1,1,1);
    v54 = v106;
    v59 = v105;
  }
  v59 = (v59 as i64 + v54) as *mut u8;
  *(&mut v59[0x60] as *mut u64) = s_107e4d59e._479_8_;
  *(&mut v59[0x68] as *mut u64) = s_107e4d59e._487_8_;
  *(&mut v59[0x70] as *mut u64) = s_107e4d59e._495_8_;
  *(&mut v59[0x78] as *mut u64) = s_107e4d59e._503_8_;
  *(&mut v59[0x80] as *mut u64) = s_107e4d59e._511_8_;
  *(&mut v59[0x88] as *mut u64) = s_107e4d59e._519_8_;
  *(&mut v59[0x90] as *mut u64) = s_107e4d59e._527_8_;
  *(&mut v59[0x98] as *mut u64) = s_107e4d59e._535_8_;
  *(&mut v59[0x20] as *mut u64) = s_107e4d59e._415_8_;
  *(&mut v59[0x28] as *mut u64) = s_107e4d59e._423_8_;
  *(&mut v59[0x30] as *mut u64) = s_107e4d59e._431_8_;
  *(&mut v59[0x38] as *mut u64) = s_107e4d59e._439_8_;
  *(&mut v59[0x40] as *mut u64) = s_107e4d59e._447_8_;
  *(&mut v59[0x48] as *mut u64) = s_107e4d59e._455_8_;
  *(&mut v59[0x50] as *mut u64) = s_107e4d59e._463_8_;
  *(&mut v59[0x58] as *mut u64) = s_107e4d59e._471_8_;
  *(v59 as *mut u64) = s_107e4d59e._383_8_;
  *(&mut v59[8] as *mut u64) = s_107e4d59e._391_8_;
  *(&mut v59[0x10] as *mut [u8; 16]) = s_107e4d59e._399_16_;
  v59[0xa0] = b'\n';
  *(a0[1] as *mut u64) = v54 + 0xa1;
  v8._8_8_ = v105 as u64;
  v8._0_8_ = v24;
  *a0 = v8._0_16_;
  if v50 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v50,1);
  }
  if v21 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v21,1);
  }
  if v81 != 0 {
    v55 = (v80 + 0x10) as *mut u64;
    v50 = v81;
    loop {
      if 2 <= (v55[-2] as u64) {
        (**((v55[-1] + 0x20) as *mut *mut *const ()))(v55[2],*v55,v55[1]);
      }
      v55 = &mut v55[8];
      v50 -= 1;
      if !(v50 != 0) {
        break;
      }
    }
  }
  if v19 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v19 << 6,8);
  }
  v63 = v75;
  if v76 != 0 {
    v43 = &mut v75[8];
    v50 = v76;
    loop {
      if *(&mut v43[-8] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v43 as *mut i64),*(&mut v43[-8] as *mut i64),1);
      }
      v43 = &mut v43[0x28];
      v50 -= 1;
      if !(v50 != 0) {
        break;
      }
    }
  }
  if v18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v18 * 0x28,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v17);
  if v16 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v16,1);
  return;
}
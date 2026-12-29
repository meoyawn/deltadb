// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1028c82c0
// Symbol: __RNvNtCs8IpwkmZUuEM_11thread_view7summary18summarize_snapshot
// Demangled: thread_view::summary::summarize_snapshot

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view7summary18summarize_snapshot(mut a0: *mut u64, mut a1: u64, mut a2: *mut i64, mut a3: *mut i64, mut a4: *mut *const (), mut a5: i64, mut a6: u64, mut a7: *mut i64)
{
  let mut v1: *mut *const (); // x21 | x27
  let mut v2: *mut u8; // x8
  let mut v3: i64; // x9
  let mut v4: u8; // stack - 0x6ff4 | w26 | w8 | w9
  let mut v5: u8; // stack - 0x6fd4 | w10 | w19 | w9
  let mut v6: [u8; 16]; // q0 | q2 | stack - 0x3820
  let mut v7: [u8; 16]; // q0 | q1 | q3 | stack - 0x138 | stack - 0x3830 | x1:x0
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x1c0 | stack - 0x6ea0 | stack - 0xf8 | stack - 0xff
  let mut v9: [u8; 16]; // q0 | q1 | stack - 0x1b8 | stack - 0x6e90 | stack - 0xe8 | stack - 0xf0
  let mut v10: u64; // stack - 0x1e8 | stack - 0x6f80 | stack - 0x6fb0 | stack - 0x6fd0 | stack - 0x78 | x0 | x2 | x8 | x9
  let mut v11: *mut i64; // stack - 0x230 | stack - 0x6f48 | x11 | x8 | x9
  let mut v12: *mut u64; // stack - 0x1e0 | stack - 0x6f50 | x11 | x8 | x9
  let mut v13: u64; // stack - 0x1d8 | stack - 0x6f68 | x0 | x8
  let mut v14: *mut i64; // q0 | stack - 0x168 | stack - 0x6ff0 | stack - 0xa0 | x8
  let mut v15: u8; // w26
  let mut v16: u64; // d0 | stack - 0x6e38 | x8
  let mut v17: u64; // stack - 0x3838 | x22 | x23 | x24
  let mut v18: *mut i64; // stack - 0x238 | x20
  let mut v19: i64; // stack - 0x6ed8 | stack - 0x6ef0 | x10 | x21 | x8 | x9
  let mut v20: i64; // stack - 0x6fa8 | stack - 0x90 | x19 | x22 | x23 | x8 | x9
  let mut v21: u64; // q0 | stack - 0x128 | stack - 0x1f0 | stack - 0x6f40 | x0 | x8
  let mut v22: *mut u64; // q0 | stack - 0x118 | stack - 0x1e0 | stack - 0x6eb8 | stack - 0x6f50 | x11 | x8 | x9
  let mut v23: *mut u64; // q0 | stack - 0x118 | stack - 0x1e0 | stack - 0x6eb8 | stack - 0x6f50 | x11 | x8 | x9
  let mut v24: u64; // d0 | stack - 0x120 | stack - 0x1e8 | stack - 0x6ec0 | stack - 0x6fb0 | w8 | w9 | x8
  let mut v25: [u8; 16]; // d0 | q0 | stack - 0x158 | stack - 0x160 | stack - 0x220 | stack - 0x228 | stack - 0x6ef0 | stack - 0x6fa0 | stack - 0x90 | x10 | x13 | x8 | x9
  let mut v26: bool; // cy | tmpcy | tmpzr | zr
  let mut v27: bool; // cy | tmpcy | tmpzr | w0 | w19 | w20 | w25 | w26 | zr
  let mut v28: u32; // w0
  let mut v29: u64; // stack - 0x1d8 | stack - 0x1f0 | stack - 0x6f40 | stack - 0x6f68 | x0 | x8
  let mut v30: *mut i64; // stack - 0x218 | stack - 0x238 | stack - 0x6f90 | stack - 0x6fe8 | x0 | x1 | x14 | x19 | x2 | x20 | x8
  let mut v31: i64; // q1 | stack - 0x37f8 | stack - 0x3808 | x0 | x10 | x8 | x9
  let mut v32: i64; // x1
  let mut v33: u64; // x1
  let mut v34: u64; // stack - 0x200 | stack - 0x6f28 | stack - 0x6f80 | stack - 0x6fd0 | stack - 0x78 | x1 | x2 | x8 | x9
  let mut v35: *mut *const (); // stack - 0x6f70 | stack - 0x6fc8 | stack - 0x88 | x1 | x10 | x21 | x4 | x8
  let mut v36: u32; // w0 | w8
  let mut v37: i64; // stack - 0x6ed0 | stack - 0x6fe0 | x10 | x11 | x19 | x20 | x8
  let mut v38: *mut u64; // x8 | x9
  let mut v39: i64; // stack - 0x158 | stack - 0x220 | stack - 0x3808 | stack - 0x6ec8 | stack - 0x6fa0 | x10 | x13 | x15 | x20 | x22 | x27 | x8 | x9
  let mut v40: i64; // stack - 0x3808 | x10 | x13 | x14 | x8 | x9
  let mut v41: u8; // stack - 0x6ec0 | stack - 0x6fd4 | w10 | w19 | w9
  let mut v42: i64; // x9
  let mut v43: *mut i64; // q0 | stack - 0x168 | stack - 0x238 | stack - 0x6f08 | stack - 0x6ff0 | stack - 0x7008 | stack - 0xa0 | x11 | x20 | x23 | x24 | x26 | x8 | x9
  let mut v44: *mut i64; // stack - 0x230 | stack - 0x6f38 | stack - 0x6f48 | x11 | x2 | x3 | x4 | x8 | x9
  let mut v45: *mut u64; // stack - 0x1e0 | stack - 0x1f8 | stack - 0x6f18 | stack - 0x6f50 | x11 | x2 | x8 | x9
  let mut v46: *mut u64; // stack - 0x208 | stack - 0x6f20 | x10 | x20 | x25 | x8 | x9
  let mut v47: *mut i64; // x11
  let mut v48: *mut i64; // q0 | stack - 0x168 | stack - 0x238 | stack - 0x6f08 | stack - 0x6f38 | stack - 0x6f78 | stack - 0x6fc0 | stack - 0x6ff0 | stack - 0x7008 | stack - 0x80 | stack - 0xa0 | x10 | x11 | x19 | x2 | x20 | x23 | x24 | x26 | x3 | x4 | x8 | x9
  let mut v49: u64; // stack - 0x210 | stack - 0x3818 | stack - 0x6f10 | x10 | x19 | x20 | x25 | x28
  let mut v50: u64; // x19 | x21 | x23 | x8
  let mut v51: i64; // stack - 0x6ec8 | stack - 0x6f90 | stack - 0x6f98 | stack - 0x6fb8 | stack - 0x90 | x1 | x10 | x19 | x20 | x22 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v52: i64; // stack - 0x6ec8 | stack - 0x6ed8 | stack - 0x6ef0 | x1 | x10 | x19 | x20 | x21 | x22 | x23 | x24 | x26 | x8 | x9
  let mut v53: u8; // w23
  let mut v54: u64; // stack - 0x6ee8 | x0 | x1 | x10 | x11 | x20 | x23 | x25 | x28 | x8
  let mut v55: i64; // stack - 0x6ec8 | stack - 0x6ed0 | x10 | x19 | x20 | x22 | x23 | x24 | x25 | x8
  let mut v56: u64; // stack - 0x3820 | stack - 0x3828 | stack - 0x3838 | stack - 0x6ee8 | x10 | x11 | x15 | x16 | x20 | x21 | x23 | x28 | x8 | x9
  let mut v57: *mut i64; // x24 | x26 | x9
  let mut v58: u64; // stack - 0x3838 | x24
  let mut v59: u8; // w20 | w26 | w28 | w9
  let mut v60: *mut i64; // q0 | stack - 0x168 | stack - 0x238 | stack - 0x6f08 | stack - 0x6ff0 | stack - 0x7008 | stack - 0xa0 | x11 | x19 | x20 | x23 | x24 | x26 | x8 | x9
  let mut v61: u64; // stack - 0x210 | stack - 0x3820 | stack - 0x3828 | stack - 0x3838 | stack - 0x6e28 | stack - 0x6ee0 | stack - 0x6f10 | stack - 0x6f58 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x23 | x25 | x28 | x8 | x9
  let mut v62: *mut i32; // d1 | stack - 0x3800 | x8 | x9
  let mut v63: *mut i64; // stack - 0x238 | stack - 0x6ff0 | stack - 0x7008 | x20 | x8
  let mut v64: *mut i64; // q0 | stack - 0x168 | stack - 0x238 | stack - 0x6f08 | stack - 0x6ff0 | stack - 0x7008 | stack - 0xa0 | x11 | x20 | x23 | x8
  let mut v65: u64; // stack - 0x6f80 | stack - 0x6fd0 | stack - 0x78 | x0 | x2 | x8 | x9
  let mut v66: *mut *const (); // stack - 0x6f70 | stack - 0x6fc8 | stack - 0x88 | x1 | x10 | x4 | x8 | x9
  let mut v67: *mut i64; // stack - 0x6f78 | stack - 0x6fc0 | stack - 0x80 | x10 | x11 | x2 | x3 | x8
  let mut v68: i64; // stack - 0x6f90 | stack - 0x6f98 | stack - 0x6fb8 | stack - 0x90 | x10 | x19 | x20 | x22 | x8 | x9
  let mut v69: i64; // stack - 0x6fa8 | stack - 0x90 | x19 | x22 | x23
  let mut v70: i64; // stack - 0x158 | stack - 0x220 | stack - 0x6fa0 | x12 | x8
  let mut v71: i64; // stack - 0x6f90 | stack - 0x6f98 | stack - 0x6fb8 | stack - 0x90 | x10 | x20 | x22 | x8 | x9
  let mut v72: i64; // stack - 0x6f90 | stack - 0x6f98 | stack - 0x6fb8 | stack - 0x90 | x10 | x19 | x20 | x22 | x8 | x9
  let mut v73: i64; // stack - 0x6f88 | x1 | x19 | x22 | x9
  let mut v74: u64; // stack - 0x6f80 | stack - 0x6fd0 | stack - 0x78 | x0 | x2 | x8 | x9
  let mut v75: *mut i64; // stack - 0x6f78 | stack - 0x6fc0 | stack - 0x80 | x10 | x11 | x2 | x3 | x8
  let mut v76: *mut *const (); // stack - 0x6f70 | stack - 0x6fc8 | stack - 0x88 | x1 | x10 | x4 | x8 | x9
  let mut v77: i64; // stack - 0x6f60 | x0 | x22 | x8
  let mut v78: u64; // stack - 0x6f58 | x8 | x9
  let mut v79: *mut i64; // q0 | stack - 0x168 | stack - 0x238 | stack - 0x6f08 | stack - 0x6ff0 | stack - 0x7008 | stack - 0xa0 | x11 | x20 | x23 | x24 | x26 | x8 | x9
  let mut v80: *mut i32; // stack - 0x6ef8 | x10 | x8
  let mut v81: u64; // stack - 0x160 | stack - 0x228 | stack - 0x6ef0 | x10 | x13 | x8 | x9
  let mut v82: u64; // stack - 0x6ee8 | x10 | x11 | x20 | x23 | x28 | x8
  let mut v83: u64; // stack - 0x6ee0 | x10 | x11 | x8 | x9
  let mut v84: i64; // stack - 0x6ed0 | x10 | x19 | x20 | x8 | x9
  let mut v85: i64; // stack - 0x6ec8 | x19 | x20 | x22 | x26 | x27 | x8
  let mut v86: u64; // d0 | stack - 0x120 | stack - 0x1e8 | stack - 0x6ec0 | stack - 0x6fb0 | w19 | w8 | x8
  let mut v87: u64; // d1 | stack - 0x110 | stack - 0x1d8 | stack - 0x6eb0 | stack - 0x6f68 | x0 | x8
  let mut v88: *mut i64; // d0 | q1 | stack - 0x108 | stack - 0x1d0 | stack - 0x6ea8
  let mut v89: u64; // d0 | stack - 0x6e80 | stack - 0xe0
  let mut v90: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x6e78 | stack - 0xd8
  let mut v91: i64; // d1 | q0 | stack - 0x198 | stack - 0x6e70 | stack - 0xd0 | x8 | x9
  let mut v92: i64; // d0 | q1 | stack - 0x190 | stack - 0x6e68 | stack - 0xc8 | x8 | x9
  let mut v93: u8; // stack - 0x6e60 | stack - 0xc0 | w8 | w9
  let mut v94: [u8; 7]; // stack - 0x6e5f | stack - 0xbf
  let mut v95: u8; // stack - 0x6e58 | stack - 0xb8
  let mut v96: [u8; 7]; // stack - 0x6e57 | stack - 0xb7
  let mut v97: u8; // stack - 0x6e50 | stack - 0xb0
  let mut v98: i32; // stack - 0x6e4f | stack - 0xaf | w12 | w13
  let mut v99: [u8; 3]; // stack - 0x6e4b | stack - 0xab
  let mut v100: u64; // d0 | q1 | stack - 0x170 | stack - 0x6e48 | stack - 0xa8 | w8
  let mut v101: u64; // q0 | stack - 0x6e30 | x8
  let mut v102: u64; // stack - 0x6e28 | x1 | x8
  let mut v103: u64; // stack - 0x6060
  let mut v104: [u8; 16]; // q1 | q3 | stack - 0x3820 | stack - 0x3828 | stack - 0x3830 | x1 | x10 | x11 | x15 | x16 | x8 | x9
  let mut v105: [u8; 16]; // q2 | q4 | stack - 0x3818 | stack - 0x3820 | stack - 0x3828 | x1 | x10 | x11 | x12 | x15 | x16 | x20 | x8 | x9
  let mut v106: [u8; 16]; // q0 | stack - 0x3808 | stack - 0x3810 | x10 | x13
  let mut v107: [u8; 16]; // q1 | stack - 0x3800 | x8
  let mut v108: [u8; 16]; // q2 | stack - 0x37e8 | stack - 0x37f0 | x10 | x11 | x8
  let mut v109: [u8; 16]; // q3 | stack - 0x37d8 | stack - 0x37e0 | w10 | w8 | w9
  let mut v110: *mut i64; // stack - 0x230 | stack - 0x6f48 | x11 | x8 | x9
  let mut v111: u64; // stack - 0x228 | stack - 0x6ef0 | x10 | x8 | x9
  let mut v112: i64; // stack - 0x158 | stack - 0x220 | stack - 0x6fa0 | x8
  let mut v113: *mut i64; // stack - 0x218 | stack - 0x6f90 | x14 | x8
  let mut v114: u64; // stack - 0x210 | stack - 0x6f10 | x10 | x19 | x25 | x28
  let mut v115: *mut u64; // stack - 0x208 | stack - 0x6f20 | x8 | x9
  let mut v116: u64; // stack - 0x200 | stack - 0x6f28 | x1 | x8
  let mut v117: *mut u64; // stack - 0x1f8 | stack - 0x6f18 | x2 | x8 | x9
  let mut v118: u64; // stack - 0x1f0 | stack - 0x6f40 | x0 | x8
  let mut v119: u64; // stack - 0x1e8 | stack - 0x6fb0 | x8
  let mut v120: *mut u64; // stack - 0x1e0 | stack - 0x1f8 | stack - 0x6f18 | stack - 0x6f50 | x11 | x2 | x8 | x9
  let mut v121: u64; // stack - 0x1d8 | stack - 0x1f0 | stack - 0x6f40 | stack - 0x6f68 | x0 | x8
  let mut v122: *mut i64; // d0 | stack - 0x1d0
  let mut v123: u64; // q0 | stack - 0x100 | stack - 0x1c8
  let mut v124: u64; // d0 | stack - 0x1c0
  let mut v125: u64; // q0 | stack - 0x1b8
  let mut v126: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0xe8
  let mut v127: u64; // d0 | stack - 0x1a0
  let mut v128: i64; // q0 | stack - 0x198
  let mut v129: i64; // d0 | stack - 0x190
  let mut v130: u64; // q0 | stack - 0x188 | stack - 0xc0
  let mut v131: u64; // d0 | stack - 0x180 | stack - 0xb8
  let mut v132: u64; // q0 | stack - 0x178 | stack - 0xb0
  let mut v133: u64; // d0 | stack - 0x170
  let mut v134: *mut i64; // q0 | stack - 0x168 | stack - 0x6ff0 | stack - 0xa0 | x8
  let mut v135: *mut i64; // d0 | stack - 0x150 | stack - 0x218 | stack - 0x6f90 | stack - 0x80 | x11 | x14 | x8
  let mut v136: u64; // q0 | stack - 0x148 | stack - 0x210 | stack - 0x6f10 | x10 | x19 | x25 | x28 | x8 | x9
  let mut v137: *mut u64; // stack - 0x140 | stack - 0x208 | stack - 0x6f20 | x8 | x9
  let mut v138: u64; // stack - 0x138 | stack - 0x200 | stack - 0x6f28 | x1 | x8
  let mut v139: *mut u64; // d0 | stack - 0x130 | stack - 0x1f8 | stack - 0x6f18 | x2 | x8 | x9
  let mut v140: u64; // d0 | d1 | stack - 0x110 | stack - 0x1d8 | stack - 0x6eb0 | stack - 0x6f68 | x0 | x8
  let mut v141: *mut i64; // d0 | q0 | q1 | stack - 0x108 | stack - 0x168 | stack - 0x1d0 | stack - 0x238 | stack - 0x6ea8 | stack - 0x6f08 | stack - 0x6ff0 | stack - 0x7008 | stack - 0xa0 | x11 | x20 | x23 | x8
  let mut v142: u8; // stack - 0x100
  let mut v143: [u8; 7]; // stack - 0xff
  let mut v144: u64; // d0 | stack - 0x1c0 | stack - 0xf8
  let mut v145: u64; // q0 | stack - 0x1b8 | stack - 0xf0
  let mut v146: u64; // stack - 0xe8
  let mut v147: u64; // d0 | stack - 0x6e80 | stack - 0xe0
  let mut v148: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x6e78 | stack - 0xd8
  let mut v149: i64; // d1 | q0 | stack - 0x198 | stack - 0x6e70 | stack - 0xd0 | x9
  let mut v150: i64; // d0 | q1 | stack - 0x190 | stack - 0x6e68 | stack - 0xc8 | x9
  let mut v151: u8; // stack - 0x6e60 | stack - 0xc0 | w9
  let mut v152: [u8; 7]; // stack - 0x6e5f | stack - 0xbf
  let mut v153: u8; // stack - 0x6e58 | stack - 0xb8
  let mut v154: [u8; 7]; // stack - 0x6e57 | stack - 0xb7
  let mut v155: u8; // stack - 0x6e50 | stack - 0xb0
  let mut v156: i32; // stack - 0x6e4f | stack - 0xaf | w13
  let mut v157: [u8; 3]; // stack - 0x6e4b | stack - 0xab
  let mut v158: u64; // d0 | q1 | stack - 0x170 | stack - 0x6e48 | stack - 0xa8 | w9
  let mut v159: *mut i64; // q0 | stack - 0x168 | stack - 0x6ff0 | stack - 0xa0 | x26 | x8
  let mut v160: *mut *const (); // stack - 0x88 | x10
  let mut v161: *mut i64; // stack - 0x80 | x11 | x8
  let mut v162: u64; // stack - 0x78 | x8
  
  v103 = 0;
  v19 = 0;
  v84 = 8;
  v85 = 0;
  v52 = *a7;
  v37 = a7[1];
  v86 = CONCAT71(v86._1_7_,0xff);
  v1 = &mut a4[a5 * 0x20];
  v48 = a3;
  v35 = a4;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17items_from_offset(&mut v16,a1,a2);
  v34 = 0x3600;
  memcpy(&mut v17,&mut v16,0x3600);
  v4 = *((a7 as i64 + 0x11) as *mut u8);
  v5 = *(&mut a7[2] as *mut u8);
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v18,&mut v17);
  if v111 != 0xffffffffffffffff {
    v59 = 0;
    v27 = 0;
    v51 = 0;
    v82 = 0;
    v83 = 0;
    v37 = v52 + v37 * 0x28;
    v61 = 0xffffffffffffffff;
    v73 = v32;
    v68 = v42;
    v79 = v47;
// label_1028c83a4:
    v55 = v52;
    v74 = v34;
    v75 = v48;
    v76 = v35;
    v81 = v111;
// label_1028c8410:
    v13 = v121;
    v12 = v120;
    v10 = v119;
    v29 = v118;
    v45 = v117;
    v34 = v116;
    v46 = v115;
    v49 = v114;
    v30 = v113;
    v39 = v112;
    v11 = v110;
    v48 = v18;
    if v18 < a3 {
      v70 = v112;
      v43 = v79;
// label_1028c84e4:
      if v51 as i32 != 0 {
        /* kuna: unstructured goto to label_1028c8528 */ panic!("kuna: unstructured goto to label_1028c8528");
      }
      if a4 != v1 {
        loop {
          v7._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(*(&mut a4[0x10] as *mut u64),*(&mut a4[0x18] as *mut u64));
          v73 = SUB168(v7._0_16_,8);
          v77 = SUB168(v7._0_16_,0);
          if v73 != 0 {
            v57 = *(a4 as *mut *mut i64);
            if v77 != 0 {
              /* kuna: unstructured goto to label_1028c8520 */ panic!("kuna: unstructured goto to label_1028c8520");
            }
            v51 = v73;
          }
          v73 = v51;
          a4 = &mut a4[0x20];
          v51 = v73;
          if a4 == v1 {
            v77 = 0;
            /* kuna: unstructured goto to label_1028c859c */ panic!("kuna: unstructured goto to label_1028c859c");
          }
        }
      }
      v77 = 0;
      a4 = v1;
      /* kuna: unstructured goto to label_1028c859c */ panic!("kuna: unstructured goto to label_1028c859c");
    }
    v52 = 2;
    if 2 <= v81 {
      v52 = v81 - 2;
    }
    if v52 != 2 { // branch-flip
      if v52 != 1 { // branch-flip
        if ((v52 == 0 && (v115 != 0x2 as *mut u64)) && (v120 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v121,v120 as i64 * 0x15,1); // crossjump-dupe
        }
      }
      else if v117 != core::ptr::null_mut__ {
        v121 = v118;
        v120 = v117;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v121,v120 as i64 * 0x15,1);
      }
    }
    else if 2 <= v114 {
      (*(v115[4] as *mut *const ()))(v118,v116);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v17);
    v60 = v79;
    if v51 as i32 == 0 {
      /* kuna: unstructured goto to label_1028c9170 */ panic!("kuna: unstructured goto to label_1028c9170");
    }
    /* kuna: unstructured goto to label_1028c9404 */ panic!("kuna: unstructured goto to label_1028c9404");
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v17);
  v82 = 0;
  v83 = 0;
  v59 = 0;
  v61 = 0xffffffffffffffff;
// label_1028c9170:
  if a4 != v1 { // branch-flip
    loop {
      v7._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(*(&mut a4[0x10] as *mut u64),*(&mut a4[0x18] as *mut u64));
      v52 = SUB168(v7._0_16_,8);
      v48 = v60;
      if v52 != 0 && SUB168(v7._0_16_,0) != 0 {
        v51 = v85;
        v48 = *(a4 as *mut *mut i64);
        v4 = (v60 != v48) | v59 ^ 1;
        v37 = 0x19;
        if v4 == 0 {
          v37 = 2;
        }
        v27 = CARRY8(v83,v37 + v52);
        v83 += v37 + v52;
        if v27 {
          v83 = 0xffffffffffffffff;
        }
        if v85 == v19 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
        }
        v46 = (v84 + v51 * 0x68) as *mut u64;
        v82 = 1;
        *v46 = 1;
        v46[1] = SUB168(v7._0_16_,0);
        v46[2] = v52;
        v46[4] = 0xffffffffffffffff;
        v46[7] = 0x107dc1944 as u64;
        v46[8] = 4;
        v46[9] = 0;
        v46[0xb] = v48 as u64;
        *(&mut v46[0xc] as *mut u8) = v4;
        v85 = v51 + 1;
        v59 = 1;
        v54 = v82;
        if a6 < v83 {
          break;
        }
      }
      a4 = &mut a4[0x20];
      v54 = v82;
      v60 = v48;
      if !(a4 != v1) {
        break;
      }
    }
  }
  else {
// label_1028c94d0:
    v54 = v82;
  }
// label_1028c94d8:
  if v61 == 2 {
    (**((v68 + 0x20) as *mut *mut *const ()))(v65,v66,v67);
  }
// label_1028c9568:
  v51 = v85;
  v37 = v84;
  v53 = v54 as u8;
  v16 = 0;
  v101 = 1;
  v102 = 0;
  v52 = v19;
  if v85 != 0 {
    v61 = 0;
    v55 = v84;
    v39 = v85;
    loop {
      v31 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(v55);
      v52 = v19;
      v61 = v31 + v61;
      v55 += 0x68;
      v39 -= 1;
      if !(v39 != 0) {
        break;
      }
    }
    if v61 <= a6 { // branch-flip
      v55 = 0;
      v51 *= 0x68;
      loop {
        v56 = *((v37 + v55) as *mut u64);
        if v56 == 0xffffffffffffffff {
          if v51 + -0x68 != v55 {
            v46 = (v37 + v55 + 0x90) as *mut u64;
            v61 = ((v51 - v55) - 0x68) as u64 / 0x68;
            loop {
              if (2 <= (v46[-5] as u64) && (v46[-4] != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[-3],v46[-4],1);
              }
              if 1 <= (v46[-1] as i64) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v46,v46[-1],1);
              }
              v46 = &mut v46[0xd];
              v61 -= 1;
              if !(v61 != 0) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_1028c96ac */ panic!("kuna: unstructured goto to label_1028c96ac");
        }
        v39 = v37 + v55;
        v106._0_16_ = *((v39 + 0x28) as *mut [u8; 16]);
        v107._0_16_ = *((v39 + 0x38) as *mut [u8; 16]);
        v108._0_16_ = *((v39 + 0x48) as *mut [u8; 16]);
        v7._0_16_ = *((v39 + 8) as *mut [u8; 16]);
        v105._0_16_ = *((v39 + 0x18) as *mut [u8; 16]);
        if v107._8_8_ != 5 { // branch-flip
          if v107._8_8_ != 4 { // branch-flip
            v31 = 0;
          }
          else {
            v31 = 0;
            if *(v107._0_8_ as *mut i32) == 0x72657355 {
              v31 = 0x17;
            }
          }
        }
        else {
          v31 = 0;
          if *(v107._0_8_ as *mut i32) == 0x6e656741 && *((v107._0_8_ + 4) as *mut u8) == b't' {
            v31 = 0x18;
          }
        }
        v109[8] = *((v39 + 0x60) as *mut u64) as u8;
        v49 = v105._8_8_;
        if v105._8_8_ != 0xffffffffffffffff {
          v31 = v106._8_8_;
        }
        if v109[8] == b'\0' {
          v31 = 0;
        }
        v104._0_8_ = SUB168(v7._0_16_,0);
        v104._8_8_ = SUB168(v7._0_16_,8);
        if v108._0_8_ != 0 {
          if v56 != 0 { // branch-flip
            if v56 != 1 { // branch-flip
              v61 = v105._0_8_;
            }
            else {
              v61 = v104._8_8_;
            }
          }
          else {
            v61 = 0;
            if (v104._0_8_ as u64) <= v104._8_8_ {
              v61 = v104._8_8_ - v104._0_8_;
            }
          }
          v40 = 2;
          if v61 != 0 {
            v40 = 3;
          }
          v31 = v108._8_8_ + v31 + v40 + 1;
        }
        if v56 != 2 { // branch-flip
          if v56 != 1 {
            v27 = (v104._0_8_ as u64) <= v104._8_8_;
            v61 = v104._8_8_ - v104._0_8_;
            v104._8_8_ = 0;
            if v27 {
              v104._8_8_ = v61;
            }
          }
        }
        else {
          v104._8_8_ = v105._0_8_;
        }
        v31 += v104._8_8_;
        v17 = v56;
        v104._0_16_ = v7._0_16_;
        v109._0_16_ = *((v39 + 0x58) as *mut [u8; 16]);
        if __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection16append_prefix_to(&mut v17,&mut v16,v31 + 2) & 1 == 0 {
          /* kuna: unstructured goto to label_1028c9fc8 */ panic!("kuna: unstructured goto to label_1028c9fc8");
        }
        if 2 <= v56 {
          if v104._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104._8_8_,v104._0_8_,1);
            v49 = v105._8_8_;
          }
        }
        if (v49 != 0xffffffffffffffff && (v49 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106._0_8_,v49,1);
        }
        v55 += 0x68;
        if !(v51 - v55 != 0) {
          break;
        }
      }
    }
    else {
      v61 = a6 - v83;
      if a6 < v83 {
        v55 = 0;
        v49 = 0;
        if 0x2c <= a6 {
          v49 = 0x2c;
        }
        v51 *= 0x68;
        v39 = 0;
        if 0x2c <= a6 {
          v39 = -0x2c;
        }
        loop {
          v61 = *((v37 + v55) as *mut u64);
          if v61 == 0xffffffffffffffff {
// label_1028c9ea8:
            if v51 + -0x68 != v55 {
              v46 = (v37 + v55 + 0x90) as *mut u64;
              v61 = ((v51 - v55) - 0x68) as u64 / 0x68;
              loop {
                if (2 <= (v46[-5] as u64) && (v46[-4] != 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[-3],v46[-4],1);
                }
                if 1 <= (v46[-1] as i64) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v46,v46[-1],1);
                }
                v46 = &mut v46[0xd];
                v61 -= 1;
                if !(v61 != 0) {
                  break;
                }
              }
            }
            break;
          }
          v31 = v37 + v55;
          v104._0_16_ = *((v31 + 8) as *mut [u8; 16]);
          v105._0_16_ = *((v31 + 0x18) as *mut [u8; 16]);
          v106._0_16_ = *((v31 + 0x28) as *mut [u8; 16]);
          v107._0_16_ = *((v31 + 0x38) as *mut [u8; 16]);
          v108._0_16_ = *((v31 + 0x48) as *mut [u8; 16]);
          v109._0_16_ = *((v31 + 0x58) as *mut [u8; 16]);
          v17 = v61;
          v54 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection16append_prefix_to(&mut v17,&mut v16,(v39 + a6) - v102);
          if v54 & 1 == 0 {
            if (2 <= v61 && (v104._0_8_ != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104._8_8_,v104._0_8_,1);
            }
            if (v105._8_8_ != -1 && (v105._8_8_ != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106._0_8_,v105._8_8_,1);
            }
            /* kuna: unstructured goto to label_1028c9ea8 */ panic!("kuna: unstructured goto to label_1028c9ea8");
          }
          if (2 <= v61 && (v104._0_8_ != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104._8_8_,v104._0_8_,1);
          }
          if (v105._8_8_ != -1 && (v105._8_8_ != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106._0_8_,v105._8_8_,1);
          }
          v55 += 0x68;
          if !(v51 - v55 != 0) {
            break;
          }
        }
        if v52 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v52 * 0x68,8);
        }
        v61 = v102;
        if v16 - v102 < v49 {
// label_1028c9fe0:
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v16,v61,v49,1,1);
        }
        if 0x2c <= a6 {
          v2 = (v101 + v102) as *mut u8;
          *(v2 as *mut u64) = s_107e4d544._41_8_;
          *(&mut v2[8] as *mut u64) = s_107e4d544._49_8_;
          *(&mut v2[0x10] as *mut u64) = s_107e4d544._57_8_;
          *(&mut v2[0x18] as *mut u64) = CONCAT44(s_107e4d544._69_4_,s_107e4d544._65_4_);
          *(&mut v2[0x1c] as *mut u64) = CONCAT44(s_107e4d544._73_4_,s_107e4d544._69_4_);
          *(&mut v2[0x24] as *mut u64) = s_107e4d544._77_8_;
        }
        v102 += v49;
        /* kuna: unstructured goto to label_1028c9f8c */ panic!("kuna: unstructured goto to label_1028c9f8c");
      }
      v55 = 0;
      v27 = 0;
      v49 = 0;
      if 0x29 <= v61 {
        v49 = 0x29;
      }
      v51 *= 0x68;
      v50 = v61 - v49;
      loop {
        v58 = *((v37 + v55) as *mut u64);
        if v58 == 0xffffffffffffffff {
          if v51 + -0x68 != v55 {
            v46 = (v37 + v55 + 0x90) as *mut u64;
            v61 = ((v51 - v55) - 0x68) as u64 / 0x68;
            loop {
              if (2 <= (v46[-5] as u64) && (v46[-4] != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[-3],v46[-4],1);
              }
              if 1 <= (v46[-1] as i64) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v46,v46[-1],1);
              }
              v46 = &mut v46[0xd];
              v61 -= 1;
              if !(v61 != 0) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_1028c96ac */ panic!("kuna: unstructured goto to label_1028c96ac");
        }
        v39 = v37 + v55;
        v106._0_16_ = *((v39 + 0x28) as *mut [u8; 16]);
        v62 = *(*((v39 + 0x38) as *mut [u8; 16]) as *mut *mut i32);
        v31 = *((v39 + 0x40) as *mut i64);
        v107._0_16_ = *((v39 + 0x38) as *mut [u8; 16]);
        v108._0_16_ = *((v39 + 0x48) as *mut [u8; 16]);
        v109._0_16_ = *((v39 + 0x58) as *mut [u8; 16]);
        v7._0_16_ = *((v39 + 8) as *mut [u8; 16]);
        v6._0_16_ = *((v39 + 0x18) as *mut [u8; 16]);
        v105._8_8_ = SUB168(v6._0_16_,8);
        v105._0_8_ = SUB168(v6._0_16_,0);
        v104._0_8_ = SUB168(v7._0_16_,0);
        v104._8_8_ = SUB168(v7._0_16_,8);
        v17 = v58;
        v104._0_16_ = v7._0_16_;
        v105._0_16_ = v6._0_16_;
        if (v31 != 4 || (*v62 != 0x72657355)) {
          if v27 {
            v27 = 1;
          }
          else {
            if v31 != 5 { // branch-flip
              if v31 == 4 {
                v27 = *v62 == 0x72657355;
                v39 = 0x17;
                /* kuna: unstructured goto to label_1028c9a78 */ panic!("kuna: unstructured goto to label_1028c9a78");
              }
              v40 = 0;
            }
            else {
              v27 = *v62 == 0x6e656741 && *(&mut v62[1] as *mut u8) == b't';
              v39 = 0x18;
// label_1028c9a78:
              v40 = 0;
              if v27 {
                v40 = v39;
              }
            }
            if v105._8_8_ != -1 {
              v40 = v106._8_8_;
            }
            if v109[8] == b'\0' {
              v40 = 0;
            }
            if v108._0_8_ != 0 {
              if v58 != 0 { // branch-flip
                if v58 != 1 { // branch-flip
                  v56 = v105._0_8_;
                }
                else {
                  v56 = v104._8_8_;
                }
              }
              else {
                v56 = 0;
                if (v104._0_8_ as u64) <= v104._8_8_ {
                  v56 = v104._8_8_ - v104._0_8_;
                }
              }
              v39 = 2;
              if v56 != 0 {
                v39 = 3;
              }
              v40 = v108._8_8_ + v40 + v39 + 1;
            }
            v56 = v105._0_8_;
            if (v58 != 2 && (v56 = v104._8_8_, v58 != 1)) {
              v56 = 0;
              if (v104._0_8_ as u64) <= v104._8_8_ {
                v56 = v104._8_8_ - v104._0_8_;
              }
            }
            v56 = v40 + v56 + 2;
            if v56 <= v50 { // branch-flip
              v50 -= v56;
              if v31 != 5 { // branch-flip
                if v31 != 4 {
                  v39 = 0;
                  if v105._8_8_ != -1 {
                    v39 = v106._8_8_;
                  }
                  if v109[8] == b'\0' {
                    v39 = 0;
                  }
                  /* kuna: unstructured goto to label_1028c9c44 */ panic!("kuna: unstructured goto to label_1028c9c44");
                }
                v39 = 0;
                if *v62 == 0x72657355 {
                  v39 = 0x17;
                }
                if v105._8_8_ != -1 {
                  v39 = v106._8_8_;
                }
                if v109[8] == b'\0' {
                  v39 = 0;
                }
                if v108._0_8_ != 0 {
                  /* kuna: unstructured goto to label_1028c9bcc */ panic!("kuna: unstructured goto to label_1028c9bcc");
                }
// label_1028c9c48:
                if v58 != 2 {
// label_1028c9c50:
                  if v58 != 1 { // branch-flip
                    v105._0_8_ = 0;
                    if (v104._0_8_ as u64) <= v104._8_8_ {
                      v105._0_8_ = v104._8_8_ - v104._0_8_;
                    }
                  }
                  else {
                    v105._0_8_ = v104._8_8_;
                  }
                }
              }
              else {
                v39 = 0;
                if *v62 == 0x6e656741 && *(&mut v62[1] as *mut u8) == b't' {
                  v39 = 0x18;
                }
                if v105._8_8_ != -1 {
                  v39 = v106._8_8_;
                }
                if v109[8] == b'\0' {
                  v39 = 0;
                }
// label_1028c9c44:
                if v108._0_8_ == 0 {
                  /* kuna: unstructured goto to label_1028c9c48 */ panic!("kuna: unstructured goto to label_1028c9c48");
                }
// label_1028c9bcc:
                if v58 != 0 { // branch-flip
                  if v58 != 1 { // branch-flip
                    v56 = v105._0_8_;
                  }
                  else {
                    v56 = v104._8_8_;
                  }
                }
                else {
                  v56 = 0;
                  if (v104._0_8_ as u64) <= v104._8_8_ {
                    v56 = v104._8_8_ - v104._0_8_;
                  }
                }
                v31 = 2;
                if v56 != 0 {
                  v31 = 3;
                }
                v39 = v108._8_8_ + v39 + v31 + 1;
                if v58 != 2 {
                  /* kuna: unstructured goto to label_1028c9c50 */ panic!("kuna: unstructured goto to label_1028c9c50");
                }
              }
              v39 += v105._0_8_;
              v56 = v50;
              if __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection16append_prefix_to(&mut v17,&mut v16,v39 + 2) & 1 == 0 {
                /* kuna: unstructured goto to label_1028c9fc8 */ panic!("kuna: unstructured goto to label_1028c9fc8");
              }
              v27 = 0;
            }
            else {
              __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection33append_complete_section_prefix_to(&mut v17,&mut v16,v50);
              if v16 - v102 < v49 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v16,v102,v49,1,1);
              }
              if 0x29 <= v61 {
                v2 = (v101 + v102) as *mut u8;
                *(v2 as *mut u64) = s_107e4d544._0_8_;
                *(&mut v2[8] as *mut u64) = s_107e4d544._8_8_;
                *(&mut v2[0x10] as *mut u64) = s_107e4d544._16_8_;
                *(&mut v2[0x18] as *mut u64) = CONCAT71(s_107e4d544._25_7_,s_107e4d544[0x18]);
                v6[7] = s_107e4d544._32_9_ as u8;
                v6[8] = SUB91(s_107e4d544._32_9_,1);
                v6[9] = SUB91(s_107e4d544._32_9_,2);
                v6[10] = SUB91(s_107e4d544._32_9_,3);
                v6[0xb] = SUB91(s_107e4d544._32_9_,4);
                v6[0xc] = SUB91(s_107e4d544._32_9_,5);
                v6[0xd] = SUB91(s_107e4d544._32_9_,6);
                v6[0xe] = SUB91(s_107e4d544._32_9_,7);
                v6[0xf] = SUB91(s_107e4d544._32_9_,8);
                v6[0] = s_107e4d544._25_7_ as u8;
                v6[1] = SUB71(s_107e4d544._25_7_,1);
                v6[2] = SUB71(s_107e4d544._25_7_,2);
                v6[3] = SUB71(s_107e4d544._25_7_,3);
                v6[4] = SUB71(s_107e4d544._25_7_,4);
                v6[5] = SUB71(s_107e4d544._25_7_,5);
                v6[6] = SUB71(s_107e4d544._25_7_,6);
                *(&mut v2[0x19] as *mut [u8; 16]) = v6._0_16_;
              }
              v102 += v49;
              v27 = 1;
            }
          }
        }
        else {
          v39 = 0x17;
          if v105._8_8_ != -1 {
            v39 = v106._8_8_;
          }
          if v109[8] == b'\0' {
            v39 = 0;
          }
          if v108._0_8_ != 0 {
            if v58 != 0 { // branch-flip
              if v58 != 1 { // branch-flip
                v56 = v105._0_8_;
              }
              else {
                v56 = v104._8_8_;
              }
            }
            else {
              v56 = 0;
              if (v104._0_8_ as u64) <= v104._8_8_ {
                v56 = v104._8_8_ - v104._0_8_;
              }
            }
            v31 = 2;
            if v56 != 0 {
              v31 = 3;
            }
            v39 = v108._8_8_ + v39 + v31 + 1;
          }
          if v58 != 2 { // branch-flip
            if v58 != 1 {
              v26 = (v104._0_8_ as u64) <= v104._8_8_;
              v56 = v104._8_8_ - v104._0_8_;
              v104._8_8_ = 0;
              if v26 {
                v104._8_8_ = v56;
              }
            }
          }
          else {
            v104._8_8_ = v105._0_8_;
          }
          v39 += v104._8_8_;
          v56 = v54;
          if __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection16append_prefix_to(&mut v17,&mut v16,v39 + 2) & 1 == 0 {
            /* kuna: unstructured goto to label_1028c9fc8 */ panic!("kuna: unstructured goto to label_1028c9fc8");
          }
        }
        if (2 <= v58 && (v104._0_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104._8_8_,v104._0_8_,1);
        }
        if (v105._8_8_ != -1 && (v105._8_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106._0_8_,v105._8_8_,1);
        }
        v55 += 0x68;
        if !(v51 - v55 != 0) {
          break;
        }
      }
    }
  }
// label_1028c96ac:
  if v52 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v52 * 0x68,8);
  }
// label_1028c9f8c:
  *a0 = v16;
  a0[1] = v101;
  a0[2] = v102;
  *(&mut a0[3] as *mut u8) = v53;
  return;
// label_1028c8520:
  a4 = &mut a4[0x20];
// label_1028c8528:
  v52 = v85;
  if (v77 == 0 || (v48 < v57)) {
    /* kuna: unstructured goto to label_1028c8894 */ panic!("kuna: unstructured goto to label_1028c8894");
  }
  v59 = (v43 != v57) | v59 ^ 1;
  v51 = 0x19;
  if v59 == 0 {
    v51 = 2;
  }
  v26 = CARRY8(v83,v51 + v73);
  v83 += v51 + v73;
  if v26 {
    v83 = 0xffffffffffffffff;
  }
  if v85 == v19 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
  }
  v51 = 0;
  v38 = (v84 + v52 * 0x68) as *mut u64;
  *(&mut v38[0xc] as *mut u8) = v59;
  v82 = 1;
  *v38 = 1;
  v38[1] = v77;
  v38[2] = v73;
  v38[4] = 0xffffffffffffffff;
  v38[7] = 0x107dc1944 as u64;
  v38[8] = 4;
  v38[9] = 0;
  v38[0xb] = v57 as u64;
  v85 = v52 + 1;
  v59 = 1;
  v43 = v57;
  if a6 < v83 {
    /* kuna: unstructured goto to label_1028c9280 */ panic!("kuna: unstructured goto to label_1028c9280");
  }
  /* kuna: unstructured goto to label_1028c84e4 */ panic!("kuna: unstructured goto to label_1028c84e4");
// label_1028c8894:
// label_1028c859c:
  v14 = v134;
  v54 = 2;
  if 2 <= v81 {
    v54 = v81 - 2;
  }
  v79 = v43;
  v52 = v55;
  if v54 == 1 {
    v54 = 0xf;
    if 0xf <= *v12 {
      v54 = *v12 - 0xf;
    }
    v50 = 0xffffffffffffffff;
    if v54 <= 0xd {
      if 1 << (v54 & 0x3f) & 0x2c01 != 0 { // branch-flip
        v50 = 0;
      }
      else {
        if v54 != 1 {
          /* kuna: unstructured goto to label_1028c8cfc */ panic!("kuna: unstructured goto to label_1028c8cfc");
        }
        v50 = 1;
      }
      v63 = v48;
    }
// label_1028c8cfc:
    v26 = v61 == 2;
    v64 = v63;
    v61 = v50;
    if v26 {
      (**((v68 + 0x20) as *mut *mut *const ()))(v65,v66,v67);
    }
    /* kuna: unstructured goto to label_1028c9100 */ panic!("kuna: unstructured goto to label_1028c9100");
  }
  if (((v54 != 6 || (v4 & 1 == 0)) || (*v30 == -1)) || (*v30 <= -1)) {
    v41 = v5;
    if v27 {
      if v69 == 0 {
        /* kuna: unstructured goto to label_1028c86a8 */ panic!("kuna: unstructured goto to label_1028c86a8");
      }
      v44 = *((v69 + 0x20) as *mut *mut i64);
      if v48 >= v44 {
        /* kuna: unstructured goto to label_1028c866c */ panic!("kuna: unstructured goto to label_1028c866c");
      }
// label_1028c8608:
      if v5 != 0x2 {
        /* kuna: unstructured goto to label_1028c86a8 */ panic!("kuna: unstructured goto to label_1028c86a8");
      }
// label_1028c8610:
      if ((v44 < v11 || v48 < *((v69 + 0x18) as *mut *mut i64) || (0xb < v54)) || (1 << (v54 & 0x3f) & 0x818 == 0)) {
        v41 = 0x2;
        /* kuna: unstructured goto to label_1028c86a8 */ panic!("kuna: unstructured goto to label_1028c86a8");
      }
      if (*((v69 + 0x18) as *mut *mut i64) != v48 || (v61 != 1)) {
        v27 = 1;
        /* kuna: unstructured goto to label_1028c9100 */ panic!("kuna: unstructured goto to label_1028c9100");
      }
      v160 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v20 = v69;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v25[8],0x10939ab6f,&mut v20);
      v51 = v85;
      v142 = ((v43 != v64) | v59 ^ 0xff) & 1;
      v25._0_8_ = 2;
      v137 = 0xffffffffffffffff as *mut u64;
      v21 = 0x107e4c6b8;
      v24 = 5;
      v23 = core::ptr::null_mut__;
      v141 = v64;
      if v85 == v19 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
      }
      v38 = (v84 + v51 * 0x68) as *mut u64;
      *v38 = v25._0_8_;
      v38[1] = v25._8_8_;
      v38[6] = v139 as u64;
      v38[7] = v21;
      v38[8] = v24;
      v38[9] = v23 as u64;
      v38[10] = v140;
      v38[0xb] = v141 as u64;
      v38[0xc] = CONCAT71(v143,v142);
      v38[2] = v135 as u64;
      v38[3] = v136;
      v7._8_8_ = v138;
      v7._0_8_ = v137 as u64;
      *(&mut v38[4] as *mut [u8; 16]) = v7._0_16_;
// label_1028c8f30:
      v27 = 1;
      v55 = v52;
      /* kuna: unstructured goto to label_1028c9024 */ panic!("kuna: unstructured goto to label_1028c9024");
    }
    if v55 != v37 { // branch-flip
      v52 = v55 + 0x28;
      v44 = *((v55 + 0x20) as *mut *mut i64);
      v69 = v55;
      v55 = v52;
      if v44 > v48 {
        /* kuna: unstructured goto to label_1028c8608 */ panic!("kuna: unstructured goto to label_1028c8608");
      }
// label_1028c866c:
      loop {
        v69 = v55;
        v55 = v69;
        if v69 == v37 {
          /* kuna: unstructured goto to label_1028c86a0 */ panic!("kuna: unstructured goto to label_1028c86a0");
        }
        v52 = v69 + 0x28;
        v44 = *((v69 + 0x20) as *mut *mut i64);
        v55 = v52;
        if !(v44 <= v48) {
          break;
        }
      }
      if v5 == 0x2 {
        /* kuna: unstructured goto to label_1028c8610 */ panic!("kuna: unstructured goto to label_1028c8610");
      }
    }
    else {
// label_1028c86a0:
      v69 = 0;
      v52 = v55;
    }
// label_1028c86a8:
    v72 = v71;
    if v54 != 2 {
      v27 = 1;
      if v54 != 4 {
        /* kuna: unstructured goto to label_1028c9100 */ panic!("kuna: unstructured goto to label_1028c9100");
      }
      if v41 != b'\0' {
        if v61 != 1 {
          /* kuna: unstructured goto to label_1028c9100 */ panic!("kuna: unstructured goto to label_1028c9100");
        }
        __RNvNtCs8IpwkmZUuEM_11thread_view7summary19tool_summary_header(&mut v20,a1,v39,a2,a3);
        if v20 != -1 {
          v51 = v85;
          v25._8_8_ = v160 as u64;
          v25._0_8_ = v20;
          v135 = v161;
          if v85 == v19 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
          }
          v38 = (v84 + v51 * 0x68) as *mut u64;
          *v38 = 2;
          *(&mut v38[1] as *mut [u8; 16]) = v25._0_16_;
          v38[3] = v135 as u64;
          v38[4] = 0xffffffffffffffff;
          v38[7] = 0x107e4c6b8;
          v38[8] = 5;
          v38[9] = 0;
          v38[0xb] = v64 as u64;
          *(&mut v38[0xc] as *mut u8) = ((v43 != v64) | v59 ^ 0xff) & 1;
          /* kuna: unstructured goto to label_1028c8f30 */ panic!("kuna: unstructured goto to label_1028c8f30");
        }
        v61 = 1;
      }
      v27 = 1;
      /* kuna: unstructured goto to label_1028c9100 */ panic!("kuna: unstructured goto to label_1028c9100");
    }
    v25._8_8_ = v39;
    v25._0_8_ = v81;
    v135 = v30;
    v136 = v49;
    v137 = v46;
    v138 = v34;
    v139 = v45;
    v21 = v29;
    v24 = v10;
    v23 = v12;
    v140 = v13;
    v148 = v127;
    v149 = v128;
    v150 = v129;
    v152 = ((v130 as u64) >> 8) as [u8; 7];
    v151 = v130 as u8;
    v154 = ((v131 as u64) >> 8) as [u8; 7];
    v153 = v131 as u8;
    v157 = ((v132 as u64) >> 0x28) as [u8; 3];
    v156 = ((v132 as u64) >> 8) as i32;
    v155 = v132 as u8;
    v158 = v133;
    v159 = v134;
    v141 = v122;
    v143 = ((v123 as u64) >> 8) as [u8; 7];
    v142 = v123 as u8;
    v144 = v124;
    v145 = v125;
    v147 = SUB168(v126._0_16_,8);
    v146 = SUB168(v126._0_16_,0);
    v64 = v134;
    if v49 != 2 { // branch-flip
      if v61 != 2 {
        /* kuna: unstructured goto to label_1028c8798 */ panic!("kuna: unstructured goto to label_1028c8798");
      }
// label_1028c87f0:
      (**((v68 + 0x20) as *mut *mut *const ()))(v65,v66,v67);
      v41 = v86 as u8;
      if v86 as u8 == 0xff {
        /* kuna: unstructured goto to label_1028c87a4 */ panic!("kuna: unstructured goto to label_1028c87a4");
      }
// label_1028c880c:
      if v41 != v24 as u8 {
        /* kuna: unstructured goto to label_1028c88fc */ panic!("kuna: unstructured goto to label_1028c88fc");
      }
      v28 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v22,&mut v23);
      v36 = 0; // branch-flip
      if v41 != 0x2 {
        v36 = v28;
      }
      else if v28 != 0 {
        if ((v100 as u8 == v158 as u8 && (v92 == v150)) && (v93 == v151)) {
          if v93 != b'\0' { // branch-flip
            if CONCAT17(v97,v96) == CONCAT17(v155,v154) && CONCAT17(v95,v94) == CONCAT17(v153,v152) {
// label_1028c88d8:
              if v91 == v149 {
                v36 = (v86._1_1_ == v24._1_1_) as u32;
                /* kuna: unstructured goto to label_1028c8900 */ panic!("kuna: unstructured goto to label_1028c8900");
              }
            }
          }
          else if (CONCAT17(v95,v94) == CONCAT17(v153,v152) && CONCAT17(v97,v96) == CONCAT17(v155,v154)) && v98 == v156 {
            /* kuna: unstructured goto to label_1028c88d8 */ panic!("kuna: unstructured goto to label_1028c88d8");
          }
        }
// label_1028c88fc:
        v36 = 0;
      }
// label_1028c8900:
      v89 = v147;
      v90 = v148;
      v91 = v149;
      v92 = v150;
      v94 = v152;
      v93 = v151;
      v96 = v154;
      v95 = v153;
      v99 = v157;
      v98 = v156;
      v97 = v155;
      v100 = v158;
      v86 = v24;
      v22 = v23;
      v87 = v140;
      v88 = v141;
      v8._1_7_ = v143;
      v8[0] = v142;
      v8._8_8_ = v144;
      v9._8_8_ = v146;
      v9._0_8_ = v145;
      if v136 != 0 {
        /* kuna: unstructured goto to label_1028c8934 */ panic!("kuna: unstructured goto to label_1028c8934");
      }
      if v36 & 1 != 0 {
// label_1028c89a8:
        v27 = 1;
        v80 = 0x107dc1944 as *mut i32;
        v78 = 4;
        /* kuna: unstructured goto to label_1028c89c4 */ panic!("kuna: unstructured goto to label_1028c89c4");
      }
// label_1028c8958:
      v86 = v24;
      v22 = v23;
      v87 = v140;
      v88 = v141;
      v89 = v147;
      v90 = v148;
      v91 = v149;
      v92 = v150;
      v93 = v151;
      v94 = v152;
      v95 = v153;
      v96 = v154;
      v97 = v155;
      v98 = v156;
      v99 = v157;
      v100 = v158;
      v30 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(a1,&mut v24) as *mut i64;
      if ((v30 == core::ptr::null_mut__ || (*v30 != 0xf)) || (v30[3] == -1)) {
        /* kuna: unstructured goto to label_1028c89a8 */ panic!("kuna: unstructured goto to label_1028c89a8");
      }
      v51 = v30[4];
      v70 = v30[5];
      v27 = 1;
      v80 = 0x107dc1944 as *mut i32;
      v78 = 4;
    }
    else {
      (*(*v46 as *mut *const ()))(&mut v20,&mut v21,v34,v45);
      v75 = v161;
      v76 = v160;
      v74 = v162;
      v72 = v20;
      if v61 == 2 {
        /* kuna: unstructured goto to label_1028c87f0 */ panic!("kuna: unstructured goto to label_1028c87f0");
      }
// label_1028c8798:
      v41 = v86 as u8;
      if v86 as u8 != 0xff {
        /* kuna: unstructured goto to label_1028c880c */ panic!("kuna: unstructured goto to label_1028c880c");
      }
// label_1028c87a4:
      v8._1_7_ = v143;
      v8[0] = v142;
      v8._8_8_ = v144;
      v9._8_8_ = v146;
      v9._0_8_ = v145;
      v86 = v24;
      v22 = v23;
      v87 = v140;
      v88 = v141;
      v89 = v147;
      v90 = v148;
      v91 = v149;
      v92 = v150;
      v93 = v151;
      v94 = v152;
      v95 = v153;
      v96 = v154;
      v97 = v155;
      v98 = v156;
      v99 = v157;
      v100 = v158;
      if v136 == 0 {
        /* kuna: unstructured goto to label_1028c8958 */ panic!("kuna: unstructured goto to label_1028c8958");
      }
// label_1028c8934:
      v24 = v86;
      v23 = v22;
      v140 = v87;
      v141 = v88;
      v147 = v89;
      v148 = v90;
      v149 = v91;
      v150 = v92;
      v151 = v93;
      v152 = v94;
      v153 = v95;
      v154 = v96;
      v155 = v97;
      v156 = v98;
      v157 = v99;
      v158 = v100;
      if v136 != 1 {
        /* kuna: unstructured goto to label_1028c8d90 */ panic!("kuna: unstructured goto to label_1028c8d90");
      }
      v27 = 0;
      v80 = 0x107e4c6b8 as *mut i32;
      v78 = 5;
// label_1028c89c4:
      v51 = 0;
    }
    v30 = a2;
    if a2 <= v48 {
      v30 = v48;
    }
    v44 = a3;
    if v11 <= a3 {
      v44 = v11;
    }
    v7._0_16_ = __RNvNtCs8IpwkmZUuEM_11thread_view7summary18trim_summary_range(a1,v30,v44,v51 == 0);
    v79 = v159;
    v55 = v85;
    v54 = SUB168(v7._0_16_,8);
    v61 = SUB168(v7._0_16_,0);
    if (v51 == 0 || v48 < a2 && (v54 <= v61)) {
      /* kuna: unstructured goto to label_1028c8d80 */ panic!("kuna: unstructured goto to label_1028c8d80");
    }
    v59 = (v43 != v159) | v59 ^ 1;
    if (v27 && (*v80 == 0x72657355)) {
      v39 = 0x17;
      if v59 == 0 {
        v39 = 0;
      }
      v27 = v61 <= v54;
      v40 = v54 - v61;
      v82 = ((v27 && v40 != 0) as u32 | v82 as u32) as u64;
      v31 = 2;
      if v27 && v40 != 0 {
        v31 = 3;
      }
      v3 = 0;
      if v27 {
        v3 = v40;
      }
      v40 = 0;
      if v51 != 0 {
        v40 = v70 + v31 + 1;
      }
      v50 = v3 + v40 + v39 + 2;
      v27 = CARRY8(v83,v50);
      v83 += v50;
      if v27 {
        v83 = 0xffffffffffffffff;
      }
    }
    if v85 == v19 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
    }
    v38 = (v84 + v55 * 0x68) as *mut u64;
    *v38 = 0;
    v38[1] = v61;
    v38[2] = v54;
    v38[3] = a1;
    v38[4] = 0xffffffffffffffff;
    v38[7] = v80 as u64;
    v38[8] = v78;
    v38[9] = v51;
    v38[10] = v70;
    v38[0xb] = v79 as u64;
    *(&mut v38[0xc] as *mut u8) = v59;
    v85 = v55 + 1;
    v68 = v72;
    if v83 <= a6 {
      if 2 <= v136 {
        (*(v137[4] as *mut *const ()))(v21,v138,v139);
      }
      if 2 <= v81 {
        if v81 != 4 { // branch-flip
          if v81 != 3 { // branch-flip
            if ((v81 != 2 || (v46 == 0x2 as *mut u64)) || (v12 == core::ptr::null_mut__)) {
              /* kuna: unstructured goto to label_1028c83c4 */ panic!("kuna: unstructured goto to label_1028c83c4");
            }
            v29 = v13;
            v45 = v12;
          }
          else if v45 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1028c83c4 */ panic!("kuna: unstructured goto to label_1028c83c4");
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v45 as i64 * 0x15,1);
        }
        else if 2 <= v49 {
          (*(v46[4] as *mut *const ()))(v29,v34,v45);
        }
      }
// label_1028c83c4:
      __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v18,&mut v17);
      v27 = 1;
      v59 = 1;
      v81 = v111;
      v66 = v76;
      v67 = v75;
      v65 = v74;
      v71 = v72;
      v51 = 1;
      v55 = v52;
      v61 = v49;
      v15 = 1;
      if v111 == 0xffffffffffffffff {
        /* kuna: unstructured goto to label_1028c92d8 */ panic!("kuna: unstructured goto to label_1028c92d8");
      }
      /* kuna: unstructured goto to label_1028c8410 */ panic!("kuna: unstructured goto to label_1028c8410");
    }
    if 2 <= v136 {
      (*(v137[4] as *mut *const ()))(v21,v138,v139);
    }
    if v81 <= 1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v17);
      v61 = v49;
      v54 = v82;
      /* kuna: unstructured goto to label_1028c954c */ panic!("kuna: unstructured goto to label_1028c954c");
    }
    v67 = v75;
    v65 = v74;
    v66 = v76;
    v61 = v49;
    if v81 != 4 {
      /* kuna: unstructured goto to label_1028c936c */ panic!("kuna: unstructured goto to label_1028c936c");
    }
    /* kuna: unstructured goto to label_1028c9504 */ panic!("kuna: unstructured goto to label_1028c9504");
  }
  if v61 != 1 {
    v64 = v48;
  }
  if v61 == 2 {
    (**((v68 + 0x20) as *mut *mut *const ()))(v65,v66,v67);
  }
  v51 = v85;
  if v85 == v19 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
  }
  v38 = (v84 + v51 * 0x68) as *mut u64;
  *v38 = 1;
  v38[1] = 0x107e4c6a7;
  v38[2] = 0x11;
  v38[4] = 0xffffffffffffffff;
  v38[7] = 0x107e4c6b8;
  v38[8] = 5;
  v38[9] = 0;
  v38[0xb] = v64 as u64;
  *(&mut v38[0xc] as *mut u8) = v59 ^ 1 | (v43 != v64);
// label_1028c9024:
  v85 = v51 + 1;
  if v83 <= a6 {
    v59 = 1;
    v79 = v64;
    v52 = v55;
    v61 = 1;
// label_1028c9100:
    v10 = v65;
    v35 = v66;
    v48 = v67;
    v51 = v68;
    v72 = v71;
    if 2 <= v81 {
      /* kuna: unstructured goto to label_1028c8dd8 */ panic!("kuna: unstructured goto to label_1028c8dd8");
    }
    if 2 <= v49 { // branch-flip
      (*(v46[4] as *mut *const ()))(v29,v34,v45);
    }
    else {
    }
    /* kuna: unstructured goto to label_1028c9068 */ panic!("kuna: unstructured goto to label_1028c9068");
  }
  v61 = 1;
// label_1028c9280:
  if 2 <= v81 { // branch-flip
    if v81 == 4 {
      /* kuna: unstructured goto to label_1028c9504 */ panic!("kuna: unstructured goto to label_1028c9504");
    }
// label_1028c936c:
    v72 = v68;
    v54 = v82;
    if v81 != 3 { // branch-flip
      if ((v81 == 2 && (v46 != 0x2 as *mut u64)) && (v12 != core::ptr::null_mut__)) {
        v29 = v13;
        v45 = v12;
// label_1028c93b4:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v45 as i64 * 0x15,1);
      }
    }
    else if v45 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1028c93b4 */ panic!("kuna: unstructured goto to label_1028c93b4");
    }
  }
  else {
// label_1028c9504:
    v72 = v68;
    v54 = v82;
    if 2 <= v49 {
      (*(v46[4] as *mut *const ()))(v29,v34,v45);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v17);
  v75 = v67;
  v76 = v66;
  v74 = v65;
  if v61 == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_1028c9568 */ panic!("kuna: unstructured goto to label_1028c9568");
  }
// label_1028c954c:
  if 2 <= v61 {
    (**((v72 + 0x20) as *mut *mut *const ()))(v74,v76,v75);
  }
  /* kuna: unstructured goto to label_1028c9568 */ panic!("kuna: unstructured goto to label_1028c9568");
// label_1028c8d80:
  if 2 <= v136 {
// label_1028c8d90:
    (*(v137[4] as *mut *const ()))(v21,v138,v139);
  }
  v27 = 1;
  v65 = v74;
  v66 = v76;
  v67 = v75;
  v68 = v72;
  v61 = v49;
  v79 = v43;
  v10 = v74;
  v35 = v76;
  v48 = v75;
  v51 = v72;
  if v81 > 1 {
// label_1028c8dd8:
    if v81 != 4 { // branch-flip
      v68 = v51;
      v65 = v10;
      v66 = v35;
      v67 = v48;
      if v81 != 3 { // branch-flip
        if ((v81 != 2 || (v46 == 0x2 as *mut u64)) || (v12 == core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_1028c9068 */ panic!("kuna: unstructured goto to label_1028c9068");
        }
        v29 = v13;
        v45 = v12;
      }
      else if v45 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1028c9068 */ panic!("kuna: unstructured goto to label_1028c9068");
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v45 as i64 * 0x15,1);
    }
    else if 2 <= v49 {
      (*(v46[4] as *mut *const ()))(v29,v34,v45);
    }
  }
// label_1028c9068:
  v35 = v76;
  v48 = v75;
  v34 = v74;
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v18,&mut v17);
  v51 = 1;
  v71 = v72;
  v74 = v65;
  v75 = v67;
  v76 = v66;
  v72 = v68;
  v15 = v59;
  if v111 == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_1028c92d8 */ panic!("kuna: unstructured goto to label_1028c92d8");
  }
  /* kuna: unstructured goto to label_1028c83a4 */ panic!("kuna: unstructured goto to label_1028c83a4");
// label_1028c92d8:
  v59 = v15;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(&mut v17);
  v67 = v75;
  v65 = v74;
  v66 = v76;
  v68 = v72;
// label_1028c9404:
  v52 = v85;
  if v77 == 0 {
    /* kuna: unstructured goto to label_1028c94d0 */ panic!("kuna: unstructured goto to label_1028c94d0");
  }
  v27 = ((v79 != v57) | v59 ^ 1) as bool;
  v37 = 0x19;
  if !v27 {
    v37 = 2;
  }
  v26 = CARRY8(v83,v37 + v73);
  v83 += v37 + v73;
  if v26 {
    v83 = 0xffffffffffffffff;
  }
  if v85 == v19 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionE8grow_oneBQ_(&mut v19);
  }
  v46 = (v84 + v52 * 0x68) as *mut u64;
  *v46 = 1;
  v46[1] = v77;
  v46[2] = v73;
  v46[4] = 0xffffffffffffffff;
  v46[7] = 0x107dc1944 as u64;
  v46[8] = 4;
  v46[9] = 0;
  v46[0xb] = v57 as u64;
  v85 = v52 + 1;
  *(&mut v46[0xc] as *mut bool) = v27;
  v82 = 1;
  v59 = 1;
  v54 = 1;
  v60 = v57;
  if v83 <= a6 {
    /* kuna: unstructured goto to label_1028c9170 */ panic!("kuna: unstructured goto to label_1028c9170");
  }
  /* kuna: unstructured goto to label_1028c94d8 */ panic!("kuna: unstructured goto to label_1028c94d8");
// label_1028c9fc8:
  v53 = v56 as u8;
  a0 = &mut v17;
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__self_append_prefix_to_output__self_len____,0x3b,s_1096496d0);
  v61 = v33;
  /* kuna: unstructured goto to label_1028c9fe0 */ panic!("kuna: unstructured goto to label_1028c9fe0");
}
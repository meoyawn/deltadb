// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1039af028; symbol: __RNvMs1_NtCs5yj3heXl1W2_12delta_common5inboxNtB5_12InboxPopover3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs5yj3heXl1W2_12delta_common5inboxNtB5_12InboxPopover3new(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut u64, mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: i64, mut a6: *mut [u8; 16]) // return-dupe x2
{
  let mut v1: i64; // x10
  let mut v2: i64; // x10 | x12 | x9
  let mut v3: bool; // tmp
  let mut v4: f32; // s0 | w10 | w9
  let mut v5: u32; // stack - 0x2e0 | stack - 0x300 | stack - 0x4f4 | w10 | w21 | w28 | w9
  let mut v6: u32; // stack - 0x3f0 | stack - 0x4e4 | w25 | w26
  let mut v7: u32; // stack - 0x3ec | w10 | w26
  let mut v8: [u8; 16]; // d0 | d1 | q0 | q1 | q2 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x378 | stack - 0x380 | stack - 0x3c0 | stack - 0x429 | stack - 0x42a | stack - 0x42b | stack - 0x42c | stack - 0x42d | stack - 0x42e | stack - 0x42f | stack - 0x430
  let mut v9: [u8; 16]; // q1 | stack - 0x414 | stack - 0x418
  let mut v10: [u8; 16]; // q0 | stack - 0x410 | stack - 0x414
  let mut v11: [u8; 16]; // q0 | stack - 0x1f4 | stack - 0x1f8 | stack - 0x1fc | stack - 0x414
  let mut v12: [u8; 16]; // d0 | q0 | stack - 0x1b4 | stack - 0x1b8 | stack - 0x1bc | stack - 0x1c0 | stack - 0x240
  let mut v13: [u8; 16]; // q1 | stack - 0x1b4 | stack - 0x1b8 | stack - 0x1bc | stack - 0x1c0
  let mut v14: [u8; 16]; // q2 | stack - 0x1a8 | stack - 0x1ac | stack - 0x1b0
  let mut v15: u64; // q0 | ram 0x109757d40
  let mut v16: u64; // d1 | ram 0x109757d48
  let mut v17: u64; // q1 | ram 0x109757d50
  let mut v18: u64; // d8 | stack - 0xa8
  let mut v19: [u8; 16]; // q1 | stack - 0x3d0
  let mut v20: u32; // stack - 0x460 | w13
  let mut v21: u32; // stack - 0x3f0 | w25
  let mut v22: u64; // d1 | stack - 0x300 | stack - 0x390 | stack - 0x450
  let mut v23: u32; // stack - 0x1e0 | stack - 0x3f0 | w25 | w26
  let mut v24: *mut [u8; 16]; // q0 | stack - 0x210 | stack - 0x428
  let mut v25: u32; // stack - 0x320 | w22
  let mut v26: [u8; 8]; // stack - 0x42f | stack - 0x430 | w8
  let mut v27: u64; // d0 | stack - 0x358 | x22
  let mut v28: u32; // stack - 0x1c0 | stack - 0x320 | w22
  let mut v29: *mut i64; // d1 | q0 | q1 | stack - 0x290 | x8
  let mut v30: i64; // stack - 0x3f8 | stack - 0x430 | x24
  let mut v31: u64; // stack - 0x338
  let mut v32: [*mut i64; 3]; // stack - 0xa0 | x8
  let mut v33: *mut [u8; 16]; // stack - 0x368 | x0 | x23 | x8
  let mut v34: u32; // stack - 0x3a0 | w20 | w22
  let mut v35: [u8; 16]; // q1 | stack - 0x4c8
  let mut v36: u64; // q0 | q1 | stack - 0x2c8 | stack - 0x3a8
  let mut v37: u32; // stack - 0x228
  let mut v38: u32; // stack - 0x318
  let mut v39: [u8; 17]; // stack - 0x81
  let mut v40: i64; // stack - 0x3f8 | stack - 0x430 | tmp_ldxn | x0 | x22 | x24 | x8
  let mut v41: i64; // tmp_ldxn | x12 | x8 | x9
  let mut v42: i32; // w0
  let mut v43: *mut u32; // x0 | x9
  let mut v44: *mut u64; // stack - 0x318 | x0
  let mut v45: *mut u64; // stack - 0x248 | stack - 0x310 | stack - 0x318 | stack - 0x560 | x0 | x1 | x19 | x20 | x23 | x8 | x9
  let mut v46: u64; // d8 | stack - 0x300 | stack - 0x350 | stack - 0xa8 | x0 | x1 | x22 | x23
  let mut v47: *mut [u8; 16]; // stack - 0x230 | stack - 0x368 | stack - 0x518 | x0 | x1 | x2 | x23 | x25 | x28 | x8
  let mut v48: i64; // stack - 0x308 | stack - 0x458 | tmp_ldxn | x0 | x1 | x12 | x20 | x22 | x8 | x9
  let mut v49: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x1d8 | stack - 0x218 | stack - 0x238 | stack - 0x500 | stack - 0x558 | x0 | x19 | x21 | x27 | x3 | x5 | x8
  let mut v50: *mut u32; // stack - 0x528 | x0 | x13 | x22 | x8 | x9
  let mut v51: *mut u32; // stack - 0x528 | x13 | x22
  let mut v52: *mut u32; // x13
  let mut v53: *mut [u8; 16]; // stack - 0x230 | stack - 0x238 | stack - 0x2d8 | stack - 0x2f8 | stack - 0x518 | x0 | x1 | x19 | x25 | x27 | x28 | x8
  let mut v54: *mut [u8; 16]; // stack - 0x238 | stack - 0x2d8 | stack - 0x2f8 | x0 | x19 | x27 | x28
  let mut v55: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x500 | stack - 0x558 | x0 | x21 | x5 | x8
  let mut v56: *mut u32; // stack - 0x208 | stack - 0x320 | stack - 0x528 | x0 | x13 | x22 | x8
  let mut v57: *mut [u8; 16]; // stack - 0x240 | stack - 0x3e8 | x0 | x1 | x23 | x27
  let mut v58: *mut [u8; 16]; // stack - 0x210 | stack - 0x230 | stack - 0x518 | x0 | x1 | x2 | x25 | x8
  let mut v59: u64; // stack - 0x288 | stack - 0x358 | x0 | x22 | x26
  let mut v60: *mut [u8; 16]; // stack - 0x238 | stack - 0x2d8 | stack - 0x2f8 | x0 | x19 | x27 | x28 | x8
  let mut v61: i64; // xzr
  let mut v62: [u8; 16]; // d0 | q0 | q1 | ram 0x108292ef0 | stack - 0x318 | stack - 0x3b0 | stack - 0x4e0 | stack - 0x550 | x1:x0
  let mut v63: [u8; 16]; // d0 | q0 | x1:x0
  let mut v64: [u8; 16]; // d0 | q0
  let mut v65: *mut u64; // stack - 0x248 | stack - 0x318 | stack - 0x560 | x0 | x20 | x23 | x8
  let mut v66: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x500 | stack - 0x558 | x0 | x21 | x27 | x5 | x8
  let mut v67: [u8; 16]; // q0 | q3 | ram 0x108292e30 | stack - 0x318 | stack - 0x450 | stack - 0x540
  let mut v68: *mut u32; // stack - 0x528 | x13 | x22
  let mut v69: u32; // stack - 0x51c | w21 | w23
  let mut v70: *mut [u8; 16]; // stack - 0x230 | stack - 0x518 | x1 | x25 | x8
  let mut v71: u32; // stack - 0x50c | w20 | w27 | w8
  let mut v72: u32; // stack - 0x2fc | stack - 0x4e4 | w26 | w8 | w9
  let mut v73: [u8; 16]; // q2 | stack - 0x4b8
  let mut v74: [u8; 16]; // q4 | stack - 0x4a8
  let mut v75: [u8; 16]; // q3 | stack - 0x498
  let mut v76: u64; // d1 | stack - 0x488
  let mut v77: u64; // q1 | stack - 0x480
  let mut v78: u64; // d2 | stack - 0x478
  let mut v79: u64; // q2 | stack - 0x470
  let mut v80: u64; // stack - 0x468 | x8
  let mut v81: u32; // stack - 0x45c | w28
  let mut v82: i64; // stack - 0x458 | x8
  let mut v83: u64; // stack - 0x450
  let mut v84: u64; // stack - 0x448 | x8
  let mut v85: u64; // stack - 0x440 | x8 | x9
  let mut v86: u16; // stack - 0x1e2 | stack - 0x438 | w8
  let mut v87: *mut u32; // stack - 0x208 | stack - 0x420 | x0
  let mut v88: u32; // stack - 0x200 | stack - 0x418
  let mut v89: u32; // stack - 0x1fc | stack - 0x414
  let mut v90: [u8; 12]; // stack - 0x410
  let mut v91: u32; // stack - 0x3ec | w26
  let mut v92: *mut [u8; 16]; // stack - 0x3e8 | x0 | x23
  let mut v93: [u8; 16]; // q0 | stack - 0x3e0
  let mut v94: [u8; 16]; // q2 | stack - 0x3c0
  let mut v95: [u8; 16]; // d0 | q0 | stack - 0x3b0 | stack - 0x4e0
  let mut v96: u32; // stack - 0x39c | w22 | w25 | w28
  let mut v97: i64; // q0 | stack - 0x398 | stack - 0x458
  let mut v98: u64; // q1 | stack - 0x2f8 | stack - 0x388 | stack - 0x448 | x8
  let mut v99: u64; // d0 | stack - 0x2f0 | stack - 0x380
  let mut v100: u64; // q0 | stack - 0x2e8 | stack - 0x378
  let mut v101: u64; // stack - 0x360 | x1
  let mut v102: u64; // q0 | stack - 0x350 | x23
  let mut v103: u64; // stack - 0x348
  let mut v104: u64; // stack - 0x340
  let mut v105: u64; // stack - 0x330
  let mut v106: u64; // stack - 0x1b0 | stack - 0x328 | x8
  let mut v107: u32; // stack - 0x1bc | stack - 0x31c | w25
  let mut v108: u32; // stack - 0x314
  let mut v109: u32; // stack - 0x310 | stack - 0x3a0
  let mut v110: u32; // stack - 0x30c | stack - 0x39c
  let mut v111: i64; // d0 | q0 | q1 | stack - 0x308 | stack - 0x398 | x20
  let mut v112: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x238 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x2f8 | stack - 0x2fc | stack - 0x300 | stack - 0x388 | stack - 0x390 | stack - 0x3d0 | stack - 0x4e4 | stack - 0x4f4 | w10 | w21 | w26 | w28 | w8 | w9 | x0 | x19 | x22 | x27 | x28
  let mut v113: u32; // stack - 0x2e0 | stack - 0x300 | stack - 0x4f4 | w10 | w21 | w28 | w9
  let mut v114: u32; // stack - 0x2dc | stack - 0x2fc | stack - 0x4e4 | w26 | w8 | w9
  let mut v115: *mut [u8; 16]; // q0 | stack - 0x238 | stack - 0x2d8 | stack - 0x2f8 | x0 | x19 | x27 | x28
  let mut v116: u64; // d0 | d1 | stack - 0x2d0 | stack - 0x3b0
  let mut v117: u64; // d0 | stack - 0x2c0
  let mut v118: u64; // q0 | stack - 0x2b8
  let mut v119: u64; // d1 | stack - 0x2b0
  let mut v120: u64; // d0 | q1 | stack - 0x2a8
  let mut v121: u64; // d0 | q0 | stack - 0x2a0
  let mut v122: u64; // d0 | d1 | q0 | stack - 0x298 | w8
  let mut v123: u64; // d0 | q1 | stack - 0x288 | x0 | x26 | x8
  let mut v124: i64; // d0 | q0 | stack - 0x280 | stack - 0x398
  let mut v125: [u8; 16]; // d1 | q0 | q1 | stack - 0x278 | stack - 0x388 | stack - 0x390
  let mut v126: u32; // stack - 0x268
  let mut v127: u32; // stack - 0x264
  let mut v128: u64; // d0 | stack - 0x260 | stack - 0x358
  let mut v129: u64; // q0 | stack - 0x258 | stack - 0x350
  let mut v130: [u8; 16]; // d1 | q1 | stack - 0x250 | stack - 0x340 | stack - 0x348
  let mut v131: *mut [u8; 16]; // d1 | stack - 0x230 | stack - 0x518 | x1 | x11 | x25 | x8
  let mut v132: u32; // stack - 0x224
  let mut v133: u64; // stack - 0x220
  let mut v134: *mut [u8; 16]; // d0 | stack - 0x1c0 | stack - 0x218 | stack - 0x238 | stack - 0x430 | stack - 0x500 | stack - 0x558 | x0 | x19 | x21 | x27 | x3 | x5 | x8
  let mut v135: *mut [u8; 16]; // q0 | stack - 0x210 | stack - 0x230 | stack - 0x518 | x0 | x1 | x2 | x25 | x8
  let mut v136: *mut u32; // stack - 0x208 | stack - 0x320 | stack - 0x528 | x0 | x13 | x22 | x8
  let mut v137: u32; // stack - 0x200
  let mut v138: u32; // stack - 0x1fc
  let mut v139: u32; // stack - 0x1f8
  let mut v140: u64; // stack - 0x1f4
  let mut v141: u16; // stack - 0x1ec
  let mut v142: u8; // stack - 0x1ea
  let mut v143: [u8; 7]; // stack - 0x1e9
  let mut v144: u16; // stack - 0x1e2 | w8
  let mut v145: u32; // stack - 0x1dc | stack - 0x3ec | w22 | w26
  let mut v146: *mut [u8; 16]; // stack - 0x1d8 | stack - 0x3e8 | x0 | x23 | x8
  let mut v147: [u8; 16]; // q0 | q1 | ram 0x108292ef0 | stack - 0x1d0 | stack - 0x318 | stack - 0x3e0 | stack - 0x550
  let mut v148: u32; // stack - 0x1bc | stack - 0x31c | w25
  let mut v149: u32; // stack - 0x1b8 | stack - 0x318
  let mut v150: u32; // stack - 0x1b4 | stack - 0x314
  let mut v151: u32; // stack - 0x1b0 | stack - 0x310
  let mut v152: u32; // stack - 0x1ac | stack - 0x30c
  let mut v153: i64; // q1 | stack - 0x1a8 | stack - 0x308
  let mut v154: u64; // d0 | stack - 0x1a0 | stack - 0x300
  let mut v155: u64; // q0 | stack - 0x198 | stack - 0x2f8
  let mut v156: u64; // d1 | stack - 0x190 | stack - 0x2f0
  let mut v157: u64; // q1 | stack - 0x188 | stack - 0x2e8
  let mut v158: u64; // d0 | stack - 0x180
  let mut v159: *mut [u8; 16]; // q0 | stack - 0x178 | stack - 0x2d8
  let mut v160: u64; // d1 | stack - 0x170 | stack - 0x2d0
  let mut v161: u64; // q1 | stack - 0x168 | stack - 0x2c8
  let mut v162: u64; // d0 | stack - 0x160 | stack - 0x2c0
  let mut v163: u64; // q0 | stack - 0x158 | stack - 0x2b8
  let mut v164: u64; // d1 | stack - 0x150 | stack - 0x2b0
  let mut v165: u64; // q1 | stack - 0x148 | stack - 0x2a8
  let mut v166: u64; // d0 | stack - 0x140 | stack - 0x2a0
  let mut v167: u64; // q0 | stack - 0x138 | stack - 0x298
  let mut v168: *mut i64; // d1 | stack - 0x130 | stack - 0x290
  let mut v169: u64; // q1 | stack - 0x128 | stack - 0x288
  let mut v170: i64; // d0 | stack - 0x120 | stack - 0x280
  let mut v171: u64; // q0 | stack - 0x118 | stack - 0x278
  let mut v172: u64; // d1 | stack - 0x110 | stack - 0x270
  let mut v173: u64; // q1 | stack - 0x108
  let mut v174: u64; // d0 | stack - 0x100 | stack - 0x260
  let mut v175: u64; // q0 | stack - 0x258 | stack - 0xf8
  let mut v176: u64; // d1 | stack - 0x250 | stack - 0xf0
  let mut v177: u64; // q1 | stack - 0x248 | stack - 0xe8
  let mut v178: u64; // d0 | stack - 0x240 | stack - 0xe0
  let mut v179: u64; // q0 | stack - 0x238 | stack - 0xd8
  let mut v180: *mut [u8; 16]; // d1 | stack - 0x230 | stack - 0xd0
  let mut v181: u64; // q1 | stack - 0xc8
  
  v65 = core::ptr::null_mut__;
  v5 = *((*a6 as i64 + 8) as *mut u32);
  v6 = *((*a6 as i64 + 0xc) as *mut u32);
  v59 = v6 as u64;
  v53 = *(a6[1] as *mut *mut [u8; 16]);
  if (v53 != 0xffffffffffffffff as *mut [u8; 16] && (v40 = *(((*v53 as i64 + 8) as *mut u32) as *mut i64), *(((*v53 as i64 + 8) as *mut u32) as *mut i64) = v40 + 1, v40 < 0)) {
    (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v4 = 25.0;
  if a4 as i32 == 0 {
    v4 = *((a5 + 0x1b3c) as *mut f32) * 0.6;
  }
  v57 = ((v4).to_bits() as u64) as *mut [u8; 16];
  v62._0_16_ = *((a6[1] as i64 + 8) as *mut [u8; 16]);
  v40 = *(*a6 as *mut i64);
  *((v40 + 0x568) as *mut i64) = *((v40 + 0x568) as *mut i64) + 1;
  v56 = *((v40 + 0x48) as *mut *mut u32);
  v50 = &mut v56[4];
  if *(v50 as *mut i64) != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&mut v56[4],a2,0xffffffff);
    v60 = *(&mut v56[10] as *mut *mut [u8; 16]);
    v47 = (v56[0xc] as u64) as *mut [u8; 16];
    v58 = a3;
    if v60 <= v47 {
// label_1039af148:
      if (0xfffffffe as *mut [u8; 16]) < v60 {
        /* kuna: unstructured goto to label_1039b0158 */ panic!("kuna: unstructured goto to label_1039b0158");
      }
      if v60 == *(&mut v56[6] as *mut *mut [u8; 16]) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v56[6]);
      }
      v45 = (*(&mut v56[8] as *mut i64) + v60 as i64 * 0x10) as *mut u64;
      v50 = 0x1 as *mut u32;
      *v45 = 1;
      *(&mut v45[1] as *mut u32) = 1;
      *(&mut v56[10] as *mut i64) = *v60 as i64 + 1;
      v56[0xc] = v60 as i32 + 1;
      /* kuna: unstructured goto to label_1039af194 */ panic!("kuna: unstructured goto to label_1039af194");
    }
  }
  else {
    v50[0] = 8;
    v50[1] = 0;
    v60 = *(&mut v56[10] as *mut *mut [u8; 16]);
    v47 = (v56[0xc] as u64) as *mut [u8; 16];
    if v60 <= v47 {
      /* kuna: unstructured goto to label_1039af148 */ panic!("kuna: unstructured goto to label_1039af148");
    }
  }
  v43 = (*(&mut v56[8] as *mut i64) + v47 as i64 * 0x10) as *mut u32;
  v7 = v43[2];
  v50 = ((v7 | 1) as u64) as *mut u32;
  v56[0xc] = *v43;
  v43[0] = 1;
  v43[1] = 0;
  v43[2] = v7 | 1;
  v60 = v47;
// label_1039af194:
  v70 = (a3 as u64 & 0xffffffff) as *mut [u8; 16];
  v56[0xd] = v56[0xd] + 1;
  v43 = &mut v56[4];
  if *(v43 as *mut i64) == 8 {
    *(v43 as *mut i64) = v61;
    v51 = v50;
    v50 = v56;
    /* kuna: unstructured goto to label_1039af1b8 */ panic!("kuna: unstructured goto to label_1039af1b8");
  }
// label_1039af30c:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v43,0);
  v51 = v50;
// label_1039af1b8:
  v58 = &mut v18 as *mut [u8; 16];
  v48 = *((v40 + 0x48) as *mut i64);
  loop {
    v41 = *((v48 + 8) as *mut i64);
    while v41 != -1 {
      v47 = v58;
      if v41 < 0 {
        /* kuna: unstructured goto to label_1039b00c8 */ panic!("kuna: unstructured goto to label_1039b00c8");
      }
      v1 = v41 + 1;
      v2 = *((v48 + 8) as *mut i64);
      v3 = v2 == v41;
      v41 = v2;
      if v3 {
        *((v48 + 8) as *mut i64) = v1;
        v69 = v57 as u32;
        v20 = SUB84(v51,0);
        v81 = SUB84(v60,0);
        v67._0_16_ = dat_108292e30;
        v84 = SUB168(dat_108292e30,8);
        v83 = SUB168(dat_108292e30,0);
        v82 = v48;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,&mut v20);
        v95._0_16_ = v62._0_16_;
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v21,&mut v20);
        v30 = v40;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v22,a1);
        v63._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0);
        v48 = SUB168(v63._0_16_,8);
        v57 = SUB168(v63._0_16_,0);
        if v48 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v63._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v48,v57);
          v46 = SUB168(v63._0_16_,8);
          v47 = SUB168(v63._0_16_,0);
        }
        else {
          v46 = 0;
          v47 = v57;
        }
        v68 = v51;
        if v47 == core::ptr::null_mut__ {
          v43 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v57,v48) as *mut u32;
          v50 = v52;
          /* kuna: unstructured goto to label_1039af30c */ panic!("kuna: unstructured goto to label_1039af30c");
        }
        v62._8_8_ = 1;
        v62._0_8_ = 1;
        *v47 = v62._0_16_;
        v101 = 0;
        *((v40 + 0x568) as *mut i64) = *((v40 + 0x568) as *mut i64) + 1;
        v57 = *((v40 + 0x48) as *mut *mut [u8; 16]);
        v72 = v6; // branch-flip
        v33 = v47;
        if *(v57[1] as *mut i64) != 0 {
          __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&mut v57[1],v46,0xffffffff);
          v56 = *(&mut v57[2][8] as *mut *mut u32);
          v50 = (*(v57[3] as *mut u32) as u64) as *mut u32;
          if v50 < v56 {
            /* kuna: unstructured goto to label_1039af2cc */ panic!("kuna: unstructured goto to label_1039af2cc");
          }
// label_1039af340:
          if (0xfffffffe as *mut u32) < v56 {
            /* kuna: unstructured goto to label_1039b0158 */ panic!("kuna: unstructured goto to label_1039b0158");
          }
          if v56 == *(&mut v57[1][8] as *mut *mut u32) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v57[1][8]);
          }
          v45 = (*(v57[2] as *mut i64) + v56 as i64 * 0x10) as *mut u64;
          v59 = 1;
          *v45 = 1;
          *(&mut v45[1] as *mut u32) = 1;
          *(&mut v57[2][8] as *mut i64) = v56 as i64 + 1;
          *(v57[3] as *mut i32) = v56 as i32 + 1;
        }
        else {
          *(v57[1] as *mut u64) = 8;
          v56 = *(&mut v57[2][8] as *mut *mut u32);
          v50 = (*(v57[3] as *mut u32) as u64) as *mut u32;
          if v56 <= v50 {
            /* kuna: unstructured goto to label_1039af340 */ panic!("kuna: unstructured goto to label_1039af340");
          }
// label_1039af2cc:
          v45 = (*(v57[2] as *mut i64) + v50 as i64 * 0x10) as *mut u64;
          v7 = *(&mut v45[1] as *mut u32);
          v59 = (v7 | 1) as u64;
          *(v57[3] as *mut u32) = *(v45 as *mut u32);
          *v45 = 1;
          *(&mut v45[1] as *mut u32) = v7 | 1;
          v56 = v50;
        }
        *(&mut v57[3][4] as *mut i32) = *(&mut v57[3][4] as *mut i32) + 1;
        v47 = &mut v57[1];
        if *(*v47 as *mut i64) == 8 {
          *(*v47 as *mut i64) = v61;
          v54 = v53;
          v45 = a0;
          v55 = a1;
          /* kuna: unstructured goto to label_1039af3a4 */ panic!("kuna: unstructured goto to label_1039af3a4");
        }
        /* kuna: unstructured goto to label_1039b0170 */ panic!("kuna: unstructured goto to label_1039b0170");
      }
    }
    InstructionSynchronizationBarrier();
  }
// label_1039b0170:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v47,0);
  v54 = v53;
  v45 = a0;
  v55 = a1;
// label_1039af3a4:
  v62._0_16_ = dat_108292ef0;
  v49 = *((v40 + 0x48) as *mut *mut [u8; 16]);
  loop {
    v48 = *(&mut (*v49)[8] as *mut i64);
    while v48 != -1 {
      v53 = v54;
      a0 = v45;
      a1 = v55;
      v50 = v56;
      v47 = v58;
      if v48 < 0 {
        /* kuna: unstructured goto to label_1039b00c8 */ panic!("kuna: unstructured goto to label_1039b00c8");
      }
      v2 = v48 + 1;
      v41 = *(&mut (*v49)[8] as *mut i64);
      v3 = v41 == v48;
      v48 = v41;
      if v3 {
        *(&mut (*v49)[8] as *mut i64) = v2;
        v23 = v59 as u32;
        v145 = v56 as u32;
        v147._0_16_ = dat_108292ef0;
        v146 = v49;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,&mut v23);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v24,&mut v23);
        v26._1_7_ = SUB87((v40 as u64) >> 8,0);
        v26[0] = v40 as u8;
        __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v25,v26);
        v27 = 0;
        v102 = 1;
        v103 = 0;
        v152 = 0;
        v151 = 0x60000020;
        v148 = ((&mut v27 as u64) >> 0x20) as u32;
        v28 = &mut v27 as u32;
        v150 = 1;
        v149 = 0x97580d0;
        v42 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(&mut v33[1],v101,&mut v28);
        if v42 != 0 { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(s_108293afc,0x37,v39,0x109757d70,0x109758100);
// label_1039b01a0:
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109756918);
// label_1039b01ac:
          v62._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v46 = SUB168(v62._0_16_,8);
          v48 = SUB168(v62._0_16_,0);
          *(&mut (*v57)[8] as *mut u64) = v46;
          v57[1][0] = 1;
        }
        else {
          v46 = v102;
          v59 = v27;
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v28,v102,v103);
          if v59 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v59,1);
          }
          if 0x19 <= (v122 as u8) {
            v48 = *v29;
            *v29 = v48 + -1;
            LORelease();
            if v48 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v29);
            }
          }
          v122 = CONCAT44(v148,v28);
          v29 = CONCAT44(v150,v149) as *mut i64;
          v123 = CONCAT44(v152,v151);
          memcpy(&mut v28,&mut v25,0x118);
          if v87 != 0xffffffffffffffff as *mut u32 {
            v48 = *(&mut v87[2] as *mut i64);
            *(&mut v87[2] as *mut i64) = v48 + -1;
            LORelease();
            if v48 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
            }
          }
          if *((v40 + 0x148) as *mut i64) != 0 { // branch-flip
            v111 = *((*((v40 + 0x140) as *mut i64) + *((v40 + 0x148) as *mut i64) * 8 + -8) as *mut i64);
          }
          else {
            v111 = 0;
          }
          v71 = a4 as u32;
          v112._0_16_ = *v58;
          v8._0_16_ = v58[1];
          v110 = SUB164(v62._0_16_,0xc);
          v109 = SUB164(v62._0_16_,8);
          v108 = SUB164(v62._0_16_,4);
          v38 = SUB164(v62._0_16_,0);
          v25 = 5;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v40,&mut v25);
          a0 = &mut v27;
          a1 = &mut v23 as *mut [u8; 16];
          v56 = &mut v28;
          __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&mut v27,v40 + 0x28,&mut v23,&mut v28);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v40);
          v57 = v92;
          v7 = v91;
          v6 = v21;
          v47 = (v21 as u64) as *mut [u8; 16];
          v59 = v91 as u64;
          if (v92 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(&mut (*v92)[8] as *mut i64), *(&mut (*v92)[8] as *mut i64) = v48 + 1, v48 < 0)) {
            (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
            return;
          }
          v147._0_16_ = v93._0_16_;
          v23 = v21;
          v145 = v91;
          v146 = v92;
          v148 = ((a1 as u64) >> 0x20) as u32;
          v28 = a1 as u32;
          v26[0] = 0;
          v107 = ((v56 as u64) >> 0x20) as u32;
          v25 = v56 as u32;
          v108 = ((a0 as u64) >> 0x20) as u32;
          v38 = SUB84(a0,0);
          v110 = ((v26 as u64) >> 0x20) as u32;
          v109 = v26 as u32;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v40,&mut v27,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::inbox::Inbox_,0x15,&mut v25,0x109756ac0);
          v58 = v47;
          a4 = &mut v30 as *mut [u8; 16];
          v65 = v45;
          v66 = v55;
          if v26[0] & 1 == 0 {
            /* kuna: unstructured goto to label_1039b01a0 */ panic!("kuna: unstructured goto to label_1039b01a0");
          }
          v62._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v40 + 0x28,v27 & 0xffffffff,v27._4_4_);
          v50 = SUB168(v62._0_16_,0);
          if v50 == core::ptr::null_mut__ {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_common::inbox::InboxDelegate__,4,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::inbox::Inbox_,0x15,0x109755ed0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          (**((SUB168(v62._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v25);
          if CONCAT44(v108,v38) != -0x686a0ebdb8340ba1 || CONCAT44(v107,v25) != -0x163659dbecf84055 {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_common::inbox::InboxDelegate__,4,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::inbox::Inbox_,0x15,0x109755ed0);
          }
          __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,&mut v50[0x1a]);
          v46 = v18;
          if (v57 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(&mut (*v57)[8] as *mut i64), *(&mut (*v57)[8] as *mut i64) = v48 + 1, v48 < 0)) {
            (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u32;
          if v56 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1039b0104 */ panic!("kuna: unstructured goto to label_1039b0104");
          }
          *v56 = v6;
          v56[1] = v7;
          *(&mut v56[2] as *mut *mut [u8; 16]) = v57;
          *(&mut v56[4] as *mut [u8; 16]) = v93._0_16_;
          *(&mut v56[8] as *mut u64) = v46;
          __RNvMst_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window18new_focus_listener(&mut v25,a5,v56,0x109755d40);
          v50 = CONCAT44(v107,v25) as *mut u32;
          v47 = CONCAT44(v108,v38) as *mut [u8; 16];
          a0 = CONCAT44(v110,v109) as *mut u64;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
          if v44 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1039b0110 */ panic!("kuna: unstructured goto to label_1039b0110");
          }
          *v44 = a0 as u64;
          v108 = ((v44 as u64) >> 0x20) as u32;
          v38 = SUB84(v44,0);
          v110 = 1;
          v109 = 0x9755d68;
          v25 = 4;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v40,&mut v25);
          __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(v50,v47);
          v59 = __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState3new(0,0);
          v31 = 0;
          v105 = 8;
          v106 = 0;
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_10KeyContext3addReECs5yj3heXl1W2_12delta_common(&mut v31,0x1082937a7,6);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_10KeyContext3addReECs5yj3heXl1W2_12delta_common(&mut v31,_menuhost_,4);
          v150 = ((v105 as u64) >> 0x20) as u32;
          v149 = v105 as u32;
          v148 = ((v31 as u64) >> 0x20) as u32;
          v28 = v31 as u32;
          v152 = ((v106 as u64) >> 0x20) as u32;
          v151 = v106 as u32;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
          v58 = v47;
          v49 = &mut v30 as *mut [u8; 16];
          if a4 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1039b011c */ panic!("kuna: unstructured goto to label_1039b011c");
          }
          v63._8_8_ = 1;
          v63._0_8_ = 1;
          *a4 = v63._0_16_;
          *((&mut a4[1] as i64 + 0) as *mut u32) = 0;
          *((&mut a4[1] as i64 + 4) as *mut u32) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
          if v58 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1039b0104 */ panic!("kuna: unstructured goto to label_1039b0104");
          }
          v64._8_8_ = 1;
          v64._0_8_ = 1;
          *v58 = v64._0_16_;
          *(v58[1] as *mut u32) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u32;
          if v56 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1039b0128 */ panic!("kuna: unstructured goto to label_1039b0128");
          }
          v57 = (*dat_1099fcff8)() as *mut [u8; 16];
          if v57[1][0] != 0x1 {
            /* kuna: unstructured goto to label_1039b01ac */ panic!("kuna: unstructured goto to label_1039b01ac");
          }
          v48 = *(*v57 as *mut i64);
          v46 = *(&mut (*v57)[8] as *mut u64);
        }
        *(*v57 as *mut i64) = v48 + 1;
        v56[0] = 1;
        v56[1] = 0;
        v56[2] = 1;
        v56[3] = 0;
        v56[4] = 0;
        v17 = dat_109757d50;
        v16 = dat_109757d48;
        v15 = dat_109757d40;
        v56[5] = 0;
        *(&mut v56[6] as *mut u64) = dat_109757d38;
        *(&mut v56[8] as *mut u64) = v15;
        *(&mut v56[10] as *mut u64) = v16;
        *(&mut v56[0xc] as *mut u64) = v17;
        *(&mut v56[0xe] as *mut i64) = v48;
        *(&mut v56[0x10] as *mut u64) = v46;
        v108 = 0;
        v38 = 0;
        v107 = 0;
        v25 = 0;
        v110 = v96;
        v109 = v34;
        v111 = v97;
        v112._0_8_ = v22;
        v112._8_8_ = v98;
        v8._0_8_ = v99;
        v8._8_8_ = v100;
        v114 = v72;
        v116 = v95._0_8_;
        v36 = v95._8_8_;
        v117 = 0;
        v118 = 8;
        v119 = 0;
        v120 = 0;
        v121 = CONCAT71(v121._1_7_,v70 as u8);
        v29 = core::ptr::null_mut__;
        v130._8_8_ = v104;
        v130._0_8_ = v103;
        v128 = v27;
        v129 = v102;
        v57 = 0xffffffffffffffff as *mut [u8; 16];
        v124 = -1;
        v142 = 2;
        v37 = 0xfffffffe;
        v141 = 0x101;
        v12._4_4_ = v148;
        v12._0_4_ = v28;
        v12._8_4_ = v149;
        v12._12_4_ = v150;
        v131 = CONCAT44(v152,v151) as *mut [u8; 16];
        v133 = 0x41c0000000000001;
        v47 = v26 as *mut [u8; 16];
        v138 = 0;
        v137 = 0;
        v139 = 0;
        v148 = 0;
        v28 = 0;
        v150 = 0;
        v149 = 1;
        v152 = 0;
        v151 = 0;
        v113 = v5;
        v115 = v54;
        v123 = v59;
        v134 = a4;
        v135 = v58;
        v136 = v56;
        __RNvMs_Cs799Gla8eRxL_6pickerINtB4_6PickerNtNtCs5yj3heXl1W2_12delta_common5inbox13InboxDelegateE14update_matchesBG_(&mut v25,&mut v28,a5,&mut v30);
        v174 = v128;
        v175 = v129;
        v176 = v130._0_8_;
        v177 = v130._8_8_;
        v181 = CONCAT44(v132,v37);
        v178 = v12._0_8_;
        v179 = v12._8_8_;
        v180 = v131;
        v166 = v121;
        v167 = v122;
        v168 = v29;
        v169 = v123;
        v173 = CONCAT44(v127,v126);
        v170 = v124;
        v171 = v125._0_8_;
        v172 = v125._8_8_;
        v158 = CONCAT44(v114,v113);
        v159 = v115;
        v160 = v116;
        v161 = v36;
        v162 = v117;
        v163 = v118;
        v164 = v119;
        v165 = v120;
        v148 = v107;
        v28 = v25;
        v150 = v108;
        v149 = v38;
        v152 = v110;
        v151 = v109;
        v153 = v111;
        v154 = v112._0_8_;
        v155 = v112._8_8_;
        v156 = v8._0_8_;
        v157 = v8._8_8_;
        v26._1_7_ = SUB87((v134 as u64) >> 8,0);
        v26[0] = v134 as u8;
        v24 = v135;
        v88 = v137;
        v87 = v136;
        v11._4_4_ = v139;
        v11._0_4_ = v138;
        v11._8_8_ = v140;
        v90._0_12_ = SUB1612(v11._0_16_,4);
        v89 = v138;
        v85 = CONCAT71(v143,v142);
        v86 = v144;
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v18);
        v48 = *v32[0];
        *v32[0] = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(v32);
        }
        a0 = (v71 as u64) as *mut u64;
        a1 = (v69 as u64) as *mut [u8; 16];
        if v146 != 0xffffffffffffffff as *mut [u8; 16] {
          v48 = *(&mut (*v146)[8] as *mut i64);
          *(&mut (*v146)[8] as *mut i64) = v48 + -1;
          LORelease();
          if v48 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v146,0x50,8);
          }
        }
        v48 = *(*v33 as *mut i64);
        *(*v33 as *mut i64) = v48 + -1;
        LORelease();
        v59 = v72 as u64;
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33);
        }
        if v92 != 0xffffffffffffffff as *mut [u8; 16] {
          v48 = *(&mut (*v92)[8] as *mut i64);
          *(&mut (*v92)[8] as *mut i64) = v48 + -1;
          LORelease();
          if v48 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,0x50,8);
          }
        }
        if *((v40 + 0x148) as *mut i64) != 0 { // branch-flip
          v111 = *((*((v40 + 0x140) as *mut i64) + *((v40 + 0x148) as *mut i64) * 8 + -8) as *mut i64);
        }
        else {
          v111 = 0;
        }
        v112._0_16_ = v19._0_16_;
        v8._0_16_ = v94._0_16_;
        v110 = SUB164(v67._0_16_,0xc);
        v109 = SUB164(v67._0_16_,8);
        v108 = SUB164(v67._0_16_,4);
        v38 = SUB164(v67._0_16_,0);
        v25 = 5;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v40,&mut v25);
        v22 = v83;
        v97 = v82;
        v98 = v84;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs5yj3heXl1W2_12delta_common(v40 + 0x58,v68,v60);
        v34 = v68 as u32;
        v96 = v60 as u32;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,0x10) as *mut u64;
        v50 = v68;
        v58 = v47;
        if v45 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1039b0134 */ panic!("kuna: unstructured goto to label_1039b0134");
        }
        v45[0x18] = v174;
        v45[0x19] = v175;
        v45[0x1a] = v176;
        v45[0x1b] = v177;
        v45[0x1c] = v178;
        v45[0x1d] = v179;
        v45[0x1e] = v180 as u64;
        v45[0x1f] = v181;
        v45[0x10] = v166;
        v45[0x11] = v167;
        v45[0x12] = v168 as u64;
        v45[0x13] = v169;
        v45[0x14] = v170;
        v45[0x15] = v171;
        v45[0x16] = v172;
        v45[0x17] = v173;
        v45[8] = v158;
        v45[9] = v159 as u64;
        v45[10] = v160;
        v45[0xb] = v161;
        v45[0xc] = v162;
        v45[0xd] = v163;
        v45[0xe] = v164;
        v45[0xf] = v165;
        *v45 = CONCAT44(v148,v28);
        v45[1] = CONCAT44(v150,v149);
        v45[2] = CONCAT44(v152,v151);
        v45[3] = v153;
        v45[4] = v154;
        v45[5] = v155;
        v45[6] = v156;
        v45[7] = v157;
        *(&mut v45[0x20] as *mut u32) = v71;
        *((v45 as i64 + 0x104) as *mut u32) = v69;
        v9._8_4_ = v88;
        v9._0_8_ = v87 as u64;
        v9._12_4_ = v89;
        v45[0x21] = CONCAT71(v26._1_7_,v26[0]);
        v45[0x22] = v24 as u64;
        *(&mut v45[0x23] as *mut [u8; 16]) = v9._0_16_;
        v10._4_12_ = v90._0_12_;
        v10._0_4_ = v89;
        *((v45 as i64 + 0x124) as *mut [u8; 16]) = v10._0_16_;
        *((v45 as i64 + 0x134) as *mut u16) = 0;
        *((v45 as i64 + 0x136) as *mut u64) = v85;
        *((v45 as i64 + 0x13e) as *mut u16) = v86;
        v62._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCs5yj3heXl1W2_12delta_common(v40 + 0x28,v68,v60,v45,0x109755ee8);
        v45 = SUB168(v62._0_16_,8);
        v60 = (v5 as u64) as *mut [u8; 16];
        if SUB168(v62._0_16_,0) != 0 {
          if *v45 as *mut *const () != core::ptr::null_mut__ {
            (*(*v45 as *mut *const ()))();
          }
          if v45[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v62._0_16_,0),v45[1],v45[2]);
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v40);
        if (v54 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(((*v54 as i64 + 8) as *mut u32) as *mut i64), *(((*v54 as i64 + 8) as *mut u32) as *mut i64) = v48 + 1, v48 < 0)) {
          (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
          return;
        }
        a0 = (v34 as u64) as *mut u64;
        v50 = (v96 as u64) as *mut u32;
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v25,&mut v34);
        v112._4_4_ = v72;
        v112._0_4_ = v5;
        v112._8_8_ = v54 as u64;
        v8._0_16_ = *((a6[1] as i64 + 8) as *mut [u8; 16]);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
        a1 = a6;
        if v45 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1039b00f8 */ panic!("kuna: unstructured goto to label_1039b00f8");
        }
        *v45 = CONCAT44(v107,v25);
        v45[1] = CONCAT44(v108,v38);
        v45[2] = CONCAT44(v110,v109);
        v45[3] = v111;
        v45[4] = v112._0_8_;
        v45[5] = v112._8_8_;
        *(&mut v45[6] as *mut [u8; 16]) = v8._0_16_;
        v108 = SUB164(dat_10829a0b0,0xc);
        v38 = SUB164(dat_10829a0b0,8);
        v107 = SUB164(dat_10829a0b0,4);
        v25 = SUB164(dat_10829a0b0,0);
        v110 = ((v45 as u64) >> 0x20) as u32;
        v109 = v45 as u32;
        v111 = 0x10975caf0;
        v62._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App16new_subscription(v40,a0,v50,&mut v25);
        v57 = SUB168(v62._0_16_,8);
        a0 = SUB168(v62._0_16_,0);
        if (v54 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(((*v54 as i64 + 8) as *mut u32) as *mut i64), *(((*v54 as i64 + 8) as *mut u32) as *mut i64) = v48 + 1, v48 < 0)) {
          (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
          return;
        }
        v50 = (v34 as u64) as *mut u32;
        v47 = (v96 as u64) as *mut [u8; 16];
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v25,&mut v34);
        v112._8_8_ = v54 as u64;
        v8._0_16_ = *((a6[1] as i64 + 8) as *mut [u8; 16]);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
        if v45 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1039b00f8 */ panic!("kuna: unstructured goto to label_1039b00f8");
        }
        *v45 = CONCAT44(v107,v25);
        v45[1] = CONCAT44(v108,v38);
        v45[2] = CONCAT44(v110,v109);
        v45[3] = v111;
        *(&mut v45[4] as *mut [u8; 16]) = v112._0_16_;
        *(&mut v45[6] as *mut [u8; 16]) = v8._0_16_;
        v62._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(v40,v50,v47,v45,0x10975c7f8);
        v58 = SUB168(v62._0_16_,8);
        a4 = SUB168(v62._0_16_,0);
        if (v54 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(((*v54 as i64 + 8) as *mut u32) as *mut i64), *(((*v54 as i64 + 8) as *mut u32) as *mut i64) = v48 + 1, v48 < 0)) {
          (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
          return;
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v35,v40,0x109757dd8);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut u32;
        if v56 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1039b0140 */ panic!("kuna: unstructured goto to label_1039b0140");
        }
        v62._0_16_ = *((a6[1] as i64 + 8) as *mut [u8; 16]);
        *(&mut v56[0x14] as *mut [u8; 16]) = v75._0_16_;
        *(&mut v56[0x18] as *mut u64) = v76;
        *(&mut v56[0x1a] as *mut u64) = v77;
        *(&mut v56[0x1c] as *mut u64) = v78;
        *(&mut v56[0x1e] as *mut u64) = v79;
        *(&mut v56[4] as *mut [u8; 16]) = v62._0_16_;
        *(&mut v56[8] as *mut [u8; 16]) = v35._0_16_;
        *v56 = v5;
        v56[1] = v72;
        *(&mut v56[2] as *mut *mut [u8; 16]) = v54;
        *(&mut v56[0x20] as *mut u64) = v80;
        *(&mut v56[0xc] as *mut [u8; 16]) = v73._0_16_;
        *(&mut v56[0x10] as *mut [u8; 16]) = v74._0_16_;
        *(&mut v56[0x48] as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v45 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1039b014c */ panic!("kuna: unstructured goto to label_1039b014c");
        }
        *v45 = v56 as u64;
        v45[1] = 0x109756778;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs5yj3heXl1W2_12delta_common(v26,v40 + 0x298,v45,0x109756798,0x109757dd8);
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v25,a2);
        v50 = (v25 as u64) as *mut u32;
        v70 = v58; // branch-flip
        if v25 != 0 {
          v149 = v38;
          v148 = v107;
          v150 = v108;
          v153 = v111;
          v152 = v110;
          v151 = v109;
          v28 = v25;
          if (v54 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(((*v54 as i64 + 8) as *mut u32) as *mut i64), *(((*v54 as i64 + 8) as *mut u32) as *mut i64) = v48 + 1, v48 < 0)) {
            (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
            return;
          }
          v47 = (v107 as u64) as *mut [u8; 16];
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v25,&mut v28);
          v8._0_16_ = *((a6[1] as i64 + 8) as *mut [u8; 16]);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
          if v45 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1039b00f8 */ panic!("kuna: unstructured goto to label_1039b00f8");
          }
          *v45 = CONCAT44(v107,v25);
          v45[1] = CONCAT44(v108,v38);
          v45[2] = CONCAT44(v110,v109);
          v45[3] = v111;
          *(&mut v45[4] as *mut [u8; 16]) = v112._0_16_;
          *(&mut v45[6] as *mut [u8; 16]) = v8._0_16_;
          v62._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(v40,v50,v47,v45,0x10975c960);
          v46 = SUB168(v62._0_16_,0);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v28);
          v48 = CONCAT44(v150,v149);
          if v48 != -1 {
            v41 = *((v48 + 8) as *mut i64);
            *((v48 + 8) as *mut i64) = v41 + -1;
            LORelease();
            if v41 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,0x50,8);
            }
          }
          v48 = 1;
          v53 = SUB168(v62._0_16_,8);
        }
        else {
          v48 = 0;
          v46 = 0;
          v53 = v58;
        }
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,v66);
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v37);
        v120 = *a2;
        v121 = a2[1];
        v122 = a2[2];
        v29 = a2[3] as *mut i64;
        v123 = CONCAT44(v96,v34);
        v125._8_8_ = v98;
        v125._0_8_ = v22;
        v124 = v97;
        v133._0_5_ = CONCAT14(v71 as u8,v133 as u32);
        v113 = CONCAT31(v113._1_3_,0xff);
        v126 = 0;
        v107 = 0;
        v25 = 0;
        v112._8_8_ = v53 as u64;
        v112._0_8_ = v46;
        v130._8_8_ = a0 as u64;
        v12._8_8_ = a4 as u64;
        v12._0_8_ = v57 as u64;
        v8[1] = v26[1];
        v8[2] = v26[2];
        v8[3] = v26[3];
        v8[4] = v26[4];
        v8[5] = v26[5];
        v8[6] = v26[6];
        v8[7] = v26[7];
        v8[0] = v26[0];
        v8._8_8_ = v24 as u64;
        v111 = v48;
        v131 = v58;
        __RNvMs1_NtCs5yj3heXl1W2_12delta_common5inboxNtB5_12InboxPopover10sync_error(&mut v25,v40);
        v57 = (*((a5 + 0x1a20) as *mut u32) as u64) as *mut [u8; 16];
        v47 = (*((a5 + 0x1a24) as *mut u32) as u64) as *mut [u8; 16];
        a0 = (*(*v66 as *mut u32) as u64) as *mut u64;
        v50 = (*((*v66 as i64 + 4) as *mut u32) as u64) as *mut u32;
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v28,v66);
        if (v54 != 0xffffffffffffffff as *mut [u8; 16] && (v48 = *(((*v54 as i64 + 8) as *mut u32) as *mut i64), *(((*v54 as i64 + 8) as *mut u32) as *mut i64) = v48 + 1, v48 < 0)) {
          (*(SoftwareBreakpoint(1,0x1039b01c4) as *mut *const ()))();
          return;
        }
        a1 = (v5 as u64) as *mut [u8; 16];
        v59 = v72 as u64;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13ensure_window(v40,a1,v59,v57,v47);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u32;
        v53 = a4;
        a4 = v66;
        v60 = v54;
        if v56 != core::ptr::null_mut__ {
          *v56 = v5;
          v56[1] = v72;
          *(&mut v56[2] as *mut *mut [u8; 16]) = v54;
          v13._4_4_ = v148;
          v13._0_4_ = v28;
          v13._8_4_ = v149;
          v13._12_4_ = v150;
          v14._4_4_ = v152;
          v14._0_4_ = v151;
          v14._8_8_ = v153;
          *(&mut v56[4] as *mut [u8; 16]) = *((a6[1] as i64 + 8) as *mut [u8; 16]);
          *(&mut v56[8] as *mut [u8; 16]) = v13._0_16_;
          *(&mut v56[0xc] as *mut [u8; 16]) = v14._0_16_;
          v62._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(v40,a0,v50,v56,0x109755ea8);
          if CONCAT44(v107,v25) != 0 {
            __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v38);
            v40 = CONCAT44(v108,v38);
            if v40 != 0 {
              v45 = CONCAT44(v110,v109) as *mut u64;
              if *v45 as *mut *const () != core::ptr::null_mut__ {
                (*(*v45 as *mut *const ()))(v40);
              }
              if v45[1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v45[1],v45[2]);
              }
            }
          }
          v107 = 0;
          v25 = 1;
          v108 = SUB164(v62._0_16_,4);
          v38 = SUB164(v62._0_16_,0);
          v110 = SUB164(v62._0_16_,0xc);
          v109 = SUB164(v62._0_16_,8);
          memcpy(v65,&mut v25,0x108);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v66);
          v40 = *((*v66 as i64 + 8) as *mut i64);
          if v40 == -1 {
            return;
          }
          v48 = *((v40 + 8) as *mut i64);
          *((v40 + 8) as *mut i64) = v48 + -1;
          LORelease();
          if v48 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
          return;
        }
        /* kuna: unstructured goto to label_1039b00f8 */ panic!("kuna: unstructured goto to label_1039b00f8");
      }
    }
    InstructionSynchronizationBarrier();
  }
// label_1039b00c8:
  v107 = 1;
  v25 = 0x975a850;
  v108 = 1;
  v38 = 0x389a280;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093b89ba,&mut v25,0x10975a860);
// label_1039b00f8:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
// label_1039b0104:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_1039b0110:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
  v58 = v47;
  v49 = a4;
// label_1039b011c:
  a4 = v49;
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_1039b0128:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_1039b0134:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x140);
// label_1039b0140:
  v56 = v50;
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
// label_1039b014c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1039b0158:
  v47 = __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(0x10829c455,0xf,0x109763a88) as *mut [u8; 16];
  /* kuna: unstructured goto to label_1039b0170 */ panic!("kuna: unstructured goto to label_1039b0170");
}
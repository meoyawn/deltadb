// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c6c3e0
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread
// Demangled: <delta_app::DeltaWindow>::select_thread

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: *mut i64)
{
  let mut v1: *mut u64; // stack - 0x1d8 | x1 | x24
  let mut v2: *mut i32; // stack - 0x308 | x25
  let mut v3: u8; // stack - 0x180 | stack - 0x4f8 | stack - 0x72 | w21 | w23 | w27 | w8
  let mut v4: u8; // stack - 0x180 | w8
  let mut v5: u8; // stack - 0x1d8 | stack - 0x1e0 | stack - 0x308 | w21
  let mut v6: u32; // stack - 0x1d0 | stack - 0x1e0 | stack - 0x310
  let mut v7: [u8; 16]; // q1 | stack - 0x1b0 | stack - 0x2f1 | stack - 0x2f3 | stack - 0x2f7 | stack - 0x2f8
  let mut v8: [u8; 7]; // stack - 0x1d7 | stack - 0x307
  let mut v9: [u8; 16]; // q0 | q1 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1d0 | stack - 0x2f0 | stack - 0x2f7 | stack - 0x300 | stack - 0x310 | stack - 0x4f7 | stack - 0x530 | stack - 0x90 | stack - 0xa0 | stack - 0xaf | x1:x0
  let mut v10: [u8; 16]; // q1 | stack - 0x300 | stack - 0x520 | stack - 0xaf
  let mut v11: [u8; 16]; // q0 | stack - 0x1b7 | stack - 0x1d7 | stack - 0x310 | stack - 0xaf
  let mut v12: [u8; 16]; // q1 | stack - 0x300 | stack - 0xaf
  let mut v13: u32; // stack - 0x310
  let mut v14: u32; // stack - 0x1cc | stack - 0x1dc | stack - 0x30c
  let mut v15: u32; // stack - 0x30c
  let mut v16: u8; // stack - 0x1d8
  let mut v17: [u8; 7]; // stack - 0x1d7
  let mut v18: [u8; 7]; // stack - 0x1d7
  let mut v19: u32; // stack - 0x1d0 | stack - 0x1e0 | stack - 0x310 | w8
  let mut v20: u32; // stack - 0x410 | w8
  let mut v21: u32; // stack - 0x1e0 | stack - 0x310 | stack - 0x410 | stack - 0xb0 | w8
  let mut v22: i64; // stack - 0x500 | x21
  let mut v23: [u8; 48]; // stack - 0x340 | w8
  let mut v24: [u8; 8]; // d0 | q0 | stack - 0x310 | stack - 0x40c | stack - 0x410 | stack - 0x440 | stack - 0xb0 | w8
  let mut v25: *mut u8; // stack - 0x478 | x0 | x11 | x8
  let mut v26: u8; // stack - 0x4c9 | w8
  let mut v27: u64; // d0 | stack - 0x1e0 | stack - 0x4c8
  let mut v28: i32; // stack - 0x498 | w1 | w8
  let mut v29: *mut u64; // d0 | stack - 0x380 | stack - 0xb0 | w8 | x8
  let mut v30: u8; // stack - 0x72 | w21 | w8
  let mut v31: [u8; 16]; // q0 | stack - 0x360
  let mut v32: *mut u8; // stack - 0x80 | w8 | x8
  let mut v33: [u8; 17]; // stack - 0x71
  let mut v34: u32; // stack - 0x1cf | stack - 0x1d0 | stack - 0x1e0
  let mut v35: u8; // stack - 0x1c0
  let mut v36: u8; // stack - 0x1b8 | stack - 0x308
  let mut v37: u8; // stack - 0x1c8 | stack - 0x2f8
  let mut v38: bool; // tmpzr | w21 | zr
  let mut v39: bool; // tmpzr
  let mut v40: *mut u8; // stack - 0x478 | x0 | x11
  let mut v41: *mut u64; // stack - 0x1d8 | stack - 0x308 | x1 | x23 | x24
  let mut v42: u64; // x1
  let mut v43: *mut u8; // x2
  let mut v44: u8; // stack - 0x1d8 | stack - 0x308 | w8
  let mut v45: u64; // d0 | stack - 0x1c0 | stack - 0x2f0 | stack - 0x4d8 | stack - 0x511 | tmp_ldxn | x23 | x26 | x8 | x9
  let mut v46: u64; // d0 | q1 | stack - 0x1b8 | stack - 0x1cf | stack - 0x2f0 | tmp_ldxn | x10 | x25 | x8 | x9
  let mut v47: u64; // d0 | q1 | stack - 0x1a8 | stack - 0x1c7 | x8
  let mut v48: u64; // d0 | q0 | stack - 0x180 | stack - 0x1c7 | stack - 0x1c8 | stack - 0x1d8 | x1 | x23 | x8
  let mut v49: u64; // x8
  let mut v50: u64; // x9
  let mut v51: u64; // x9
  let mut v52: u64; // x9
  let mut v53: u64; // d0 | d1 | q0 | q1 | stack - 0x1bf | stack - 0x1c0 | stack - 0x1c1 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x2e8 | stack - 0x2f8 | stack - 0x310 | stack - 0x408 | x24 | x26 | x27 | x5 | x9
  let mut v54: *mut u8; // x11
  let mut v55: *mut u8; // x11
  let mut v56: *mut u8; // x11
  let mut v57: *mut u8; // x11
  let mut v58: u64; // q0 | stack - 0x1b8 | stack - 0x2e8 | stack - 0x500 | x10 | x21 | x25 | x9
  let mut v59: *mut [u8; 16]; // x23
  let mut v60: i64; // d0 | d1 | stack - 0x1d7 | stack - 0x1e0 | stack - 0x310 | tmp_ldxn | x0 | x23 | x24 | x25 | x8 | x9
  let mut v61: *mut u64; // x25 | x8
  let mut v62: u64; // d2 | q0 | q1 | stack - 0x1b8 | stack - 0x1b9 | stack - 0x1c8 | stack - 0x1d0 | x25 | x3
  let mut v63: u64; // q0 | stack - 0x2e8 | x9
  let mut v64: u64; // q0 | q2 | stack - 0x2e8
  let mut v65: u8; // stack - 0x4d8 | stack - 0x511
  let mut v66: [u8; 7]; // stack - 0x4d7 | stack - 0x510
  let mut v67: u8; // stack - 0x4f8 | w27
  let mut v68: [u8; 16]; // q0 | q1 | stack - 0x4ef | stack - 0x4f7 | stack - 0x530 | x10 | x8 | x9
  let mut v69: i32; // stack - 0x4e7 | w12
  let mut v70: [u8; 3]; // stack - 0x4e3
  let mut v71: i64; // stack - 0x4e0 | x8
  let mut v72: u8; // stack - 0x4d8 | stack - 0x511
  let mut v73: [u8; 7]; // stack - 0x4d7 | stack - 0x510
  let mut v74: u64; // q0 | stack - 0x1d8 | stack - 0x4c0
  let mut v75: [u8; 16]; // q1 | stack - 0x1d0 | stack - 0x4b8
  let mut v76: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x4a8
  let mut v77: u32; // stack - 0x494
  let mut v78: i64; // stack - 0x490 | x0
  let mut v79: u8; // stack - 0x470 | w10
  let mut v80: [u8; 7]; // stack - 0x46f
  let mut v81: u8; // stack - 0x468
  let mut v82: [u8; 7]; // stack - 0x467
  let mut v83: u8; // stack - 0x460
  let mut v84: u64; // d1 | stack - 0x45f
  let mut v85: [u8; 7]; // stack - 0x457
  let mut v86: u8; // stack - 0x1c1 | stack - 0x2f1 | stack - 0x450
  let mut v87: [u8; 7]; // stack - 0x2f0 | stack - 0x44f
  let mut v88: u64; // q0 | stack - 0x448
  let mut v89: u64; // d0 | stack - 0x440 | stack - 0xb0
  let mut v90: u64; // stack - 0x438
  let mut v91: u64; // d1 | stack - 0x430
  let mut v92: [u8; 7]; // stack - 0x3f8 | stack - 0x428 | stack - 0x98
  let mut v93: u8; // stack - 0x3f1 | stack - 0x421 | stack - 0x91
  let mut v94: [u8; 7]; // stack - 0x3f0 | stack - 0x420 | stack - 0x90
  let mut v95: u32; // stack - 0x40c
  let mut v96: u64; // q0 | stack - 0x408 | stack - 0xa8 | x27
  let mut v97: u64; // d0 | d1 | stack - 0x1c8 | stack - 0x400 | stack - 0xa0
  let mut v98: [u8; 7]; // stack - 0x3f8
  let mut v99: u8; // stack - 0x1b9 | stack - 0x3f1
  let mut v100: [u8; 7]; // stack - 0x3f0
  let mut v101: u8; // stack - 0x1b1 | stack - 0x3e9
  let mut v102: u64; // q2 | stack - 0x1b0 | stack - 0x3e8
  let mut v103: u64; // d3 | stack - 0x3e0
  let mut v104: u64; // q3 | stack - 0x3d8
  let mut v105: u64; // d2 | stack - 0x3d0
  let mut v106: u64; // q2 | stack - 0x190 | stack - 0x3c8
  let mut v107: u64; // d0 | stack - 0x188 | stack - 0x3c0
  let mut v108: u64; // q0 | stack - 0x180 | stack - 0x3b8
  let mut v109: u64; // d0 | d1 | stack - 0x178 | stack - 0x3b0
  let mut v110: u64; // q0 | q1 | stack - 0x170 | stack - 0x3a8
  let mut v111: u64; // d2 | stack - 0x168 | stack - 0x3a0
  let mut v112: u64; // q2 | stack - 0x160 | stack - 0x398
  let mut v113: u64; // stack - 0x158 | stack - 0x390 | x9
  let mut v114: *mut u32; // q0 | stack - 0x378 | stack - 0xa8 | x21
  let mut v115: *mut u8; // d1 | stack - 0x370 | stack - 0xa0 | x8
  let mut v116: u64; // q1 | stack - 0x368 | stack - 0x98
  let mut v117: *mut u8; // stack - 0x350 | x8
  let mut v118: u32; // stack - 0x1dc | stack - 0x30c | stack - 0x40c
  let mut v119: u8; // stack - 0x1d8 | stack - 0x308 | w8
  let mut v120: [u8; 7]; // stack - 0x1d7 | stack - 0x307
  let mut v121: u8; // stack - 0x300 | stack - 0xa0
  let mut v122: [u8; 7]; // stack - 0x2ff | stack - 0x9f
  let mut v123: u8; // stack - 0x1c8 | stack - 0x2f8
  let mut v124: i32; // stack - 0x1c7 | stack - 0x2f7 | w12
  let mut v125: u16; // stack - 0x1c3 | stack - 0x2f3
  let mut v126: u8; // stack - 0x1c1 | stack - 0x2f1 | stack - 0x3f1 | stack - 0x91
  let mut v127: [u8; 7]; // stack - 0x2f0
  let mut v128: u8; // stack - 0x1b9 | stack - 0x2e9
  let mut v129: u8; // stack - 0x1b8 | stack - 0x2e8 | stack - 0x3f1 | stack - 0x421 | stack - 0x91
  let mut v130: [u8; 6]; // stack - 0x1b7 | stack - 0x2e7
  let mut v131: u8; // stack - 0x2e1
  let mut v132: u64; // d1 | q0 | stack - 0x2e0
  let mut v133: u64; // q1 | stack - 0x2d8
  let mut v134: u64; // d0 | stack - 0x2d0
  let mut v135: u64; // q0 | stack - 0x2c8
  let mut v136: u64; // d1 | stack - 0x2c0
  let mut v137: u64; // q1 | stack - 0x2b8
  let mut v138: u64; // d0 | stack - 0x2b0
  let mut v139: u64; // q0 | stack - 0x2a8
  let mut v140: *mut *mut u8; // d1 | stack - 0x2a0
  let mut v141: u64; // q1 | stack - 0x298
  let mut v142: u64; // d0 | stack - 0x290
  let mut v143: u64; // q0 | stack - 0x288
  let mut v144: u64; // d1 | stack - 0x280
  let mut v145: u64; // q1 | stack - 0x278
  let mut v146: u64; // d0 | stack - 0x270
  let mut v147: u64; // q0 | stack - 0x268
  let mut v148: u64; // d1 | stack - 0x260
  let mut v149: u64; // q1 | stack - 0x258
  let mut v150: u64; // d0 | stack - 0x250
  let mut v151: u64; // q0 | stack - 0x248
  let mut v152: u64; // d1 | stack - 0x240
  let mut v153: u64; // q1 | stack - 0x238
  let mut v154: u32; // stack - 0x1cc | stack - 0x1dc | stack - 0x30c | stack - 0x7d | w8 | x8
  let mut v155: u8; // stack - 0x1d8 | stack - 0x308 | w8
  let mut v156: [u8; 7]; // stack - 0x1d7 | stack - 0x307
  let mut v157: u32; // stack - 0x1cc | stack - 0x1dc
  let mut v158: i32; // stack - 0x1c7 | stack - 0x2f7 | w14
  let mut v159: u16; // stack - 0x1c3 | stack - 0x2f3
  let mut v160: u8; // stack - 0x1c1 | stack - 0x2f1
  let mut v161: [u8; 6]; // stack - 0x1bf
  let mut v162: u8; // stack - 0x1b9 | stack - 0x3f1
  let mut v163: [u8; 6]; // stack - 0x1b7
  let mut v164: u8; // stack - 0x1b1 | stack - 0x3e9
  let mut v165: u64; // d0 | d1 | q2 | stack - 0x1b0 | stack - 0x3e8
  let mut v166: u8; // stack - 0x1a8 | stack - 0x2f8
  let mut v167: [u8; 7]; // stack - 0x1a7
  let mut v168: u8; // stack - 0x1a0
  let mut v169: [u8; 7]; // stack - 0x19f
  let mut v170: u8; // stack - 0x198 | stack - 0x2e8
  let mut v171: [u8; 7]; // stack - 0x197
  let mut v172: u64; // d0 | d1 | q2 | stack - 0x190 | stack - 0x2e0 | stack - 0x3c8
  let mut v173: u64; // d0 | q0 | q1 | stack - 0x188 | stack - 0x2d8 | stack - 0x3c0
  let mut v174: u64; // d0 | q0 | stack - 0x180 | stack - 0x2d0 | stack - 0x3b8 | w23 | x8
  let mut v175: u64; // d0 | d1 | q0 | stack - 0x178 | stack - 0x2c8 | stack - 0x3b0
  let mut v176: u64; // d1 | q0 | q1 | stack - 0x170 | stack - 0x2c0 | stack - 0x3a8
  let mut v177: u64; // d2 | q1 | stack - 0x168 | stack - 0x2b8 | stack - 0x3a0
  let mut v178: u64; // d0 | q2 | stack - 0x160 | stack - 0x2b0 | stack - 0x398
  let mut v179: u64; // q0 | stack - 0x158 | stack - 0x2a8 | stack - 0x390 | x9
  let mut v180: *mut *mut u8; // d1 | stack - 0x150 | stack - 0x2a0 | x8
  let mut v181: u64; // q1 | stack - 0x148 | stack - 0x298
  let mut v182: u64; // d0 | stack - 0x140 | stack - 0x290
  let mut v183: u64; // q0 | stack - 0x138 | stack - 0x288
  let mut v184: u64; // d1 | stack - 0x130 | stack - 0x280
  let mut v185: u64; // q1 | stack - 0x128 | stack - 0x278
  let mut v186: u64; // d0 | stack - 0x120 | stack - 0x270
  let mut v187: u64; // q0 | stack - 0x118 | stack - 0x268
  let mut v188: u64; // d1 | stack - 0x110 | stack - 0x260
  let mut v189: u64; // q1 | stack - 0x108 | stack - 0x258
  let mut v190: u64; // d0 | stack - 0x100 | stack - 0x250
  let mut v191: u64; // q0 | stack - 0x248 | stack - 0xf8
  let mut v192: u64; // d1 | stack - 0x240 | stack - 0xf0
  let mut v193: u64; // q1 | stack - 0x238 | stack - 0xe8
  let mut v194: u64; // stack - 0x300 | stack - 0xe0 | x2 | x26 | x27 | x28
  let mut v195: u8; // stack - 0xb8
  let mut v196: u64; // q0 | stack - 0x378 | stack - 0x438 | stack - 0xa8 | x0 | x9
  let mut v197: u8; // stack - 0xa0 | w10
  let mut v198: [u8; 7]; // stack - 0x9f
  let mut v199: [u8; 7]; // stack - 0x3f8 | stack - 0x428 | stack - 0x98
  let mut v200: u8; // stack - 0x3f1 | stack - 0x421 | stack - 0x91
  let mut v201: [u8; 7]; // stack - 0x3f0 | stack - 0x420 | stack - 0x90
  let mut v202: u8; // stack - 0x89
  let mut v203: u64; // q0 | stack - 0x88
  
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x10a]);
  *(&mut a0[0x10a] as *mut u8) = 0xff;
  *a0 = 0;
  v3 = *(&mut a0[0x8b] as *mut u8);
  if v3 == 2 {
    /* kuna: unstructured goto to label_100c6c4b8 */ panic!("kuna: unstructured goto to label_100c6c4b8");
  }
  if ((a0[0x8f] != *(&mut a1[2][8] as *mut i64) || a0[0x8e] != *(a1[2] as *mut i64) || (a0[0x8a] != *(*a1 as *mut i64))) || (v3 != (*a1)[8])) {
// label_100c6c4b0:
    *(&mut a0[0x8b] as *mut u8) = 2;
  }
  else if v3 & 1 != 0 { // branch-flip
    if *((a0 as i64 + 0x461) as *mut i64) != *(&mut a1[1][1] as *mut i64) || *((a0 as i64 + 0x459) as *mut i64) != *(&mut (*a1)[9] as *mut i64) {
      /* kuna: unstructured goto to label_100c6c4b0 */ panic!("kuna: unstructured goto to label_100c6c4b0");
    }
  }
  else if (*((a0 as i64 + 0x459) as *mut i64) != *(&mut (*a1)[9] as *mut i64) || *((a0 as i64 + 0x461) as *mut i64) != *(&mut a1[1][1] as *mut i64)) || *((a0 as i64 + 0x469) as *mut i32) != *(&mut a1[1][9] as *mut i32) {
    /* kuna: unstructured goto to label_100c6c4b0 */ panic!("kuna: unstructured goto to label_100c6c4b0");
  }
// label_100c6c4b8:
  v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,*(&mut a0[0x126] as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
  v60 = SUB168(v9._0_16_,0);
  if (v60 != 0 && ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v156,v155) == 0xc9d60661509f9b0 && CONCAT44(v154,v19) == -0x7d03343d044ebdfb)) {
    v58 = *((v60 + 0x20) as *mut i64);
    v3 = *((v60 + 0x28) as *mut u8);
    v9._0_16_ = *((v60 + 0x29) as *mut [u8; 16]);
    v10._0_16_ = *((v60 + 0x39) as *mut [u8; 16]);
    v45 = *((v60 + 0x48) as *mut i64);
    v66 = (v45 >> 8) as [u8; 7];
    v65 = v45 as u8;
    if v3 == 2 {
      /* kuna: unstructured goto to label_100c6c5f0 */ panic!("kuna: unstructured goto to label_100c6c5f0");
    }
    v48 = *((v60 + 0x39) as *mut u64);
    v35 = (v48 >> 0x38) as u8;
    v160 = (v48 >> 0x30) as u8;
    v159 = (v48 >> 0x20) as u16;
    v158 = v48 as i32;
    v162 = ((*((v60 + 0x41) as *mut u64) as u64) >> 0x30) as u8;
    v161 = *((v60 + 0x41) as *mut u64) as [u8; 6];
    v46 = *((v60 + 0x48) as *mut i64);
    v164 = (v46 >> 0x38) as u8;
    v163 = (v46 >> 8) as [u8; 6];
    v36 = v46 as u8;
    v11._0_16_ = *((v60 + 0x29) as *mut [u8; 16]);
    v37 = SUB161(v11._0_16_,0xf);
    v157 = SUB164(v11._0_16_,0xb);
    v34 = SUB164(v11._0_16_,7);
    v156 = SUB167(v11._0_16_,0);
    if ((v46 != *(&mut a1[2][8] as *mut i64) || CONCAT17(v162,CONCAT61(v161,v35)) != *(a1[2] as *mut i64) || (v58 != *(*a1 as *mut i64))) || (v3 != (*a1)[8])) {
// label_100c6c5d0:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a0[0x10c]);
      *(&mut a0[0x10c] as *mut u8) = 0xff;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow23dismiss_command_palette(a0,a2,a3);
    }
    else if v3 & 1 != 0 { // branch-flip
      if SUB168(v11._0_16_,8) != *(&mut a1[1][1] as *mut i64) || SUB168(v11._0_16_,0) != *(&mut (*a1)[9] as *mut i64) {
        /* kuna: unstructured goto to label_100c6c5d0 */ panic!("kuna: unstructured goto to label_100c6c5d0");
      }
    }
    else if (SUB168(v11._0_16_,0) != *(&mut (*a1)[9] as *mut i64) || SUB168(v11._0_16_,8) != *(&mut a1[1][1] as *mut i64)) || v48 & 0xffffffff != *(&mut a1[1][9] as *mut u32) as u64 {
      /* kuna: unstructured goto to label_100c6c5d0 */ panic!("kuna: unstructured goto to label_100c6c5d0");
    }
// label_100c6c5f0:
    if *(&mut a0[0x16d] as *mut i32) != 0 { // branch-flip
      v4 = *(&mut a0[0x81] as *mut u8);
      v48 = v174;
    }
    else {
      __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsd3o7nXBhynO_6thread8ThreadIdE6retainNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1r_11DeltaWindow13select_threads0_0EB1r_(&mut a0[0x59],a1);
      v60 = a0[0x5b];
      if v60 == a0[0x59] {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread8ThreadIdE8grow_oneCs5yj3heXl1W2_12delta_common(&mut a0[0x59]);
      }
      v59 = a0[0x5a] as *mut [u8; 16];
      if v60 != 0 {
        memmove(&mut v59[3],v59,v60 * 0x30);
      }
      v11._0_16_ = *a1;
      v53 = *(&mut a1[1][8] as *mut u64);
      v62 = *(a1[2] as *mut u64);
      v64 = *(&mut a1[2][8] as *mut u64);
      *(v59[1] as *mut u64) = *(a1[1] as *mut u64);
      *(&mut v59[1][8] as *mut u64) = v53;
      *(v59[2] as *mut u64) = v62;
      *(&mut v59[2][8] as *mut u64) = v64;
      *v59 = v11._0_16_;
      a0[0x5b] = v60 + 1;
      v4 = *(&mut a0[0x81] as *mut u8);
      v48 = v174;
    }
    if v4 == 2 {
      /* kuna: unstructured goto to label_100c6c718 */ panic!("kuna: unstructured goto to label_100c6c718");
    }
    v60 = *((a0 as i64 + 0x409) as *mut i64);
    v46 = *((a0 as i64 + 0x411) as *mut i64);
    v47 = *((a0 as i64 + 0x419) as *mut u64);
    v53 = *((a0 as i64 + 0x421) as *mut u64);
    v35 = (v47 >> 0x38) as u8;
    v160 = (v47 >> 0x30) as u8;
    v159 = (v47 >> 0x20) as u16;
    v158 = v47 as i32;
    v36 = ((v53 as u64) >> 0x38) as u8;
    v162 = ((v53 as u64) >> 0x30) as u8;
    v161 = v53 as [u8; 6];
    v11._0_16_ = *((a0 as i64 + 0x429) as *mut [u8; 16]);
    v166 = SUB161(v11._0_16_,0xf);
    v165 = SUB168(v11._0_16_,7);
    v164 = SUB161(v11._0_16_,6);
    v163 = SUB166(v11._0_16_,0);
    v168 = ((*((a0 as i64 + 0x439) as *mut u64) as u64) >> 0x38) as u8;
    v167 = *((a0 as i64 + 0x439) as *mut u64) as [u8; 7];
    v169 = *((a0 as i64 + 0x441) as *mut u64) as [u8; 7];
    v171 = ((a0[0x89] as u64) >> 8) as [u8; 7];
    v170 = a0[0x89] as u8;
    v34._0_1_ = ((v60 as u64) >> 0x38) as u8;
    v156 = v60 as [u8; 7];
    v37 = (v46 >> 0x38) as u8;
    v157 = (v46 >> 0x18) as u32;
    v34._1_3_ = v46 as [u8; 3];
    if ((CONCAT17(v164,CONCAT61(v163,v36)) != *(&mut a1[2][8] as *mut i64) || CONCAT17(v162,CONCAT61(v161,v35)) != *(a1[2] as *mut i64) || (a0[0x80] != *(*a1 as *mut i64))) || (v4 != (*a1)[8])) {
// label_100c6c710:
      *(&mut a0[0x81] as *mut u8) = 2;
    }
    else if v4 & 1 != 0 { // branch-flip
      if v46 != *(&mut a1[1][1] as *mut i64) || v60 != *(&mut (*a1)[9] as *mut i64) {
        /* kuna: unstructured goto to label_100c6c710 */ panic!("kuna: unstructured goto to label_100c6c710");
      }
    }
    else if (v60 != *(&mut (*a1)[9] as *mut i64) || v46 != *(&mut a1[1][1] as *mut i64)) || v47 & 0xffffffff != *(&mut a1[1][9] as *mut u32) as u64 {
      /* kuna: unstructured goto to label_100c6c710 */ panic!("kuna: unstructured goto to label_100c6c710");
    }
// label_100c6c718:
    v174 = v48;
    if *((a0 as i64 + 0x849) as *mut u8) == 0x2 {
      /* kuna: unstructured goto to label_100c6c808 */ panic!("kuna: unstructured goto to label_100c6c808");
    }
    v4 = *(&mut a0[0x109] as *mut u8);
    v174._1_7_ = (v48 >> 8) as [u8; 7];
    v174 = CONCAT71(v174._1_7_,v4);
    v169 = ((a0[0x105] as u64) >> 8) as [u8; 7];
    v168 = a0[0x105] as u8;
    v171 = ((a0[0x106] as u64) >> 8) as [u8; 7];
    v170 = a0[0x106] as u8;
    v172 = a0[0x107];
    v173 = a0[0x108];
    v53 = a0[0x100];
    v154 = ((a0[0xfd] as u64) >> 0x20) as u32;
    v19 = a0[0xfd] as u32;
    v156 = ((a0[0xfe] as u64) >> 8) as [u8; 7];
    v155 = a0[0xfe] as u8;
    v157 = ((a0[0xff] as u64) >> 0x20) as u32;
    v34 = a0[0xff] as u32;
    v160 = ((v53 as u64) >> 0x38) as u8;
    v159 = ((v53 as u64) >> 0x28) as u16;
    v158 = ((v53 as u64) >> 8) as i32;
    v37 = v53 as u8;
    v53 = a0[0x101];
    v62 = a0[0x102];
    v162 = ((v53 as u64) >> 0x38) as u8;
    v161 = ((v53 as u64) >> 8) as [u8; 6];
    v35 = v53 as u8;
    v164 = ((v62 as u64) >> 0x38) as u8;
    v163 = ((v62 as u64) >> 8) as [u8; 6];
    v36 = v62 as u8;
    v165 = a0[0x103];
    v167 = ((a0[0x104] as u64) >> 8) as [u8; 7];
    v166 = a0[0x104] as u8;
    v60 = 0x30;
    if v4 & 1 == 0 {
      v60 = 0;
    }
    v12._0_16_ = *((&mut v34 as i64 + v60) as *mut [u8; 16]);
    v46 = *(&mut (&mut v35)[v60] as *mut i64);
    v63 = *(&mut (&mut v36)[v60] as *mut i64);
    v126 = SUB161(v12._0_16_,0xf);
    v125 = SUB162(v12._0_16_,0xd);
    v124 = SUB164(v12._0_16_,9);
    v123 = SUB161(v12._0_16_,8);
    v122 = SUB167(v12._0_16_,1);
    v121 = SUB161(v12._0_16_,0);
    v128 = (v46 >> 0x38) as u8;
    v127 = v46 as [u8; 7];
    v131 = (v63 >> 0x38) as u8;
    v130 = (v63 >> 8) as [u8; 6];
    v129 = v63 as u8;
    v11._0_16_ = *((&mut v19 as i64 + v60) as *mut [u8; 16]);
    v120 = SUB167(v11._0_16_,9);
    v119 = SUB161(v11._0_16_,8);
    v118 = SUB164(v11._0_16_,4);
    v21 = SUB164(v11._0_16_,0);
    if ((v63 != *(&mut a1[2][8] as *mut i64) || v46 != *(a1[2] as *mut i64) || (SUB168(v11._0_16_,0) != *(*a1 as *mut i64))) || (v119 != (*a1)[8])) {
// label_100c6c7f4:
      v174._2_6_ = (v48 >> 0x10) as [u8; 6];
      v174._0_2_ = CONCAT11(2,v4);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v19);
    }
    else if v119 != b'\0' { // branch-flip
      if SUB168(v12._0_16_,1) != *(&mut a1[1][1] as *mut i64) || CONCAT17(v121,v120) != *(&mut (*a1)[9] as *mut i64) {
        /* kuna: unstructured goto to label_100c6c7f4 */ panic!("kuna: unstructured goto to label_100c6c7f4");
      }
    }
    else if (CONCAT17(v121,v120) != *(&mut (*a1)[9] as *mut i64) || SUB168(v12._0_16_,1) != *(&mut a1[1][1] as *mut i64)) || v124 != *(&mut a1[1][9] as *mut i32) {
      /* kuna: unstructured goto to label_100c6c7f4 */ panic!("kuna: unstructured goto to label_100c6c7f4");
    }
// label_100c6c808:
    v4 = *(&mut a0[0x97] as *mut u8);
    if v4 == 2 {
      /* kuna: unstructured goto to label_100c6c8bc */ panic!("kuna: unstructured goto to label_100c6c8bc");
    }
    if ((a0[0x9b] != *(&mut a1[2][8] as *mut i64) || a0[0x9a] != *(a1[2] as *mut i64) || (a0[0x96] != *(*a1 as *mut i64))) || (v4 != (*a1)[8])) {
// label_100c6c890:
      if (*(&mut a0[0x9c] as *mut u8) == 0xff && (0xd <= (a0[0x9f] as u64))) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[0x9d],a0[0x9f],1);
      }
      *(&mut a0[0x97] as *mut u8) = 2;
    }
    else if v4 & 1 != 0 { // branch-flip
      if *((a0 as i64 + 0x4c1) as *mut i64) != *(&mut a1[1][1] as *mut i64) || *((a0 as i64 + 0x4b9) as *mut i64) != *(&mut (*a1)[9] as *mut i64) {
        /* kuna: unstructured goto to label_100c6c890 */ panic!("kuna: unstructured goto to label_100c6c890");
      }
    }
    else if (*((a0 as i64 + 0x4b9) as *mut i64) != *(&mut (*a1)[9] as *mut i64) || *((a0 as i64 + 0x4c1) as *mut i64) != *(&mut a1[1][1] as *mut i64)) || *((a0 as i64 + 0x4c9) as *mut i32) != *(&mut a1[1][9] as *mut i32) {
      /* kuna: unstructured goto to label_100c6c890 */ panic!("kuna: unstructured goto to label_100c6c890");
    }
// label_100c6c8bc:
    v4 = *(&mut a0[0xbd] as *mut u8);
    if v4 == 2 {
      /* kuna: unstructured goto to label_100c6c948 */ panic!("kuna: unstructured goto to label_100c6c948");
    }
    if ((a0[0xc1] != *(&mut a1[2][8] as *mut i64) || a0[0xc0] != *(a1[2] as *mut i64) || (a0[0xbc] != *(*a1 as *mut i64))) || (v4 != (*a1)[8])) {
// label_100c6c940:
      *(&mut a0[0xbd] as *mut u8) = 2;
    }
    else if v4 & 1 != 0 { // branch-flip
      if *((a0 as i64 + 0x5f1) as *mut i64) != *(&mut a1[1][1] as *mut i64) || *((a0 as i64 + 0x5e9) as *mut i64) != *(&mut (*a1)[9] as *mut i64) {
        /* kuna: unstructured goto to label_100c6c940 */ panic!("kuna: unstructured goto to label_100c6c940");
      }
    }
    else if (*((a0 as i64 + 0x5e9) as *mut i64) != *(&mut (*a1)[9] as *mut i64) || *((a0 as i64 + 0x5f1) as *mut i64) != *(&mut a1[1][1] as *mut i64)) || *((a0 as i64 + 0x5f9) as *mut i32) != *(&mut a1[1][9] as *mut i32) {
      /* kuna: unstructured goto to label_100c6c940 */ panic!("kuna: unstructured goto to label_100c6c940");
    }
// label_100c6c948:
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow21clear_active_subagent(a0,*a3);
    v41 = &mut a0[0x158];
    v20 = CONCAT31(v20._1_3_,1);
    v21 &= 0xffffff00;
    v154 = ((&mut v20 as u64) >> 0x20) as u32;
    v19 = &mut v20 as u32;
    v156 = ((v41 as u64) >> 8) as [u8; 7];
    v8 = v156;
    v155 = v41 as u8;
    v5 = v155;
    v157 = ((&mut v21 as u64) >> 0x20) as u32;
    v14 = v157;
    v34 = &mut v21 as u32;
    v6 = v34;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut a0[0x158],_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v19,0x109549f20);
    if v21 & 1 == 0 {
      /* kuna: unstructured goto to label_100c6dde8 */ panic!("kuna: unstructured goto to label_100c6dde8");
    }
    v60 = *a3;
    v118 = 0;
    v21 = 0;
    v120 = 0;
    v119 = 0x1;
    v122 = 0;
    v121 = 0;
    v157 = 0;
    v34 = 0x60000020;
    v156 = 0x1095538;
    v155 = 0xa8;
    v19 = v6;
    v154 = v14;
    if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,&mut v19) != 0 {
// label_100c6ddf4:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,v33,0x1095517e8,0x1095538d8);
      /* kuna: unstructured goto to label_100c6de18 */ panic!("kuna: unstructured goto to label_100c6de18");
    }
    v46 = CONCAT44(v118,v21);
    v53 = CONCAT71(v120,v119);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App27dismiss_system_notification(v60,v53,CONCAT71(v122,v121));
    if v46 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v46,1);
    }
    if *(&mut a0[0x17f] as *mut i32) != 0 {
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[0x17f]);
      v60 = a0[0x180];
      if v60 != -1 {
        v46 = *((v60 + 8) as *mut i64);
        *((v60 + 8) as *mut i64) = v46 + -1;
        LORelease();
        if v46 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,0x50,8);
        }
      }
    }
    *(&mut a0[0x17f] as *mut u32) = 0;
    if v3 == 2 {
      /* kuna: unstructured goto to label_100c6cc48 */ panic!("kuna: unstructured goto to label_100c6cc48");
    }
    v71 = SUB168(v10._0_16_,7);
    v70 = SUB163(v10._0_16_,4);
    v69 = SUB164(v10._0_16_,0);
    v22 = v58;
    v67 = v3;
    v68._0_16_ = v9._0_16_;
    v72 = v65;
    v73 = v66;
    if ((v45 == *(&mut a1[2][8] as *mut i64) && v71 == *(a1[2] as *mut i64) && (v58 == *(*a1 as *mut i64))) && (v3 == (*a1)[8])) {
      v68._0_8_ = SUB168(v9._0_16_,0); // branch-flip
      v68._8_8_ = SUB168(v9._0_16_,8);
      if v3 & 1 != 0 {
        v38 = v68._8_8_ != *(&mut a1[1][1] as *mut i64);
        v39 = v68._0_8_ != *(&mut (*a1)[9] as *mut i64);
        if v38 || v39 {
          /* kuna: unstructured goto to label_100c6caf8 */ panic!("kuna: unstructured goto to label_100c6caf8");
        }
      }
      else {
        v38 = v68._0_8_ != *(&mut (*a1)[9] as *mut i64);
        v39 = v68._8_8_ != *(&mut a1[1][1] as *mut i64);
        if (v38 || v39) || v69 != *(&mut a1[1][9] as *mut i32) {
          /* kuna: unstructured goto to label_100c6caf8 */ panic!("kuna: unstructured goto to label_100c6caf8");
        }
      }
// label_100c6cc48:
      v9._0_16_ = a1[1];
      v118 = ((*(*a1 as *mut u64) as u64) >> 0x20) as u32;
      v21 = *(*a1 as *mut u64) as u32;
      v120 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
      v119 = *(&mut (*a1)[8] as *mut u64) as u8;
      v126 = SUB161(v9._0_16_,0xf);
      v125 = SUB162(v9._0_16_,0xd);
      v124 = SUB164(v9._0_16_,9);
      v123 = SUB161(v9._0_16_,8);
      v122 = SUB167(v9._0_16_,1);
      v121 = SUB161(v9._0_16_,0);
      v9._0_16_ = a1[2];
      v131 = SUB161(v9._0_16_,0xf);
      v130 = SUB166(v9._0_16_,9);
      v129 = SUB161(v9._0_16_,8);
      v128 = SUB161(v9._0_16_,7);
      v127 = SUB167(v9._0_16_,0);
      v60 = *a3;
      v9._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a0[0x3f],&mut v21);
      v48 = SUB168(v9._0_16_,8);
      if SUB168(v9._0_16_,0) != 1 {
// label_100c6cdfc:
        if *((a0 as i64 + 0xd52) as *mut u8) == 0x5 {
          *((a0 as i64 + 0xd52) as *mut u8) = 0xff;
        }
// label_100c6ce18:
        v9._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a0[0x3f],a1);
        v48 = SUB168(v9._0_16_,8);
        if SUB168(v9._0_16_,0) != 1 { // branch-flip
          v26 = 1;
        }
        else {
          v47 = a0[0x41];
          if v47 <= v48 {
            /* kuna: unstructured goto to label_100c6de3c */ panic!("kuna: unstructured goto to label_100c6de3c");
          }
          v60 = *((a0[0x40] + v48 * 0x1570) as *mut i64);
          v38 = v60 - 2 & 0xfffffffffffffffd != 0;
          v26 = (!v38 && v60 != 0) && (v38 || v60 != 1);
        }
        v118 = ((&mut v26 as u64) >> 0x20) as u32;
        v21 = &mut v26 as u32;
        v120 = ((a1 as u64) >> 8) as [u8; 7];
        v119 = a1 as u8;
        v20 &= 0xffffff00;
        v154 = ((&mut v21 as u64) >> 0x20) as u32;
        v19 = &mut v21 as u32;
        v157 = ((&mut v20 as u64) >> 0x20) as u32;
        v34 = &mut v20 as u32;
        v155 = v5;
        v156 = v8;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut a0[0x158],_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v19,0x109549f48);
        if v20 & 1 != 0 {
          v1 = &mut a0[0x126];
          v2 = &mut a0[0x16d] as *mut i32;
          v9._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a0[0x3f],a1);
          v17 = v156;
          v44 = v155;
          v14 = v118;
          v6 = v21;
          v48 = SUB168(v9._0_16_,8);
          v21 = a1 as u32;
          v13 = v21;
          v118 = ((a1 as u64) >> 0x20) as u32;
          v15 = v118;
          v155 = v1 as u8;
          v16 = v155;
          v156 = ((v1 as u64) >> 8) as [u8; 7];
          v18 = v156;
          v21 = v6;
          v118 = v14;
          if SUB168(v9._0_16_,0) != 1 { // branch-flip
            v9._0_16_ = a1[1];
            v154 = ((*(*a1 as *mut u64) as u64) >> 0x20) as u32;
            v19 = *(*a1 as *mut u64) as u32;
            v156 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
            v155 = *(&mut (*a1)[8] as *mut u64) as u8;
            v160 = SUB161(v9._0_16_,0xf);
            v159 = SUB162(v9._0_16_,0xd);
            v158 = SUB164(v9._0_16_,9);
            v37 = SUB161(v9._0_16_,8);
            v157 = SUB164(v9._0_16_,4);
            v34 = SUB164(v9._0_16_,0);
            v9._0_16_ = a1[2];
            v164 = SUB161(v9._0_16_,0xf);
            v163 = SUB166(v9._0_16_,9);
            v36 = SUB161(v9._0_16_,8);
            v162 = SUB161(v9._0_16_,7);
            v161 = SUB166(v9._0_16_,1);
            v35 = SUB161(v9._0_16_,0);
            if __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow17start_thread_load(a0,&mut v19,a2,a3) & 1 != 0 { // branch-flip
              if *v2 == 0 {
                __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut a0[0x71],a2,*a3);
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCs8hsSsqM5tuH_9delta_app10ErrorToastEEBZ_(&mut a0[0x26]);
              a0[0x26] = 2;
              v60 = *a3;
              v43 = _delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_;
              v53 = 0x10954b7d0;
              v62 = 0x1f;
              v41 = v1;
              v155 = v16;
              v156 = v18;
            }
            else {
              v60 = *a3;
              v43 = _delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_;
              v53 = 0x109549f70;
              v62 = 0x22;
              v155 = v5;
              v156 = v8;
            }
            v157 = ((&mut v20 as u64) >> 0x20) as u32;
            v34 = &mut v20 as u32;
            v154 = ((&mut v21 as u64) >> 0x20) as u32;
            v19 = &mut v21 as u32;
            v20 &= 0xffffff00;
            v21 = v13;
            v118 = v15;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v60,v41,v43,v62,&mut v19,v53);
            if v20 & 1 != 0 {
              return;
            }
          }
          else {
            v47 = a0[0x41];
            v155 = v44;
            v156 = v17;
            if v47 <= v48 {
              /* kuna: unstructured goto to label_100c6de3c */ panic!("kuna: unstructured goto to label_100c6de3c");
            }
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19displayed_thread_id(&mut v27,a0,a1,*a3);
            v154 = ((v27 as u64) >> 0x20) as u32;
            v19 = v27 as u32;
            v156 = ((v74 as u64) >> 8) as [u8; 7];
            v155 = v74 as u8;
            v160 = SUB161(v75._0_16_,0xf);
            v159 = SUB162(v75._0_16_,0xd);
            v158 = SUB164(v75._0_16_,9);
            v37 = SUB161(v75._0_16_,8);
            v157 = SUB164(v75._0_16_,4);
            v34 = SUB164(v75._0_16_,0);
            v164 = SUB161(v76._0_16_,0xf);
            v163 = SUB166(v76._0_16_,9);
            v36 = SUB161(v76._0_16_,8);
            v162 = SUB161(v76._0_16_,7);
            v161 = SUB166(v76._0_16_,1);
            v35 = SUB161(v76._0_16_,0);
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25ensure_native_thread_view(&mut v28,a0,&mut v19,a2,a3);
            v53 = v50; // branch-flip
            if v28 != 0 {
              v154 = ((v27 as u64) >> 0x20) as u32;
              v19 = v27 as u32;
              v156 = ((v74 as u64) >> 8) as [u8; 7];
              v155 = v74 as u8;
              v160 = SUB161(v75._0_16_,0xf);
              v159 = SUB162(v75._0_16_,0xd);
              v158 = SUB164(v75._0_16_,9);
              v37 = SUB161(v75._0_16_,8);
              v157 = SUB164(v75._0_16_,4);
              v34 = SUB164(v75._0_16_,0);
              v164 = SUB161(v76._0_16_,0xf);
              v163 = SUB166(v76._0_16_,9);
              v36 = SUB161(v76._0_16_,8);
              v162 = SUB161(v76._0_16_,7);
              v161 = SUB166(v76._0_16_,1);
              v35 = SUB161(v76._0_16_,0);
              __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow20engage_loaded_thread(a0,&mut v19,a3);
              v53 = v51;
              if v28 == 0 {
                /* kuna: unstructured goto to label_100c6d0f4 */ panic!("kuna: unstructured goto to label_100c6d0f4");
              }
              v118 = ((&mut a0[0x96] as u64) >> 0x20) as u32;
              v21 = &mut a0[0x96] as u32;
              v120 = ((v2 as u64) >> 8) as [u8; 7];
              v119 = v2 as u8;
              v122 = ((a2 as u64) >> 8) as [u8; 7];
              v121 = a2 as u8;
              v20 &= 0xffffff00;
              v154 = ((&mut v21 as u64) >> 0x20) as u32;
              v19 = &mut v21 as u32;
              v156 = ((&mut v28 as u64) >> 8) as [u8; 7];
              v155 = &mut v28 as u8;
              v157 = ((&mut v20 as u64) >> 0x20) as u32;
              v34 = &mut v20 as u32;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut v28,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v19,0x10954a510);
              if v20 & 1 == 0 {
                /* kuna: unstructured goto to label_100c6dde8 */ panic!("kuna: unstructured goto to label_100c6dde8");
              }
              v53 = v52;
              if v28 == 0 {
                /* kuna: unstructured goto to label_100c6d0f4 */ panic!("kuna: unstructured goto to label_100c6d0f4");
              }
              v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,v28,v77);
              v60 = SUB168(v9._0_16_,0);
              if (v60 == 0 || ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v156,v155) != 0x622b2340d1d71ebf || CONCAT44(v154,v19) != -0x5a1f0f1fd87d22d2)) {
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0); // return-dupe
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              if *((v60 + 0x3441) as *mut u8) != b'\0' { // branch-flip
                v40 = *((v60 + 0x3010) as *mut *mut u8);
                v79 = *((v60 + 0x3018) as *mut u8);
                v53 = *((v60 + 0x3031) as *mut u64);
                v154 = ((*((v60 + 0x3019) as *mut u64) as u64) >> 0x20) as u32;
                v19 = *((v60 + 0x3019) as *mut u64) as u32;
                v156 = ((*((v60 + 0x3021) as *mut u64) as u64) >> 8) as [u8; 7];
                v155 = *((v60 + 0x3021) as *mut u64) as u8;
                v157 = ((*((v60 + 0x3029) as *mut u64) as u64) >> 0x20) as u32;
                v34 = *((v60 + 0x3029) as *mut u64) as u32;
                v159 = ((v53 as u64) >> 0x28) as u16;
                v158 = ((v53 as u64) >> 8) as i32;
                v37 = v53 as u8;
                v53 = *((v60 + 0x3038) as *mut u64);
                v62 = *((v60 + 0x3040) as *mut u64);
                v161 = ((v53 as u64) >> 0x10) as [u8; 6];
                v35 = ((v53 as u64) >> 8) as u8;
                v160 = v53 as u8;
                v163 = ((v62 as u64) >> 0x10) as [u8; 6];
                v36 = ((v62 as u64) >> 8) as u8;
                v162 = v62 as u8;
                v53 = *((v60 + 0x3048) as *mut u64);
                v44 = *((v60 + 0x3050) as *mut u8);
                v100 = ((*((v60 + 0x3070) as *mut u64) as u64) >> 8) as [u8; 7];
                v96 = *((v60 + 0x3059) as *mut u64);
                v97 = *((v60 + 0x3061) as *mut u64);
                v95 = ((*((v60 + 0x3051) as *mut u64) as u64) >> 0x20) as u32;
                v20 = *((v60 + 0x3051) as *mut u64) as u32;
                v99 = ((*((v60 + 0x3069) as *mut u64) as u64) >> 0x38) as u8;
                v98 = *((v60 + 0x3069) as *mut u64) as [u8; 7];
              }
              else {
                v79 = 2;
                v44 = 0x2;
                v53 = 0;
              }
              v118 = v154;
              v21 = v19;
              v120 = v156;
              v119 = v155;
              v122 = (CONCAT44(v157,v34) >> 8) as [u8; 7];
              v121 = v34 as u8;
              v125 = v159;
              v124 = v158;
              v123 = v37;
              v127 = (CONCAT62(v161,CONCAT11(v35,v160)) >> 8) as [u8; 7];
              v126 = v160;
              v130 = v163;
              v129 = v36;
              v128 = v162;
              v24._4_4_ = v95;
              v24._0_4_ = v20;
              v196 = v96 as *mut u32;
              v198 = ((v97 as u64) >> 8) as [u8; 7];
              v197 = v97 as u8;
              v199 = v98;
              v201 = v100;
              v200 = v99;
            }
            else {
// label_100c6d0f4:
              v44 = 0x2;
              v79 = 2;
            }
            v84 = CONCAT71(v122,v121);
            v85 = CONCAT25(v125,CONCAT41(v124,v123));
            v81 = ((v118 as u32) >> 0x18) as u8;
            v80 = CONCAT44(v118,v21) as [u8; 7];
            v83 = ((v120 as [u8; 7]) >> 0x30) as u8;
            v82 = CONCAT71(v120,v119) as [u8; 7];
            v88 = CONCAT62(v130,CONCAT11(v129,v128));
            v87 = v127;
            v86 = v126;
            v91 = CONCAT71(v198,v197);
            v89 = v24._0_8_;
            v90 = v196 as u64;
            v92 = v199;
            v94 = v201;
            v93 = v200;
            v25 = v40;
            if v44 != 0x2 { // branch-flip
              v123 = SUB161(v24._0_16_,0xf);
              v122 = SUB167(v24._0_16_,8);
              v121 = SUB161(v24._0_16_,7);
              v120 = SUB167(v24._0_16_,0);
              v128 = ((v199 as [u8; 7]) >> 0x30) as u8;
              v127 = CONCAT61(v199 as [u8; 6],((v198 as [u8; 7]) >> 0x30) as u8);
              v126 = ((v198 as [u8; 7]) >> 0x28) as u8;
              v125 = ((v198 as [u8; 7]) >> 0x18) as u16;
              v124 = v91 as i32;
              v131 = ((v201 as [u8; 7]) >> 0x30) as u8;
              v130 = v201 as [u8; 6];
              v129 = v200;
              v118 = ((v53 as u64) >> 0x20) as u32;
              v21 = v53 as u32;
              v119 = v44;
              __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13subthread_ref(&mut v19,*(&mut a0[0x126] as *mut u32),*((a0 as i64 + 0x934) as *mut u32),a1,&mut v21,*a3);
              v109 = v175;
              v110 = v176;
              v111 = v177;
              v112 = v178;
              v113 = v179;
              v97 = CONCAT17(v160,CONCAT25(v159,CONCAT41(v158,v37)));
              v98 = CONCAT61(v161,v35);
              v100 = CONCAT61(v163,v36);
              v103 = CONCAT71(v167,v166);
              v104 = CONCAT71(v169,v168);
              v101 = v164;
              v102 = v165;
              v105 = CONCAT71(v171,v170);
              v106 = v172;
              v107 = v173;
              v108 = v174;
              v96 = CONCAT44(v157,v34);
              v95 = ((v156 as [u8; 7]) >> 0x18) as u32;
              v20 = CONCAT71(v156,v155) as u32;
              v99 = v162;
            }
            else {
              v19 = 0xffffffff;
              v154 = 0xffffffff;
            }
            v173 = v107;
            v174 = v108;
            v175 = v109;
            v176 = v110;
            v177 = v111;
            v178 = v112;
            v160 = ((v97 as u64) >> 0x38) as u8;
            v159 = ((v97 as u64) >> 0x28) as u16;
            v158 = ((v97 as u64) >> 8) as i32;
            v37 = v97 as u8;
            v162 = v99;
            v161 = ((v98 as [u8; 7]) >> 8) as [u8; 6];
            v35 = v98 as u8;
            v165 = v102;
            v164 = v101;
            v163 = ((v100 as [u8; 7]) >> 8) as [u8; 6];
            v36 = v100 as u8;
            v169 = ((v104 as u64) >> 8) as [u8; 7];
            v168 = v104 as u8;
            v167 = ((v103 as u64) >> 8) as [u8; 7];
            v166 = v103 as u8;
            v172 = v106;
            v171 = ((v105 as u64) >> 8) as [u8; 7];
            v170 = v105 as u8;
            v157 = ((v96 as u64) >> 0x20) as u32;
            v34 = v96 as u32;
            v156 = (CONCAT44(v95,v20) >> 8) as [u8; 7];
            v155 = v20 as u8;
            v179 = v113;
            v180 = &mut v25;
            v11[0xf] = 0;
            v11._0_15_ = v24._1_15_;
            v24._0_16_ = v11._0_16_ << 8;
            v118 = ((&mut v19 as u64) >> 0x20) as u32;
            v21 = &mut v19 as u32;
            v122 = ((v24 as u64) >> 8) as [u8; 7];
            v121 = SUB81(v24,0);
            v119 = v5;
            v120 = v8;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut a0[0x158],_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v21,0x109549f98);
            if v24[0] & 1 != 0 {
              v60 = CONCAT44(v154,v19);
              if ((v60 != -2 && (v60 != -1)) && (v60 == 3)) {
                (**((CONCAT71(v156,v155) + 0x20) as *mut *mut *const ()))(CONCAT17(v162,CONCAT61(v161,v35)),CONCAT44(v157,v34),CONCAT17(v160,CONCAT25(v159,CONCAT41(v158,v37))));
              }
              v9._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a0[0x3f],a1);
              v48 = SUB168(v9._0_16_,8);
              if SUB168(v9._0_16_,0) != 1 { // branch-flip
                v38 = 1;
              }
              else {
                v47 = a0[0x41];
                if v47 <= v48 {
                  /* kuna: unstructured goto to label_100c6de3c */ panic!("kuna: unstructured goto to label_100c6de3c");
                }
                v48 = *((a0[0x40] + v48 * 0x1570) as *mut u64);
                v38 = 1 < v48;
                if (v48 <= 1 && (*(&mut a0[0x16d] as *mut i32) == 0)) {
                  v9._0_16_ = a1[1];
                  v154 = ((*(*a1 as *mut u64) as u64) >> 0x20) as u32;
                  v19 = *(*a1 as *mut u64) as u32;
                  v156 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
                  v155 = *(&mut (*a1)[8] as *mut u64) as u8;
                  v160 = SUB161(v9._0_16_,0xf);
                  v159 = SUB162(v9._0_16_,0xd);
                  v158 = SUB164(v9._0_16_,9);
                  v37 = SUB161(v9._0_16_,8);
                  v157 = SUB164(v9._0_16_,4);
                  v34 = SUB164(v9._0_16_,0);
                  v9._0_16_ = a1[2];
                  v164 = SUB161(v9._0_16_,0xf);
                  v163 = SUB166(v9._0_16_,9);
                  v36 = SUB161(v9._0_16_,8);
                  v162 = SUB161(v9._0_16_,7);
                  v161 = SUB166(v9._0_16_,1);
                  v35 = SUB161(v9._0_16_,0);
                  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27change_thread_archive_state(a0,&mut v19,0,a2,a3);
                  v38 = 0;
                }
              }
              v12[0xf] = 0;
              v12._0_15_ = v24._1_15_;
              v24._0_16_ = v12._0_16_ << 8;
              v154 = ((&mut v21 as u64) >> 0x20) as u32;
              v19 = &mut v21 as u32;
              v157 = ((v24 as u64) >> 0x20) as u32;
              v34 = v24 as u32;
              v21 = v13;
              v118 = v15;
              v155 = v16;
              v156 = v18;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut a0[0x126],_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,&mut v19,0x10954b7f8);
              if v24[0] & 1 != 0 {
                v9._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a0[0x3f],&mut v27);
                v48 = SUB168(v9._0_16_,8);
                if SUB168(v9._0_16_,0) == 1 {
                  v47 = a0[0x41];
                  if v47 <= v48 {
                    /* kuna: unstructured goto to label_100c6de3c */ panic!("kuna: unstructured goto to label_100c6de3c");
                  }
                  v61 = (a0[0x40] + v48 * 0x1570) as *mut u64;
                  if (*v61 <= 1 && (*(&mut v61[0x2a0] as *mut i32) != 0)) {
                    v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,*(&mut v61[0x2a0] as *mut i32),*((v61 as i64 + 0x1504) as *mut u32));
                    if (SUB168(v9._0_16_,0) == 0 || ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v156,v155) != 0x622b2340d1d71ebf || CONCAT44(v154,v19) != -0x5a1f0f1fd87d22d2)) {
                      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
                      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,0x1095468c0);
                    }
                    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,SUB168(v9._0_16_,0) + 0x30d8);
                    if v21 != 0 {
                      v156 = v120;
                      v155 = v119;
                      v154 = v118;
                      v19 = v21;
                      v160 = v126;
                      v159 = v125;
                      v158 = v124;
                      v37 = v123;
                      v157 = ((v122 as [u8; 7]) >> 0x18) as u32;
                      v34 = CONCAT71(v122,v121) as u32;
                      v29 = CONCAT71(v29._1_7_,1) as *mut u64;
                      v23[0] = 0;
                      v196 = &mut v19;
                      v24._0_8_ = &mut v29 as [u8; 8];
                      v198 = ((v23 as u64) >> 8) as [u8; 7];
                      v197 = SUB81(v23,0);
                      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut v19,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,v24,0x1095480d0);
                      if v23[0] & 1 == 0 {
                        /* kuna: unstructured goto to label_100c6dde8 */ panic!("kuna: unstructured goto to label_100c6dde8");
                      }
                      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v19);
                      v60 = CONCAT71(v156,v155);
                      if v60 != -1 {
                        v45 = *((v60 + 8) as *mut i64);
                        *((v60 + 8) as *mut i64) = v45 + -1;
                        LORelease();
                        if v45 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,0x50,8);
                        }
                      }
                    }
                  }
                }
                __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26observe_active_thread_view(a0,a3);
                __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow28dispatch_pending_thread_copy(a0,a2,*a3);
                __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow29dispatch_pending_share_dialog(a0,a3);
                v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,*(&mut a0[0x126] as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
                if (SUB168(v9._0_16_,0) == 0 || ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v156,v155) != 0xc9d60661509f9b0 || CONCAT44(v154,v19) != -0x7d03343d044ebdfb)) {
                  /* kuna: unstructured goto to label_100c6de18 */ panic!("kuna: unstructured goto to label_100c6de18");
                }
                if __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace13thread_runner(SUB168(v9._0_16_,0),a1) != 0 {
                  v9._0_16_ = a1[1];
                  v154 = ((*(*a1 as *mut u64) as u64) >> 0x20) as u32;
                  v19 = *(*a1 as *mut u64) as u32;
                  v156 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
                  v155 = *(&mut (*a1)[8] as *mut u64) as u8;
                  v160 = SUB161(v9._0_16_,0xf);
                  v159 = SUB162(v9._0_16_,0xd);
                  v158 = SUB164(v9._0_16_,9);
                  v37 = SUB161(v9._0_16_,8);
                  v157 = SUB164(v9._0_16_,4);
                  v34 = SUB164(v9._0_16_,0);
                  v9._0_16_ = a1[2];
                  v164 = SUB161(v9._0_16_,0xf);
                  v163 = SUB166(v9._0_16_,9);
                  v36 = SUB161(v9._0_16_,8);
                  v162 = SUB161(v9._0_16_,7);
                  v161 = SUB166(v9._0_16_,1);
                  v35 = SUB161(v9._0_16_,0);
                  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow22provision_cloud_runner(a0,&mut v19,0,a3);
                }
                if !v38 {
                  v3 = *(&mut a0[0x97] as *mut u8);
                  if (((v3 != 2 && (a0[0x9b] == *(&mut a1[2][8] as *mut i64) && a0[0x9a] == *(a1[2] as *mut i64))) && (a0[0x96] == *(*a1 as *mut i64))) && (v3 == (*a1)[8])) {
                    if v3 & 1 != 0 { // branch-flip
                      if *((a0 as i64 + 0x4c1) as *mut i64) == *(&mut a1[1][1] as *mut i64) && *((a0 as i64 + 0x4b9) as *mut i64) == *(&mut (*a1)[9] as *mut i64) {
// label_100c6d630:
                        *(&mut a0[0x97] as *mut u8) = 2;
                        v5 = *(&mut a0[0x9c] as *mut u8);
                        v32._0_3_ = *((a0 as i64 + 0x4e1) as *mut u32) as [u8; 3];
                        v32._0_7_ = CONCAT43(*((a0 as i64 + 0x4e4) as *mut u32),v32 as [u8; 3]);
                        v53 = a0[0x9d];
                        v62 = a0[0x9e];
                        v48 = a0[0x9f];
                        v146 = a0[0xb4];
                        v147 = a0[0xb5];
                        v148 = a0[0xb6];
                        v149 = a0[0xb7];
                        v150 = a0[0xb8];
                        v151 = a0[0xb9];
                        v152 = a0[0xba];
                        v153 = a0[0xbb];
                        v138 = a0[0xac];
                        v139 = a0[0xad];
                        v140 = a0[0xae] as *mut *mut u8;
                        v141 = a0[0xaf];
                        v142 = a0[0xb0];
                        v143 = a0[0xb1];
                        v144 = a0[0xb2];
                        v145 = a0[0xb3];
                        v64 = a0[0xa5];
                        v132 = a0[0xa6];
                        v133 = a0[0xa7];
                        v128 = ((a0[0xa4] as u64) >> 0x38) as u8;
                        v127 = a0[0xa4] as [u8; 7];
                        v131 = ((v64 as u64) >> 0x38) as u8;
                        v130 = ((v64 as u64) >> 8) as [u8; 6];
                        v129 = v64 as u8;
                        v134 = a0[0xa8];
                        v135 = a0[0xa9];
                        v136 = a0[0xaa];
                        v137 = a0[0xab];
                        v9._0_16_ = *(&mut a0[0xa0] as *mut [u8; 16]);
                        v10._0_16_ = *(&mut a0[0xa2] as *mut [u8; 16]);
                        v120 = SUB167(v9._0_16_,9);
                        v119 = SUB161(v9._0_16_,8);
                        v118 = SUB164(v9._0_16_,4);
                        v21 = SUB164(v9._0_16_,0);
                        v126 = SUB161(v10._0_16_,0xf);
                        v125 = SUB162(v10._0_16_,0xd);
                        v124 = SUB164(v10._0_16_,9);
                        v123 = SUB161(v10._0_16_,8);
                        v122 = SUB167(v10._0_16_,1);
                        v121 = SUB161(v10._0_16_,0);
                        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19displayed_thread_id(v23,a0,a1,*a3);
                        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25ensure_native_thread_view(&mut v29,a0,v23,a2,a3);
                        if v29 as i32 != 0 { // branch-flip
                          v196 = v114;
                          v24._0_8_ = v29 as [u8; 8];
                          v198 = ((v115 as u64) >> 8) as [u8; 7];
                          v197 = SUB81(v115,0);
                          v200 = ((v116 as u64) >> 0x38) as u8;
                          v199 = v116 as [u8; 7];
                          v19._1_3_ = SUB83(v32,0);
                          v19 = CONCAT31(v19._1_3_,v5);
                          v154 = v32._3_4_;
                          v156 = ((v53 as u64) >> 8) as [u8; 7];
                          v155 = v53 as u8;
                          v157 = ((v62 as u64) >> 0x20) as u32;
                          v34 = v62 as u32;
                          v160 = (v48 >> 0x38) as u8;
                          v159 = (v48 >> 0x28) as u16;
                          v158 = (v48 >> 8) as i32;
                          v37 = v48 as u8;
                          v186 = v146;
                          v187 = v147;
                          v188 = v148;
                          v189 = v149;
                          v190 = v150;
                          v191 = v151;
                          v192 = v152;
                          v193 = v153;
                          v178 = v138;
                          v179 = v139;
                          v180 = v140;
                          v181 = v141;
                          v182 = v142;
                          v183 = v143;
                          v184 = v144;
                          v185 = v145;
                          v169 = (CONCAT17(v128,v127) >> 8) as [u8; 7];
                          v168 = v127 as u8;
                          v171 = (CONCAT17(v131,CONCAT61(v130,v129)) >> 8) as [u8; 7];
                          v170 = v129;
                          v172 = v132;
                          v173 = v133;
                          v174 = v134;
                          v175 = v135;
                          v176 = v136;
                          v177 = v137;
                          v165 = CONCAT71(v122,v121);
                          v7[8] = v123;
                          v7._0_8_ = v165;
                          v7._9_4_ = v124;
                          v7._13_2_ = v125;
                          v7[0xf] = v126;
                          v164 = ((v120 as [u8; 7]) >> 0x30) as u8;
                          v163 = v120 as [u8; 6];
                          v36 = v119;
                          v162 = ((v118 as u32) >> 0x18) as u8;
                          v161 = (CONCAT44(v118,v21) >> 8) as [u8; 6];
                          v35 = v21 as u8;
                          v167 = SUB167(v7._0_16_,9);
                          v166 = v123;
                          v30 = 0;
                          v31._8_8_ = v24 as u64;
                          v31._0_8_ = &mut v19 as u64;
                          v117 = &mut v30;
                          v194 = a2;
                          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,v24,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,v31,0x10954a4c0);
                          if v30 & 1 == 0 {
                            /* kuna: unstructured goto to label_100c6dde8 */ panic!("kuna: unstructured goto to label_100c6dde8");
                          }
                          if (v19 as u8 == 0xff && (v48 = CONCAT17(v160,CONCAT25(v159,CONCAT41(v158,v37))), 0xd <= v48)) {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v156,v155),v48,1);
                          }
                          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v24);
                          if v196 != 0xffffffffffffffff as *mut u32 {
                            v60 = *((v196 as i64 + 8) as *mut i64);
                            *((v196 as i64 + 8) as *mut i64) = v60 + -1;
                            LORelease();
                            if v60 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v196,0x50,8);
                            }
                          }
                        }
                        else {
                          if (v5 == 0xff && (0xd <= v48)) {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v48,1);
                          }
                          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v19,0x10780a9c9,0x29,0x109552868);
                          v195 = 0;
                          v24._0_16_ = *a1;
                          v9._0_16_ = a1[1];
                          v200 = SUB161(v9._0_16_,0xf);
                          v199 = SUB167(v9._0_16_,8);
                          v198 = SUB167(v9._0_16_,1);
                          v197 = SUB161(v9._0_16_,0);
                          v9._0_16_ = a1[2];
                          v203 = SUB168(v9._0_16_,8);
                          v202 = SUB161(v9._0_16_,7);
                          v201 = SUB167(v9._0_16_,0);
                          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19with_thread_context(&mut v21,a0,&mut v19,v24,*a3);
                          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a0,&mut v21,0,a3);
                        }
                      }
                    }
                    else if (*((a0 as i64 + 0x4b9) as *mut i64) == *(&mut (*a1)[9] as *mut i64) && *((a0 as i64 + 0x4c1) as *mut i64) == *(&mut a1[1][1] as *mut i64)) && *((a0 as i64 + 0x4c9) as *mut i32) == *(&mut a1[1][9] as *mut i32) {
                      /* kuna: unstructured goto to label_100c6d630 */ panic!("kuna: unstructured goto to label_100c6d630");
                    }
                  }
                  v3 = *(&mut a0[0xbd] as *mut u8);
                  if (((v3 != 2 && (a0[0xc1] == *(&mut a1[2][8] as *mut i64) && a0[0xc0] == *(a1[2] as *mut i64))) && (a0[0xbc] == *(*a1 as *mut i64))) && (v3 == (*a1)[8])) {
                    if v3 & 1 != 0 { // branch-flip
                      if *((a0 as i64 + 0x5f1) as *mut i64) == *(&mut a1[1][1] as *mut i64) && *((a0 as i64 + 0x5e9) as *mut i64) == *(&mut (*a1)[9] as *mut i64) {
// label_100c6d910:
                        *(&mut a0[0xbd] as *mut u8) = 2;
                        v31._0_16_ = *(&mut a0[0xc2] as *mut [u8; 16]);
                        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19displayed_thread_id(v23,a0,a1,*a3);
                        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25ensure_native_thread_view(v24,a0,v23,a2,a3);
                        if v24._0_4_ != 0 {
                          v120 = SUB167(v24._0_16_,9);
                          v119 = SUB161(v24._0_16_,8);
                          v118 = SUB164(v24._0_16_,4);
                          v126 = v200;
                          v125 = ((v199 as [u8; 7]) >> 0x28) as u16;
                          v124 = ((v199 as [u8; 7]) >> 8) as i32;
                          v123 = v199 as u8;
                          v122 = v198;
                          v121 = v197;
                          v45 = *a3;
                          v21 = v24._0_4_;
                          v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v45 + 0x28,v24._0_4_,v118);
                          v60 = SUB168(v9._0_16_,0);
                          if (v60 == 0 || ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v156,v155) != 0x622b2340d1d71ebf || CONCAT44(v154,v19) != -0x5a1f0f1fd87d22d2)) {
                            /* kuna: unstructured goto to label_100c6de50 */ panic!("kuna: unstructured goto to label_100c6de50");
                          }
                          v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v45 + 0x28,*((v60 + 0x30d8) as *mut u32),*((v60 + 0x30dc) as *mut u32));
                          if SUB168(v9._0_16_,0) == 0 {
                            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,0x1095468c0);
                          }
                          (**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19);
                          if CONCAT71(v156,v155) != -0x2344e38188eb87cd || CONCAT44(v154,v19) != 0x478b2f588ca61d1f {
                            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,0x1095468c0);
                          }
                          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,SUB168(v9._0_16_,0) + 0x2010);
                          v32 = v31;
                          v30 = 2;
                          v29 = &mut v32;
                          v115 = &mut v30;
                          v114 = &mut v19;
                          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v45,&mut v19,0x107806da9,0x2b,&mut v29,0x109549ac0);
                          v3 = v30;
                          if v30 == 2 {
                            /* kuna: unstructured goto to label_100c6dde8 */ panic!("kuna: unstructured goto to label_100c6dde8");
                          }
                          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v19);
                          v60 = CONCAT71(v156,v155);
                          if v60 != -1 {
                            v45 = *((v60 + 8) as *mut i64);
                            *((v60 + 8) as *mut i64) = v45 + -1;
                            LORelease();
                            if v45 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,0x50,8);
                            }
                          }
                          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v21);
                          v60 = CONCAT71(v120,v119);
                          if v60 != -1 {
                            v45 = *((v60 + 8) as *mut i64);
                            *((v60 + 8) as *mut i64) = v45 + -1;
                            LORelease();
                            if v45 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,0x50,8);
                            }
                          }
                          if v3 & 1 != 0 {
                            /* kuna: unstructured goto to label_100c6db44 */ panic!("kuna: unstructured goto to label_100c6db44");
                          }
                        }
                        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v19,0x10780abe0,0x2b,0x109552a48);
                        v195 = 0;
                        v24._0_16_ = *a1;
                        v9._0_16_ = a1[1];
                        v200 = SUB161(v9._0_16_,0xf);
                        v199 = SUB167(v9._0_16_,8);
                        v198 = SUB167(v9._0_16_,1);
                        v197 = SUB161(v9._0_16_,0);
                        v9._0_16_ = a1[2];
                        v203 = SUB168(v9._0_16_,8);
                        v202 = SUB161(v9._0_16_,7);
                        v201 = SUB167(v9._0_16_,0);
                        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19with_thread_context(&mut v21,a0,&mut v19,v24,*a3);
                        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a0,&mut v21,0,a3);
                      }
                    }
                    else if (*((a0 as i64 + 0x5e9) as *mut i64) == *(&mut (*a1)[9] as *mut i64) && *((a0 as i64 + 0x5f1) as *mut i64) == *(&mut a1[1][1] as *mut i64)) && *((a0 as i64 + 0x5f9) as *mut i32) == *(&mut a1[1][9] as *mut i32) {
                      /* kuna: unstructured goto to label_100c6d910 */ panic!("kuna: unstructured goto to label_100c6d910");
                    }
                  }
// label_100c6db44:
                  v60 = a0[0x80];
                  v48 = a0[0x81];
                  v53 = a0[0x82];
                  v62 = a0[0x83];
                  v154 = ((v60 as u64) >> 0x20) as u32;
                  v19 = v60 as u32;
                  v156 = (v48 >> 8) as [u8; 7];
                  v155 = v48 as u8;
                  v157 = ((v53 as u64) >> 0x20) as u32;
                  v34 = v53 as u32;
                  v6 = v34;
                  v160 = ((v62 as u64) >> 0x38) as u8;
                  v159 = ((v62 as u64) >> 0x28) as u16;
                  v158 = ((v62 as u64) >> 8) as i32;
                  v37 = v62 as u8;
                  v45 = a0[0x84];
                  v58 = a0[0x85];
                  v165 = a0[0x86];
                  v47 = a0[0x87];
                  v162 = (v45 >> 0x38) as u8;
                  v161 = (v45 >> 8) as [u8; 6];
                  v35 = v45 as u8;
                  v164 = (v58 >> 0x38) as u8;
                  v163 = (v58 >> 8) as [u8; 6];
                  v36 = v58 as u8;
                  v167 = (v47 >> 8) as [u8; 7];
                  v166 = v47 as u8;
                  v169 = ((a0[0x88] as u64) >> 8) as [u8; 7];
                  v168 = a0[0x88] as u8;
                  v171 = ((a0[0x89] as u64) >> 8) as [u8; 7];
                  v170 = a0[0x89] as u8;
                  if ((v155 != 0x2 && (v58 == *(&mut a1[2][8] as *mut i64) && v45 == *(a1[2] as *mut i64))) && ((v60 == *(*a1 as *mut i64) && (v155 == (*a1)[8])))) {
                    v34._0_1_ = v53 as u8; // branch-flip
                    v8 = ((v53 as u64) >> 8) as [u8; 7];
                    if v48 & 1 != 0 {
                      if CONCAT17(v37,v8) != *(&mut a1[1][1] as *mut i64) || CONCAT17(v34 as u8,v156) != *(&mut (*a1)[9] as *mut i64) {
                        /* kuna: unstructured goto to label_100c6dc44 */ panic!("kuna: unstructured goto to label_100c6dc44");
                      }
                    }
                    else if (CONCAT17(v34 as u8,v156) != *(&mut (*a1)[9] as *mut i64) || CONCAT17(v37,v8) != *(&mut a1[1][1] as *mut i64)) || v158 != *(&mut a1[1][9] as *mut i32) {
                      /* kuna: unstructured goto to label_100c6dc44 */ panic!("kuna: unstructured goto to label_100c6dc44");
                    }
                    v9._0_16_ = *((a0 as i64 + 0x419) as *mut [u8; 16]);
                    v121 = ((*((a0 as i64 + 0x409) as *mut u64) as u64) >> 0x38) as u8;
                    v120 = *((a0 as i64 + 0x409) as *mut u64) as [u8; 7];
                    v123 = ((*((a0 as i64 + 0x411) as *mut u64) as u64) >> 0x38) as u8;
                    v122 = *((a0 as i64 + 0x411) as *mut u64) as [u8; 7];
                    v128 = SUB161(v9._0_16_,0xe);
                    v127 = SUB167(v9._0_16_,7);
                    v126 = SUB161(v9._0_16_,6);
                    v125 = SUB162(v9._0_16_,4);
                    v124 = SUB164(v9._0_16_,0);
                    v53 = a0[0x85];
                    v132 = a0[0x86];
                    v131 = ((v53 as u64) >> 0x38) as u8;
                    v130 = ((v53 as u64) >> 8) as [u8; 6];
                    v129 = v53 as u8;
                    v24._0_16_ = *((a0 as i64 + 0x439) as *mut [u8; 16]);
                    v197 = *((a0 as i64 + 0x449) as *mut u8);
                    v119 = v155;
                    *(&mut a0[0x81] as *mut u8) = 2;
                    v21 = v19;
                    v118 = v154;
                    v34 = v6;
                    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13open_subagent(a0,&mut v21,v47 & 0xff,v24,a2,a3);
                    /* kuna: unstructured goto to label_100c6dd88 */ panic!("kuna: unstructured goto to label_100c6dd88");
                  }
// label_100c6dc44:
                  v174 = a0[0x109];
                  v169 = ((a0[0x105] as u64) >> 8) as [u8; 7];
                  v168 = a0[0x105] as u8;
                  v171 = ((a0[0x106] as u64) >> 8) as [u8; 7];
                  v170 = a0[0x106] as u8;
                  v172 = a0[0x107];
                  v173 = a0[0x108];
                  v53 = *(*(&mut a0[0xfd] as *mut [u8; 16]) as *mut u64);
                  v62 = a0[0x100];
                  v154 = ((v53 as u64) >> 0x20) as u32;
                  v19 = v53 as u32;
                  v156 = ((a0[0xfe] as u64) >> 8) as [u8; 7];
                  v155 = a0[0xfe] as u8;
                  v157 = ((a0[0xff] as u64) >> 0x20) as u32;
                  v34 = a0[0xff] as u32;
                  v160 = ((v62 as u64) >> 0x38) as u8;
                  v159 = ((v62 as u64) >> 0x28) as u16;
                  v158 = ((v62 as u64) >> 8) as i32;
                  v37 = v62 as u8;
                  v53 = a0[0x101];
                  v62 = a0[0x102];
                  v9._0_16_ = *(&mut a0[0x103] as *mut [u8; 16]);
                  v162 = ((v53 as u64) >> 0x38) as u8;
                  v161 = ((v53 as u64) >> 8) as [u8; 6];
                  v35 = v53 as u8;
                  v164 = ((v62 as u64) >> 0x38) as u8;
                  v163 = ((v62 as u64) >> 8) as [u8; 6];
                  v36 = v62 as u8;
                  v167 = SUB167(v9._0_16_,9);
                  v166 = SUB161(v9._0_16_,8);
                  v165 = SUB168(v9._0_16_,0);
                  v6 = (v174 >> 8) as u32;
                  if v6 & 0xff != 2 {
                    v3 = v174 as u8;
                    v60 = 0x30;
                    if v174 & 1 == 0 {
                      v60 = 0;
                    }
                    v53 = *(&mut (&mut v37)[v60] as *mut u64);
                    v45 = *(&mut (&mut v35)[v60] as *mut i64);
                    v58 = *(&mut (&mut v36)[v60] as *mut i64);
                    v122 = ((*((&mut v34 as i64 + v60) as *mut u64) as u64) >> 8) as [u8; 7];
                    v121 = *((&mut v34 as i64 + v60) as *mut u64) as u8;
                    v126 = ((v53 as u64) >> 0x38) as u8;
                    v125 = ((v53 as u64) >> 0x28) as u16;
                    v124 = ((v53 as u64) >> 8) as i32;
                    v123 = v53 as u8;
                    v128 = (v45 >> 0x38) as u8;
                    v127 = v45 as [u8; 7];
                    v131 = (v58 >> 0x38) as u8;
                    v130 = (v58 >> 8) as [u8; 6];
                    v129 = v58 as u8;
                    v9._0_16_ = *((&mut v19 as i64 + v60) as *mut [u8; 16]);
                    v120 = SUB167(v9._0_16_,9);
                    v119 = SUB161(v9._0_16_,8);
                    v118 = SUB164(v9._0_16_,4);
                    v21 = SUB164(v9._0_16_,0);
                    if ((v58 == *(&mut a1[2][8] as *mut i64) && v45 == *(a1[2] as *mut i64) && (SUB168(v9._0_16_,0) == *(*a1 as *mut i64))) && (v119 == (*a1)[8])) {
                      if v119 != b'\0' { // branch-flip
                        if CONCAT17(v123,v122) == *(&mut a1[1][1] as *mut i64) && CONCAT17(v121,v120) == *(&mut (*a1)[9] as *mut i64) {
// label_100c6dcf4:
                          v24._0_16_ = *(&mut a0[0xfd] as *mut [u8; 16]);
                          v198 = ((a0[0xff] as u64) >> 8) as [u8; 7];
                          v197 = a0[0xff] as u8;
                          v200 = ((a0[0x100] as u64) >> 0x38) as u8;
                          v199 = a0[0x100] as [u8; 7];
                          v203 = a0[0x102];
                          v202 = ((a0[0x101] as u64) >> 0x38) as u8;
                          v201 = a0[0x101] as [u8; 7];
                          v9._0_16_ = *(&mut a0[0x105] as *mut [u8; 16]);
                          v118 = ((a0[0x103] as u64) >> 0x20) as u32;
                          v21 = a0[0x103] as u32;
                          v120 = ((a0[0x104] as u64) >> 8) as [u8; 7];
                          v119 = a0[0x104] as u8;
                          v126 = SUB161(v9._0_16_,0xf);
                          v125 = SUB162(v9._0_16_,0xd);
                          v124 = SUB164(v9._0_16_,9);
                          v123 = SUB161(v9._0_16_,8);
                          v122 = SUB167(v9._0_16_,1);
                          v121 = SUB161(v9._0_16_,0);
                          v9._0_16_ = *(&mut a0[0x107] as *mut [u8; 16]);
                          v131 = SUB161(v9._0_16_,0xf);
                          v130 = SUB166(v9._0_16_,9);
                          v129 = SUB161(v9._0_16_,8);
                          v128 = SUB161(v9._0_16_,7);
                          v127 = SUB167(v9._0_16_,0);
                          v174._2_6_ = (v174 >> 0x10) as [u8; 6];
                          v174._0_2_ = CONCAT11(2,v174 as u8);
                          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v19);
                          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow33open_subthread_with_parent_scroll(a0,v24,&mut v21,v3 & 1,v6 & 1,1,a2,a3);
                          /* kuna: unstructured goto to label_100c6dd88 */ panic!("kuna: unstructured goto to label_100c6dd88");
                        }
                      }
                      else if (CONCAT17(v121,v120) == *(&mut (*a1)[9] as *mut i64) && CONCAT17(v123,v122) == *(&mut a1[1][1] as *mut i64)) && v124 == *(&mut a1[1][9] as *mut i32) {
                        /* kuna: unstructured goto to label_100c6dcf4 */ panic!("kuna: unstructured goto to label_100c6dcf4");
                      }
                    }
                  }
                }
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
// label_100c6dd88:
                if (v28 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v28), v78 != -1)) {
                  v60 = *((v78 + 8) as *mut i64);
                  *((v78 + 8) as *mut i64) = v60 + -1;
                  LORelease();
                  if v60 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,0x50,8);
                  }
                }
                return;
              }
            }
          }
        }
// label_100c6dde8:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10);
        /* kuna: unstructured goto to label_100c6ddf4 */ panic!("kuna: unstructured goto to label_100c6ddf4");
      }
      v47 = a0[0x41];
      if v48 < v47 {
        v61 = (a0[0x40] + v48 * 0x1570) as *mut u64;
        if (((1 < *v61 || (__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(v61) == 0)) || (SUB168(__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread27welcome_onboarding_activity(v61),8) & 1 != 0)) || (v40 = __RNvNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle24try_onboarding_lifecycle(v60) as *mut u8, v40 == core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_100c6cdfc */ panic!("kuna: unstructured goto to label_100c6cdfc");
        }
        v25 = v40;
        v95 = 0;
        v20 = 0;
        v96 = 1;
        v97 = 0;
        v34 = 0x60000020;
        v157 = 0;
        v154 = ((&mut v20 as u64) >> 0x20) as u32;
        v19 = &mut v20 as u32;
        v156 = 0x1095538;
        v155 = 0xa8;
        if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v21,&mut v19) != 0 {
          /* kuna: unstructured goto to label_100c6ddf4 */ panic!("kuna: unstructured goto to label_100c6ddf4");
        }
        v53 = v96;
        v45 = CONCAT44(v95,v20);
        __RNvMs_NtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycleNtB4_19OnboardingLifecycle24associate_welcome_thread(&mut v19,&mut v25,v96,v97,v60);
        v58 = CONCAT44(v154,v19);
        if (v58 != -1 && (v58 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v156,v155),v58,1);
        }
        if v45 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v45,1);
        }
        v45 = *(v25 as *mut i64);
        *(v25 as *mut i64) = v45 + -1;
        if v45 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle5StateEE9drop_slowB1i_(&mut v25);
        }
        if v58 == -1 {
          /* kuna: unstructured goto to label_100c6cdfc */ panic!("kuna: unstructured goto to label_100c6cdfc");
        }
        v23[0] = 5;
        v10[0xf] = 0;
        v10._0_15_ = v24._1_15_;
        v24._0_16_ = v10._0_16_ << 8;
        v95 = 0;
        v20 = 0;
        if (*((a0 as i64 + 0xd52) as *mut u8) != 0x5 && (v40 = __RNvNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle24try_onboarding_lifecycle(v60) as *mut u8, v40 != core::ptr::null_mut__)) {
          v25 = v40;
          __RNvMs_NtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycleNtB4_19OnboardingLifecycle10begin_flow(&mut v19,&mut v25,v60);
          v160 = ((v23 as u64) >> 0x38) as u8;
          v159 = ((v23 as u64) >> 0x28) as u16;
          v158 = ((v23 as u64) >> 8) as i32;
          v37 = SUB81(v23,0);
          v162 = ((v24 as u64) >> 0x38) as u8;
          v161 = ((v24 as u64) >> 8) as [u8; 6];
          v35 = SUB81(v24,0);
          v164 = ((&mut v20 as u64) >> 0x38) as u8;
          v163 = ((&mut v20 as u64) >> 8) as [u8; 6];
          v36 = &mut v20 as u8;
          __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events10onboarding27OnboardingScreenViewedEventNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1M_11DeltaWindow24report_onboarding_screen0EB1M_(&mut v19);
          *((a0 as i64 + 0xd52) as *mut u8) = 5;
          v60 = *(v25 as *mut i64);
          *(v25 as *mut i64) = v60 + -1;
          if v60 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle5StateEE9drop_slowB1i_(&mut v25);
          }
        }
        /* kuna: unstructured goto to label_100c6ce18 */ panic!("kuna: unstructured goto to label_100c6ce18");
      }
      /* kuna: unstructured goto to label_100c6de3c */ panic!("kuna: unstructured goto to label_100c6de3c");
    }
// label_100c6caf8:
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19displayed_thread_id(&mut v19,a0,&mut v22,*a3);
    v9._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a0[0x3f],&mut v19);
    v48 = SUB168(v9._0_16_,8);
    if SUB168(v9._0_16_,0) != 1 {
      /* kuna: unstructured goto to label_100c6cc48 */ panic!("kuna: unstructured goto to label_100c6cc48");
    }
    v47 = a0[0x41];
    if v47 <= v48 {
      /* kuna: unstructured goto to label_100c6de3c */ panic!("kuna: unstructured goto to label_100c6de3c");
    }
    v61 = (a0[0x40] + v48 * 0x1570) as *mut u64;
    if (1 < *v61 || (*(&mut v61[0x2a0] as *mut i32) == 0)) {
      /* kuna: unstructured goto to label_100c6cc48 */ panic!("kuna: unstructured goto to label_100c6cc48");
    }
    v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,*(&mut v61[0x2a0] as *mut i32),*((v61 as i64 + 0x1504) as *mut u32));
    if (SUB168(v9._0_16_,0) != 0 && ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), CONCAT71(v120,v119) == 0x622b2340d1d71ebf && CONCAT44(v118,v21) == -0x5a1f0f1fd87d22d2)) {
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,SUB168(v9._0_16_,0) + 0x30d8);
      if v20 != 0 {
        v120 = ((v96 as u64) >> 8) as [u8; 7];
        v119 = v96 as u8;
        v118 = v95;
        v21 = v20;
        v126 = v99;
        v125 = ((v98 as [u8; 7]) >> 0x28) as u16;
        v124 = ((v98 as [u8; 7]) >> 8) as i32;
        v123 = v98 as u8;
        v122 = ((v97 as u64) >> 8) as [u8; 7];
        v121 = v97 as u8;
        v23[0] = 1;
        v9[0xf] = 0;
        v9._0_15_ = v24._1_15_;
        v24._0_16_ = v9._0_16_ << 8;
        v25 = v23;
        v80 = ((&mut v21 as u64) >> 8) as [u8; 7];
        v79 = SUB81(&mut v21,0);
        v82 = ((v24 as u64) >> 8) as [u8; 7];
        v81 = SUB81(v24,0);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut v21,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,&mut v25,0x1095480a8);
        if v24[0] & 1 == 0 {
          /* kuna: unstructured goto to label_100c6dde8 */ panic!("kuna: unstructured goto to label_100c6dde8");
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v21);
        v60 = CONCAT71(v120,v119);
        if v60 != -1 {
          v45 = *((v60 + 8) as *mut i64);
          *((v60 + 8) as *mut i64) = v45 + -1;
          LORelease();
          if v45 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,0x50,8);
          }
        }
      }
      /* kuna: unstructured goto to label_100c6cc48 */ panic!("kuna: unstructured goto to label_100c6cc48");
    }
  }
  else {
// label_100c6de18:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
    v48 = v42;
    v47 = v49;
// label_100c6de3c:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v48,v47,0x10957fe08);
  }
// label_100c6de50:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,0x1095468c0);
}
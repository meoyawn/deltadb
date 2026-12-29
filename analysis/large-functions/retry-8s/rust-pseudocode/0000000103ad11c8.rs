// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103ad11c8; symbol: __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter30sync_activity_collapse_setting

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter30sync_activity_collapse_setting(mut a0: *mut u32, mut a1: *mut u32) // return-dupe x3
{
  let mut v1: u8; // stack - 0x24e0 | stack - 0xf19 | w10 | w20 | w8 | w9
  let mut v2: u32; // w11 | w12 | w8
  let mut v3: i32; // tmp
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x1338 | stack - 0x1340 | x1:x0
  let mut v5: [u8; 16]; // d1 | q0 | q1 | stack - 0x1368 | stack - 0x1370 | stack - 0x2378 | stack - 0x237f | stack - 0x2380 | stack - 0x2b10 | stack - 0xf14 | stack - 0xf18 | stack - 0xf1c | stack - 0xf20 | w8 | x1 | x8 | x9
  let mut v6: [u8; 16]; // q0 | q1 | ram 0x109763eb0 | stack - 0x1370 | stack - 0x21f0 | stack - 0xf00 | stack - 0xf01 | stack - 0xf08 | stack - 0xf0c | stack - 0xf10 | x1:x0
  let mut v7: [u8; 16]; // d1 | d2 | q1 | q2 | stack - 0x1358 | stack - 0x1360 | stack - 0x2368 | stack - 0x2370 | stack - 0xf01 | stack - 0xf08 | stack - 0xf0c | stack - 0xf10
  let mut v8: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1348 | stack - 0x1350 | stack - 0x2358 | stack - 0x2360 | stack - 0xef1 | stack - 0xef8 | stack - 0xef9 | stack - 0xf00
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x24c0 | stack - 0xef0 | stack - 0xef1 | stack - 0xef8 | stack - 0xef9
  let mut v10: [u8; 16]; // q1 | stack - 0x2250 | stack - 0x24b0 | stack - 0xee0 | stack - 0xee1 | stack - 0xee8 | stack - 0xee9
  let mut v11: [u8; 16]; // d1 | q1 | q2 | stack - 0x2470 | stack - 0xea0 | stack - 0xea1 | stack - 0xea8 | stack - 0xea9
  let mut v12: [u8; 1104]; // stack - 0x2ab8
  let mut v13: u32; // stack - 0x23e8 | stack - 0xf20 | w1 | w8
  let mut v14: u32; // stack - 0x2200 | stack - 0xf20 | w1
  let mut v15: [u8; 256]; // stack - 0x2668
  let mut v16: u32; // stack - 0xf18
  let mut v17: u64; // d0 | stack - 0x2280 | stack - 0x24e0 | w8
  let mut v18: [u8; 7]; // stack - 0xee0
  let mut v19: [u8; 7]; // stack - 0xf00
  let mut v20: i64; // stack - 0x2448 | x8
  let mut v21: [u8; 17]; // stack - 0x81
  let mut v22: i64; // stack - 0x23a8 | x8 | x9
  let mut v23: *mut u32; // stack - 0x2400 | x19 | x8
  let mut v24: [u8; 8]; // stack - 0x2100 | w8
  let mut v25: *mut i64; // stack - 0x23f8 | x10 | x8
  let mut v26: u32; // stack - 0x2388 | stack - 0x2390 | w8
  let mut v27: u8; // stack - 0x2380 | w8
  let mut v28: u8; // stack - 0x2300 | w8
  let mut v29: u64; // stack - 0x2430 | w8
  let mut v30: i64; // stack - 0x23e8 | x9
  let mut v31: *mut u32; // d0 | stack - 0x2420 | x19 | x20 | x22 | x23 | x9
  let mut v32: [*mut i64; 15]; // stack - 0x20f8 | x8
  let mut v33: *mut u32; // stack - 0x2460 | x20 | x8
  let mut v34: *mut i64; // stack - 0x2458 | x10 | x8
  let mut v35: [*mut i64; 15]; // stack - 0x2560 | x8
  let mut v36: i64; // d0 | stack - 0x2398 | stack - 0x23e8 | stack - 0x2408 | tmp_ldxn | x1 | x10 | x11 | x19 | x20 | x8 | x9
  let mut v37: *mut u32; // stack - 0x23c0 | stack - 0x23e0 | stack - 0x2ad0 | x0 | x23 | x25 | x8
  let mut v38: *mut u64; // stack - 0x2418 | stack - 0xf18 | x0 | x19 | x22 | x8
  let mut v39: u8; // b8 | d8 | h8 | s8 | stack - 0x2080 | stack - 0x2b1c | stack - 0xf10 | w10 | w13 | w19 | w8 | w9
  let mut v40: i64; // d8 | stack - 0x2440 | stack - 0x2ac0 | tmp_ldxn | x0 | x22 | x8 | x9
  let mut v41: *mut u64; // stack - 0x21f8 | x11 | x8
  let mut v42: *mut u8; // stack - 0xf20 | x8
  let mut v43: u64; // x12 | x14 | x8
  let mut v44: u8; // stack - 0x23f0 | stack - 0x2450 | stack - 0xf20 | w9
  let mut v45: *mut i64; // stack - 0x23b8 | stack - 0x23d8 | stack - 0xf18 | x11 | x8 | x9
  let mut v46: *mut u8; // x8 | x9
  let mut v47: *mut u8; // x9
  let mut v48: u64; // stack - 0x2438 | x0 | x1 | x10 | x11 | x12 | x14 | x27 | x28
  let mut v49: *mut i64; // stack - 0x23b8 | stack - 0x23d8 | stack - 0xed8 | stack - 0xf18 | stack - 0xf20 | x0 | x11 | x20 | x8 | x9
  let mut v50: i64; // d0 | stack - 0x2398 | tmp_ldxn | x11 | x19 | x8
  let mut v51: u64; // stack - 0x2438 | x10 | x12 | x13 | x21 | x23 | x8
  let mut v52: *mut u32; // stack - 0x23c0 | stack - 0x23e0 | stack - 0x2400 | stack - 0x2420 | stack - 0x2ac8 | stack - 0x2ad0 | x1 | x19 | x20 | x22 | x23 | x25 | x4 | x8
  let mut v53: *mut u32; // stack - 0x2460 | stack - 0x2ad8 | stack - 0x2ae0 | x0 | x20 | x21 | x24 | x8
  let mut v54: *mut u32; // stack - 0x2420 | stack - 0x2ad8 | stack - 0x2ae0 | x0 | x20 | x21 | x23 | x24 | x8
  let mut v55: *mut u32; // stack - 0x2ad8 | stack - 0x2ae0 | x0 | x20 | x21 | x24 | x25 | x4 | x8
  let mut v56: *mut u32; // x0 | x23
  let mut v57: *mut u32; // stack - 0x23c0 | stack - 0x23e0 | stack - 0x2ad0 | x0 | x23 | x25 | x8
  let mut v58: *mut u32; // stack - 0x2ad8 | x0 | x21 | x24 | x8
  let mut v59: *mut u32; // stack - 0x23c0 | stack - 0x23e0 | stack - 0x2ad0 | x23 | x25 | x8
  let mut v60: *mut u32; // stack - 0x23c0 | stack - 0x23e0 | stack - 0x2ad0 | x23 | x25 | x8
  let mut v61: u64; // q0 | stack - 0xf11
  let mut v62: u64; // d0 | d9 | stack - 0xf19 | stack - 0xf20 | x0
  let mut v63: u8; // h9
  let mut v64: u8; // s9
  let mut v65: u8; // s9
  let mut v66: u8; // d9
  let mut v67: u8; // d9
  let mut v68: u8; // d9
  let mut v69: u8; // d9
  let mut v70: u64; // stack - 0x2b18 | x11 | x9
  let mut v71: u64; // stack - 0x1370 | stack - 0x2b10 | x1 | x8 | x9
  let mut v72: u32; // stack - 0x2af4 | w8
  let mut v73: u32; // stack - 0x2ae8 | w9
  let mut v74: *mut u32; // stack - 0x2ac8 | x1 | x19 | x8
  let mut v75: u8; // stack - 0x2568 | w8
  let mut v76: u8; // stack - 0x24e8 | w8
  let mut v77: u64; // q0 | stack - 0x2278 | stack - 0x24d8
  let mut v78: u64; // d1 | stack - 0x2270 | stack - 0x24d0
  let mut v79: u64; // q1 | stack - 0x2268 | stack - 0x24c8
  let mut v80: u64; // d0 | d1 | stack - 0x2240 | stack - 0x24a0
  let mut v81: u64; // q0 | q1 | stack - 0x2238 | stack - 0x2498
  let mut v82: u64; // d1 | d2 | stack - 0x2230 | stack - 0x2490
  let mut v83: u64; // q1 | q2 | stack - 0x2228 | stack - 0x2488
  let mut v84: u64; // d0 | d1 | stack - 0x2220 | stack - 0x2480
  let mut v85: u64; // q0 | q1 | stack - 0x2218 | stack - 0x2478
  let mut v86: u8; // stack - 0x2450 | w9
  let mut v87: i64; // stack - 0x2440 | x0 | x9
  let mut v88: u64; // stack - 0x2438 | x1 | x10 | x12 | x8
  let mut v89: i64; // stack - 0x2428 | x8
  let mut v90: *mut u64; // q0 | stack - 0x2418 | x19 | x22 | x8
  let mut v91: *mut *mut u32; // d1 | stack - 0x2410 | x8
  let mut v92: i64; // q1 | stack - 0x2408 | x20 | x8
  let mut v93: u8; // stack - 0x23f0 | w9
  let mut v94: *mut u32; // stack - 0x23e0 | x0 | x10 | x25 | x8
  let mut v95: *mut i64; // d0 | stack - 0x23d8 | x11 | x8 | x9
  let mut v96: *mut i64; // q0 | stack - 0x23d0 | x10 | x9
  let mut v97: i64; // stack - 0x23c8 | x9
  let mut v98: *mut u32; // stack - 0x23c0 | x25
  let mut v99: *mut i64; // stack - 0x23b8 | x8 | x9
  let mut v100: *mut i64; // stack - 0x23b0 | x10
  let mut v101: *mut i64; // stack - 0x23a0 | x0 | x9
  let mut v102: i64; // stack - 0x2398 | x19 | x8
  let mut v103: [u8; 3]; // stack - 0x2384 | stack - 0x238c
  let mut v104: u32; // stack - 0x2388 | stack - 0x2390 | w8
  let mut v105: [u8; 3]; // stack - 0x2384
  let mut v106: [u8; 7]; // stack - 0x237f
  let mut v107: u64; // q0 | stack - 0x1368 | stack - 0x2378
  let mut v108: u64; // d1 | stack - 0x1360 | stack - 0x2370
  let mut v109: u64; // q1 | stack - 0x1358 | stack - 0x2368
  let mut v110: u64; // d0 | stack - 0x1350 | stack - 0x2360
  let mut v111: u64; // q0 | stack - 0x1348 | stack - 0x2358
  let mut v112: u64; // d1 | stack - 0x2350
  let mut v113: u64; // q1 | stack - 0x2348
  let mut v114: i64; // d0 | stack - 0x2340
  let mut v115: i64; // q0 | stack - 0x2338
  let mut v116: i64; // d1 | stack - 0x2330
  let mut v117: i64; // q1 | stack - 0x2328
  let mut v118: i64; // d0 | stack - 0x2320
  let mut v119: u64; // q0 | stack - 0x2318
  let mut v120: u64; // d1 | stack - 0x2310
  let mut v121: u64; // q1 | stack - 0x2308
  let mut v122: [u8; 7]; // stack - 0x22ff
  let mut v123: u64; // q0 | stack - 0x22f8
  let mut v124: u64; // d1 | stack - 0x22f0
  let mut v125: u64; // q1 | stack - 0x22e8
  let mut v126: u64; // d2 | stack - 0x22e0
  let mut v127: u64; // q2 | stack - 0x22d8
  let mut v128: u64; // d3 | stack - 0x22d0
  let mut v129: u64; // q3 | stack - 0x22c8
  let mut v130: [u8; 16]; // q0 | stack - 0x22c0
  let mut v131: [u8; 16]; // q1 | stack - 0x22b0
  let mut v132: [u8; 16]; // q2 | stack - 0x22a0
  let mut v133: [u8; 16]; // q3 | stack - 0x2290
  let mut v134: u64; // d0 | stack - 0x2280 | stack - 0x24e0
  let mut v135: u64; // q0 | stack - 0x2278 | stack - 0x24d8
  let mut v136: u64; // d1 | stack - 0x2270 | stack - 0x24d0
  let mut v137: u64; // q1 | stack - 0x2268 | stack - 0x24c8
  let mut v138: u64; // d0 | stack - 0x2260 | stack - 0x24c0
  let mut v139: u64; // q0 | stack - 0x2258 | stack - 0x24b8
  let mut v140: [u8; 16]; // q1 | stack - 0x2250 | stack - 0x24b0
  let mut v141: u64; // d0 | stack - 0x2240 | stack - 0x24a0
  let mut v142: u64; // q0 | stack - 0x2238 | stack - 0x2498
  let mut v143: u64; // d1 | stack - 0x2230 | stack - 0x2490
  let mut v144: u64; // q1 | stack - 0x2228 | stack - 0x2488
  let mut v145: u64; // d0 | stack - 0x2220 | stack - 0x2480
  let mut v146: u64; // q0 | stack - 0x2218 | stack - 0x2478
  let mut v147: u64; // d1 | stack - 0x2210 | stack - 0x2470
  let mut v148: u64; // q1 | stack - 0x2208 | stack - 0x2468
  let mut v149: u32; // stack - 0x21fc | stack - 0xf1c
  let mut v150: u32; // stack - 0x21f8 | stack - 0xf18
  let mut v151: u32; // stack - 0x21f4 | stack - 0xf14
  let mut v152: u32; // stack - 0x21f0 | stack - 0xf10
  let mut v153: [u8; 12]; // stack - 0x21ec
  let mut v154: u8; // stack - 0x2080 | w19 | w8
  let mut v155: u64; // stack - 0x2070
  let mut v156: u64; // d0 | d1 | stack - 0x1340 | stack - 0x2350
  let mut v157: u64; // q0 | q1 | stack - 0x1338 | stack - 0x2348
  let mut v158: i64; // d0 | d1 | stack - 0x1330 | stack - 0x2340 | stack - 0xee0
  let mut v159: i64; // q0 | q1 | stack - 0x1328 | stack - 0x2338 | stack - 0xed8
  let mut v160: i64; // d1 | d2 | stack - 0x1320 | stack - 0x2330 | stack - 0xed0
  let mut v161: i64; // q1 | q2 | stack - 0x1318 | stack - 0x2328 | stack - 0xec8
  let mut v162: i64; // d0 | stack - 0x1310 | stack - 0x2320 | stack - 0xec0 | x8
  let mut v163: u64; // q0 | stack - 0x1308 | stack - 0x2318 | stack - 0xeb8
  let mut v164: u64; // d1 | stack - 0x1300 | stack - 0x2310 | stack - 0xeb0
  let mut v165: u64; // q1 | stack - 0x12f8 | stack - 0x2308 | stack - 0xea8
  let mut v166: u64; // d0 | stack - 0x12f0 | stack - 0xea0
  let mut v167: u64; // q0 | stack - 0x12e8 | stack - 0x22f8 | stack - 0xe98
  let mut v168: u64; // d1 | stack - 0x12e0 | stack - 0x22f0 | stack - 0xe90
  let mut v169: u64; // q1 | stack - 0x12d8 | stack - 0x22e8
  let mut v170: u64; // d0 | d2 | stack - 0x12d0 | stack - 0x22e0
  let mut v171: u64; // q0 | q2 | stack - 0x12c8 | stack - 0x22d8
  let mut v172: u64; // d1 | d3 | stack - 0x12c0 | stack - 0x22d0
  let mut v173: u64; // q1 | q3 | stack - 0x12b8 | stack - 0x22c8
  let mut v174: [u8; 16]; // d0 | q0 | stack - 0x12b0 | stack - 0x22c0
  let mut v175: [u8; 16]; // d1 | q1 | stack - 0x12a0 | stack - 0x22b0
  let mut v176: [u8; 16]; // d0 | q0 | q2 | stack - 0x1290 | stack - 0x22a0
  let mut v177: [u8; 16]; // d1 | q1 | q3 | stack - 0x1280 | stack - 0x2290
  let mut v178: u64; // stack - 0x1070
  let mut v179: u32; // stack - 0x21fc | stack - 0x23e4 | stack - 0x24e0 | stack - 0xf1c | w20 | w9
  let mut v180: u32; // stack - 0xf14
  let mut v181: u32; // stack - 0xf10
  let mut v182: u32; // stack - 0xf0c
  let mut v183: [u8; 7]; // stack - 0xf08
  let mut v184: u8; // stack - 0xf01
  let mut v185: u8; // stack - 0xef9
  let mut v186: [u8; 7]; // stack - 0xef8
  let mut v187: u8; // stack - 0xef1
  let mut v188: [u8; 7]; // stack - 0xef0
  let mut v189: u8; // stack - 0xee9
  let mut v190: [u8; 7]; // stack - 0xee8
  let mut v191: u8; // stack - 0xee1
  let mut v192: u8; // stack - 0xed9
  let mut v193: [u8; 7]; // stack - 0xed8
  let mut v194: u8; // stack - 0xed1
  let mut v195: [u8; 7]; // stack - 0xed0
  let mut v196: u8; // stack - 0xec9
  let mut v197: [u8; 7]; // stack - 0xec8
  let mut v198: u8; // stack - 0xec1
  let mut v199: [u8; 7]; // stack - 0xec0
  let mut v200: u8; // stack - 0xeb9
  let mut v201: [u8; 7]; // stack - 0xeb8
  let mut v202: u8; // stack - 0xeb1
  let mut v203: [u8; 7]; // stack - 0xeb0
  let mut v204: u8; // stack - 0xea9
  let mut v205: [u8; 7]; // stack - 0xea8
  let mut v206: u8; // stack - 0xea1
  let mut v207: [u8; 7]; // stack - 0xea0
  let mut v208: u8; // stack - 0xe99
  let mut v209: [u8; 7]; // stack - 0xe98
  let mut v210: u8; // stack - 0xe91
  let mut v211: [u8; 7]; // stack - 0xe90
  let mut v212: u8; // stack - 0xe89
  let mut v213: u64; // q1 | stack - 0x12d8 | stack - 0xe88
  let mut v214: u64; // d0 | stack - 0x12d0 | stack - 0xe80
  let mut v215: u64; // q0 | stack - 0x12c8 | stack - 0xe78
  let mut v216: u64; // d1 | stack - 0x12c0 | stack - 0xe70
  let mut v217: u64; // q1 | stack - 0x12b8 | stack - 0xe68
  let mut v218: u64; // d0 | stack - 0x12b0 | stack - 0xe60
  let mut v219: u64; // q0 | stack - 0x12a8 | stack - 0xe58
  let mut v220: u64; // d1 | stack - 0x12a0 | stack - 0xe50
  let mut v221: u64; // q1 | stack - 0x1298 | stack - 0xe48
  let mut v222: u64; // d0 | stack - 0x1290 | stack - 0xe40
  let mut v223: u64; // q0 | stack - 0x1288 | stack - 0xe38
  let mut v224: u64; // d1 | stack - 0x1280 | stack - 0xe30
  let mut v225: u64; // q1 | stack - 0x1278 | stack - 0xe28
  let mut v226: *mut u64; // stack - 0xe20 | x8
  
  v178 = 0;
  v155 = 0;
  v54 = *(a1 as *mut *mut u32);
  v37 = __RNvCse8sEpx4w0MC_14delta_settings22collapse_tool_activity(v54) as *mut u32;
  v40 = *(&mut a0[0x8b8] as *mut i64);
  v52 = a1;
  if 0x7fffffffffffffff <= *((v40 + 0xe78) as *mut u64) {
    /* kuna: unstructured goto to label_103ad28dc */ panic!("kuna: unstructured goto to label_103ad28dc");
  }
  v39 = *((v40 + 0xe98) as *mut u8);
  *((v40 + 0xe78) as *mut u64) = *((v40 + 0xe78) as *mut u64) + 1;
  v48 = **((v40 + 0xe80) as *mut *mut u64);
  **((v40 + 0xe80) as *mut *mut u64) = v48 + 1;
  v6._0_16_ = v5._0_16_;
  if 0xffffffffffffffff <= v48 {
    v5._0_16_ = v6._0_16_;
    (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  if 0x7fffffffffffffff <= *((v40 + 0xe88) as *mut u64) {
    /* kuna: unstructured goto to label_103ad28e8 */ panic!("kuna: unstructured goto to label_103ad28e8");
  }
  v49 = *((v40 + 0xe80) as *mut *mut i64);
  *((v40 + 0xe88) as *mut u64) = *((v40 + 0xe88) as *mut u64) + 1;
  v48 = **((v40 + 0xe90) as *mut *mut u64);
  **((v40 + 0xe90) as *mut *mut u64) = v48 + 1;
  if 0xffffffffffffffff <= v48 {
    v5._0_16_ = v6._0_16_;
    (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
    return;
  }
  v45 = *((v40 + 0xe90) as *mut *mut i64);
  v181 = CONCAT31(v181._1_3_,v39);
  v179 = ((v49 as u64) >> 0x20) as u32;
  v13 = v49 as u32;
  v180 = ((v45 as u64) >> 0x20) as u32;
  v16 = SUB84(v45,0);
  *((v40 + 0xe88) as *mut i64) = *((v40 + 0xe88) as *mut i64) + -1;
  *((v40 + 0xe78) as *mut i64) = *((v40 + 0xe78) as *mut i64) + -1;
  if v37 as u32 == v39 as u32 {
    v40 = *v49;
    *v49 = v40 + -1;
    if v40 + -1 != 0 { // branch-flip
      v40 = *v45;
      *v45 = v40 + -1;
      if v40 + -1 != 0 {
        return;
      }
    }
    else {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_NtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsENtNtBI_9allocator11RcAllocatorEE9drop_slowB2K_(&mut v13);
      v40 = *(CONCAT44(v180,v16) as *mut i64) + -1;
      *(CONCAT44(v180,v16) as *mut i64) = v40;
      if v40 != 0 {
        return;
      }
    }
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v16);
    return;
  }
  v40 = *v49;
  *v49 = v40 + -1;
  if v40 + -1 != 0 { // branch-flip
    v40 = *v45 + -1;
    *v45 = v40;
  }
  else {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_NtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsENtNtBI_9allocator11RcAllocatorEE9drop_slowB2K_(&mut v13);
    v40 = *(CONCAT44(v180,v16) as *mut i64) + -1;
    *(CONCAT44(v180,v16) as *mut i64) = v40;
  }
  if v40 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v16);
  }
  v59 = &mut a0[0x5cc];
  v52 = 0x22e0 as *mut u32;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v12,a0);
  __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex4sync(&mut v13,*(&mut a0[0x8b8] as *mut i64) + 0x10,v12);
  if CONCAT44(v179,v13) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v180,v16),CONCAT44(v179,v13) << 8,8);
  }
  v53 = &mut v14;
  v55 = core::ptr::null_mut__;
  if *(v59 as *mut u8) != 0xff {
    v55 = v59;
  }
  __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter26streaming_action_run_state(v15,a0,*(&mut a0[0x8b8] as *mut i64) + 0x10,v12,v55);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v13,&mut a0[0x650]);
  v55 = v54; // branch-flip
  v56 = v37;
  v58 = a0;
  v74 = a1;
  if v13 != 0 {
    v150 = v16;
    v149 = v179;
    v151 = v180;
    v6._4_4_ = v182;
    v6._0_4_ = v181;
    v6._8_7_ = v183;
    v6[0xf] = v184;
    v153._0_12_ = SUB1612(v6._0_16_,4);
    v152 = v181;
    v14 = v13;
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v54[10],v13,v179);
    v40 = SUB168(v6._0_16_,0);
    v60 = v59;
    if v40 == 0 {
      /* kuna: unstructured goto to label_103ad2958 */ panic!("kuna: unstructured goto to label_103ad2958");
    }
    (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v5);
    if v5._8_8_ != -0xc1040e2e837e64d || v5._0_8_ != 0x752fbe3d67108bf1 {
      /* kuna: unstructured goto to label_103ad2958 */ panic!("kuna: unstructured goto to label_103ad2958");
    }
    v39 = *((v40 + 0x3808) as *mut u8);
    v2 = 2;
    if 2 <= v39 {
      v2 = v39 as u32 - 2;
    }
    if v2 != 0 { // branch-flip
      if v2 & 0xff != 1 {
        v36 = 0;
        if v39 & 1 == 0 {
          v36 = 0x118;
        }
        v46 = (v40 + 0x35d8 + v36) as *mut u8;
        v200 = ((*(&mut v46[0x61] as *mut u64) as u64) >> 0x38) as u8;
        v199 = *(&mut v46[0x61] as *mut u64) as [u8; 7];
        v202 = ((*(&mut v46[0x69] as *mut u64) as u64) >> 0x38) as u8;
        v201 = *(&mut v46[0x69] as *mut u64) as [u8; 7];
        v204 = ((*(&mut v46[0x71] as *mut u64) as u64) >> 0x38) as u8;
        v203 = *(&mut v46[0x71] as *mut u64) as [u8; 7];
        v206 = ((*(&mut v46[0x79] as *mut u64) as u64) >> 0x38) as u8;
        v205 = *(&mut v46[0x79] as *mut u64) as [u8; 7];
        v208 = ((*(&mut v46[0x81] as *mut u64) as u64) >> 0x38) as u8;
        v207 = *(&mut v46[0x81] as *mut u64) as [u8; 7];
        v209 = *(&mut v46[0x89] as *mut u64) as [u8; 7];
        v211 = ((*(&mut v46[0x90] as *mut u64) as u64) >> 8) as [u8; 7];
        v210 = *(&mut v46[0x90] as *mut u64) as u8;
        v185 = ((*(&mut v46[0x21] as *mut u64) as u64) >> 0x38) as u8;
        v19 = *(&mut v46[0x21] as *mut u64) as [u8; 7];
        v187 = ((*(&mut v46[0x29] as *mut u64) as u64) >> 0x38) as u8;
        v186 = *(&mut v46[0x29] as *mut u64) as [u8; 7];
        v189 = ((*(&mut v46[0x31] as *mut u64) as u64) >> 0x38) as u8;
        v188 = *(&mut v46[0x31] as *mut u64) as [u8; 7];
        v191 = ((*(&mut v46[0x39] as *mut u64) as u64) >> 0x38) as u8;
        v190 = *(&mut v46[0x39] as *mut u64) as [u8; 7];
        v192 = ((*(&mut v46[0x41] as *mut u64) as u64) >> 0x38) as u8;
        v18 = *(&mut v46[0x41] as *mut u64) as [u8; 7];
        v194 = ((*(&mut v46[0x49] as *mut u64) as u64) >> 0x38) as u8;
        v193 = *(&mut v46[0x49] as *mut u64) as [u8; 7];
        v196 = ((*(&mut v46[0x51] as *mut u64) as u64) >> 0x38) as u8;
        v195 = *(&mut v46[0x51] as *mut u64) as [u8; 7];
        v198 = ((*(&mut v46[0x59] as *mut u64) as u64) >> 0x38) as u8;
        v197 = *(&mut v46[0x59] as *mut u64) as [u8; 7];
        v179 = ((*(&mut v46[1] as *mut u64) as u64) >> 0x20) as u32;
        v13 = *(&mut v46[1] as *mut u64) as u32;
        v180 = ((*(&mut v46[9] as *mut u64) as u64) >> 0x20) as u32;
        v16 = *(&mut v46[9] as *mut u64) as u32;
        v6._0_16_ = *(&mut v46[0x11] as *mut [u8; 16]);
        v184 = SUB161(v6._0_16_,0xf);
        v183 = SUB167(v6._0_16_,8);
        v182 = SUB164(v6._0_16_,4);
        v181 = SUB164(v6._0_16_,0);
        if *v46 == 0x3 {
          /* kuna: unstructured goto to label_103ad15ac */ panic!("kuna: unstructured goto to label_103ad15ac");
        }
      }
      v17 = CONCAT71(v17._1_7_,0xff);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v14);
      v40 = CONCAT44(v151,v150);
      if v40 != -1 {
        v36 = *((v40 + 8) as *mut i64);
        *((v40 + 8) as *mut i64) = v36 + -1;
        LORelease();
        if v36 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
        }
      }
    }
    else {
      v36 = 0;
      if *((v40 + 0x36d8) as *mut u8) == b'\0' {
        v36 = 0x80;
      }
      v38 = (v40 + 0x35d8 + v36) as *mut u64;
      v193 = ((v38[8] as u64) >> 8) as [u8; 7];
      v192 = v38[8] as u8;
      v195 = ((v38[9] as u64) >> 8) as [u8; 7];
      v194 = v38[9] as u8;
      v197 = ((v38[10] as u64) >> 8) as [u8; 7];
      v196 = v38[10] as u8;
      v199 = ((v38[0xb] as u64) >> 8) as [u8; 7];
      v198 = v38[0xb] as u8;
      v201 = ((v38[0xc] as u64) >> 8) as [u8; 7];
      v200 = v38[0xc] as u8;
      v203 = ((v38[0xd] as u64) >> 8) as [u8; 7];
      v202 = v38[0xd] as u8;
      v205 = ((v38[0xe] as u64) >> 8) as [u8; 7];
      v204 = v38[0xe] as u8;
      v207 = ((v38[0xf] as u64) >> 8) as [u8; 7];
      v206 = v38[0xf] as u8;
      v62 = *v38;
      v61 = v38[1];
      v180._0_3_ = ((v62 as u64) >> 0x28) as [u8; 3];
      v16 = ((v62 as u64) >> 8) as u32;
      v179._3_1_ = v62 as u8;
      v182._0_3_ = ((v61 as u64) >> 0x28) as [u8; 3];
      v181 = ((v61 as u64) >> 8) as u32;
      v180._3_1_ = v61 as u8;
      v183 = ((v38[2] as u64) >> 8) as [u8; 7];
      v182._3_1_ = v38[2] as u8;
      v19 = ((v38[3] as u64) >> 8) as [u8; 7];
      v184 = v38[3] as u8;
      v186 = ((v38[4] as u64) >> 8) as [u8; 7];
      v185 = v38[4] as u8;
      v188 = ((v38[5] as u64) >> 8) as [u8; 7];
      v187 = v38[5] as u8;
      v190 = ((v38[6] as u64) >> 8) as [u8; 7];
      v189 = v38[6] as u8;
      v18 = ((v38[7] as u64) >> 8) as [u8; 7];
      v191 = v38[7] as u8;
// label_103ad15ac:
      v1 = v179._3_1_;
      v17 = CONCAT35(v180 as [u8; 3],CONCAT41(v16,v179._3_1_));
      v77 = CONCAT35(v182 as [u8; 3],CONCAT41(v181,v180._3_1_));
      v80 = CONCAT71(v193,v192);
      v81 = CONCAT71(v195,v194);
      v82 = CONCAT71(v197,v196);
      v83 = CONCAT71(v199,v198);
      v84 = CONCAT71(v201,v200);
      v85 = CONCAT71(v203,v202);
      v11._1_7_ = v205;
      v11[0] = v204;
      v11[8] = v206;
      v11._9_7_ = v207;
      v78 = CONCAT71(v183,v182._3_1_);
      v79 = CONCAT71(v19,v184);
      v9._1_7_ = v186;
      v9[0] = v185;
      v9[8] = v187;
      v9._9_7_ = v188;
      v10._1_7_ = v190;
      v10[0] = v189;
      v10[8] = v191;
      v10._9_7_ = v18;
      v53 = (CONCAT41(v16,v179._3_1_) as u64 & 0xff) as *mut u32;
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v14);
      v40 = CONCAT44(v151,v150);
      if v40 != -1 {
        v36 = *((v40 + 8) as *mut i64);
        *((v40 + 8) as *mut i64) = v36 + -1;
        LORelease();
        if v36 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
        }
      }
      if v1 != 0xff {
        v4._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v12,&mut v17);
        v71 = SUB168(v4._0_16_,8);
        v40 = *(&mut a0[0x8b8] as *mut i64);
        if 0x7fffffffffffffff <= *((v40 + 0xe78) as *mut u64) {
          /* kuna: unstructured goto to label_103ad28dc */ panic!("kuna: unstructured goto to label_103ad28dc");
        }
        v44 = *((v40 + 0xe98) as *mut u8);
        *((v40 + 0xe78) as *mut u64) = *((v40 + 0xe78) as *mut u64) + 1;
        v36 = **((v40 + 0xe80) as *mut *mut i64);
        **((v40 + 0xe80) as *mut *mut i64) = v36 + 1;
        v6._0_16_ = v5._0_16_;
        if v36 != -1 {
          if 0x7fffffffffffffff <= *((v40 + 0xe88) as *mut u64) {
            /* kuna: unstructured goto to label_103ad28e8 */ panic!("kuna: unstructured goto to label_103ad28e8");
          }
          v53 = *((v40 + 0xe80) as *mut *mut u32);
          *((v40 + 0xe88) as *mut u64) = *((v40 + 0xe88) as *mut u64) + 1;
          v48 = **((v40 + 0xe90) as *mut *mut u64);
          **((v40 + 0xe90) as *mut *mut u64) = v48 + 1;
          if 0xffffffffffffffff <= v48 {
            v5._0_16_ = v6._0_16_;
            (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
            return;
          }
          v34 = *((v40 + 0xe90) as *mut *mut i64);
          *((v40 + 0xe88) as *mut i64) = *((v40 + 0xe88) as *mut i64) + -1;
          *((v40 + 0xe78) as *mut i64) = *((v40 + 0xe78) as *mut i64) + -1;
          v33 = v53; // branch-flip
          v86 = v44;
          if SUB168(v4._0_16_,0) & 1 != 0 {
            v5._0_8_ = v71;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
            if v49 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103ad28f4 */ panic!("kuna: unstructured goto to label_103ad28f4");
            }
            *v49 = &mut v53[4] as i64;
            v49[1] = 0;
            v192 = 0;
            v18 = 1;
            v194 = ((v49 as u64) >> 0x38) as u8;
            v193 = SUB87(v49,0);
            v73 = 1;
            v196 = 0;
            v195 = 1;
            v149 = ((v12 as u64) >> 0x20) as u32;
            v14 = v12 as u32;
            v151 = ((v5 as u64) >> 0x20) as u32;
            v150 = SUB84(v5,0);
            v185 = 0;
            v19 = 2;
            v179 = 0;
            v13 = 2;
            if __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapIBO_INtNtNtBa_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB1G_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsENtNtB1I_9allocator11RcAllocatorE4iter0ENCNvMs1_B4c_NtB4c_19ActionGroupSnapshot11action_runs0ENCB5S_s_0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvMsg_NtB8_7flattenINtB7L_13FlattenCompatppE13iter_try_fold7flattenINtNtB8_5chain5ChainIBO_INtNtNtBc_5slice4iter4IterIB3G_NtB4c_9ActionRunEENvYB9y_INtNtBc_7convert5AsRefB9D_E6as_refEINtNtBc_6option4IterB9D_EEuINtNtNtBc_3ops12control_flow11ControlFlowuENCINvNvXsi_B7L_B7Y_B6S_8try_fold7flattenB8K_uBb2_NCINvNvB6S_3any5checkRB9D_NCNCNvMs1_NtB4e_16thread_formatterNtBd6_15ThreadFormatter30sync_activity_collapse_settings0_00E0E0E0Bb2_EB4e_(&mut v18,&mut v14,&mut v13) & 1 == 0 {
              v40 = CONCAT17(v192,v18);
              if (v40 != -1 && (v40 != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v194,v193),v40 << 4,8);
              }
              v192 = 0xff;
              v18 = 0xffffffffffffff;
              v179 = 0;
              v13 = 2;
              if (CONCAT17(v185,v19) != 2 && (__RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chainINtB5_5ChainINtNtB7_3map3MapINtNtNtBb_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCs5yj3heXl1W2_12delta_common13action_groups9ActionRunEENvYB1G_INtNtBb_7convert5AsRefB2b_E6as_refEINtNtBb_6option4IterB2b_EENtNtNtB9_6traits8iterator8Iterator8try_folduQNCINvNvB4e_3any5checkRB2b_NCNCNvMs1_NtB2f_16thread_formatterNtB5x_15ThreadFormatter30sync_activity_collapse_settings0_00E0INtNtNtBb_3ops12control_flow11ControlFlowuEEB2f_(&mut v19,&mut v14) & 1 != 0)) {
                v73 = 1;
              }
              else {
                v73 = 0;
                v185 = 0;
                v19 = 2;
              }
            }
            v40 = CONCAT17(v192,v18);
            if (v40 != -1 && (v40 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v194,v193),v40 << 4,8);
            }
            v72 = 1;
          }
          else {
            v73 = 0;
            v72 = 0;
          }
          /* kuna: unstructured goto to label_103ad1834 */ panic!("kuna: unstructured goto to label_103ad1834");
        }
        v5._0_16_ = v6._0_16_;
        (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
        return;
      }
    }
  }
  else {
    v17 = CONCAT71(v17._1_7_,0xff);
  }
  v40 = *(&mut a0[0x8b8] as *mut i64);
  if 0x7fffffffffffffff <= *((v40 + 0xe78) as *mut u64) {
    /* kuna: unstructured goto to label_103ad28dc */ panic!("kuna: unstructured goto to label_103ad28dc");
  }
  v44 = *((v40 + 0xe98) as *mut u8);
  *((v40 + 0xe78) as *mut u64) = *((v40 + 0xe78) as *mut u64) + 1;
  v36 = **((v40 + 0xe80) as *mut *mut i64);
  **((v40 + 0xe80) as *mut *mut i64) = v36 + 1;
  v6._0_16_ = v5._0_16_;
  if v36 != -1 {
    if 0x7fffffffffffffff <= *((v40 + 0xe88) as *mut u64) {
      /* kuna: unstructured goto to label_103ad28e8 */ panic!("kuna: unstructured goto to label_103ad28e8");
    }
    v53 = *((v40 + 0xe80) as *mut *mut u32);
    *((v40 + 0xe88) as *mut u64) = *((v40 + 0xe88) as *mut u64) + 1;
    v36 = **((v40 + 0xe90) as *mut *mut i64);
    **((v40 + 0xe90) as *mut *mut i64) = v36 + 1;
    if v36 != -1 {
      v73 = 0;
      v72 = 0;
      v34 = *((v40 + 0xe90) as *mut *mut i64);
      *((v40 + 0xe88) as *mut i64) = *((v40 + 0xe88) as *mut i64) + -1;
      *((v40 + 0xe78) as *mut i64) = *((v40 + 0xe78) as *mut i64) + -1;
      v33 = v53;
      v86 = v44;
// label_103ad1834:
      v40 = *(&mut a0[0x8ba] as *mut i64);
      v41 = (v40 + 0x10) as *mut u64;
      if 0x7fffffffffffffff <= *v41 {
        /* kuna: unstructured goto to label_103ad290c */ panic!("kuna: unstructured goto to label_103ad290c");
      }
      *((v40 + 0x10) as *mut u64) = *v41 + 1;
      v149 = (((v40 + 0x18) as u64) >> 0x20) as u32;
      v14 = (v40 + 0x18) as u32;
      v151 = ((v41 as u64) >> 0x20) as u32;
      v150 = SUB84(v41,0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v49 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103ad28f4 */ panic!("kuna: unstructured goto to label_103ad28f4");
      }
      *v49 = &mut v53[4] as i64;
      v49[1] = 0;
      v192 = 0;
      v18 = 1;
      v194 = ((v49 as u64) >> 0x38) as u8;
      v193 = SUB87(v49,0);
      v179 = 0;
      v13 = 2;
      v185 = 0;
      v19 = 2;
      v196 = 0;
      v195 = 1;
      v198 = ((v15 as u64) >> 0x38) as u8;
      v197 = SUB87(v15,0);
      v200 = ((&mut v14 as u64) >> 0x38) as u8;
      v199 = SUB87(&mut v14,0);
      v202 = ((v12 as u64) >> 0x38) as u8;
      v201 = SUB87(v12,0);
      v204 = ((&mut a0[0x8be] as u64) >> 0x38) as u8;
      v203 = SUB87(&mut a0[0x8be],0);
      v53 = &mut v13;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEbEEINtB2_18SpecFromIterNestedB11_INtNtNtNtB19_4iter8adapters10filter_map9FilterMapINtNtB2m_7flatten7FlatMapINtNtB2m_3map3MapINtNtNtB2o_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB4q_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtB6_2rc2RcNtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsENtNtB4s_9allocator11RcAllocatorE4iter0ENCNvMs1_B6F_NtB6F_19ActionGroupSnapshot11action_runs0EINtNtB2m_5chain5ChainIB3u_INtNtNtB19_5slice4iter4IterIB6q_NtB6F_9ActionRunEENvYBa2_INtNtB19_7convert5AsRefBa7_E6as_refEINtNtB19_6option4IterBa7_EENCB8l_s_0ENCNvMs1_NtB6H_16thread_formatterNtBbP_15ThreadFormatter30sync_activity_collapse_settings1_0EE9from_iterB6H_(&mut v20,&mut v13);
      *(CONCAT44(v151,v150) as *mut i64) = *(CONCAT44(v151,v150) as *mut i64) + -1;
      v42 = v21;
      v40 = v87;
      v48 = v88;
      v57 = v37;
      if 2 <= v88 {
        /* kuna: unstructured goto to label_103ad2918 */ panic!("kuna: unstructured goto to label_103ad2918");
      }
      loop {
        loop {
          v179 = ((v42 as u64) >> 0x20) as u32;
          v13 = v42 as u32;
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v5,v58);
          __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex5empty(&mut v13,v58,v57);
          __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex10initialize(&mut v13,v5);
          __RNvMs0_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_17TranscriptChanges7consume(&mut v14,&mut v53[0x264]);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeECs5yj3heXl1W2_12delta_common(&mut v14);
          memcpy(&mut v14,&mut v13,0xe90);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v5);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xea0,8) as *mut u32;
          if v37 != core::ptr::null_mut__ {
            break;
          }
// label_103ad2900:
          v37 = v57;
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xea0);
// label_103ad290c:
          v6._0_16_ = __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109764bc8);
          v48 = SUB168(v6._0_16_,8);
          v40 = SUB168(v6._0_16_,0);
          v42 = CONCAT44(v179,v13) as *mut u8;
          v54 = v55;
          v57 = v37;
          a0 = v58;
// label_103ad2918:
          v179 = ((v42 as u64) >> 0x20) as u32;
          v13 = v42 as u32;
          if v48 > 0x14 {
            /* kuna: unstructured goto to label_103ad297c */ panic!("kuna: unstructured goto to label_103ad297c");
          }
          __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTINtNtNtBa_3ops5range5RangejEbENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyjNCNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2Q_15ThreadFormatter30sync_activity_collapse_settings2_0E0EB2S_(v40,v48,1,&mut v13);
          v42 = CONCAT44(v179,v13) as *mut u8;
          v55 = v54;
          v58 = a0;
        }
        v37[0] = 1;
        v37[1] = 0;
        v37[2] = 1;
        v37[3] = 0;
        memcpy(&mut v37[4],&mut v14,0xe90);
        v40 = **((v58 as i64 + v52 as i64) as *mut *mut i64) + -1;
        **((v58 as i64 + v52 as i64) as *mut *mut i64) = v40;
        if v40 != 0 { // branch-flip
          *((v58 as i64 + v52 as i64) as *mut *mut u32) = v37;
          v39 = *(v59 as *mut u8);
        }
        else {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs5yj3heXl1W2_12delta_common13action_groups16ActionGroupIndexE9drop_slowBH_(v58 as i64 + v52 as i64);
          *((v58 as i64 + v52 as i64) as *mut *mut u32) = v37;
          v39 = *(v59 as *mut u8);
        }
        if v39 != 0xff {
          if v39 == 3 {
            v40 = **(&mut v58[0x5ce] as *mut *mut i64);
            **(&mut v58[0x5ce] as *mut *mut i64) = v40 + -1;
            LORelease();
            if v40 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v58[0x5ce]);
            }
          }
        }
        *(v59 as *mut u8) = 0xff;
        __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter26streaming_action_run_state(&mut v14,v58,*(&mut v58[0x8b8] as *mut i64) + 0x10,v12,0);
        v29 = 0;
        v40 = *(&mut v58[0x8ba] as *mut i64);
        v54 = v55;
        a0 = v58;
        v60 = v59;
        if *((v40 + 0x10) as *mut i64) == 0 {
          *((v40 + 0x10) as *mut u64) = 0xffffffffffffffff;
          v6._0_16_ = dat_109763eb0;
          v31 = *((v40 + 0x18) as *mut *mut u32);
          v90 = *((v40 + 0x20) as *mut *mut u64);
          v91 = *((v40 + 0x28) as *mut *mut *mut u32);
          v92 = *((v40 + 0x30) as *mut i64);
          *((v40 + 0x18) as *mut [u8; 16]) = dat_109763ea0;
          *((v40 + 0x28) as *mut [u8; 16]) = v6._0_16_;
          v36 = *((v58 as i64 + v52 as i64) as *mut i64);
          v56 = v37;
          if 0x7fffffffffffffff <= *((v36 + 0xe78) as *mut u64) { // branch-flip
// label_103ad28dc:
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109767188);
// label_103ad28e8:
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1097671a0);
            v55 = v54;
            v37 = v56;
            v58 = a0;
          }
          else {
            v44 = *((v36 + 0xe98) as *mut u8);
            *((v36 + 0xe78) as *mut u64) = *((v36 + 0xe78) as *mut u64) + 1;
            v48 = **((v36 + 0xe80) as *mut *mut u64);
            **((v36 + 0xe80) as *mut *mut u64) = v48 + 1;
            v6._0_16_ = v5._0_16_;
            if 0xffffffffffffffff <= v48 {
              break;
            }
            if 0x7fffffffffffffff <= *((v36 + 0xe88) as *mut u64) {
              /* kuna: unstructured goto to label_103ad28e8 */ panic!("kuna: unstructured goto to label_103ad28e8");
            }
            v52 = *((v36 + 0xe80) as *mut *mut u32);
            *((v36 + 0xe88) as *mut u64) = *((v36 + 0xe88) as *mut u64) + 1;
            v50 = **((v36 + 0xe90) as *mut *mut i64);
            **((v36 + 0xe90) as *mut *mut i64) = v50 + 1;
            if v50 == -1 {
              break;
            }
            v25 = *((v36 + 0xe90) as *mut *mut i64);
            *((v36 + 0xe88) as *mut i64) = *((v36 + 0xe88) as *mut i64) + -1;
            *((v36 + 0xe78) as *mut i64) = *((v36 + 0xe78) as *mut i64) + -1;
            v23 = v52;
            v93 = v44;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
            if v49 != core::ptr::null_mut__ {
              *v49 = &mut v52[4] as i64;
              v49[1] = 0;
              v30 = 2;
              v97 = 2;
              v22 = 1;
              v101 = v49;
              v102 = 1;
// label_103ad1c90:
              if v22 != -1 {
                v36 = v102; // branch-flip
                if v102 != 0 {
                  loop {
                    loop {
                      v50 = v102;
                      v49 = v101[v36 * 2 + -2] as *mut i64;
                      v48 = v101[v36 * 2 + -1];
                      if *v49 == 0 {
                        break;
                      }
                      if *v49 != 1 { // branch-flip
                        if v48 < (v49[3] as u64) {
                          v45 = v49[2] as *mut i64;
// label_103ad1d60:
                          v101[v36 * 2 + -1] = v48 + 1;
                          v52 = (v45[v48 * 0x12 + 0x10] + 0x10) as *mut u32;
                          v36 = *((v45[v48 * 0x12 + 0x10] + 800) as *mut i64);
                          v95 = *((v36 + 0x18) as *mut *mut i64);
                          v94 = core::ptr::null_mut__;
                          if *(v52 as *mut i64) != -1 {
                            v94 = v52;
                          }
                          v96 = &mut v95[*((v36 + 0x20) as *mut i64)];
                          v30 = 1;
                          v36 = 1;
                          /* kuna: unstructured goto to label_103ad1c60 */ panic!("kuna: unstructured goto to label_103ad1c60");
                        }
                      }
                      else {
                        v43 = v49[0x49];
                        v51 = v49[2];
                        if v43 <= 4 {
                          v51 = v43;
                        }
                        if v48 < v51 {
                          v45 = v49[1] as *mut i64;
                          if v43 <= 4 {
                            v45 = &mut v49[1];
                          }
                          /* kuna: unstructured goto to label_103ad1d60 */ panic!("kuna: unstructured goto to label_103ad1d60");
                        }
                      }
// label_103ad1cb4:
                      v36 -= 1;
                      v102 = v36;
                      if v36 == 0 {
                        /* kuna: unstructured goto to label_103ad1da8 */ panic!("kuna: unstructured goto to label_103ad1da8");
                      }
                    }
                    if *(&mut v49[1] as *mut u32) <= v48 {
                      /* kuna: unstructured goto to label_103ad1cb4 */ panic!("kuna: unstructured goto to label_103ad1cb4");
                    }
                    v101[v36 * 2 + -1] = v48 + 1;
                    v36 = v49[v48 + 2];
                    if v102 == v22 {
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_5boxed3BoxDNtNtNtCs4Yjp15tVtvY_8proptest8strategy6traits9ValueTreep5ValueNtNtCs5yj3heXl1W2_12delta_common15thread_scenario10ThreadItemEL_EE8grow_oneB29_(&mut v22);
                    }
                    v101[v50 * 2] = v36 + 0x10;
                    (&mut v101[v50 * 2])[1] = 0;
                    v36 = v50 + 1;
                    v102 = v36;
                    if !(v36 != 0) {
                      break;
                    }
                  }
// label_103ad1da8:
                  if v22 != -1 {
                    /* kuna: unstructured goto to label_103ad1db4 */ panic!("kuna: unstructured goto to label_103ad1db4");
                  }
                }
                else {
// label_103ad1db4:
                  if v22 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v22 << 4,8);
                  }
                }
                v22 = -1;
              }
              v52 = v98;
              if v97 != 2 {
                if v99 != core::ptr::null_mut__ {
                  if v99 != v100 {
                    v49 = &mut v99[1];
                    v45 = v99;
                    v99 = v49;
                    /* kuna: unstructured goto to label_103ad1df4 */ panic!("kuna: unstructured goto to label_103ad1df4");
                  }
                  v99 = core::ptr::null_mut__;
                }
                if v97 != 1 {
                  /* kuna: unstructured goto to label_103ad22a4 */ panic!("kuna: unstructured goto to label_103ad22a4");
                }
                v98 = core::ptr::null_mut__;
                v60 = v52;
                if v52 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad22a4 */ panic!("kuna: unstructured goto to label_103ad22a4");
                }
// label_103ad1e18:
                loop {
                  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot20resolve_anchor_range(&mut v13,v12,&mut v52[0xe]);
                  v36 = v30;
                  if v13 & 1 != 0 {
                    v39 = v154;
                    if v88 != 0 {
                      if v88 != 1 { // branch-flip
                        v48 = 0;
                        v51 = v88;
                        loop {
                          v43 = (v51 >> 1) + v48;
                          if *((v87 + v43 * 0x18 + 8) as *mut u64) <= CONCAT44(v180,v16) {
                            v48 = v43;
                          }
                          v51 -= v51 >> 1;
                          if !(1 < v51) {
                            break;
                          }
                        }
                      }
                      else {
                        v48 = 0;
                      }
                      if *((v87 + v48 * 0x18 + 8) as *mut u64) <= CONCAT44(v180,v16) {
                        v48 += 1;
                      }
                      if v48 != v88 {
                        v51 = CONCAT44(v182,v181);
                        v41 = (v87 + v48 * 0x18) as *mut u64;
                        if *v41 < v51 {
                          if *(&mut v41[2] as *mut u8) & 1 == 0 {
                            v36 = v48 * -0x18 + v88 * 0x18;
                            v46 = (v87 + v48 * 0x18 + 0x28) as *mut u8;
                            loop {
                              v36 -= 0x18;
                              if (v36 == 0 || (v51 <= *(&mut v46[-0x10] as *mut u64))) {
                                if (v154 == 2 || ((__RNvXsg_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_11ActionRunIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,&mut v52[0x8e]) == 0 || (v39 & 1 != 0)))) {
                                  /* kuna: unstructured goto to label_103ad20fc */ panic!("kuna: unstructured goto to label_103ad20fc");
                                }
                                v39 = *(&mut v52[0x8e] as *mut u8);
                                v2 = v39 as u32 - 3;
                                if v39 <= 2 {
                                  v2 = 1;
                                }
                                if v2 != 0 { // branch-flip
                                  if v2 & 0xff != 1 { // branch-flip
                                    v105 = (v52[0x8f] >> 8) as [u8; 3];
                                    v104 = *((v52 as i64 + 0x239) as *mut u32);
                                    v49 = *(&mut v52[0x90] as *mut *mut i64);
                                    v70 = v70 & 0xffffffffffffff00 | *(&mut v52[0x92] as *mut u8) as u64;
                                    v39 = 5;
                                  }
                                  else {
                                    v105 = (v52[0x8f] >> 8) as [u8; 3];
                                    v104 = *((v52 as i64 + 0x239) as *mut u32);
                                    v49 = *(&mut v52[0x90] as *mut *mut i64);
                                    v70 = *(&mut v52[0x92] as *mut u64);
                                    v192 = ((*(&mut v52[0xa4] as *mut u64) as u64) >> 0x38) as u8;
                                    v18 = *(&mut v52[0xa4] as *mut u64) as [u8; 7];
                                    v194 = ((*(&mut v52[0xa6] as *mut u64) as u64) >> 0x38) as u8;
                                    v193 = *(&mut v52[0xa6] as *mut u64) as [u8; 7];
                                    v196 = ((*(&mut v52[0xa8] as *mut u64) as u64) >> 0x38) as u8;
                                    v195 = *(&mut v52[0xa8] as *mut u64) as [u8; 7];
                                    v198 = ((*(&mut v52[0xaa] as *mut u64) as u64) >> 0x38) as u8;
                                    v197 = *(&mut v52[0xaa] as *mut u64) as [u8; 7];
                                    v200 = ((*(&mut v52[0xac] as *mut u64) as u64) >> 0x38) as u8;
                                    v199 = *(&mut v52[0xac] as *mut u64) as [u8; 7];
                                    v179 = ((*(&mut v52[0x94] as *mut u64) as u64) >> 0x20) as u32;
                                    v13 = *(&mut v52[0x94] as *mut u64) as u32;
                                    v180 = ((*(&mut v52[0x96] as *mut u64) as u64) >> 0x20) as u32;
                                    v16 = *(&mut v52[0x96] as *mut u64) as u32;
                                    v182 = ((*(&mut v52[0x98] as *mut u64) as u64) >> 0x20) as u32;
                                    v181 = *(&mut v52[0x98] as *mut u64) as u32;
                                    v184 = ((*(&mut v52[0x9a] as *mut u64) as u64) >> 0x38) as u8;
                                    v183 = *(&mut v52[0x9a] as *mut u64) as [u8; 7];
                                    v185 = ((*(&mut v52[0x9c] as *mut u64) as u64) >> 0x38) as u8;
                                    v19 = *(&mut v52[0x9c] as *mut u64) as [u8; 7];
                                    v187 = ((*(&mut v52[0x9e] as *mut u64) as u64) >> 0x38) as u8;
                                    v186 = *(&mut v52[0x9e] as *mut u64) as [u8; 7];
                                    v189 = ((*(&mut v52[0xa0] as *mut u64) as u64) >> 0x38) as u8;
                                    v188 = *(&mut v52[0xa0] as *mut u64) as [u8; 7];
                                    v191 = ((*(&mut v52[0xa2] as *mut u64) as u64) >> 0x38) as u8;
                                    v190 = *(&mut v52[0xa2] as *mut u64) as [u8; 7];
                                  }
                                }
                                else {
                                  v49 = *(&mut v52[0x90] as *mut *mut i64);
                                  v36 = *v49;
                                  *v49 = v36 + 1;
                                  v6._0_16_ = v5._0_16_;
                                  if v36 < 0 {
                                    v5._0_16_ = v6._0_16_;
                                    (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
                                    return;
                                  }
                                  v70 = *(&mut v52[0x92] as *mut u64);
                                  v39 = 3;
                                }
                                v8[7] = v185;
                                v8._0_7_ = v19;
                                v8._8_7_ = v186;
                                v8[0xf] = v187;
                                v156 = CONCAT17(v189,v188);
                                v157 = CONCAT17(v191,v190);
                                v158 = CONCAT17(v192,v18);
                                v159 = CONCAT17(v194,v193);
                                v160 = CONCAT17(v196,v195);
                                v161 = CONCAT17(v198,v197);
                                v5._4_4_ = v179;
                                v5._0_4_ = v13;
                                v5._8_4_ = v16;
                                v5._12_4_ = v180;
                                v7._4_4_ = v182;
                                v7._0_4_ = v181;
                                v7._8_7_ = v183;
                                v7[0xf] = v184;
                                v103 = v105;
                                v26 = v104;
                                v162 = CONCAT17(v200,v199);
                                if (*(v59 as *mut u8) != 0xff && (*(v59 as *mut u8) == 3)) {
                                  v36 = **(&mut v58[0x5ce] as *mut *mut i64);
                                  **(&mut v58[0x5ce] as *mut *mut i64) = v36 + -1;
                                  LORelease();
                                  if v36 == 1 {
                                    DataMemoryBarrier(2,1);
                                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v58[0x5ce]);
                                  }
                                }
                                *(v59 as *mut u8) = v39;
                                *((v58 as i64 + 0x1731) as *mut u32) = v26;
                                v58[0x5cd] = CONCAT31(v103,v26._3_1_);
                                *(&mut v58[0x5ce] as *mut *mut i64) = v49;
                                *(&mut v58[0x5d0] as *mut u64) = v70;
                                v4._8_8_ = v157;
                                v4._0_8_ = v156;
                                *(&mut v58[0x5e2] as *mut i64) = v158;
                                *(&mut v58[0x5e4] as *mut i64) = v159;
                                *(&mut v58[0x5e6] as *mut i64) = v160;
                                *(&mut v58[0x5e8] as *mut i64) = v161;
                                *(&mut v58[0x5ea] as *mut i64) = v162;
                                *(&mut v58[0x5d2] as *mut u64) = v5._0_8_;
                                *(&mut v58[0x5d4] as *mut u64) = v5._8_8_;
                                *(&mut v58[0x5d6] as *mut u64) = v7._0_8_;
                                *(&mut v58[0x5d8] as *mut u64) = v7._8_8_;
                                *(&mut v58[0x5da] as *mut u64) = v8._0_8_;
                                *(&mut v58[0x5dc] as *mut u64) = v8._8_8_;
                                *(&mut v58[0x5de] as *mut [u8; 16]) = v4._0_16_;
                                /* kuna: unstructured goto to label_103ad20fc */ panic!("kuna: unstructured goto to label_103ad20fc");
                              }
                              v47 = &mut v46[0x18];
                              v1 = *v46;
                              v46 = v47;
                              if !(v1 == b'\0') {
                                break;
                              }
                            }
                          }
                          v1 = *(&mut v52[0x8e] as *mut u8) - 3;
                          if *(&mut v52[0x8e] as *mut u8) <= 2 {
                            v1 = 0x1;
                          }
                          if v1 != b'\0' { // branch-flip
                            if v1 != 0x1 {
                              *((&mut v13 as u64 | 1) as *mut [u8; 16]) = *((v52 as i64 + 0x239) as *mut [u8; 16]);
                              v44 = 5;
                              /* kuna: unstructured goto to label_103ad20e0 */ panic!("kuna: unstructured goto to label_103ad20e0");
                            }
                            v192 = ((*(&mut v52[0x9e] as *mut u64) as u64) >> 0x38) as u8;
                            v18 = *(&mut v52[0x9e] as *mut u64) as [u8; 7];
                            v194 = ((*(&mut v52[0xa0] as *mut u64) as u64) >> 0x38) as u8;
                            v193 = *(&mut v52[0xa0] as *mut u64) as [u8; 7];
                            v196 = ((*(&mut v52[0xa2] as *mut u64) as u64) >> 0x38) as u8;
                            v195 = *(&mut v52[0xa2] as *mut u64) as [u8; 7];
                            v198 = ((*(&mut v52[0xa4] as *mut u64) as u64) >> 0x38) as u8;
                            v197 = *(&mut v52[0xa4] as *mut u64) as [u8; 7];
                            v200 = ((*(&mut v52[0xa6] as *mut u64) as u64) >> 0x38) as u8;
                            v199 = *(&mut v52[0xa6] as *mut u64) as [u8; 7];
                            v202 = ((*(&mut v52[0xa8] as *mut u64) as u64) >> 0x38) as u8;
                            v201 = *(&mut v52[0xa8] as *mut u64) as [u8; 7];
                            v204 = ((*(&mut v52[0xaa] as *mut u64) as u64) >> 0x38) as u8;
                            v203 = *(&mut v52[0xaa] as *mut u64) as [u8; 7];
                            v206 = ((*(&mut v52[0xac] as *mut u64) as u64) >> 0x38) as u8;
                            v205 = *(&mut v52[0xac] as *mut u64) as [u8; 7];
                            v179 = ((*(&mut v52[0x8e] as *mut u64) as u64) >> 0x20) as u32;
                            v13 = *(&mut v52[0x8e] as *mut u64) as u32;
                            v180 = ((*(&mut v52[0x90] as *mut u64) as u64) >> 0x20) as u32;
                            v16 = *(&mut v52[0x90] as *mut u64) as u32;
                            v182 = ((*(&mut v52[0x92] as *mut u64) as u64) >> 0x20) as u32;
                            v181 = *(&mut v52[0x92] as *mut u64) as u32;
                            v184 = ((*(&mut v52[0x94] as *mut u64) as u64) >> 0x38) as u8;
                            v183 = *(&mut v52[0x94] as *mut u64) as [u8; 7];
                            v6._0_16_ = *(&mut v52[0x96] as *mut [u8; 16]);
                            v187 = SUB161(v6._0_16_,0xf);
                            v186 = SUB167(v6._0_16_,8);
                            v185 = SUB161(v6._0_16_,7);
                            v19 = SUB167(v6._0_16_,0);
                            v189 = ((*(&mut v52[0x9a] as *mut u64) as u64) >> 0x38) as u8;
                            v188 = *(&mut v52[0x9a] as *mut u64) as [u8; 7];
                            v191 = ((*(&mut v52[0x9c] as *mut u64) as u64) >> 0x38) as u8;
                            v190 = *(&mut v52[0x9c] as *mut u64) as [u8; 7];
                          }
                          else {
                            v49 = *(&mut v52[0x90] as *mut *mut i64);
                            v36 = *v49;
                            *v49 = v36 + 1;
                            v6._0_16_ = v5._0_16_;
                            if v36 < 0 {
                              v5._0_16_ = v6._0_16_;
                              (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
                              return;
                            }
                            v180 = ((v49 as u64) >> 0x20) as u32;
                            v16 = SUB84(v49,0);
                            v182 = ((*(&mut v52[0x92] as *mut u64) as u64) >> 0x20) as u32;
                            v181 = *(&mut v52[0x92] as *mut u64) as u32;
                            v44 = 3;
// label_103ad20e0:
                            v13 = CONCAT31(v13._1_3_,v44);
                          }
                          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs5yj3heXl1W2_12delta_common13action_groups11ActionRunIdbINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v40 + 0x18,&mut v13,1);
// label_103ad20fc:
                          __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot20resolve_anchor_range(&mut v13,v12,&mut v52[0x4e]);
                          v36 = v30;
                          if (((CONCAT44(v179,v13) == 1 && (v72 & 1 != 0)) && (v71 < v51)) && (CONCAT44(v182,v181) <= v71)) {
                            v89 = CONCAT44(v182,v181) - 1;
                            v29 = 1;
                          }
                          /* kuna: unstructured goto to label_103ad1f68 */ panic!("kuna: unstructured goto to label_103ad1f68");
                        }
                      }
                    }
                    if v92 != 0 {
                      v48 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCs5yj3heXl1W2_12delta_common13action_groups11ActionRunIdEB1T_(&mut v23,&mut v52[0x8e]);
                      v38 = v90;
                      v54 = v31;
                      v50 = 0;
                      v39 = (v48 >> 0x39) as u8;
                      loop {
                        v48 &= v38 as u64;
                        v62 = *((v54 as i64 + v48) as *mut u64);
                        v63 = ((v62 as u64) >> 8) as u8;
                        v64 = ((v62 as u64) >> 0x10) as u8;
                        v65 = ((v62 as u64) >> 0x18) as u8;
                        v66 = ((v62 as u64) >> 0x20) as u8;
                        v67 = ((v62 as u64) >> 0x28) as u8;
                        v68 = ((v62 as u64) >> 0x30) as u8;
                        v69 = ((v62 as u64) >> 0x38) as u8;
                        v51 = CONCAT17(-(v69 == v39),CONCAT16(-(v68 == v39),CONCAT15(-(v67 == v39),CONCAT14(-(v66 == v39),CONCAT13(-(v65 == v39),CONCAT12(-(v64 == v39),CONCAT11(-(v63 == v39),-(v62 as u8 == v39)))))))) & 0x8080808080808080;
                        while v51 != 0 {
                          v43 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
                          v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                          v43 = v48 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v38 as u64;
                          if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs5yj3heXl1W2_12delta_common13action_groups11ActionRunIdINtB2_10EquivalentBq_E10equivalentBu_(&mut v52[0x8e],&mut v54[(v43 * -0x11 + -0x11) * 2]) & 1 != 0 {
                            v39 = *(&mut v52[0x8e] as *mut u8);
                            v1 = v39 - 3;
                            if v39 <= 2 {
                              v1 = 0x1;
                            }
                            if v1 != b'\0' { // branch-flip
                              if v1 != 0x1 {
                                *((&mut v13 as u64 | 1) as *mut [u8; 16]) = *((v52 as i64 + 0x239) as *mut [u8; 16]);
                                v44 = 5;
                                /* kuna: unstructured goto to label_103ad1f40 */ panic!("kuna: unstructured goto to label_103ad1f40");
                              }
                              v192 = ((*(&mut v52[0x9e] as *mut u64) as u64) >> 0x38) as u8;
                              v18 = *(&mut v52[0x9e] as *mut u64) as [u8; 7];
                              v194 = ((*(&mut v52[0xa0] as *mut u64) as u64) >> 0x38) as u8;
                              v193 = *(&mut v52[0xa0] as *mut u64) as [u8; 7];
                              v196 = ((*(&mut v52[0xa2] as *mut u64) as u64) >> 0x38) as u8;
                              v195 = *(&mut v52[0xa2] as *mut u64) as [u8; 7];
                              v198 = ((*(&mut v52[0xa4] as *mut u64) as u64) >> 0x38) as u8;
                              v197 = *(&mut v52[0xa4] as *mut u64) as [u8; 7];
                              v200 = ((*(&mut v52[0xa6] as *mut u64) as u64) >> 0x38) as u8;
                              v199 = *(&mut v52[0xa6] as *mut u64) as [u8; 7];
                              v202 = ((*(&mut v52[0xa8] as *mut u64) as u64) >> 0x38) as u8;
                              v201 = *(&mut v52[0xa8] as *mut u64) as [u8; 7];
                              v204 = ((*(&mut v52[0xaa] as *mut u64) as u64) >> 0x38) as u8;
                              v203 = *(&mut v52[0xaa] as *mut u64) as [u8; 7];
                              v206 = ((*(&mut v52[0xac] as *mut u64) as u64) >> 0x38) as u8;
                              v205 = *(&mut v52[0xac] as *mut u64) as [u8; 7];
                              v62 = *(&mut v52[0x8e] as *mut u64);
                              v179 = ((v62 as u64) >> 0x20) as u32;
                              v13 = v62 as u32;
                              v180 = ((*(&mut v52[0x90] as *mut u64) as u64) >> 0x20) as u32;
                              v16 = *(&mut v52[0x90] as *mut u64) as u32;
                              v182 = ((*(&mut v52[0x92] as *mut u64) as u64) >> 0x20) as u32;
                              v181 = *(&mut v52[0x92] as *mut u64) as u32;
                              v184 = ((*(&mut v52[0x94] as *mut u64) as u64) >> 0x38) as u8;
                              v183 = *(&mut v52[0x94] as *mut u64) as [u8; 7];
                              v6._0_16_ = *(&mut v52[0x96] as *mut [u8; 16]);
                              v187 = SUB161(v6._0_16_,0xf);
                              v186 = SUB167(v6._0_16_,8);
                              v185 = SUB161(v6._0_16_,7);
                              v19 = SUB167(v6._0_16_,0);
                              v189 = ((*(&mut v52[0x9a] as *mut u64) as u64) >> 0x38) as u8;
                              v188 = *(&mut v52[0x9a] as *mut u64) as [u8; 7];
                              v191 = ((*(&mut v52[0x9c] as *mut u64) as u64) >> 0x38) as u8;
                              v190 = *(&mut v52[0x9c] as *mut u64) as [u8; 7];
                            }
                            else {
                              v49 = *(&mut v52[0x90] as *mut *mut i64);
                              v36 = *v49;
                              *v49 = v36 + 1;
                              v6._0_16_ = v5._0_16_;
                              if v36 < 0 {
                                v5._0_16_ = v6._0_16_;
                                (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
                                return;
                              }
                              v180 = ((v49 as u64) >> 0x20) as u32;
                              v16 = SUB84(v49,0);
                              v182 = ((*(&mut v52[0x92] as *mut u64) as u64) >> 0x20) as u32;
                              v181 = *(&mut v52[0x92] as *mut u64) as u32;
                              v44 = 3;
// label_103ad1f40:
                              v13 = CONCAT31(v13._1_3_,v44);
                            }
                            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs5yj3heXl1W2_12delta_common13action_groups11ActionRunIdbINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v40 + 0x18,&mut v13,*(&mut v54[(v43 * -0x11 + -1) * 2] as *mut u8));
                            v36 = v30;
                            /* kuna: unstructured goto to label_103ad1f68 */ panic!("kuna: unstructured goto to label_103ad1f68");
                          }
                          v51 = v51 - 1 & v51;
                        }
                        v36 = v30;
                        if NEON_umaxv(CONCAT17(-(v69 == 0xff),CONCAT16(-(v68 == 0xff),CONCAT15(-(v67 == 0xff),CONCAT14(-(v66 == 0xff),CONCAT13(-(v65 == 0xff),CONCAT12(-(v64 == 0xff),CONCAT11(-(v63 == 0xff),-(v62 as u8 == 0xff)))))))),1) & 1 != 0 {
                          /* kuna: unstructured goto to label_103ad1f68 */ panic!("kuna: unstructured goto to label_103ad1f68");
                        }
                        v50 += 8;
                        v48 += v50;
                      }
                    }
                  }
// label_103ad1f68:
                  v60 = v52;
                  v30 = v36;
                  if v36 == 2 {
                    /* kuna: unstructured goto to label_103ad1c90 */ panic!("kuna: unstructured goto to label_103ad1c90");
                  }
// label_103ad1c60:
                  v52 = v94;
                  if v95 != core::ptr::null_mut__ {
                    if v95 != v96 {
                      v49 = &mut v95[1];
                      v45 = v95;
                      v95 = v49;
// label_103ad1df4:
                      v52 = (*v45 + 0x10) as *mut u32;
                      /* kuna: unstructured goto to label_103ad1e18 */ panic!("kuna: unstructured goto to label_103ad1e18");
                    }
                    v95 = core::ptr::null_mut__;
                  }
                  if v36 != 1 {
                    break;
                  }
                  v94 = core::ptr::null_mut__;
                  v60 = v52;
                  if !(v52 != core::ptr::null_mut__) {
                    break;
                  }
                }
                v30 = 2;
                /* kuna: unstructured goto to label_103ad1c90 */ panic!("kuna: unstructured goto to label_103ad1c90");
              }
// label_103ad22a4:
              v36 = *(v23 as *mut i64);
              *(v23 as *mut i64) = v36 + -1;
              if v36 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_NtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsENtNtBI_9allocator11RcAllocatorEE9drop_slowB2K_(&mut v23);
              }
              v36 = *v25;
              *v25 = v36 + -1;
              if v36 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v25);
              }
              v38 = v90;
              if v90 != core::ptr::null_mut__ {
                if v92 != 0 {
                  v54 = &mut v31[2];
                  v36 = *(v31 as *mut i64);
                  v48 = CONCAT17(-(0 <= v36),CONCAT16(-(b'\0' <= (((v36 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v36 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v36 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v36 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v36 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v36 as u64) >> 8) as u8)),-(b'\0' <= (v36 as u8))))))))) & 0x8080808080808080;
                  v60 = 0x88 as *mut u32;
                  v52 = v31;
                  v36 = v92;
                  loop {
                    while v48 == 0 {
                      v37 = &mut v54[2];
                      v50 = *(v54 as *mut i64);
                      v52 = &mut v52[-0x110];
                      v48 = CONCAT17(-(0 <= v50),CONCAT16(-(b'\0' <= (((v50 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v50 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v50 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v50 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v50 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v50 as u64) >> 8) as u8)),-(b'\0' <= (v50 as u8))))))))) & 0x8080808080808080;
                      v54 = v37;
                    }
                    v51 = (v48 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v48 >> 7 & 0xff00ff00ff00ff) << 8;
                    v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                    v3 = ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) as i32;
                    if *(&mut v52[(-v3 as i64 * 0x11 + -0x11) * 2] as *mut u8) == 0x3 {
                      v49 = *(&mut v52[(-v3 as i64 * 0x11 + -0x10) * 2] as *mut *mut i64);
                      v50 = *v49;
                      *v49 = v50 + -1;
                      LORelease();
                      if v50 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v52[(-v3 as i64 * 0x11 + -0x10) * 2]);
                      }
                    }
                    v48 = v48 - 1 & v48;
                    v36 -= 1;
                    if !(v36 != 0) {
                      break;
                    }
                  }
                }
                v36 = v38 as i64 * 0x89 + 0x91;
                if v36 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v31[(v38 as i64 * -0x11 + -0x11) * 2],v36,8);
                }
              }
              a0 = &mut v26;
              *((v40 + 0x10) as *mut i64) = *((v40 + 0x10) as *mut i64) + 1;
              v52 = core::ptr::null_mut__;
              if *(v59 as *mut u8) != 0xff {
                v52 = v59;
              }
              __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter26streaming_action_run_state(&mut v13,v58,*(&mut v58[0x8b8] as *mut i64) + 0x10,v12,v52);
              if (*(&mut v59[0x248] as *mut u8) != 2 && (*(&mut v59[0x228] as *mut u8) == 3)) {
                v40 = **(&mut v58[0x7f6] as *mut *mut i64);
                **(&mut v58[0x7f6] as *mut *mut i64) = v40 + -1;
                LORelease();
                if v40 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v58[0x7f6]);
                }
              }
              memcpy(&mut v58[0x7b4],&mut v13,0x188);
              __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(&mut v27,v12,0,0);
              __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(&mut v28,v12,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v12),1);
              v53 = v55;
              v54 = v58;
              v37 = v59;
              if (v27 != 0xff && (v28 != 0xff)) {
                v158 = v114;
                v159 = v115;
                v160 = v116;
                v161 = v117;
                v162 = v118;
                v163 = v119;
                v164 = v120;
                v165 = v121;
                v5._1_7_ = v106;
                v5[0] = v27;
                v5._8_8_ = v107;
                v7._8_8_ = v109;
                v7._0_8_ = v108;
                v8._8_8_ = v111;
                v8._0_8_ = v110;
                v156 = v112;
                v157 = v113;
                v166 = CONCAT71(v122,v28);
                v172 = v128;
                v173 = v129;
                v170 = v126;
                v171 = v127;
                v168 = v124;
                v169 = v125;
                v167 = v123;
                v177._0_16_ = v133._0_16_;
                v176._0_16_ = v132._0_16_;
                v175._0_16_ = v131._0_16_;
                v174._0_16_ = v130._0_16_;
                v52 = &mut v13;
                __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v13,&mut v58[0x650]);
                if v13 == 0 {
                  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v13);
                  v62 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs5yj3heXl1W2_12delta_common(0x10829c55e,0xf,&mut v13);
                  v179 = ((v62 as u64) >> 0x20) as u32;
                  v13 = v62 as u32;
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v13);
                  v2 = v73 ^ 1 | v29 as u32;
                  v6._0_16_ = v5._0_16_;
                  /* kuna: unstructured goto to label_103ad28d0 */ panic!("kuna: unstructured goto to label_103ad28d0");
                }
                v94 = CONCAT44(v180,v16) as *mut u32;
                v95 = CONCAT44(v182,v181) as *mut i64;
                v96 = CONCAT17(v184,v183) as *mut i64;
                v30 = CONCAT44(v179,v13);
                v218 = v174._0_8_;
                v219 = v174._8_8_;
                v220 = v175._0_8_;
                v221 = v175._8_8_;
                v222 = v176._0_8_;
                v223 = v176._8_8_;
                v224 = v177._0_8_;
                v225 = v177._8_8_;
                v208 = ((v166 as u64) >> 0x38) as u8;
                v207 = v166 as [u8; 7];
                v210 = ((v167 as u64) >> 0x38) as u8;
                v209 = v167 as [u8; 7];
                v212 = ((v168 as u64) >> 0x38) as u8;
                v211 = v168 as [u8; 7];
                v213 = v169;
                v214 = v170;
                v215 = v171;
                v216 = v172;
                v217 = v173;
                v192 = ((v158 as u64) >> 0x38) as u8;
                v18 = v158 as [u8; 7];
                v194 = ((v159 as u64) >> 0x38) as u8;
                v193 = v159 as [u8; 7];
                v196 = ((v160 as u64) >> 0x38) as u8;
                v195 = v160 as [u8; 7];
                v198 = ((v161 as u64) >> 0x38) as u8;
                v197 = v161 as [u8; 7];
                v200 = ((v162 as u64) >> 0x38) as u8;
                v199 = v162 as [u8; 7];
                v202 = ((v163 as u64) >> 0x38) as u8;
                v201 = v163 as [u8; 7];
                v204 = ((v164 as u64) >> 0x38) as u8;
                v203 = v164 as [u8; 7];
                v206 = ((v165 as u64) >> 0x38) as u8;
                v205 = v165 as [u8; 7];
                v179 = SUB164(v5._0_16_,4);
                v13 = SUB164(v5._0_16_,0);
                v180 = SUB164(v5._0_16_,0xc);
                v16 = SUB164(v5._0_16_,8);
                v182 = SUB164(v7._0_16_,4);
                v181 = SUB164(v7._0_16_,0);
                v184 = SUB161(v7._0_16_,0xf);
                v183 = SUB167(v7._0_16_,8);
                v187 = SUB161(v8._0_16_,0xf);
                v186 = SUB167(v8._0_16_,8);
                v185 = SUB161(v8._0_16_,7);
                v19 = SUB167(v8._0_16_,0);
                v191 = ((v157 as u64) >> 0x38) as u8;
                v190 = v157 as [u8; 7];
                v189 = ((v156 as u64) >> 0x38) as u8;
                v188 = v156 as [u8; 7];
                v226 = &mut v29;
                v23 = (v23 as u64 & 0xffffffffffffff00) as *mut u32;
                v90 = &mut v30;
                v91 = &mut v23;
                v31 = v52;
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v55,&mut v30,0x10829c38f,0xf,&mut v31,0x109764020);
                if v23 as u64 & 1 != 0 {
                  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v30);
                  if v94 != 0xffffffffffffffff as *mut u32 {
                    v40 = *(&mut v94[2] as *mut i64);
                    *(&mut v94[2] as *mut i64) = v40 + -1;
                    LORelease();
                    if v40 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,0x50,8);
                    }
                  }
                  /* kuna: unstructured goto to label_103ad2624 */ panic!("kuna: unstructured goto to label_103ad2624");
                }
                /* kuna: unstructured goto to label_103ad294c */ panic!("kuna: unstructured goto to label_103ad294c");
              }
// label_103ad2624:
              v2 = v73 ^ 1 | v29 as u32;
              v6._0_16_ = v5._0_16_;
// label_103ad28d0:
              v5._0_16_ = v6._0_16_;
              if v2 & 1 == 0 {
                if v17 as u8 != 0xff {
                  v147 = v11._0_8_;
                  v148 = v11._8_8_;
                  v138 = v9._0_8_;
                  v139 = v9._8_8_;
                  v40 = *(&mut v58[0x650] as *mut i64);
                  v5._0_16_ = *(&mut v58[0x654] as *mut [u8; 16]);
                  v180 = SUB164(v5._0_16_,0xc);
                  v16 = SUB164(v5._0_16_,8);
                  v179 = SUB164(v5._0_16_,4);
                  v13 = SUB164(v5._0_16_,0);
                  v52 = *(&mut v58[0x652] as *mut *mut u32);
                  v134 = v17;
                  v135 = v77;
                  v136 = v78;
                  v137 = v79;
                  v140._0_16_ = v10._0_16_;
                  v141 = v80;
                  v142 = v81;
                  v143 = v82;
                  v144 = v83;
                  v145 = v84;
                  v146 = v85;
                  if v52 != 0xffffffffffffffff as *mut u32 {
                    v36 = *(&mut v52[2] as *mut i64);
                    *(&mut v52[2] as *mut i64) = v36 + 1;
                    if v36 < 0 {
                      break;
                    }
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa0,8) as *mut u64;
                  if v38 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_103ad2940 */ panic!("kuna: unstructured goto to label_103ad2940");
                  }
                  v38[8] = v141;
                  v38[9] = v142;
                  v38[10] = v143;
                  v38[0xb] = v144;
                  v38[0xc] = v145;
                  v38[0xd] = v146;
                  v38[0xe] = v147;
                  v38[0xf] = v148;
                  *v38 = v134;
                  v38[1] = v135;
                  v38[2] = v136;
                  v38[3] = v137;
                  v38[4] = v138;
                  v38[5] = v139;
                  *(&mut v38[6] as *mut [u8; 16]) = v140._0_16_;
                  v38[0x10] = v40;
                  v38[0x11] = v52 as u64;
                  *(&mut v38[0x12] as *mut [u8; 16]) = v5._0_16_;
                  v180 = ((v38 as u64) >> 0x20) as u32;
                  v16 = SUB84(v38,0);
                  v182 = 1;
                  v181 = 0x9764be0;
                  v13 = 4;
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v55,&mut v13);
                }
              }
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v55,v74[2],v74[3]);
              if (v154 != 2 && (v24[0] == 0x3)) {
                v40 = *v32[0];
                *v32[0] = v40 + -1;
                LORelease();
                if v40 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v32);
                }
              }
              if v20 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v20 * 0x18,8);
              }
              v40 = *(v33 as *mut i64);
              *(v33 as *mut i64) = v40 + -1;
              if v40 + -1 != 0 { // branch-flip
                v40 = *v34 + -1;
                *v34 = v40;
              }
              else {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_NtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsENtNtBI_9allocator11RcAllocatorEE9drop_slowB2K_(&mut v33);
                v40 = *v34 + -1;
                *v34 = v40;
              }
              if v40 != 0 { // branch-flip
              }
              else {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v34);
              }
              if v76 != 0x2 {
                if v75 == 0x3 {
                  v40 = *v35[0];
                  *v35[0] = v40 + -1;
                  LORelease();
                  if v40 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v35);
                  }
                }
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v12);
              return;
            }
          }
// label_103ad28f4:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
          v57 = v37;
          /* kuna: unstructured goto to label_103ad2900 */ panic!("kuna: unstructured goto to label_103ad2900");
        }
        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109764c00);
// label_103ad2940:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa0);
// label_103ad294c:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109763f18);
// label_103ad2958:
        v6._0_16_ = __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10829c38b,4,0x10829c38f,0xf,0x109763a70);
        v48 = SUB168(v6._0_16_,8);
        v40 = SUB168(v6._0_16_,0);
        v42 = CONCAT44(v179,v13) as *mut u8;
        v57 = v37;
        v59 = v60;
// label_103ad297c:
        v179 = ((v42 as u64) >> 0x20) as u32;
        v13 = v42 as u32;
        __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTINtNtNtB8_3ops5range5RangejEbENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2s_15ThreadFormatter30sync_activity_collapse_settings2_0E0INtNtB1C_3vec3VecBZ_EEB2u_(v40,v48,&mut v13);
        v42 = CONCAT44(v179,v13) as *mut u8;
        v55 = v54;
        v58 = a0;
      }
    }
  }
// label_103ad28d8:
  v5._0_16_ = v6._0_16_;
  (*(SoftwareBreakpoint(1,0x103ad28dc) as *mut *const ()))();
  return;
}
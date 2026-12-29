// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10610a71c; symbol: __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client12new_with_git

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client12new_with_git(mut a0: *mut *const (), mut a1: *mut i64, mut a2: *mut i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut i64, mut a6: *mut i64, mut a7: *mut u64, mut a8: *mut u64, mut a9: *mut i64) -> *mut i64
{
  let mut v1: *mut i64; // stack - 0x2c8 | x10 | x26
  let mut v2: u64; // stack - 0x210 | x13 | x15
  let mut v3: u8; // w8
  let mut v4: u64; // stack - 0x100 | stack - 0x270 | x10 | x13 | x14
  let mut v5: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0x459 | stack - 0x460 | x8
  let mut v6: [u8; 16]; // q2 | stack - 0x230 | stack - 0x251 | stack - 0x258 | stack - 0x259 | stack - 0x260
  let mut v7: [u8; 16]; // q0 | q2 | q3 | ram 0x1099441e0 | stack - 0x110 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x250 | stack - 0x270 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x459 | stack - 0x481 | stack - 0x4a8 | stack - 0x560 | stack - 0xb7 | x1:x0
  let mut v8: [u8; 16]; // q0 | q1 | ram 0x1099441f0 | stack - 0x170 | stack - 0x198 | stack - 0x1a0 | stack - 0x260 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x449 | stack - 0x471 | stack - 0x498 | stack - 0x570 | stack - 0xa7
  let mut v9: [u8; 16]; // q2 | stack - 0x188 | stack - 0x190 | stack - 0x240
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x119 | stack - 0x120 | stack - 0x230
  let mut v11: *mut i64; // stack + 0x8 | stack - 0x5b0 | x11 | x19 | x4
  let mut v12: *mut i64; // stack - 0x5c8 | x0 | x10 | x26 | x3 | x9
  let mut v13: *mut i64; // stack - 0x170 | stack - 0x258 | stack - 0x268 | stack - 0x2d8 | stack - 0x480 | stack - 0x578 | stack - 0x5d8 | x0 | x10 | x11 | x2 | x20 | x21 | x24 | x28 | x8
  let mut v14: *mut i64; // stack - 0x260 | stack - 0x270 | stack - 0x488 | stack - 0x580 | x0 | x1 | x11 | x21 | x9
  let mut v15: [u8; 7]; // stack - 0x260 | stack - 0x270 | stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x77 | stack - 0x87 | stack - 0xae
  let mut v16: u8; // stack - 0x259 | stack - 0x269 | stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x78 | stack - 0x90 | stack - 0xb7
  let mut v17: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v18: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v19: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x87 | stack - 0x9e
  let mut v20: u8; // stack - 0x268 | stack - 0x288 | stack - 0x88
  let mut v21: [u8; 7]; // stack - 0x8f
  let mut v22: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x90 | stack - 0x9f
  let mut v23: [u8; 7]; // stack - 0x97
  let mut v24: [u8; 7]; // stack - 0x9e
  let mut v25: u8; // stack - 0x9f
  let mut v26: [u8; 7]; // stack - 0xa6
  let mut v27: u8; // stack - 0xa7
  let mut v28: [u8; 7]; // stack - 0xae
  let mut v29: u8; // stack - 0xb7
  let mut v30: [u8; 7]; // stack - 0xbe
  let mut v31: [u8; 9]; // stack - 0x119
  let mut v32: [u8; 7]; // stack - 0x120
  let mut v33: u8; // stack - 0x121
  let mut v34: [u8; 7]; // stack - 0x128
  let mut v35: [u8; 7]; // stack - 0x150
  let mut v36: u8; // stack - 0x151
  let mut v37: [u8; 7]; // stack - 0x158
  let mut v38: i64; // stack - 0x188
  let mut v39: i64; // stack - 0x190
  let mut v40: i64; // stack - 0x198
  let mut v41: i64; // stack - 0x1a0
  let mut v42: i64; // stack - 0x1a8
  let mut v43: i64; // stack - 0x1b0
  let mut v44: i64; // stack - 0x1b8
  let mut v45: i64; // stack - 0x1c0
  let mut v46: i64; // stack - 0x1c8
  let mut v47: i64; // stack - 0x1d0
  let mut v48: i64; // stack - 0x1e0
  let mut v49: i64; // stack - 0x1e8
  let mut v50: i64; // stack - 0x1f0
  let mut v51: i64; // stack - 0x1f8
  let mut v52: i64; // stack - 0x200
  let mut v53: i64; // stack - 0x208
  let mut v54: u8; // stack - 0x249
  let mut v55: [u8; 7]; // stack - 0x250
  let mut v56: u8; // stack - 0x251
  let mut v57: [u8; 7]; // stack - 0x258
  let mut v58: u8; // stack - 0x259
  let mut v59: [u8; 7]; // stack - 0x260
  let mut v60: [u8; 7]; // stack - 0x277
  let mut v61: u8; // stack - 0x278
  let mut v62: [u8; 7]; // stack - 0x27f
  let mut v63: u8; // stack - 0x280
  let mut v64: [u8; 7]; // stack - 0x287
  let mut v65: u8; // stack - 0x288
  let mut v66: [u8; 7]; // stack - 0x28f
  let mut v67: u8; // stack - 0x290
  let mut v68: [u8; 7]; // stack - 0x297
  let mut v69: i64; // stack - 0x2b8
  let mut v70: *mut i64; // stack - 0x2d0
  let mut v71: *mut i64; // stack - 0x2d8
  let mut v72: [u8; 7]; // stack - 0x2df
  let mut v73: u8; // stack - 0x2e0
  let mut v74: [u8; 7]; // stack - 0x2e7
  let mut v75: u8; // stack - 0x2e8
  let mut v76: [u8; 7]; // stack - 0x2ef
  let mut v77: *mut i64; // stack - 0x2f7
  let mut v78: u8; // stack - 0x2f8
  let mut v79: [u8; 7]; // stack - 0x2ff
  let mut v80: [u8; 7]; // stack - 0x306
  let mut v81: u8; // stack - 0x307
  let mut v82: [u8; 7]; // stack - 0x30e
  let mut v83: u8; // stack - 0x30f
  let mut v84: [u8; 7]; // stack - 0x316
  let mut v85: *mut i64; // stack - 0x31e
  let mut v86: u8; // stack - 0x31f
  let mut v87: [u8; 7]; // stack - 0x326
  let mut v88: [u8; 7]; // stack - 0x32d
  let mut v89: u8; // stack - 0x32e
  let mut v90: [u8; 7]; // stack - 0x335
  let mut v91: u8; // stack - 0x336
  let mut v92: [u8; 7]; // stack - 0x33d
  let mut v93: *mut i64; // stack - 0x345
  let mut v94: u8; // stack - 0x346
  let mut v95: [u8; 7]; // stack - 0x34d
  let mut v96: [u8; 7]; // stack - 0x354
  let mut v97: u8; // stack - 0x355
  let mut v98: [u8; 7]; // stack - 0x35c
  let mut v99: u8; // stack - 0x35d
  let mut v100: [u8; 7]; // stack - 0x364
  let mut v101: *mut i64; // stack - 0x36c
  let mut v102: u8; // stack - 0x36d
  let mut v103: [u8; 7]; // stack - 0x374
  let mut v104: [u8; 7]; // stack - 0x37b
  let mut v105: u8; // stack - 0x37c
  let mut v106: [u8; 7]; // stack - 0x383
  let mut v107: u8; // stack - 0x384
  let mut v108: [u8; 7]; // stack - 0x38b
  let mut v109: *mut i64; // stack - 0x393
  let mut v110: u8; // stack - 0x394
  let mut v111: [u8; 7]; // stack - 0x39b
  let mut v112: [u8; 7]; // stack - 0x3a2
  let mut v113: u8; // stack - 0x3a3
  let mut v114: [u8; 7]; // stack - 0x3aa
  let mut v115: u8; // stack - 0x3ab
  let mut v116: [u8; 7]; // stack - 0x3b2
  let mut v117: *mut i64; // stack - 0x3ba
  let mut v118: u8; // stack - 0x3bb
  let mut v119: [u8; 7]; // stack - 0x3c2
  let mut v120: [u8; 7]; // stack - 0x3c9
  let mut v121: u8; // stack - 0x3ca
  let mut v122: [u8; 7]; // stack - 0x3d1
  let mut v123: u8; // stack - 0x3d2
  let mut v124: [u8; 7]; // stack - 0x3d9
  let mut v125: *mut i64; // stack - 0x3e1
  let mut v126: u8; // stack - 0x3e2
  let mut v127: [u8; 7]; // stack - 0x3e9
  let mut v128: [u8; 7]; // stack - 0x3f0
  let mut v129: u8; // stack - 0x3f1
  let mut v130: [u8; 7]; // stack - 0x3f8
  let mut v131: u8; // stack - 0x3f9
  let mut v132: [u8; 7]; // stack - 0x400
  let mut v133: *mut i64; // stack - 0x408
  let mut v134: u8; // stack - 0x409
  let mut v135: [u8; 7]; // stack - 0x410
  let mut v136: [u8; 7]; // stack - 0x417
  let mut v137: u8; // stack - 0x418
  let mut v138: [u8; 7]; // stack - 0x41f
  let mut v139: u8; // stack - 0x420
  let mut v140: [u8; 7]; // stack - 0x427
  let mut v141: *mut i64; // stack - 0x42f
  let mut v142: u8; // stack - 0x430
  let mut v143: [u8; 7]; // stack - 0x437
  let mut v144: [u8; 7]; // stack - 0x440
  let mut v145: u8; // stack - 0x441
  let mut v146: i64; // stack - 0x449
  let mut v147: [u8; 7]; // stack - 0x450
  let mut v148: [u8; 9]; // stack - 0x459
  let mut v149: [u8; 7]; // stack - 0x460
  let mut v150: [u8; 7]; // stack - 0x468
  let mut v151: u8; // stack - 0x469
  let mut v152: [u8; 7]; // stack - 0x470
  let mut v153: u8; // stack - 0x471
  let mut v154: [u8; 7]; // stack - 0x478
  let mut v155: *mut i64; // stack - 0x480
  let mut v156: u8; // stack - 0x481
  let mut v157: [u8; 7]; // stack - 0x488
  let mut v158: [u8; 7]; // stack - 0x48f
  let mut v159: u8; // stack - 0x490
  let mut v160: [u8; 7]; // stack - 0x497
  let mut v161: u8; // stack - 0x498
  let mut v162: [u8; 7]; // stack - 0x49f
  let mut v163: *mut i64; // stack - 0x4a7
  let mut v164: u8; // stack - 0x4a8
  let mut v165: [u8; 7]; // stack - 0x4af
  let mut v166: [u8; 7]; // stack - 0x270 | stack - 0x488
  let mut v167: u8; // stack - 0x269 | stack - 0x481
  let mut v168: *mut [u8; 16]; // stack - 0x588 | x22 | x8
  let mut v169: [u8; 7]; // stack - 0x250 | stack - 0x260 | stack - 0x270 | stack - 0x488
  let mut v170: i64; // d0 | stack - 0x550
  let mut v171: u64; // d0 | stack - 0x140 | stack - 0x250
  let mut v172: [u8; 7]; // stack - 0x460
  let mut v173: [u8; 7]; // stack - 0x270 | stack - 0x488
  let mut v174: i64; // stack - 0x4d0 | stack - 0x5a0 | x11 | x8
  let mut v175: [u8; 8]; // stack - 0x261 | stack - 0x267 | stack - 0x268 | stack - 0x288 | stack - 0x88 | w8
  let mut v176: u64; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3c2 | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v177: u64; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x4af | stack - 0x90 | stack - 0xb7
  let mut v178: u64; // stack - 0x290 | stack - 0x297 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v179: *mut i64; // stack - 0x2d8 | stack - 0x5d8 | x11 | x20
  let mut v180: i64; // stack - 0x2b8 | stack - 0x5d0 | x10 | x8
  let mut v181: *mut i64; // stack - 0x2b0 | x8
  let mut v182: [*mut i64; 2]; // stack - 0x2a8 | x8
  let mut v183: *mut i64; // stack - 0x2d0 | x8
  let mut v184: [*mut i64; 2]; // stack - 0x2c8 | x8
  let mut v185: *mut i64; // stack - 0x4c8 | x8
  let mut v186: [*mut i64; 2]; // stack - 0x4c0 | x8
  let mut v187: [u8; 7]; // stack - 0x260 | stack - 0x270
  let mut v188: bool; // tmpzr | zr
  let mut v189: i64; // tmp_ldxn | x8
  let mut v190: i64; // d0 | ram 0x1099f7588 | stack - 0x4d0 | stack - 0x5a0 | stack - 0xd0 | tmp_ldxn | x10 | x11 | x12 | x8
  let mut v191: i64; // d1 | d2 | q0 | ram 0x1099f7590 | stack - 0x280 | stack - 0x449 | stack - 0x570 | stack - 0x80 | stack - 0xd8 | tmp_ldxn | x11 | x21 | x8
  let mut v192: i32; // w0
  let mut v193: *mut i64; // stack - 0x260 | stack - 0x268 | stack - 0x5a8 | stack - 0xb6 | x0 | x10 | x21 | x27 | x5 | x8
  let mut v194: *mut i64; // stack - 0x160 | stack - 0x260 | stack - 0x270 | x0 | x1 | x21
  let mut v195: *mut i64; // stack - 0x168 | stack - 0x170 | stack - 0x2b0 | x0 | x10 | x20 | x21 | x24 | x26 | x28 | x8
  let mut v196: *mut i64; // stack - 0x138 | stack - 0x160 | stack - 0x170 | stack - 0x258 | stack - 0x2d8 | stack - 0x5d8 | x0 | x11 | x20 | x21 | x24 | x28
  let mut v197: *mut u64; // stack + 0x0 | x0 | x23
  let mut v198: *mut u64; // x0 | x24 | x25
  let mut v199: *mut i64; // stack - 0x260 | stack - 0x268 | stack - 0x5a8 | x0 | x10 | x27 | x5
  let mut v200: u64; // x1
  let mut v201: *mut u64; // stack - 0x5c0 | x0 | x10 | x25 | x7 | x8
  let mut v202: i64; // d1 | stack - 0x2b8 | stack - 0x5d0 | stack - 0xe0 | x10 | x14 | x8 | x9
  let mut v203: u64; // stack - 0x1d8 | x9
  let mut v204: *mut i64; // q0 | q1 | stack - 0x248 | stack - 0x288 | stack - 0x2a8 | stack - 0x558 | stack - 0x5c8 | stack - 0x88 | x0 | x10 | x26 | x3 | x9
  let mut v205: u64; // x13
  let mut v206: *mut u8; // x24
  let mut v207: *mut i64; // stack - 0x248 | stack - 0x270 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0x5b8 | stack - 0xb6 | x0 | x28 | x6
  let mut v208: i64; // ram 0x1099f7578 | xzr
  let mut v209: u64; // q0 | q1 | stack - 0x268 | stack - 0xe8 | x15
  let mut v210: [u8; 16]; // d1 | q1 | stack - 0x220 | x1:x0
  let mut v211: u64; // d0 | d1 | ram 0x109940028 | stack - 0x130 | stack - 0x269
  let mut v212: u64; // q1 | stack - 0x140
  let mut v213: i64; // d2 | q2 | stack - 0xf0
  let mut v214: i64; // d3 | q2 | stack - 0xf8
  let mut v215: i64; // q3 | stack - 0x180
  let mut v216: *mut u64; // stack - 0x5c0 | x0 | x25 | x7
  let mut v217: *mut i64; // stack - 0x270 | stack - 0x5b8 | x0 | x11 | x28 | x6
  let mut v218: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe7050 | stack - 0x4d0 | stack - 0x598 | stack - 0x5a0 | x11 | x8
  let mut v219: *mut [u8; 16]; // stack - 0x588 | x0 | x8
  let mut v220: i64; // q1 | q2 | stack - 0x278 | stack - 0x568 | stack - 0x78
  let mut v221: i64; // d0 | d1 | stack - 0x290 | stack - 0x560 | stack - 0x90
  let mut v222: *mut i64; // q0 | stack - 0x480 | stack - 0x548
  let mut v223: i64; // d1 | stack - 0x540
  let mut v224: [u8; 7]; // stack - 0x470 | stack - 0x538
  let mut v225: u8; // stack - 0x469 | stack - 0x531
  let mut v226: [u8; 7]; // stack - 0x468 | stack - 0x530
  let mut v227: u8; // stack - 0x529
  let mut v228: i64; // q0 | stack - 0x528
  let mut v229: [u8; 16]; // q1 | stack - 0x520
  let mut v230: i64; // d0 | stack - 0x510
  let mut v231: i64; // q0 | stack - 0x508
  let mut v232: i64; // d1 | stack - 0x500
  let mut v233: i64; // q1 | stack - 0x4f8
  let mut v234: i64; // d0 | stack - 0x4f0
  let mut v235: i64; // q0 | stack - 0x4e8
  let mut v236: i64; // stack - 0x4e0 | x8
  let mut v237: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v238: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v239: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v240: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v241: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v242: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v243: u8; // stack - 0x269 | stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v244: *mut i64; // q0 | stack - 0x170 | stack - 0x258 | stack - 0x268 | stack - 0x2d8 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0x578 | stack - 0x5d8 | stack - 0xb6 | x0 | x10 | x11 | x2 | x20 | x21 | x24 | x28 | x8
  let mut v245: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v246: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v247: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v248: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v249: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v250: [u8; 9]; // stack - 0x459
  let mut v251: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v252: i64; // d1 | d2 | stack - 0x280 | stack - 0x449 | stack - 0x570 | stack - 0x80
  let mut v253: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v254: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v255: [u8; 7]; // stack - 0x437
  let mut v256: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v257: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v258: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v259: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v260: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v261: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v262: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v263: [u8; 7]; // stack - 0x410
  let mut v264: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v265: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v266: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v267: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v268: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v269: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v270: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v271: [u8; 7]; // stack - 0x3e9
  let mut v272: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v273: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v274: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v275: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v276: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v277: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v278: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v279: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v280: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v281: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v282: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v283: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v284: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v285: [u8; 7]; // stack - 0x39b
  let mut v286: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v287: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v288: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v289: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v290: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v291: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v292: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v293: [u8; 7]; // stack - 0x374
  let mut v294: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v295: *mut i64; // q1 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v296: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v297: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v298: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v299: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v300: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v301: [u8; 7]; // stack - 0x34d
  let mut v302: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v303: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v304: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v305: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v306: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v307: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v308: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v309: [u8; 7]; // stack - 0x326
  let mut v310: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v311: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v312: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v313: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v314: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v315: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v316: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v317: [u8; 7]; // stack - 0x2ff
  let mut v318: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v319: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v320: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v321: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v322: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v323: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v324: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v325: [u8; 7]; // stack - 0x28f | stack - 0x8f
  let mut v326: u8; // stack - 0x268 | stack - 0x288 | stack - 0x88
  let mut v327: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v328: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v329: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v330: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v331: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v332: u8; // stack - 0x249 | stack - 0x259 | stack - 0x269 | stack - 0x481
  let mut v333: u8; // stack - 0x259 | stack - 0x269
  let mut v334: [u8; 7]; // stack - 0x258
  let mut v335: u8; // stack - 0x251
  let mut v336: [u8; 7]; // stack - 0x250 | stack - 0x270
  let mut v337: u8; // stack - 0x249 | stack - 0x269
  let mut v338: *mut i64; // q0 | q1 | q2 | stack - 0x138 | stack - 0x248 | stack - 0x288 | stack - 0x558 | stack - 0x88
  let mut v339: [u8; 16]; // d1 | d3 | q0 | q1 | q3 | ram 0x1099441f0 | stack - 0x121 | stack - 0x128 | stack - 0x130 | stack - 0x240 | stack - 0x260 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x449 | stack - 0x471 | stack - 0x498 | stack - 0x570 | stack - 0xa7
  let mut v340: [u8; 16]; // d1 | q1 | stack - 0x110 | stack - 0x220
  let mut v341: u64; // d0 | d2 | stack - 0x100 | stack - 0x210
  let mut v342: i64; // q0 | q2 | stack - 0x208 | stack - 0xf8
  let mut v343: i64; // d1 | d3 | stack - 0x200 | stack - 0xf0
  let mut v344: i64; // q1 | q3 | stack - 0x1f8 | stack - 0xe8
  let mut v345: i64; // d0 | stack - 0x1f0 | stack - 0xe0
  let mut v346: i64; // q0 | stack - 0x1e8 | stack - 0xd8
  let mut v347: i64; // d1 | stack - 0x1e0 | stack - 0xd0 | x8
  let mut v348: u64; // q1 | stack - 0x1d8
  let mut v349: i64; // d0 | d2 | stack - 0x1d0
  let mut v350: i64; // q0 | q2 | stack - 0x1c8
  let mut v351: i64; // d1 | stack - 0x1c0
  let mut v352: i64; // q1 | stack - 0x1b8
  let mut v353: i64; // d0 | stack - 0x1b0
  let mut v354: i64; // q0 | stack - 0x1a8
  let mut v355: i64; // d1 | stack - 0x1a0
  let mut v356: i64; // q1 | stack - 0x198
  let mut v357: i64; // d0 | stack - 0x190
  let mut v358: i64; // q0 | stack - 0x188
  let mut v359: i64; // stack - 0x180 | x8
  let mut v360: *mut i64; // d1 | stack - 0x160 | x0 | x21
  let mut v361: [u8; 7]; // stack - 0x158
  let mut v362: u8; // stack - 0x151 | stack - 0x441
  let mut v363: [u8; 7]; // stack - 0x150 | stack - 0x440
  let mut v364: *mut i64; // q0 | stack - 0x138 | stack - 0x4a7
  let mut v365: u64; // d1 | stack - 0x130 | stack - 0x240
  let mut v366: [u8; 7]; // stack - 0x128 | stack - 0x497
  let mut v367: u8; // stack - 0x121 | stack - 0x490
  let mut v368: [u8; 7]; // stack - 0x120 | stack - 0x48f
  let mut v369: [u8; 9]; // stack - 0x119
  let mut v370: [u8; 16]; // q1 | stack - 0x110
  let mut v371: u64; // d0 | stack - 0x100
  let mut v372: i64; // q0 | stack - 0xf8
  let mut v373: i64; // d1 | stack - 0xf0
  let mut v374: i64; // q1 | stack - 0xe8
  let mut v375: i64; // d0 | stack - 0xe0
  let mut v376: i64; // q0 | stack - 0xd8
  let mut v377: i64; // stack - 0xd0 | x8
  let mut v378: [u8; 7]; // stack - 0xbe
  let mut v379: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v380: *mut i64; // q0 | stack - 0x2f7 | stack - 0x31e | stack - 0x345 | stack - 0x36c | stack - 0x393 | stack - 0x3ba | stack - 0x3e1 | stack - 0x408 | stack - 0x42f | stack - 0x480 | stack - 0x4a7 | stack - 0xb6
  let mut v381: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v382: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v383: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v384: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v385: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  let mut v386: [u8; 7]; // stack - 0x97
  let mut v387: u8; // stack - 0x290 | stack - 0x2f8 | stack - 0x31f | stack - 0x346 | stack - 0x36d | stack - 0x394 | stack - 0x3bb | stack - 0x3e2 | stack - 0x409 | stack - 0x430 | stack - 0x481 | stack - 0x4a8 | stack - 0x90 | stack - 0xb7
  let mut v388: [u8; 7]; // stack - 0x28f | stack - 0x8f
  let mut v389: u8; // stack - 0x268 | stack - 0x288 | stack - 0x88
  let mut v390: [u8; 7]; // stack - 0x287 | stack - 0x2ef | stack - 0x316 | stack - 0x33d | stack - 0x364 | stack - 0x38b | stack - 0x3b2 | stack - 0x3d9 | stack - 0x400 | stack - 0x427 | stack - 0x450 | stack - 0x478 | stack - 0x49f | stack - 0x87 | stack - 0xae
  let mut v391: u8; // stack - 0x280 | stack - 0x2e8 | stack - 0x30f | stack - 0x336 | stack - 0x35d | stack - 0x384 | stack - 0x3ab | stack - 0x3d2 | stack - 0x3f9 | stack - 0x420 | stack - 0x471 | stack - 0x498 | stack - 0x80 | stack - 0xa7
  let mut v392: [u8; 7]; // stack - 0x27f | stack - 0x2e7 | stack - 0x30e | stack - 0x335 | stack - 0x35c | stack - 0x383 | stack - 0x3aa | stack - 0x3d1 | stack - 0x3f8 | stack - 0x41f | stack - 0x470 | stack - 0x497 | stack - 0x7f | stack - 0xa6
  let mut v393: u8; // stack - 0x278 | stack - 0x2e0 | stack - 0x307 | stack - 0x32e | stack - 0x355 | stack - 0x37c | stack - 0x3a3 | stack - 0x3ca | stack - 0x3f1 | stack - 0x418 | stack - 0x441 | stack - 0x469 | stack - 0x490 | stack - 0x78 | stack - 0x9f
  let mut v394: [u8; 7]; // stack - 0x277 | stack - 0x2df | stack - 0x306 | stack - 0x32d | stack - 0x354 | stack - 0x37b | stack - 0x3a2 | stack - 0x3c9 | stack - 0x3f0 | stack - 0x417 | stack - 0x440 | stack - 0x468 | stack - 0x48f | stack - 0x77 | stack - 0x9e
  
  if dat_1099f7570 != 0 {
    /* kuna: unstructured goto to label_10610b778 */ panic!("kuna: unstructured goto to label_10610b778");
  }
  v189 = *a1;
  *a1 = v189 + 1;
  v216 = a7;
  v199 = a5;
  v11 = a4;
  v12 = a3;
  v13 = a2;
  v14 = a1;
  v168 = a0 as *mut [u8; 16];
  v15 = v394;
  v16 = v393;
  v17 = v392;
  v18 = v391;
  v19 = v390;
  v20 = v389;
  v21 = v388;
  v22 = v387;
  v23 = v386;
  v24 = v385;
  v25 = v384;
  v26 = v383;
  v27 = v382;
  v28 = v381;
  v193 = v380;
  v29 = v379;
  v30 = v378;
  v190 = v377;
  v191 = v376;
  v202 = v375;
  v209 = v374;
  v213 = v373;
  v214 = v372;
  v4 = v371;
  v7._0_16_ = v370._0_16_;
  v31 = v369;
  v32 = v368;
  v33 = v367;
  v34 = v366;
  v211 = v365;
  v196 = v364;
  v212 = v171;
  v35 = v363;
  v36 = v362;
  v37 = v361;
  v194 = v360;
  v8._0_16_ = v5._0_16_;
  v215 = v359;
  v38 = v358;
  v39 = v357;
  v40 = v356;
  v41 = v355;
  v42 = v354;
  v43 = v353;
  v44 = v352;
  v45 = v351;
  v46 = v350;
  v47 = v349;
  v203 = v348;
  v48 = v347;
  v49 = v346;
  v50 = v345;
  v51 = v344;
  v52 = v343;
  v53 = v342;
  v2 = v341;
  v210._0_16_ = v340._0_16_;
  v6._0_16_ = v10._0_16_;
  v9._0_16_ = v339._0_16_;
  v207 = v338;
  v54 = v337;
  v55 = v336;
  v56 = v335;
  v57 = v334;
  v58 = v333;
  v59 = v187;
  v60 = v331;
  v61 = v330;
  v62 = v329;
  v63 = v328;
  v64 = v327;
  v65 = v326;
  v66 = v325;
  v67 = v178._7_1_;
  v68 = v178 as [u8; 7];
  v204 = v182[0];
  v195 = v181;
  v69 = v180;
  v1 = v184[0];
  v70 = v183;
  v71 = v179;
  v72 = v324;
  v73 = v323;
  v74 = v322;
  v75 = v321;
  v76 = v320;
  v77 = v319;
  v78 = v318;
  v79 = v317;
  v80 = v316;
  v81 = v315;
  v82 = v314;
  v83 = v313;
  v84 = v312;
  v85 = v311;
  v86 = v310;
  v87 = v309;
  v88 = v308;
  v89 = v307;
  v90 = v306;
  v91 = v305;
  v92 = v304;
  v93 = v303;
  v94 = v302;
  v95 = v301;
  v96 = v300;
  v97 = v299;
  v98 = v298;
  v99 = v297;
  v100 = v296;
  v101 = v295;
  v102 = v294;
  v103 = v293;
  v104 = v292;
  v105 = v291;
  v106 = v290;
  v107 = v289;
  v108 = v288;
  v109 = v287;
  v110 = v286;
  v111 = v285;
  v112 = v284;
  v113 = v283;
  v114 = v282;
  v115 = v281;
  v116 = v280;
  v117 = v279;
  v118 = v176._7_1_;
  v119 = v176 as [u8; 7];
  v120 = v278;
  v121 = v277;
  v122 = v276;
  v123 = v275;
  v124 = v274;
  v125 = v273;
  v126 = v272;
  v127 = v271;
  v128 = v270;
  v129 = v269;
  v130 = v268;
  v131 = v267;
  v132 = v266;
  v133 = v265;
  v134 = v264;
  v135 = v263;
  v136 = v262;
  v137 = v261;
  v138 = v260;
  v139 = v259;
  v140 = v258;
  v141 = v257;
  v142 = v256;
  v143 = v255;
  v144 = v254;
  v145 = v253;
  v146 = v252;
  v147 = v251;
  v148 = v250;
  v149 = v172;
  v150 = v249;
  v151 = v248;
  v152 = v247;
  v153 = v246;
  v154 = v245;
  v155 = v244;
  v156 = v243;
  v157 = v173;
  v158 = v242;
  v159 = v241;
  v160 = v240;
  v161 = v239;
  v162 = v238;
  v163 = v237;
  v164 = v177._7_1_;
  v165 = v177 as [u8; 7];
  loop {
    v177._7_1_ = v164;
    v237 = v163;
    v238 = v162;
    v239 = v161;
    v240 = v160;
    v241 = v159;
    v242 = v158;
    v173 = v157;
    v243 = v156;
    v244 = v155;
    v245 = v154;
    v246 = v153;
    v247 = v152;
    v248 = v151;
    v249 = v150;
    v250 = v148;
    v251 = v147;
    v252 = v146;
    v253 = v145;
    v254 = v144;
    v256 = v142;
    v257 = v141;
    v258 = v140;
    v259 = v139;
    v260 = v138;
    v261 = v137;
    v262 = v136;
    v264 = v134;
    v265 = v133;
    v266 = v132;
    v267 = v131;
    v268 = v130;
    v269 = v129;
    v270 = v128;
    v272 = v126;
    v273 = v125;
    v274 = v124;
    v275 = v123;
    v276 = v122;
    v277 = v121;
    v278 = v120;
    v176._7_1_ = v118;
    v279 = v117;
    v280 = v116;
    v281 = v115;
    v282 = v114;
    v283 = v113;
    v284 = v112;
    v286 = v110;
    v287 = v109;
    v288 = v108;
    v289 = v107;
    v290 = v106;
    v291 = v105;
    v292 = v104;
    v294 = v102;
    v295 = v101;
    v296 = v100;
    v297 = v99;
    v298 = v98;
    v299 = v97;
    v300 = v96;
    v302 = v94;
    v303 = v93;
    v304 = v92;
    v305 = v91;
    v306 = v90;
    v307 = v89;
    v308 = v88;
    v310 = v86;
    v311 = v85;
    v312 = v84;
    v313 = v83;
    v314 = v82;
    v315 = v81;
    v316 = v80;
    v318 = v78;
    v319 = v77;
    v320 = v76;
    v321 = v75;
    v322 = v74;
    v323 = v73;
    v324 = v72;
    v178._7_1_ = v67;
    v325 = v66;
    v326 = v65;
    v327 = v64;
    v328 = v63;
    v329 = v62;
    v330 = v61;
    v331 = v60;
    v187 = v59;
    v333 = v58;
    v334 = v57;
    v335 = v56;
    v336 = v55;
    v337 = v54;
    v338 = v207;
    v339._0_16_ = v9._0_16_;
    v10._0_16_ = v6._0_16_;
    v340._0_16_ = v210._0_16_;
    v341 = v2;
    v342 = v53;
    v343 = v52;
    v344 = v51;
    v345 = v50;
    v346 = v49;
    v347 = v48;
    v348 = v203;
    v349 = v47;
    v350 = v46;
    v351 = v45;
    v352 = v44;
    v353 = v43;
    v354 = v42;
    v355 = v41;
    v356 = v40;
    v357 = v39;
    v358 = v38;
    v359 = v215;
    v5._0_16_ = v8._0_16_;
    v360 = v194;
    v361 = v37;
    v362 = v36;
    v363 = v35;
    v171 = v212;
    v364 = v196;
    v365 = v211;
    v366 = v34;
    v367 = v33;
    v368 = v32;
    v379 = v29;
    v380 = v193;
    v381 = v28;
    v382 = v27;
    v383 = v26;
    v384 = v25;
    v385 = v24;
    v387 = v22;
    v388 = v21;
    v389 = v20;
    v390 = v19;
    v391 = v18;
    v392 = v17;
    v393 = v16;
    v394 = v15;
    if v189 <= -1 {
      v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64; // jump-as-call, return-dupe
      return v199;
    }
    v332 = ((v14 as u64) >> 0x38) as u8;
    v167 = v332;
    v169 = SUB87(v14,0);
    v166 = v169;
    v175[7] = ((v13 as u64) >> 0x38) as u8;
    v175._1_6_ = SUB86((v13 as u64) >> 8,0);
    v175[0] = v13 as u8;
    v189 = *v14;
    *v14 = v189 + -1;
    LORelease();
    v177._0_7_ = v165;
    v172 = v149;
    v255 = v143;
    v263 = v135;
    v271 = v127;
    v176._0_7_ = v119;
    v285 = v111;
    v293 = v103;
    v301 = v95;
    v309 = v87;
    v317 = v79;
    v179 = v71;
    v183 = v70;
    v184[0] = v1;
    v180 = v69;
    v181 = v195;
    v182[0] = v204;
    v178._0_7_ = v68;
    v369 = v31;
    v370._0_16_ = v7._0_16_;
    v371 = v4;
    v372 = v214;
    v373 = v213;
    v374 = v209;
    v375 = v202;
    v376 = v191;
    v377 = v190;
    v378 = v30;
    v386 = v23;
    if v189 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v169);
    }
    a4 = a9;
    v197 = a8;
    v190 = *v14;
    *v14 = v190 + 1;
    if v190 < 0 {
      v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
      return v199;
    }
    __RNvXs1n_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorageNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v170,v12);
    v173 = v166; // branch-flip
    v243 = v167;
    v244 = v13;
    if dat_1099f7578 != 0 {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(NODE_TYPES,v200,0xffffffff);
    }
    else {
      dat_1099f7578 = 8;
    }
    v191 = dat_1099f7590;
    a0 = 0x426f5f55a2abdec9 as *mut *const ();
    v206 = 0x15cb037f781d4ba2 as *mut u8;
    v202 = dat_1099f7590 * 0x60;
    v190 = dat_1099f7588;
    loop {
      if v202 == 0 {
        if dat_1099f7590 == dat_1099f7580 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f7580);
        }
        v201 = (dat_1099f7588 + v191 * 0x60) as *mut u64;
        *v201 = 0x109213980;
        v201[1] = 0x10;
        v201[2] = 0x10921c93f as u64;
        v201[3] = 0x3d;
        v201[4] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtNtBc_16repository_store13legacy_import19RepositoryStoreDataEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2G_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceBc_ as u64;
        v201[5] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtNtBc_16repository_store13legacy_import19RepositoryStoreDataEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceBc_ as u64;
        v201[6] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtNtBc_16repository_store13legacy_import19RepositoryStoreDataEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2H_3ptr8non_null7NonNulluEEE9call_onceBc_ as u64;
        v201[7] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtNtBc_16repository_store13legacy_import19RepositoryStoreDataEs2_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceBc_ as u64;
        v201[8] = 0x15cb037f781d4ba2;
        v201[9] = 0x426f5f55a2abdec9;
        v201[10] = 0x28;
        v201[0xb] = 0;
        dat_1099f7590 = v191 + 1;
        break;
      }
      v193 = (v190 + 0x40) as *mut i64;
      v196 = (v190 + 0x48) as *mut i64;
      v190 += 0x60;
      v202 -= 0x60;
      if !(*v196 != 0x426f5f55a2abdec9 || *v193 != 0x15cb037f781d4ba2) {
        break;
      }
    }
    if dat_1099f7578 != 8 { // branch-flip
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(NODE_TYPES,0);
    }
    else {
      dat_1099f7578 = v208;
    }
    v193 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v193[2] as *mut u8) != 0x1 { // branch-flip
      v7._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      a1 = SUB168(v7._0_16_,8);
      v196 = SUB168(v7._0_16_,0);
      v193[1] = a1 as i64;
      *(&mut v193[2] as *mut u8) = 1;
    }
    else {
      v196 = *v193 as *mut i64;
      a1 = v193[1] as *mut i64;
    }
    *v193 = v196 as i64 + 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v193 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut i64;
    v8._0_16_ = dat_1099441f0;
    v7._0_16_ = dat_1099441e0;
    a3 = v12;
    a5 = v199;
    if v193 != core::ptr::null_mut__ {
      *v193 = 1;
      v193[1] = 1;
      v193[2] = 0;
      v193[3] = 0;
      v193[4] = 0x10;
      v193[5] = 0;
      *(&mut v193[6] as *mut [u8; 16]) = dat_1099441e0;
      *(&mut v193[8] as *mut [u8; 16]) = dat_1099441f0;
      v193[10] = v196 as i64;
      v193[0xb] = a1 as i64;
      *(&mut v193[0xc] as *mut [u8; 16]) = dat_1099441e0;
      *(&mut v193[0xe] as *mut [u8; 16]) = dat_1099441f0;
      v193[0x10] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v194 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x800,8) as *mut i64;
      a5 = v193; // branch-flip
      if v194 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v195 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8) as *mut i64;
        a2 = v196;
        a1 = v194;
        v204 = v12;
        if v195 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10610b73c */ panic!("kuna: unstructured goto to label_10610b73c");
        }
        *v195 = 1;
        v195[1] = 1;
        v207 = &mut v195[2];
        *v207 = 0;
        *(&mut v195[3] as *mut u8) = 0;
        v195[4] = 0x40;
        v195[5] = v194 as i64;
        v195[6] = 0;
        v195[7] = 0;
        a1 = &mut v195[0xc];
        *a1 = 0;
        *(&mut v195[8] as *mut [u8; 16]) = dat_109213900;
        *(&mut v195[10] as *mut [u8; 16]) = dat_106fe7050;
        v218._0_16_ = dat_106fe7050;
        v195[0xd] = 0;
        v195[0xe] = 0;
        *(&mut v195[0xf] as *mut u8) = 0;
        *((v195 as i64 + 0x79) as *mut u16) = 1;
        v190 = *v195;
        *v195 = v190 + 1;
        if v190 < 0 {
          v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
          return v199;
        }
        v360 = core::ptr::null_mut__;
        v5._8_8_ = 0;
        v5._0_8_ = v195 as u64;
        v196 = v195;
        v217 = a6;
        if v195[2] == 0 {
          __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs3D23YHuNlAj_7deltadb(v207);
          __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
          if dat_109a3e160 & 0x7fffffffffffffff != 0 {
            /* kuna: unstructured goto to label_10610b828 */ panic!("kuna: unstructured goto to label_10610b828");
          }
// label_10610a9f8:
          a0 = GLOBAL_PANIC_COUNT;
          if *(&mut v195[3] as *mut u8) == b'\0' {
            *(&mut v195[0xf] as *mut u8) = 1;
            /* kuna: unstructured goto to label_10610aa0c */ panic!("kuna: unstructured goto to label_10610aa0c");
          }
          v175[0] = 0;
          /* kuna: unstructured goto to label_10610b84c */ panic!("kuna: unstructured goto to label_10610b84c");
        }
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if dat_109a3e160 & 0x7fffffffffffffff == 0 {
          /* kuna: unstructured goto to label_10610a9f8 */ panic!("kuna: unstructured goto to label_10610a9f8");
        }
// label_10610b828:
        a0 = GLOBAL_PANIC_COUNT;
        v192 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path();
        if *(&mut v195[3] as *mut u8) != b'\0' {
          /* kuna: unstructured goto to label_10610b9fc */ panic!("kuna: unstructured goto to label_10610b9fc");
        }
        *(&mut v195[0xf] as *mut u8) = 1;
        if v192 != 0 {
// label_10610aa0c:
          if (dat_109a3e160 & 0x7fffffffffffffff != 0 && (__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0)) {
            *(&mut v195[3] as *mut u8) = 1;
          }
        }
        a0 = GLOBAL_PANIC_COUNT;
        v206 = &mut v195[0xf] as *mut u8;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v207);
        if *v207 == 0 {
          /* kuna: unstructured goto to label_10610b878 */ panic!("kuna: unstructured goto to label_10610b878");
        }
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if dat_109a3e160 & 0x7fffffffffffffff != 0 {
          /* kuna: unstructured goto to label_10610b890 */ panic!("kuna: unstructured goto to label_10610b890");
        }
// label_10610aa38:
        if *(&mut v196[3] as *mut u8) != b'\0' {
          v175[0] = 0;
// label_10610b8c8:
          v332 = ((v207 as u64) >> 0x38) as u8;
          v169 = SUB87(v207,0);
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v169,0x109945f28,0x109946438);
          /* kuna: unstructured goto to label_10610b8f4 */ panic!("kuna: unstructured goto to label_10610b8f4");
        }
        v196[10] = v196[10] + 1;
      }
      else {
        v192 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x800);
        v207 = a6;
// label_10610b9fc:
        v175[0] = v192 as u8 ^ 1;
// label_10610b84c:
        v332 = ((v207 as u64) >> 0x38) as u8;
        v169 = SUB87(v207,0);
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v169,0x109945f28,0x1099467f0);
// label_10610b878:
        __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs3D23YHuNlAj_7deltadb(v207);
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff == 0 {
          /* kuna: unstructured goto to label_10610aa38 */ panic!("kuna: unstructured goto to label_10610aa38");
        }
// label_10610b890:
        v192 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path();
        if *(&mut v196[3] as *mut u8) != b'\0' {
          v175[0] = v192 as u8 ^ 1;
          /* kuna: unstructured goto to label_10610b8c8 */ panic!("kuna: unstructured goto to label_10610b8c8");
        }
        v196[10] = v196[10] + 1;
        if v192 == 0 {
          /* kuna: unstructured goto to label_10610aa58 */ panic!("kuna: unstructured goto to label_10610aa58");
        }
      }
      if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff != 0 {
        /* kuna: unstructured goto to label_10610b94c */ panic!("kuna: unstructured goto to label_10610b94c");
      }
// label_10610aa58:
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(v196[2]);
      v190 = *v196;
      *v196 = v190 + 1;
      if v190 < 0 {
        v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
        return v199;
      }
      if *v207 != 0 { // branch-flip
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff == 0 {
          /* kuna: unstructured goto to label_10610aa88 */ panic!("kuna: unstructured goto to label_10610aa88");
        }
// label_10610b910:
        v3 = *(&mut v196[3] as *mut u8);
        v198 = ((__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() ^ 1) as u64) as *mut u64;
        a2 = v196;
        v194 = a1;
        v201 = v216;
      }
      else {
// label_10610b8f4:
        __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs3D23YHuNlAj_7deltadb(v207);
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff != 0 {
          /* kuna: unstructured goto to label_10610b910 */ panic!("kuna: unstructured goto to label_10610b910");
        }
// label_10610aa88:
        v3 = *(&mut v196[3] as *mut u8);
        v198 = core::ptr::null_mut__;
        a2 = v196;
        v194 = a1;
        v201 = v216;
      }
      v216 = v198;
      v332 = ((v207 as u64) >> 0x38) as u8;
      v16 = v332;
      v169 = SUB87(v207,0);
      v15 = v169;
      v196 = a2;
      a1 = v194;
      if v3 != b'\0' {
        v175[0] = v216 as u8;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v169,0x109945f28,0x109946f48);
// label_10610b94c:
        if __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0 {
          *(&mut v196[3] as *mut u8) = 1;
        }
        /* kuna: unstructured goto to label_10610aa58 */ panic!("kuna: unstructured goto to label_10610aa58");
      }
      v195 = v5._8_8_ as *mut i64;
      loop {
        v204 = *v194 as *mut i64;
        v4 = v195 as i64 - v204 as i64;
        v1 = v204;
        if v195 < v204 {
          /* kuna: unstructured goto to label_10610aaa0 */ panic!("kuna: unstructured goto to label_10610aaa0");
        }
        v332 = (v4 >> 0x38) as u8;
        v169 = SUB87(v4,0);
        v203 = a2[7];
        if v203 <= v4 {
          break;
        }
        v190 = a2[5];
        v191 = a2[6];
        v205 = a2[4];
        v2 = 0;
        if v205 <= v191 + v4 {
          v2 = v205;
        }
        v202 = v190 + ((v191 + v4) - v2) * 0x20;
        v1 = (v195 as i64 + 1) as *mut i64;
        v209 = *((v202 + 0x18) as *mut i64) + -1;
        *((v202 + 0x18) as *mut i64) = v209;
        if v209 == 0 {
          v188 = v195 != v204;
          v204 = v1;
          a6 = v207;
          if v188 {
            /* kuna: unstructured goto to label_10610b6ec */ panic!("kuna: unstructured goto to label_10610b6ec");
          }
          v4 = 0;
          if v205 <= v191 + 1 {
            v4 = v205;
          }
          a2[6] = (v191 + 1) - v4;
          a2[7] = v203 - 1;
          if *((v190 + v191 * 0x20) as *mut u8) != 0xff {
            *v194 = v1 as i64;
            if *v206 & 1 == 0 {
              __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifylECs3D23YHuNlAj_7deltadb(&mut a2[0xd]);
            }
            /* kuna: unstructured goto to label_10610aaa0 */ panic!("kuna: unstructured goto to label_10610aaa0");
          }
          /* kuna: unstructured goto to label_10610b70c */ panic!("kuna: unstructured goto to label_10610b70c");
        }
// label_10610aaa0:
        v195 = v1;
      }
      v5._8_8_ = v195 as u64;
      v190 = a2[9];
      a2[9] = v190 + -1;
      if ((v190 + -1 == 0 && (a2[10] == 0)) && (*((a2 as i64 + 0x7a) as *mut u8) & 1 == 0)) {
        *((a2 as i64 + 0x7a) as *mut u8) = 1;
        __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&mut a2[0xd]);
        __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&mut a2[0xe]);
      }
      if ((v216 as u64 & 1 == 0 && (*(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff != 0)) && (__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0)) {
        *(&mut a2[3] as *mut u8) = 1;
      }
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(a2[2]);
      v190 = *a2;
      *a2 = v190 + -1;
      LORelease();
      if v190 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCs82bWklYMk3w_3std4sync6poison5mutex5MutexINtCsbGVFIgMN4Bl_15async_broadcast5InnerNtNtCs3D23YHuNlAj_7deltadb16repository_store20RepositoryStoreEventEEE9drop_slowB2d_(v5);
      }
      v196 = v360;
      v216 = v5 as *mut u64;
      if v360 != core::ptr::null_mut__ {
        __RNvXs0_NvCshVqfctqd8ce_14event_listener1__INtB7_13InnerListeneruINtNtCshxvaOLs88l5_5alloc4sync3ArcINtB7_5InneruEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v360);
        v190 = *(v196[6] as *mut i64);
        *(v196[6] as *mut i64) = v190 + -1;
        LORelease();
        if v190 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCshVqfctqd8ce_14event_listener5InneruEE9drop_slowCsknDSj2gI8Pz_4gpui();
        }
        if (*v196 != 0 && (*(&mut v196[1] as *mut u8) == 0x2)) {
          if v196[2] != 0 { // branch-flip
            (**((v196[2] + 0x18) as *mut *mut *const ()))(v196[3]);
          }
          else {
            v190 = *(v196[3] as *mut i64);
            *(v196[3] as *mut i64) = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6ZByqZAfSof_7parking5InnerE9drop_slowCseGWjvoPCZLi_12futures_lite(&mut v196[3]);
            }
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v196,0x38,8);
      }
      v190 = *v193;
      *v193 = v190 + 1;
      if v190 < 0 {
        v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
        return v199;
      }
      __RNvXs1n_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorageNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v171,&mut v170);
      if *v207 != 0 { // branch-flip
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff == 0 {
          /* kuna: unstructured goto to label_10610ac6c */ panic!("kuna: unstructured goto to label_10610ac6c");
        }
// label_10610b978:
        v192 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path();
        if *(&mut a2[3] as *mut u8) == b'\0' {
          a2[0xb] = a2[0xb] + 1;
          if v192 != 0 {
            /* kuna: unstructured goto to label_10610ac80 */ panic!("kuna: unstructured goto to label_10610ac80");
          }
          /* kuna: unstructured goto to label_10610ac8c */ panic!("kuna: unstructured goto to label_10610ac8c");
        }
        v175[0] = v192 as u8 ^ 1;
// label_10610b99c:
        v169 = v15;
        v332 = v16;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v169,0x109945f28,0x109946e70);
// label_10610b9c8:
        if __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0 {
          *(&mut a2[3] as *mut u8) = 1;
        }
      }
      else {
        __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs3D23YHuNlAj_7deltadb(v207);
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
        if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff != 0 {
          /* kuna: unstructured goto to label_10610b978 */ panic!("kuna: unstructured goto to label_10610b978");
        }
// label_10610ac6c:
        if *(&mut a2[3] as *mut u8) != b'\0' {
          v175[0] = 0;
          /* kuna: unstructured goto to label_10610b99c */ panic!("kuna: unstructured goto to label_10610b99c");
        }
        a2[0xb] = a2[0xb] + 1;
// label_10610ac80:
        if *(*(a0 as *mut [u8; 16]) as *mut u64) & 0x7fffffffffffffff != 0 {
          /* kuna: unstructured goto to label_10610b9c8 */ panic!("kuna: unstructured goto to label_10610b9c8");
        }
      }
// label_10610ac8c:
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(a2[2]);
      v190 = *a2;
      *a2 = v190 + 1;
      if v190 < 0 {
        v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
        return v199;
      }
      v341 = v371;
      v342 = v372;
      v343 = v373;
      v344 = v374;
      v345 = v375;
      v346 = v376;
      v347 = v377;
      v339[0xf] = v367;
      v339._8_7_ = v366;
      v337 = ((v171 as u64) >> 0x38) as u8;
      v336 = SUB87(v171,0);
      v338 = v364;
      v339._0_8_ = v365;
      v10._7_9_ = v369;
      v10._0_7_ = v368;
      v340._0_16_ = v370._0_16_;
      v333 = ((v193 as u64) >> 0x38) as u8;
      v187 = SUB87(v193,0);
      v335 = ((a2 as u64) >> 0x38) as u8;
      v334 = SUB87(a2,0);
      v348 &= 0xffffffffffffff00;
      __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCNvMs4_NtCs3D23YHuNlAj_7deltadb16repository_storeNtB1w_15RepositoryStore3new0EB1y_(&mut v172,&mut v173,2,&mut v169,0x1099464b0);
      v210._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEE3newCs3D23YHuNlAj_7deltadb(&mut v172);
      a0 = SUB168(v210._0_16_,8);
      a1 = SUB168(v210._0_16_,0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut i64;
      if a6 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10610b748 */ panic!("kuna: unstructured goto to label_10610b748");
      }
      *a6 = 1;
      a6[1] = 1;
      a6[0x1d] = v230;
      a6[0x1e] = v231;
      a6[0x1f] = v232;
      a6[0x20] = v233;
      a6[0x21] = v234;
      a6[0x22] = v235;
      a6[0x15] = v170;
      a6[0x16] = v222 as i64;
      a6[0x17] = v223;
      a6[0x18] = CONCAT17(v225,v224);
      a6[0x19] = CONCAT17(v227,v226);
      a6[0x1a] = v228;
      a6[2] = 0;
      a6[3] = 0;
      *(&mut a6[4] as *mut u8) = 0;
      a6[5] = 0;
      a6[6] = 8;
      a6[8] = 0;
      a6[9] = 0;
      a6[7] = 0;
      *(&mut a6[10] as *mut [u8; 16]) = v7._0_16_;
      *(&mut a6[0xc] as *mut [u8; 16]) = v8._0_16_;
      a6[0xe] = a1 as i64;
      a6[0xf] = a0 as i64;
      a6[0x10] = v14 as i64;
      a6[0x11] = v13 as i64;
      a6[0x12] = v193 as i64;
      a6[0x13] = a2 as i64;
      a6[0x14] = a2 as i64;
      a6[0x23] = v236;
      *(&mut a6[0x1b] as *mut [u8; 16]) = v229._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v196 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,0x10) as *mut i64;
      a3 = v204;
      if v196 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10610b754 */ panic!("kuna: unstructured goto to label_10610b754");
      }
      *(v196 as *mut u8) = 0xff;
      v196[0xc] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
      v194 = a1;
      if a5 != core::ptr::null_mut__ {
        *a5 = 1;
        a5[1] = 1;
        a5[2] = v196 as i64;
        a5[3] = v196 as i64;
        *(&mut a5[4] as *mut [u8; 16]) = dat_10774e610;
        a5[6] = 0;
        a5[8] = 0;
        v190 = *a5;
        *a5 = v190 + 1;
        if v190 < 0 {
          v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
          return v199;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v219 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
        if v219 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10610b718 */ panic!("kuna: unstructured goto to label_10610b718");
        }
        v210._8_8_ = 1;
        v210._0_8_ = 1;
        *v219 = v210._0_16_;
        *(v219[1] as *mut u64) = v218._0_8_;
        *(&mut v219[1][8] as *mut u64) = v218._8_8_;
        v219[2][0] = 1;
        *(&mut v219[2][1] as *mut [u8; 16]) = *v168;
        __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v174);
        v190 = v174;
        v218._0_8_ = v174;
        v238 = SUB167(v7._0_16_,9);
        v15 = v238;
        v237 = SUB168(v7._0_16_,1);
        v207 = v237;
        v177._7_1_ = SUB161(v7._0_16_,0);
        v16 = v177._7_1_;
        v242 = SUB167(v8._0_16_,9);
        v19 = v242;
        v241 = SUB161(v8._0_16_,8);
        v22 = v241;
        v240 = SUB167(v8._0_16_,1);
        v17 = v240;
        v239 = SUB161(v8._0_16_,0);
        v18 = v239;
        v379 = v177._7_1_;
        v380 = v237;
        v381 = v238;
        v382 = v239;
        v383 = v240;
        v384 = v241;
        v385 = v242;
        __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v169);
        v194 = CONCAT17(v332,v169) as *mut i64;
        __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v175);
        v193 = CONCAT17(v175[7],CONCAT61(v175._1_6_,v175[0])) as *mut i64;
        v191 = *v193;
        *v193 = v191 + -1;
        LORelease();
        if v191 != 1 { // branch-flip
          v191 = *(CONCAT17(v333,v187) as *mut i64);
          *(CONCAT17(v333,v187) as *mut i64) = v191 + -1;
          LORelease();
          if v191 != 1 {
            /* kuna: unstructured goto to label_10610aea0 */ panic!("kuna: unstructured goto to label_10610aea0");
          }
// label_10610b68c:
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v187);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(v175);
          v191 = *(CONCAT17(v333,v187) as *mut i64);
          *(CONCAT17(v333,v187) as *mut i64) = v191 + -1;
          LORelease();
          if v191 == 1 {
            /* kuna: unstructured goto to label_10610b68c */ panic!("kuna: unstructured goto to label_10610b68c");
          }
// label_10610aea0:
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
        }
        v196 = &mut v176;
        a0 = (&mut v169 as *mut [u8; 16]) as *mut *const ();
        v193 = a5;
        if a3 != core::ptr::null_mut__ {
          v196 = &mut v176;
          *a3 = 1;
          a3[1] = 1;
          a3[2] = 0;
          a3[3] = v194 as i64;
          *(&mut a3[4] as *mut u8) = 0;
          *((a3 as i64 + 0x21) as *mut u64) = CONCAT17(v379,v378);
          *((a3 as i64 + 0x29) as *mut *mut i64) = v380;
          *((a3 as i64 + 0x31) as *mut u64) = CONCAT17(v382,v381);
          *((a3 as i64 + 0x39) as *mut u64) = CONCAT17(v384,v383);
          a3[8] = CONCAT71(v385,v384);
          a1 = &mut v177;
          v250 = SUB169(v7._0_16_,0);
          v252 = SUB168(v8._0_16_,0);
          v191 = v252;
          v243 = v16;
          v244 = v207;
          v245 = v15;
          v246 = v18;
          v247 = v17;
          v248 = v22;
          v249 = v19;
          v251 = v15;
          v253 = v22;
          v254 = v19;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
          a2 = v196;
          v168 = &mut v169 as *mut [u8; 16];
          a7 = v216;
          if a0 as *mut [u8; 16] == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10610b760 */ panic!("kuna: unstructured goto to label_10610b760");
          }
          v211 = *v197;
          v212 = v197[1];
          *(*(a0 as *mut [u8; 16]) as *mut u64) = 1;
          *(&mut (*(a0 as *mut [u8; 16]))[8] as *mut u64) = 1;
          *(*((a0 as i64 + 0x10) as *mut [u8; 16]) as *mut u64) = v211;
          *(&mut (*((a0 as i64 + 0x10) as *mut [u8; 16]))[8] as *mut u64) = v212;
          *(*((a0 as i64 + 0x20) as *mut [u8; 16]) as *mut u64) = v197[2];
          v256 = v16;
          v257 = v207;
          v258 = v15;
          v259 = v18;
          v260 = v17;
          v261 = v22;
          v262 = v19;
          v264 = v16;
          v265 = v207;
          v266 = v15;
          v267 = v18;
          v268 = v17;
          v269 = v22;
          v270 = v19;
          v272 = v16;
          v273 = v207;
          v274 = v15;
          v275 = v18;
          v276 = v17;
          v277 = v22;
          v278 = v19;
          v176._7_1_ = v16;
          v279 = v207;
          v280 = v15;
          v281 = v18;
          v282 = v17;
          v283 = v22;
          v284 = v19;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v197 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
          v211 = dat_109940028;
          if v197 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10610b718 */ panic!("kuna: unstructured goto to label_10610b718");
          }
          a1 = &mut v178;
          v332 = dat_109940028 as u8;
          v187 = ((dat_109940030 as u64) >> 8) as [u8; 7];
          v175[7] = dat_109940030 as u8;
          v334 = ((dat_109940038 as u64) >> 8) as [u8; 7];
          v333 = dat_109940038 as u8;
          v335 = dat_109940040 as u8;
          *v197 = 1;
          v197[1] = 1;
          *((v197 as i64 + 0x11) as *mut u64) = CONCAT17(v332,v169);
          *((v197 as i64 + 0x19) as *mut u64) = CONCAT17(v175[7],((v211 as u64) >> 8) as [u8; 7]);
          *(&mut v197[2] as *mut u8) = 0;
          *((v197 as i64 + 0x21) as *mut u64) = CONCAT17(v333,v187);
          *((v197 as i64 + 0x29) as *mut u64) = CONCAT17(v335,v334);
          v197[6] = dat_109940040;
          v175[7] = SUB161(v7._0_16_,0xf);
          v175._1_6_ = SUB166(v7._0_16_,9);
          v175[0] = SUB161(v7._0_16_,8);
          v20 = v175[0];
          v332 = SUB161(v7._0_16_,7);
          v169 = SUB167(v7._0_16_,0);
          v335 = SUB161(v8._0_16_,0xf);
          v334 = SUB167(v8._0_16_,8);
          v333 = SUB161(v8._0_16_,7);
          v187 = SUB167(v8._0_16_,0);
          v338 = SUB168(v7._0_16_,8);
          v204 = v338;
          v339._0_16_ = v8._0_16_;
          v286 = v16;
          v287 = v207;
          v288 = v15;
          v289 = v18;
          v290 = v17;
          v291 = v22;
          v292 = v19;
          v294 = v16;
          v295 = v207;
          v296 = v15;
          v297 = v18;
          v298 = v17;
          v299 = v22;
          v300 = v19;
          v302 = v16;
          v303 = v207;
          v304 = v15;
          v305 = v18;
          v306 = v17;
          v307 = v22;
          v308 = v19;
          v336 = v169;
          v337 = v332;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut u64;
          if a7 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10610b724 */ panic!("kuna: unstructured goto to label_10610b724");
          }
          v6[7] = v333;
          v6._0_7_ = v187;
          v6._8_7_ = v334;
          v6[0xf] = v335;
          *a7 = 1;
          a7[1] = 1;
          a7[2] = CONCAT17(v332,v169);
          a7[3] = CONCAT17(v175[7],CONCAT61(v175._1_6_,v175[0]));
          *(&mut a7[4] as *mut [u8; 16]) = v6._0_16_;
          a7[6] = CONCAT17(v337,v336);
          a7[7] = v338 as u64;
          a7[8] = v339._0_8_;
          a7[9] = v339._8_8_;
          v310 = v16;
          v311 = v207;
          v312 = v15;
          v313 = v18;
          v314 = v17;
          v315 = v22;
          v316 = v19;
          v318 = v16;
          v319 = v207;
          v320 = v15;
          v321 = v18;
          v322 = v17;
          v323 = v22;
          v324 = v19;
          __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v179);
          v196 = v179;
          __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v180);
          v202 = v180;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v198 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut u64;
          v216 = a7;
          if v198 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10610b724 */ panic!("kuna: unstructured goto to label_10610b724");
          }
          v198[2] = 0;
          v198[3] = 0;
          v198[6] = 0;
          v198[7] = 0;
          *v198 = 1;
          v198[1] = 1;
          v198[4] = 8;
          v198[5] = 0;
          v198[8] = 8;
          v198[9] = 0;
          a2 = v5 as *mut i64;
          v220 = SUB168(v8._0_16_,8);
          v221 = SUB168(v7._0_16_,0);
          v388 = SUB167(v7._0_16_,1);
          v353 = a4[0x18];
          v354 = a4[0x19];
          v355 = a4[0x1a];
          v356 = a4[0x1b];
          v357 = a4[0x1c];
          v358 = a4[0x1d];
          v359 = a4[0x1e];
          v345 = a4[0x10];
          v346 = a4[0x11];
          v347 = a4[0x12];
          v348 = a4[0x13];
          v349 = a4[0x14];
          v350 = a4[0x15];
          v351 = a4[0x16];
          v352 = a4[0x17];
          v10._0_16_ = *(&mut a4[8] as *mut [u8; 16]);
          v340._0_16_ = *(&mut a4[10] as *mut [u8; 16]);
          v341 = a4[0xc];
          v342 = a4[0xd];
          v343 = a4[0xe];
          v344 = a4[0xf];
          v209 = a4[1];
          v332 = ((*a4 as u64) >> 0x38) as u8;
          v169 = SUB87(*a4,0);
          v175[7] = (v209 >> 0x38) as u8;
          v175._1_6_ = SUB86(v209 >> 8,0);
          v175[0] = v209 as u8;
          v333 = ((a4[2] as u64) >> 0x38) as u8;
          v187 = SUB87(a4[2],0);
          v335 = ((a4[3] as u64) >> 0x38) as u8;
          v334 = a4[3] as [u8; 7];
          v338 = a4[5] as *mut i64;
          v339._0_16_ = *(&mut a4[6] as *mut [u8; 16]);
          v337 = ((a4[4] as u64) >> 0x38) as u8;
          v336 = SUB87(a4[4],0);
          a4 = &mut v177;
          v171 = CONCAT17(v177._7_1_,v177 as [u8; 7]);
          v365 = CONCAT17(v239,v238);
          v364 = v237;
          v366 = v240;
          v368 = v242;
          v367 = v241;
          v170 = CONCAT17(v243,v173);
          v223 = CONCAT17(v246,v245);
          v222 = v244;
          v224 = v247;
          v226 = v249;
          v225 = v248;
          v5._7_9_ = v250;
          v5._0_7_ = v172;
          v361 = ((v252 as u64) >> 8) as [u8; 7];
          v360 = CONCAT17(v252 as u8,v251) as *mut i64;
          v363 = v254;
          v362 = v253;
          v178._7_1_ = v16;
          v325 = v388;
          v326 = v20;
          v327 = v15;
          v328 = v18;
          v329 = v17;
          v330 = v22;
          v331 = v19;
          v387 = v16;
          v389 = v20;
          v390 = v15;
          v391 = v18;
          v392 = v17;
          v393 = v22;
          v394 = v19;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v194 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x6f0,0x10) as *mut i64;
          if v194 != core::ptr::null_mut__ {
            *v194 = 1;
            v194[1] = 1;
            v194[2] = 0;
            v194[3] = 0;
            *(&mut v194[4] as *mut u8) = 0;
            v194[5] = 0;
            v194[6] = 8;
            v194[7] = 0;
            v194[8] = 0;
            v194[9] = 0;
            v194[10] = 0;
            *((v194 as i64 + 0x51) as *mut u64) = 0;
            *((v194 as i64 + 0x59) as *mut u64) = 0;
            v194[0xd] = 0;
            v194[0xe] = 8;
            v194[0xf] = 0;
            v194[0x10] = 0;
            v194[0x11] = 0;
            v194[0x12] = 0;
            v194[0x13] = 0;
            v194[0x14] = 8;
            v194[0x17] = 0;
            *(&mut v194[0x18] as *mut u8) = 0;
            v194[0x15] = 0;
            v194[0x16] = 0;
            v194[0x19] = 0;
            v194[0x1a] = 8;
            v194[0x1d] = 0;
            v194[0x1b] = 0;
            v194[0x1c] = 0;
            v194[0x1e] = v221;
            v194[0x1f] = v204 as i64;
            v194[0x20] = v191;
            v194[0x21] = v220;
            v194[0x22] = 0;
            v194[0x23] = 0;
            v194[0x24] = 8;
            v194[0x25] = 0;
            v194[0x26] = 0;
            v194[0x27] = 0;
            v194[0x28] = 8;
            v194[0x29] = 0;
            v194[0x2a] = 0;
            v194[0x2b] = 0;
            v194[0x2c] = 8;
            v194[0x2d] = 0;
            v194[0x2e] = 0;
            v194[0x2f] = 0;
            v194[0x30] = 8;
            v194[0x31] = 0;
            v194[0x32] = 0;
            v194[0x33] = v190;
            v194[0x34] = 0;
            v194[0x36] = 0;
            v194[0x37] = 0;
            *(&mut v194[0x3a] as *mut u8) = 0;
            v194[0x3b] = 0;
            v194[0x3c] = 8;
            v194[0x3d] = 0;
            v194[0x3e] = 0;
            v194[0x3f] = v221;
            v194[0x40] = v204 as i64;
            v194[0x41] = v191;
            v194[0x42] = v220;
            *(&mut v194[0x43] as *mut u8) = 0;
            *(&mut v194[0x44] as *mut u8) = 0;
            v194[0x45] = 0;
            v194[0x46] = 1;
            v194[0x47] = 0;
            v194[0x48] = 0;
            v194[0x49] = v221;
            v194[0x4a] = v204 as i64;
            v194[0x4b] = v191;
            v194[0x4c] = v220;
            v194[0x4d] = v221;
            v194[0x4e] = v204 as i64;
            v194[0x4f] = v191;
            v194[0x50] = v220;
            *(&mut v194[0x51] as *mut u16) = 0;
            *((v194 as i64 + 0x28a) as *mut u8) = 0;
            *(&mut v194[0x52] as *mut u8) = 0;
            v194[0x56] = CONCAT71(v300,v299);
            *((v194 as i64 + 0x291) as *mut u64) = CONCAT17(v294,v293);
            *((v194 as i64 + 0x299) as *mut *mut i64) = v295;
            *((v194 as i64 + 0x2a1) as *mut u64) = CONCAT17(v297,v296);
            *((v194 as i64 + 0x2a9) as *mut u64) = CONCAT17(v299,v298);
            v194[0x57] = 0;
            v194[0x58] = 0;
            v194[0x59] = v196 as i64;
            v194[0x5a] = 0;
            v194[0x5b] = v202;
            v194[0x5c] = v14 as i64;
            v194[0x5d] = v13 as i64;
            v194[0x5e] = v11 as i64;
            v194[0x5f] = v199 as i64;
            v194[0x60] = v217 as i64;
            v194[0x61] = v201 as i64;
            *(&mut v194[0x62] as *mut u8) = 0;
            v194[0x66] = CONCAT71(v262,v261);
            *((v194 as i64 + 0x311) as *mut u64) = CONCAT17(v256,v255);
            *((v194 as i64 + 0x319) as *mut *mut i64) = v257;
            *((v194 as i64 + 0x321) as *mut u64) = CONCAT17(v259,v258);
            *((v194 as i64 + 0x329) as *mut u64) = CONCAT17(v261,v260);
            *(&mut v194[0x67] as *mut u8) = 0;
            v194[0x6b] = CONCAT71(v270,v269);
            *((v194 as i64 + 0x339) as *mut u64) = CONCAT17(v264,v263);
            *((v194 as i64 + 0x341) as *mut *mut i64) = v265;
            *((v194 as i64 + 0x349) as *mut u64) = CONCAT17(v267,v266);
            *((v194 as i64 + 0x351) as *mut u64) = CONCAT17(v269,v268);
            *(&mut v194[0x6c] as *mut u8) = 0;
            v194[0x70] = CONCAT71(v278,v277);
            *((v194 as i64 + 0x361) as *mut u64) = CONCAT17(v272,v271);
            *((v194 as i64 + 0x369) as *mut *mut i64) = v273;
            *((v194 as i64 + 0x371) as *mut u64) = CONCAT17(v275,v274);
            *((v194 as i64 + 0x379) as *mut u64) = CONCAT17(v277,v276);
            *(&mut v194[0x71] as *mut u8) = 0;
            v194[0x75] = CONCAT71(v284,v283);
            *((v194 as i64 + 0x389) as *mut u64) = CONCAT17(v176._7_1_,v176 as [u8; 7]);
            *((v194 as i64 + 0x391) as *mut *mut i64) = v279;
            *((v194 as i64 + 0x399) as *mut u64) = CONCAT17(v281,v280);
            *((v194 as i64 + 0x3a1) as *mut u64) = CONCAT17(v283,v282);
            v194[0x76] = a5 as i64;
            *(&mut v194[0x77] as *mut u8) = 0;
            v194[0x7b] = CONCAT71(v368,v367);
            *((v194 as i64 + 0x3b9) as *mut u64) = v171;
            *((v194 as i64 + 0x3c1) as *mut *mut i64) = v364;
            *((v194 as i64 + 0x3c9) as *mut u64) = v365;
            *((v194 as i64 + 0x3d1) as *mut u64) = CONCAT17(v367,v366);
            *(&mut v194[0x7c] as *mut u8) = 0;
            v194[0x80] = CONCAT71(v226,v225);
            *((v194 as i64 + 0x3e1) as *mut i64) = v170;
            *((v194 as i64 + 0x3e9) as *mut *mut i64) = v222;
            *((v194 as i64 + 0x3f1) as *mut i64) = v223;
            *((v194 as i64 + 0x3f9) as *mut u64) = CONCAT17(v225,v224);
            *(&mut v194[0x81] as *mut u8) = 0;
            v194[0x85] = CONCAT71(v363,v362);
            *((v194 as i64 + 0x409) as *mut u64) = v5._0_8_;
            *((v194 as i64 + 0x411) as *mut u64) = v5._8_8_;
            *((v194 as i64 + 0x419) as *mut *mut i64) = v360;
            *((v194 as i64 + 0x421) as *mut u64) = CONCAT17(v362,v361);
            *(&mut v194[0x86] as *mut u8) = 0;
            v194[0x8a] = CONCAT71(v292,v291);
            *((v194 as i64 + 0x431) as *mut u64) = CONCAT17(v286,v285);
            *((v194 as i64 + 0x439) as *mut *mut i64) = v287;
            *((v194 as i64 + 0x441) as *mut u64) = CONCAT17(v289,v288);
            *((v194 as i64 + 0x449) as *mut u64) = CONCAT17(v291,v290);
            *(&mut v194[0x8b] as *mut u8) = 0;
            v194[0x8f] = CONCAT71(v308,v307);
            *((v194 as i64 + 0x459) as *mut u64) = CONCAT17(v302,v301);
            *((v194 as i64 + 0x461) as *mut *mut i64) = v303;
            *((v194 as i64 + 0x469) as *mut u64) = CONCAT17(v305,v304);
            *((v194 as i64 + 0x471) as *mut u64) = CONCAT17(v307,v306);
            v194[0x90] = &mut a7[2] as i64;
            *(&mut v194[0x91] as *mut u8) = 0;
            v194[0x95] = CONCAT71(v316,v315);
            *((v194 as i64 + 0x489) as *mut u64) = CONCAT17(v310,v309);
            *((v194 as i64 + 0x491) as *mut *mut i64) = v311;
            *((v194 as i64 + 0x499) as *mut u64) = CONCAT17(v313,v312);
            *((v194 as i64 + 0x4a1) as *mut u64) = CONCAT17(v315,v314);
            *(&mut v194[0x96] as *mut u8) = 0;
            v194[0x9a] = CONCAT71(v324,v323);
            *((v194 as i64 + 0x4b1) as *mut u64) = CONCAT17(v318,v317);
            *((v194 as i64 + 0x4b9) as *mut *mut i64) = v319;
            *((v194 as i64 + 0x4c1) as *mut u64) = CONCAT17(v321,v320);
            *((v194 as i64 + 0x4c9) as *mut u64) = CONCAT17(v323,v322);
            v194[0x9b] = 0;
            *(&mut v194[0x9c] as *mut u8) = 0;
            v194[0xa0] = CONCAT71(v394,v393);
            *((v194 as i64 + 0x4e1) as *mut u64) = CONCAT17(v387,v386);
            *((v194 as i64 + 0x4e9) as *mut u64) = CONCAT17(v389,v388);
            *((v194 as i64 + 0x4f1) as *mut u64) = CONCAT17(v391,v390);
            *((v194 as i64 + 0x4f9) as *mut u64) = CONCAT17(v393,v392);
            *(&mut v194[0xa1] as *mut u8) = 0;
            v194[0xa5] = CONCAT71(v331,v330);
            *((v194 as i64 + 0x509) as *mut u64) = CONCAT17(v178._7_1_,v178 as [u8; 7]);
            *((v194 as i64 + 0x511) as *mut u64) = CONCAT17(v326,v325);
            *((v194 as i64 + 0x519) as *mut u64) = CONCAT17(v328,v327);
            *((v194 as i64 + 0x521) as *mut u64) = CONCAT17(v330,v329);
            v194[0xa6] = 1;
            v194[0xa7] = v219 as i64;
            v194[0xa8] = a0 as i64;
            v194[0xa9] = a3 as i64;
            v194[0xaa] = a6 as i64;
            v194[0xab] = v197 as i64;
            v194[0xac] = v198 as i64;
            v190 = *v12;
            v191 = v12[1];
            v202 = v12[2];
            v209 = v12[3];
            v213 = v12[5];
            v214 = v12[6];
            v215 = v12[7];
            v194[0xb1] = v12[4];
            v194[0xb2] = v213;
            v194[0xb3] = v214;
            v194[0xb4] = v215;
            v194[0xad] = v190;
            v194[0xae] = v191;
            v194[0xaf] = v202;
            v194[0xb0] = v209;
            v190 = v12[8];
            v191 = v12[9];
            v202 = v12[10];
            v209 = v12[0xb];
            v213 = v12[0xc];
            v214 = v12[0xd];
            v194[0xbb] = v12[0xe];
            v194[0xb7] = v202;
            v194[0xb8] = v209;
            v194[0xb9] = v213;
            v194[0xba] = v214;
            v194[0xb5] = v190;
            v194[0xb6] = v191;
            v194[0xc2] = v339._0_8_;
            v194[0xc3] = v339._8_8_;
            v194[0xc0] = CONCAT17(v337,v336);
            v194[0xc1] = v338 as i64;
            v194[0xbe] = CONCAT17(v333,v187);
            v194[0xbf] = CONCAT17(v335,v334);
            v194[0xbc] = CONCAT17(v332,v169);
            v194[0xbd] = CONCAT17(v175[7],CONCAT61(v175._1_6_,v175[0]));
            v194[0xca] = v343;
            v194[0xcb] = v344;
            v194[200] = v341;
            v194[0xc9] = v342;
            v194[0xc6] = v340._0_8_;
            v194[199] = v340._8_8_;
            v194[0xc4] = v10._0_8_;
            v194[0xc5] = v10._8_8_;
            v7._8_8_ = v352;
            v7._0_8_ = v351;
            *(&mut v194[0xd2] as *mut [u8; 16]) = v7._0_16_;
            v194[0xd0] = v349;
            v194[0xd1] = v350;
            v194[0xce] = v347;
            v194[0xcf] = v348;
            v194[0xcc] = v345;
            v194[0xcd] = v346;
            v8._8_8_ = v356;
            v8._0_8_ = v355;
            v9._8_8_ = v358;
            v9._0_8_ = v357;
            v194[0xda] = v359;
            *(&mut v194[0xd8] as *mut [u8; 16]) = v9._0_16_;
            *(&mut v194[0xd6] as *mut [u8; 16]) = v8._0_16_;
            v194[0xd4] = v353;
            v194[0xd5] = v354;
            v194[0xdb] = dat_1092163b0;
            *(&mut v194[0xdc] as *mut u16) = 0;
            __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v181);
            v196 = 0xffffffffffffffff as *mut i64;
            v190 = *v181;
            *v181 = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v181);
            }
            v190 = *v182[0];
            *v182[0] = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(v182);
            }
            __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v183);
            v190 = *v183;
            *v183 = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v183);
            }
            v190 = *v184[0];
            *v184[0] = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(v184);
            }
            a4 = &mut v174;
            __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v185);
            v190 = *v185;
            *v185 = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v185);
            }
            v190 = *v186[0];
            *v186[0] = v190 + -1;
            LORelease();
            if v190 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(v186);
            }
            loop {
              v190 = v194[1];
              while v190 != -1 {
                v204 = a3;
                if v190 < 0 {
                  /* kuna: unstructured goto to label_10610b6bc */ panic!("kuna: unstructured goto to label_10610b6bc");
                }
                v202 = v190 + 1;
                v191 = v194[1];
                v188 = v191 == v190;
                v190 = v191;
                if v188 {
                  v194[1] = v202;
                  v190 = *(v194[0x5e] as *mut i64);
                  *(v194[0x5e] as *mut i64) = v190 + 1;
                  if v190 < 0 {
                    v199 = (*(SoftwareBreakpoint(1,0x10610b7bc) as *mut *const ()))() as *mut i64;
                    return v199;
                  }
                  v7._0_16_ = *(&mut v194[0x5e] as *mut [u8; 16]);
                  v175[7] = SUB161(v7._0_16_,0xf);
                  v175._1_6_ = SUB166(v7._0_16_,9);
                  v175[0] = SUB161(v7._0_16_,8);
                  v332 = SUB161(v7._0_16_,7);
                  v169 = SUB167(v7._0_16_,0);
                  v333 = ((v194 as u64) >> 0x38) as u8;
                  v16 = v333;
                  v187 = SUB87(v194,0);
                  v15 = v187;
                  v339[8] = 0;
                  __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB1w_6Client33watch_connectivity_for_sync_wakes0EB1y_(&mut v171,&mut v194[0x5c],2,&mut v169,0x1099467a8);
                  __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v171);
                  /* kuna: unstructured goto to label_10610b5f0 */ panic!("kuna: unstructured goto to label_10610b5f0");
                }
              }
              InstructionSynchronizationBarrier();
            }
          }
          /* kuna: unstructured goto to label_10610b76c */ panic!("kuna: unstructured goto to label_10610b76c");
        }
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_10610b6bc:
      v332 = 0;
      v169 = 0x1099426f0;
      v175[7] = 0;
      v175[1] = 0xf8;
      v175[2] = 0x2f;
      v175[3] = 6;
      v175[4] = 1;
      v175[5] = 0;
      v175[6] = 0;
      v175[0] = 0x4c;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&mut v169,0x109942700);
// label_10610b6ec:
      __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v169,__,0);
      a1 = v194;
      a5 = v193;
// label_10610b70c:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109945e90);
      a3 = v204;
// label_10610b718:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
// label_10610b724:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
      /* kuna: unstructured goto to label_10610b730 */ panic!("kuna: unstructured goto to label_10610b730");
    }
// label_10610b730:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
    a2 = v196;
    v204 = a3;
// label_10610b73c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
    v193 = a5;
    v207 = a6;
// label_10610b748:
    a6 = v207;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
    a3 = v204;
    a5 = v193;
// label_10610b754:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x70);
    v168 = a0 as *mut [u8; 16];
    a7 = v216;
// label_10610b760:
    a0 = v168 as *mut *const ();
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_10610b76c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x6f0);
// label_10610b778:
    v171 = CONCAT71(v171._1_7_,1);
    v332 = ((&mut v171 as u64) >> 0x38) as u8;
    v169 = SUB87(&mut v171,0);
    __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(0x1099f7570,0,&mut v169,0x109942b10,0x109946718);
    v189 = *a1;
    *a1 = v189 + 1;
    v216 = a7;
    v199 = a5;
    v11 = a4;
    v12 = a3;
    v13 = a2;
    v14 = a1;
    v168 = a0 as *mut [u8; 16];
    v15 = v394;
    v16 = v393;
    v17 = v392;
    v18 = v391;
    v19 = v390;
    v20 = v389;
    v21 = v388;
    v22 = v387;
    v23 = v386;
    v24 = v385;
    v25 = v384;
    v26 = v383;
    v27 = v382;
    v28 = v381;
    v193 = v380;
    v29 = v379;
    v30 = v378;
    v190 = v377;
    v191 = v376;
    v202 = v375;
    v209 = v374;
    v213 = v373;
    v214 = v372;
    v4 = v371;
    v7._0_16_ = v370._0_16_;
    v31 = v369;
    v32 = v368;
    v33 = v367;
    v34 = v366;
    v211 = v365;
    v196 = v364;
    v212 = v171;
    v35 = v363;
    v36 = v362;
    v37 = v361;
    v194 = v360;
    v8._0_16_ = v5._0_16_;
    v215 = v359;
    v38 = v358;
    v39 = v357;
    v40 = v356;
    v41 = v355;
    v42 = v354;
    v43 = v353;
    v44 = v352;
    v45 = v351;
    v46 = v350;
    v47 = v349;
    v203 = v348;
    v48 = v347;
    v49 = v346;
    v50 = v345;
    v51 = v344;
    v52 = v343;
    v53 = v342;
    v2 = v341;
    v210._0_16_ = v340._0_16_;
    v6._0_16_ = v10._0_16_;
    v9._0_16_ = v339._0_16_;
    v207 = v338;
    v54 = v337;
    v55 = v336;
    v56 = v335;
    v57 = v334;
    v58 = v333;
    v59 = v187;
    v60 = v331;
    v61 = v330;
    v62 = v329;
    v63 = v328;
    v64 = v327;
    v65 = v326;
    v66 = v325;
    v67 = v178._7_1_;
    v68 = v178 as [u8; 7];
    v204 = v182[0];
    v195 = v181;
    v69 = v180;
    v1 = v184[0];
    v70 = v183;
    v71 = v179;
    v72 = v324;
    v73 = v323;
    v74 = v322;
    v75 = v321;
    v76 = v320;
    v77 = v319;
    v78 = v318;
    v79 = v317;
    v80 = v316;
    v81 = v315;
    v82 = v314;
    v83 = v313;
    v84 = v312;
    v85 = v311;
    v86 = v310;
    v87 = v309;
    v88 = v308;
    v89 = v307;
    v90 = v306;
    v91 = v305;
    v92 = v304;
    v93 = v303;
    v94 = v302;
    v95 = v301;
    v96 = v300;
    v97 = v299;
    v98 = v298;
    v99 = v297;
    v100 = v296;
    v101 = v295;
    v102 = v294;
    v103 = v293;
    v104 = v292;
    v105 = v291;
    v106 = v290;
    v107 = v289;
    v108 = v288;
    v109 = v287;
    v110 = v286;
    v111 = v285;
    v112 = v284;
    v113 = v283;
    v114 = v282;
    v115 = v281;
    v116 = v280;
    v117 = v279;
    v118 = v176._7_1_;
    v119 = v176 as [u8; 7];
    v120 = v278;
    v121 = v277;
    v122 = v276;
    v123 = v275;
    v124 = v274;
    v125 = v273;
    v126 = v272;
    v127 = v271;
    v128 = v270;
    v129 = v269;
    v130 = v268;
    v131 = v267;
    v132 = v266;
    v133 = v265;
    v134 = v264;
    v135 = v263;
    v136 = v262;
    v137 = v261;
    v138 = v260;
    v139 = v259;
    v140 = v258;
    v141 = v257;
    v142 = v256;
    v143 = v255;
    v144 = v254;
    v145 = v253;
    v146 = v252;
    v147 = v251;
    v148 = v250;
    v149 = v172;
    v150 = v249;
    v151 = v248;
    v152 = v247;
    v153 = v246;
    v154 = v245;
    v155 = v244;
    v156 = v243;
    v157 = v173;
    v158 = v242;
    v159 = v241;
    v160 = v240;
    v161 = v239;
    v162 = v238;
    v163 = v237;
    v164 = v177._7_1_;
    v165 = v177 as [u8; 7];
  }
// label_10610b5f0:
  v190 = v194[1];
  while v190 != -1 {
    if v190 < 0 {
      /* kuna: unstructured goto to label_10610b6bc */ panic!("kuna: unstructured goto to label_10610b6bc");
    }
    v202 = v190 + 1;
    v191 = v194[1];
    v188 = v191 == v190;
    v190 = v191;
    if v188 {
      v194[1] = v202;
      v175[7] = ((a5 as u64) >> 0x38) as u8;
      v175._1_6_ = SUB86((a5 as u64) >> 8,0);
      v175[0] = a5 as u8;
      v341 &= 0xffffffffffffff00;
      v169 = v15;
      v332 = v16;
      __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB1w_6Client26run_repository_blob_loader0EB1y_(&mut v171,&mut v194[0x5c],2,&mut v169,0x109946730);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v171);
      return v194;
    }
  }
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_10610b5f0 */ panic!("kuna: unstructured goto to label_10610b5f0");
}
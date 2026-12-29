// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100791fe8; symbol: __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE50encode_active_history_replication_timeline_updatesCs8hsSsqM5tuH_9delta_app

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE50encode_active_history_replication_timeline_updatesCs8hsSsqM5tuH_9delta_app(mut a0: *mut u32, mut a1: i64, mut a2: u64, mut a3: *mut [u8; 16], mut a4: i64) // return-dupe x2
{
  let mut v1: u8; // stack - 0x118 | stack - 0x198 | stack - 0x5e8 | w0 | w27 | w8
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | ram 0x10777047b | ram 0x10777047c | ram 0x10777047d | ram 0x10777047e | ram 0x10777047f | ram 0x107770480 | ram 0x107770481 | ram 0x107770482 | ram 0x107770483 | ram 0x107770484 | ram 0x107770485 | ram 0x107770486 | ram 0x107770487 | ram 0x107770488 | ram 0x107770489 | ram 0x10777048a
  let mut v4: [u8; 16]; // q0 | ram 0x10777ddd5 | ram 0x10777ddd9
  let mut v5: [u8; 16]; // q0 | stack - 0x500 | stack - 0x508 | x8 | x9
  let mut v6: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x498 | stack - 0x4a0
  let mut v7: *mut u8; // stack - 0x210 | x9
  let mut v8: [u8; 16]; // q1 | stack - 0x120 | stack - 0x454 | stack - 0x458 | stack - 0x45c | stack - 0x460
  let mut v9: *mut *const (); // stack - 0x208 | x8
  let mut v10: [u8; 16]; // q0 | stack - 0x44c | stack - 0x450 | stack - 0x454 | stack - 0x458
  let mut v11: [u8; 16]; // q0 | stack - 0x448 | stack - 0x44c | stack - 0x454 | stack - 0x540
  let mut v12: u64; // stack - 0x130 | stack - 0x598 | x15 | x25
  let mut v13: u64; // x24
  let mut v14: [u8; 8]; // q0 | stack - 0x444 | stack - 0x448 | stack - 0x44c | stack - 0x450 | stack - 0x520 | stack - 0x5d8 | x20 | x25 | x9
  let mut v15: [u8; 16]; // q0 | q1 | stack - 0x120 | stack - 0x190 | stack - 0x444 | stack - 0x448 | stack - 0x44c | stack - 0x450 | stack - 0x4c0 | stack - 0x4f0 | x1:x0
  let mut v16: [u8; 16]; // q0 | stack - 0x427 | stack - 0x428 | stack - 0x42f | stack - 0x430
  let mut v17: [u8; 16]; // d1 | q1 | q2 | stack - 0x1f8 | stack - 0x200 | stack - 0x268 | stack - 0x270 | stack - 0x3df
  let mut v18: [u8; 16]; // q0
  let mut v19: [u8; 16]; // q0 | stack - 0x191 | stack - 0x197 | stack - 0x198 | stack - 0x19f | stack - 0x1a0 | stack - 0x440 | stack - 0x4b0 | x1:x0
  let mut v20: [u8; 16]; // q0 | stack - 0x110 | stack - 0x117 | stack - 0x118 | stack - 0x11c | stack - 0x330
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x104 | stack - 0x108 | stack - 0x10c | stack - 0x110 | stack - 0x300
  let mut v22: [u8; 16]; // q0 | stack - 0x104 | stack - 0x108 | stack - 0x10c | stack - 0x110
  let mut v23: [u8; 16]; // q0 | stack - 0x104 | stack - 0x108 | stack - 0x10c | stack - 0x110 | stack - 0x2e0
  let mut v24: [u8; 16]; // q1 | stack - 0xe7 | stack - 0xe8 | stack - 0xef | stack - 0xf0
  let mut v25: [u8; 16]; // q0 | stack - 0x170 | stack - 0x1e0 | stack - 0xd8 | stack - 0xe0 | stack - 0xe7
  let mut v26: u32; // stack - 0x460 | w8
  let mut v27: u32; // stack - 0x120 | stack - 0x448 | stack - 0x450 | stack - 0x460 | w8
  let mut v28: u32; // stack - 0x100 | stack - 0x189
  let mut v29: u8; // stack - 0x1a0
  let mut v30: *mut u8; // d0 | stack - 0x210 | stack - 0x280 | x1 | x9
  let mut v31: [u8; 8]; // d0 | stack - 0x45c | stack - 0x548
  let mut v32: i64; // stack - 0x4c8 | x8
  let mut v33: [u64; 2]; // stack - 0x130 | x25
  let mut v34: i64; // stack - 0x508 | x1 | x9
  let mut v35: [u8; 16]; // q0 | stack - 0x4b0 | x10 | x8 | x9
  let mut v36: u64; // stack - 0xb0
  let mut v37: [u8; 24]; // stack - 0xa0
  let mut v38: [*mut i64; 2]; // stack - 0x518 | x8
  let mut v39: u32; // stack - 0x324 | stack - 0x458
  let mut v40: *mut u8; // d0 | stack - 0x210 | stack - 0x280 | x8
  let mut v41: u32; // stack - 0x110 | stack - 0x450
  let mut v42: *mut i64; // stack - 0x550 | x8 | x9
  let mut v43: u8; // stack - 0x191 | stack - 0x440
  let mut v44: u64; // stack - 0x4c8 | stack - 0x558 | stack - 0x570 | tmp_ldxn | x0 | x1 | x13 | x23 | x8 | x9
  let mut v45: *mut [u8; 16]; // x0
  let mut v46: u64; // stack - 0x340 | stack - 0x598 | x0 | x17 | x24 | x8
  let mut v47: *mut u64; // x0
  let mut v48: u64; // stack - 0x368 | stack - 0x578 | x0 | x15 | x27 | x8
  let mut v49: u64; // stack - 0x3f8 | stack - 0x5a8 | stack - 0x88 | x0 | x1 | x25 | x27 | x8
  let mut v50: u64; // stack - 0x558 | x0 | x1 | x8
  let mut v51: u64; // stack - 0x568 | x0
  let mut v52: *mut u8; // x0
  let mut v53: u64; // stack - 0x388 | stack - 0x590 | stack - 0x5d0 | stack - 0x5e8 | x0 | x10 | x13 | x8
  let mut v54: u64; // x1
  let mut v55: i64; // stack - 0x600 | x1 | x20 | x8
  let mut v56: u8; // b8 | d8 | h8 | s8 | w8
  let mut v57: u64; // stack - 0x560 | x19 | x20 | x25 | x8 | x9
  let mut v58: *mut i64; // stack - 0x580 | x0 | x20 | x22 | x24 | x26 | x8
  let mut v59: *mut i64; // stack - 0x528 | stack - 0x5c0 | x0 | x19 | x20 | x21 | x22 | x26 | x8
  let mut v60: i64; // stack - 0x1a0 | stack - 0x588 | x0 | x1 | x15 | x20 | x21 | x24 | x4 | x9
  let mut v61: i64; // stack - 0x5f0 | x0 | x1 | x10 | x12 | x23 | x24 | x9
  let mut v62: i64; // stack - 0x5f0 | x1 | x9
  let mut v63: *mut i64; // x10 | x11
  let mut v64: *mut i64; // x11
  let mut v65: [u8; 8]; // stack - 0x520 | stack - 0x5d8 | x20 | x25 | x9
  let mut v66: *mut i64; // stack - 0x528 | stack - 0x5c0 | x0 | x21 | x22
  let mut v67: i64; // x25 | x28
  let mut v68: u64; // d9 | stack - 0x360 | stack - 0x578 | stack - 0x590 | stack - 0x5a8 | x0 | x1 | x16 | x2 | x8
  let mut v69: u64; // stack - 0x5f8 | x0 | x1
  let mut v70: i64; // stack - 0x5f0 | x1
  let mut v71: u64; // stack - 0x440 | stack - 0x5e0 | x8
  let mut v72: u64; // stack - 0x5d0 | x0 | x10
  let mut v73: u64; // stack - 0x368 | stack - 0x578 | stack - 0x5c8 | x12 | x15 | x8 | x9
  let mut v74: u32; // stack - 0x5ac | w14 | w8
  let mut v75: u64; // q0 | stack - 0x454 | stack - 0x540
  let mut v76: u64; // stack - 0x44c | stack - 0x538 | x8
  let mut v77: i64; // stack - 0x530 | stack - 0x5a0 | x23 | x8 | x9
  let mut v78: *mut i64; // stack - 0x528 | stack - 0x5c0 | x0 | x19 | x20 | x21 | x22 | x26 | x8
  let mut v79: u64; // stack - 0x500 | x8
  let mut v80: u64; // stack - 0x4f8 | x10 | x8
  let mut v81: [u8; 16]; // q0 | q1 | stack - 0x4c0 | stack - 0x4f0
  let mut v82: i64; // d1 | stack - 0x4b0 | stack - 0x4e0 | x10
  let mut v83: i64; // q1 | stack - 0x4a8 | stack - 0x4d8 | x9
  let mut v84: [u8; 16]; // q0 | q1 | stack - 0x4c0 | stack - 0x4f0 | x1 | x11 | x8 | x9
  let mut v85: u64; // d0 | stack - 0x120 | stack - 0x4a0
  let mut v86: u64; // q0 | stack - 0x118 | stack - 0x498
  let mut v87: u64; // stack - 0x490 | x8
  let mut v88: u64; // d0 | stack - 0x480
  let mut v89: [u8; 7]; // stack - 0x478
  let mut v90: u8; // stack - 0x191 | stack - 0x471
  let mut v91: [u8; 7]; // stack - 0x190 | stack - 0x470
  let mut v92: u32; // stack - 0x45c | w8 | w9
  let mut v93: u32; // stack - 0x320 | stack - 0x454
  let mut v94: u32; // stack - 0x31c | stack - 0x44f | stack - 0x450 | w11 | w8
  let mut v95: u32; // stack - 0x44c
  let mut v96: u32; // stack - 0x108 | stack - 0x448
  let mut v97: u32; // stack - 0x104 | stack - 0x310 | stack - 0x444
  let mut v98: [u8; 7]; // stack - 0x190 | stack - 0x43f
  let mut v99: u8; // stack - 0x438 | w14 | w8
  let mut v100: [u8; 7]; // stack - 0x437
  let mut v101: u8; // stack - 0x430
  let mut v102: [u8; 7]; // stack - 0x298 | stack - 0x42f
  let mut v103: u8; // stack - 0x291 | stack - 0x428
  let mut v104: [u8; 7]; // stack - 0x290 | stack - 0x427
  let mut v105: u64; // q0 | stack - 0x420 | stack - 0x5d0 | x0 | x10 | x11 | x13 | x9
  let mut v106: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x418
  let mut v107: u64; // stack - 0x2b0 | stack - 0x408 | x8
  let mut v108: u64; // stack - 0x400 | stack - 0x5c8 | x12 | x8 | x9
  let mut v109: u64; // stack - 0x3f8 | stack - 0x88 | x0 | x1 | x25 | x27
  let mut v110: u8; // stack - 0x118 | stack - 0x3f0 | stack - 0x5e8 | w0 | w27 | w8
  let mut v111: *mut u8; // d0 | stack - 0x210 | stack - 0x280 | stack - 0x3ef
  let mut v112: *mut *const (); // q0 | stack - 0x208 | stack - 0x278 | stack - 0x3e7
  let mut v113: [u8; 7]; // stack - 0x3df
  let mut v114: i64; // stack - 0x3d8 | x8
  let mut v115: u8; // stack - 0x3d0
  let mut v116: [u8; 7]; // stack - 0x3cf
  let mut v117: u8; // stack - 0x3c8
  let mut v118: [u8; 7]; // stack - 0x3c7
  let mut v119: u8; // stack - 0x3c0
  let mut v120: [u8; 7]; // stack - 0x3bf
  let mut v121: u8; // stack - 0x3b8
  let mut v122: [u8; 7]; // stack - 0x3b7
  let mut v123: u8; // stack - 0x3b0
  let mut v124: u64; // d0 | d1 | stack - 0x160 | stack - 0x1d0 | stack - 0x240 | stack - 0x3af | stack - 0xd7
  let mut v125: u64; // q0 | q1 | stack - 0x158 | stack - 0x1c8 | stack - 0x238 | stack - 0x3a7 | stack - 0xcf
  let mut v126: [u8; 7]; // stack - 0x39f
  let mut v127: u8; // stack - 0x398
  let mut v128: [u8; 7]; // stack - 0x148 | stack - 0x1b8 | stack - 0x228 | stack - 0x397 | stack - 0xbf
  let mut v129: u8; // stack - 0x141 | stack - 0x1b1 | stack - 0x221 | stack - 0x390 | stack - 0xb8
  let mut v130: [u8; 7]; // stack - 0x140 | stack - 0x1b0 | stack - 0x220 | stack - 0x38f | stack - 0xb7
  let mut v131: u64; // stack - 0x388 | stack - 0x590 | x0 | x13 | x8
  let mut v132: u64; // d0 | stack - 0x300 | stack - 0x380
  let mut v133: u64; // q0 | stack - 0x2f8 | stack - 0x378
  let mut v134: u64; // stack - 0x2f0 | stack - 0x370 | x8
  let mut v135: u64; // stack - 0x368 | stack - 0x578 | x15 | x8
  let mut v136: u64; // stack - 0x360 | stack - 0x5a8 | x16 | x8
  let mut v137: u64; // d0 | stack - 0x2e0 | stack - 0x358
  let mut v138: u64; // q0 | stack - 0x2d8 | stack - 0x350
  let mut v139: u64; // stack - 0x2d0 | stack - 0x348 | x8
  let mut v140: u64; // stack - 0x340 | stack - 0x598 | x17 | x8
  let mut v141: u32; // stack - 0x11c | stack - 0x330
  let mut v142: u64; // d0 | stack - 0x32c | stack - 0x460
  let mut v143: u32; // stack - 0x110 | stack - 0x324
  let mut v144: u32; // stack - 0x10c | stack - 0x320
  let mut v145: u32; // stack - 0x108 | stack - 0x31c
  let mut v146: u64; // stack - 0x318
  let mut v147: u32; // stack - 0x310 | stack - 0xfc | w9
  let mut v148: u64; // stack - 0x2f0 | x8
  let mut v149: [u8; 16]; // d0 | q0 | stack - 0x104 | stack - 0x108 | stack - 0x10c | stack - 0x110 | stack - 0x2e0
  let mut v150: u64; // stack - 0x2d0 | x8
  let mut v151: u64; // stack - 0x2b0 | stack - 0x490 | x8
  let mut v152: u64; // d0 | stack - 0x2a0 | stack - 0x437 | stack - 0x480
  let mut v153: [u8; 7]; // stack - 0x298 | stack - 0x478
  let mut v154: u8; // stack - 0x291 | stack - 0x471
  let mut v155: [u8; 7]; // stack - 0x290 | stack - 0x470
  let mut v156: *mut *const (); // q0 | stack - 0x208 | stack - 0x278
  let mut v157: u64; // d1 | stack - 0x200 | stack - 0x270
  let mut v158: u64; // q1 | stack - 0x1f8 | stack - 0x268
  let mut v159: u64; // d1 | stack - 0x180 | stack - 0x1f0 | stack - 0x260 | stack - 0x3cf
  let mut v160: u64; // q1 | stack - 0x178 | stack - 0x1e8 | stack - 0x258 | stack - 0x3c7
  let mut v161: u64; // d0 | stack - 0x1e0 | stack - 0x250 | stack - 0x3bf
  let mut v162: u64; // q0 | stack - 0x1d8 | stack - 0x248 | stack - 0x3b7
  let mut v163: u64; // d0 | d1 | stack - 0x160 | stack - 0x1d0 | stack - 0x240 | stack - 0xd7
  let mut v164: u64; // q0 | q1 | stack - 0x158 | stack - 0x1c8 | stack - 0x238 | stack - 0xcf
  let mut v165: u64; // d1 | d2 | stack - 0x150 | stack - 0x1c0 | stack - 0x230 | stack - 0x39f | stack - 0xc7
  let mut v166: [u8; 7]; // stack - 0x148 | stack - 0x1b8 | stack - 0x228 | stack - 0xbf
  let mut v167: u8; // stack - 0x141 | stack - 0x1b1 | stack - 0x221 | stack - 0xb8
  let mut v168: [u8; 7]; // stack - 0x140 | stack - 0x1b0 | stack - 0x220 | stack - 0xb7
  let mut v169: *mut *const (); // q0 | stack - 0x208 | stack - 0x278 | x8
  let mut v170: u64; // d1 | stack - 0x200 | stack - 0x270 | x10 | x8
  let mut v171: u64; // q1 | stack - 0x1f8 | stack - 0x268
  let mut v172: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0x1e0
  let mut v173: u64; // d0 | d1 | stack - 0x160 | stack - 0x1d0 | stack - 0xd7
  let mut v174: u64; // q0 | q1 | stack - 0x158 | stack - 0x1c8 | stack - 0xcf
  let mut v175: u64; // d1 | d2 | stack - 0x150 | stack - 0x1c0 | stack - 0xc7
  let mut v176: [u8; 7]; // stack - 0x148 | stack - 0x1b8 | stack - 0xbf
  let mut v177: u8; // stack - 0x141 | stack - 0x1b1 | stack - 0xb8
  let mut v178: [u8; 7]; // stack - 0x140 | stack - 0x1b0 | stack - 0xb7
  let mut v179: [u8; 7]; // stack - 0x19f
  let mut v180: u8; // stack - 0x198 | w8
  let mut v181: [u8; 6]; // stack - 0x197 | stack - 0x444
  let mut v182: u8; // stack - 0x108 | stack - 0x191 | stack - 0x440
  let mut v183: [u8; 7]; // stack - 0x190 | stack - 0x43f
  let mut v184: u8; // stack - 0x100 | stack - 0x189
  let mut v185: u8; // stack - 0x188
  let mut v186: [u8; 7]; // stack - 0x187
  let mut v187: u64; // d1 | stack - 0x180 | stack - 0x1f0
  let mut v188: u64; // q1 | stack - 0x178 | stack - 0x1e8
  let mut v189: u64; // d0 | d1 | stack - 0x160 | stack - 0x1d0 | stack - 0xd7
  let mut v190: u64; // q0 | q1 | stack - 0x158 | stack - 0x1c8 | stack - 0xcf
  let mut v191: u64; // d1 | d2 | stack - 0x150 | stack - 0x1c0 | stack - 0xc7
  let mut v192: [u8; 7]; // stack - 0x148 | stack - 0x1b8 | stack - 0xbf
  let mut v193: u8; // stack - 0x141 | stack - 0x1b1 | stack - 0xb8
  let mut v194: [u8; 7]; // stack - 0x140 | stack - 0x1b0 | stack - 0xb7
  let mut v195: u32; // stack - 0x11c | stack - 0x444 | stack - 0x44c | stack - 0x45c | w9
  let mut v196: u8; // stack - 0x118 | stack - 0x5e8 | w0 | w27
  let mut v197: [u8; 7]; // stack - 0x117
  let mut v198: u32; // stack - 0x10c | stack - 0x44c
  let mut v199: u32; // stack - 0x108 | stack - 0x191 | stack - 0x448
  let mut v200: u32; // stack - 0x104 | stack - 0x444
  let mut v201: u32; // stack - 0xfc | w9
  let mut v202: u8; // stack - 0x438 | stack - 0xf8
  let mut v203: [u8; 7]; // stack - 0x437 | stack - 0xf7
  let mut v204: u8; // stack - 0xf0
  let mut v205: [u8; 7]; // stack - 0xef
  let mut v206: u8; // stack - 0xe8
  let mut v207: [u8; 7]; // stack - 0xe7
  let mut v208: u64; // q2 | stack - 0xe0 | x13
  let mut v209: u8; // stack - 0xd8
  let mut v210: u64; // d1 | stack - 0x160 | stack - 0xd7
  let mut v211: u64; // q1 | stack - 0x158 | stack - 0xcf
  let mut v212: u64; // d2 | stack - 0x150 | stack - 0xc7
  let mut v213: [u8; 7]; // stack - 0x148 | stack - 0xbf
  let mut v214: u8; // stack - 0x141 | stack - 0xb8
  let mut v215: [u8; 7]; // stack - 0x140 | stack - 0xb7
  let mut v216: u64; // stack - 0xa8
  let mut v217: u64; // stack - 0x88 | x1 | x27
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningCs8hsSsqM5tuH_9delta_app(&mut v26);
  if v26 != 0xffffffff {
    *(&mut a0[4] as *mut u64) = CONCAT44(v95,v94);
    *(&mut a0[6] as *mut u64) = CONCAT44(v97,v96);
    *(&mut a0[8] as *mut u64) = CONCAT71(v98,v43);
    *(&mut a0[10] as *mut u64) = CONCAT71(v100,v99);
    *(&mut a0[0xc] as *mut u64) = CONCAT71(v102,v101);
    *(&mut a0[0xe] as *mut u64) = CONCAT71(v104,v103);
    *(&mut a0[0x10] as *mut u64) = v105;
    *a0 = v26;
    a0[1] = v92;
    *(&mut a0[2] as *mut u64) = CONCAT44(v93,v39);
    return;
  }
  v42 = CONCAT44(v93,v39) as *mut i64;
  if a3 != core::ptr::null_mut__ { // branch-flip
    __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE39active_history_replication_timeline_idsCs8hsSsqM5tuH_9delta_app(&mut v26,a1,a2);
    if v26 != 0xffffffff {
      v10._4_4_ = v93;
      v10._0_4_ = v39;
      v10._8_4_ = v94;
      v10._12_4_ = v95;
      *(&mut a0[8] as *mut u64) = CONCAT71(v98,v43);
      *(&mut a0[10] as *mut u64) = CONCAT71(v100,v99);
      *(&mut a0[0xc] as *mut u64) = CONCAT71(v102,v101);
      *(&mut a0[0xe] as *mut u64) = CONCAT71(v104,v103);
      *(&mut a0[0x10] as *mut u64) = v105;
      *(&mut a0[2] as *mut [u8; 16]) = v10._0_16_;
      *(&mut a0[6] as *mut u64) = CONCAT44(v97,v96);
      *a0 = v26;
      a0[1] = v92;
      /* kuna: unstructured goto to label_10079382c */ panic!("kuna: unstructured goto to label_10079382c");
    }
    v44 = CONCAT44(v93,v39);
    v59 = CONCAT44(v95,v94) as *mut i64;
    if CONCAT44(v97,v96) != a4 { // branch-flip
      v179 = ((a4 as u64) >> 8) as [u8; 7];
      v29 = a4 as u8;
      v195 = v97;
      v27 = v96;
      v92 = ((&mut v29 as u64) >> 0x20) as u32;
      v26 = &mut v29 as u32;
      v93 = 1;
      v39 = 0x6d3c274;
      v95 = ((&mut v27 as u64) >> 0x20) as u32;
      v94 = &mut v27 as u32;
      v97 = 1;
      v96 = 0x6d3c274;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v31,0x10935a200,&mut v26);
      v39 = SUB84(v31._0_8_,4);
      v92 = SUB84(v31._0_8_,0);
      v94 = ((v75 as u64) >> 0x20) as u32;
      v93 = v75 as u32;
      v96 = ((v76 as u64) >> 0x20) as u32;
      v95 = v76 as u32;
      *a0 = 2;
      *(&mut a0[1] as *mut u64) = CONCAT44(v92,v26);
      *(&mut a0[3] as *mut u64) = CONCAT44(v93,v39);
      v11._8_4_ = v95;
      v11._0_8_ = v75;
      v11._12_4_ = v96;
      *(&mut a0[4] as *mut [u8; 16]) = v11._0_16_;
    }
    else {
      v19._0_16_ = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCs8hsSsqM5tuH_9delta_app(0);
      v68 = SUB168(v19._0_16_,8);
      v45 = SUB168(v19._0_16_,0);
      if v45 == core::ptr::null_mut__ {
// label_1007938c4:
        __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(s_109561378);
// label_1007938d0:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3c);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2d); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v19._0_16_ = *v45;
      *(*v45 as *mut i64) = *(*v45 as *mut i64) + 1;
      v93 = SUB164(dat_10953cfe8,0xc);
      v39 = SUB164(dat_10953cfe8,8);
      v92 = SUB164(dat_10953cfe8,4);
      v26 = SUB164(dat_10953cfe8,0);
      v97 = SUB164(dat_10953cff8,0xc);
      v96 = SUB164(dat_10953cff8,8);
      v95 = SUB164(dat_10953cff8,4);
      v94 = SUB164(dat_10953cff8,0);
      v100 = SUB167(v19._0_16_,9);
      v99 = SUB161(v19._0_16_,8);
      v98 = SUB167(v19._0_16_,1);
      v43 = SUB161(v19._0_16_,0);
      if a4 != 0 {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdRNtNtBU_19history_replication24ReplicatedTimelineUpdateEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&mut v26,a4,&mut v43,1);
        v60 = a4;
        loop {
          v19._0_16_ = *a3;
          v15._0_16_ = a3[1];
          v182 = SUB161(v19._0_16_,0xf);
          v181._0_6_ = SUB166(v19._0_16_,9);
          v180 = SUB161(v19._0_16_,8);
          v179 = SUB167(v19._0_16_,1);
          v29 = SUB161(v19._0_16_,0);
          v186 = SUB167(v15._0_16_,9);
          v185 = SUB161(v15._0_16_,8);
          v184 = SUB161(v15._0_16_,7);
          v183 = SUB167(v15._0_16_,0);
          v19._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdRNtNtBR_19history_replication24ReplicatedTimelineUpdateNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs8hsSsqM5tuH_9delta_app(&mut v26,&mut v29,a3);
          v68 = SUB168(v19._0_16_,8);
          v45 = SUB168(v19._0_16_,0);
          a3 = &mut a3[0x12][8] as *mut [u8; 16];
          v60 -= 1;
          if !(v60 != 0) {
            break;
          }
        }
      }
      v8._4_4_ = v92;
      v8._0_4_ = v26;
      v8._8_4_ = v39;
      v8._12_4_ = v93;
      v198 = v95;
      v41 = v94;
      v200 = v97;
      v199 = v96;
      v197 = SUB167(v8._0_16_,9);
      v196 = v39 as u8;
      v195 = v92;
      v27 = v26;
      v203 = v100;
      v202 = v99;
      v201 = ((v98 as [u8; 7]) >> 0x18) as u32;
      v28 = CONCAT71(v98,v43) as u32;
      if CONCAT44(v97,v96) != a4 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v45,v68);
        v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3c,1) as *mut u64;
        if v47 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1007938d0 */ panic!("kuna: unstructured goto to label_1007938d0");
        }
        *v47 = dat_10777dda9;
        v47[1] = dat_10777ddb1;
        *(&mut v47[2] as *mut [u8; 16]) = dat_10777ddb9;
        v47[4] = dat_10777ddc9;
        v47[5] = CONCAT44(dat_10777ddd5,dat_10777ddd1);
        v4._4_12_ = dat_10777ddd9;
        v4._0_4_ = dat_10777ddd5;
        *((v47 as i64 + 0x2c) as *mut [u8; 16]) = v4._0_16_;
        *a0 = 2;
        a0[2] = 0x3c;
        a0[3] = 0;
        *(&mut a0[4] as *mut *mut u64) = v47;
        a0[6] = 0x3c;
        a0[7] = 0;
        v60 = CONCAT71(v197,v196);
        if (v60 != 0 && (v61 = v60 * 0x29 + 0x31, v61 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v195,v27) + v60 * -0x28 + -0x28,v61,8);
        }
      }
      else {
        __RNvNtCs3D23YHuNlAj_7deltadb19history_replication50encode_history_replication_timeline_updates_prefix(&mut v26,a4);
        v7 = CONCAT44(v92,v26) as *mut u8;
        v9 = CONCAT44(v93,v39) as *mut *const ();
        if v7 != 0xffffffffffffffff as *mut u8 {
          v170 = CONCAT44(v95,v94);
          v30 = v7;
          v169 = v9;
          if a4 != 0 {
            v58 = v59;
            while  {
              v1 = *(&mut v58[1] as *mut u8);
              v1 != 0x2
            } {
              v179 = ((*v58 as u64) >> 8) as [u8; 7];
              v29 = *v58 as u8;
              v19._0_16_ = *((v58 as i64 + 9) as *mut [u8; 16]);
              v184 = SUB161(v19._0_16_,0xe);
              v183 = SUB167(v19._0_16_,7);
              v182 = SUB161(v19._0_16_,6);
              v181._0_6_ = SUB166(v19._0_16_,0);
              v186 = ((v58[3] as u64) >> 8) as [u8; 7];
              v185 = v58[3] as u8;
              v180 = v1;
              if CONCAT44(v200,v199) == 0 {
// label_100793178:
                v40 = &mut v29;
                v156 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v39,0x109358fa4,&mut v40);
                *(&mut a0[4] as *mut u64) = CONCAT44(v95,v94);
                *(&mut a0[6] as *mut u64) = CONCAT44(v97,v96);
                *(&mut a0[8] as *mut u64) = CONCAT71(v98,v43);
                *(&mut a0[10] as *mut u64) = CONCAT71(v100,v99);
                v16._1_7_ = v102;
                v16[0] = v101;
                v16[8] = v103;
                v16._9_7_ = v104;
                *(&mut a0[0xc] as *mut [u8; 16]) = v16._0_16_;
                *(&mut a0[0x10] as *mut u64) = v105;
                *a0 = 2;
                a0[1] = v92;
                *(&mut a0[2] as *mut u64) = CONCAT44(v93,v39);
// label_1007931d0:
                if v44 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v44 << 5,8);
                }
                if v30 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v169,v30,1);
                }
                /* kuna: unstructured goto to label_1007931f8 */ panic!("kuna: unstructured goto to label_1007931f8");
              }
              v58 = &mut v58[4];
              v46 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdECs8hsSsqM5tuH_9delta_app(&mut v28,&mut v29);
              v60 = 0;
              v48 = CONCAT71(v197,v196);
              v61 = CONCAT44(v195,v27);
              v56 = (v46 >> 0x39) as u8;
              v46 &= v48;
              v68 = *((v61 + v46) as *mut u64);
              v57 = CONCAT17(-(((v68 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v68 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v68 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v68 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v68 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v68 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v68 as u64) >> 8) as u8 == v56),-(v68 as u8 == v56)))))))) & 0x8080808080808080;
// label_100792230:
              if v57 == 0 {
                if NEON_umaxv(CONCAT17(-(((v68 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v68 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v68 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v68 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v68 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v68 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v68 as u64) >> 8) as u8 == 0xff),-(v68 as u8 == 0xff)))))))),1) & 1 == 0 {
                  v60 += 8;
                  v46 = v46 + v60 & v48;
                  v68 = *((v61 + v46) as *mut u64);
                  v57 = CONCAT17(-(((v68 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v68 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v68 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v68 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v68 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v68 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v68 as u64) >> 8) as u8 == v56),-(v68 as u8 == v56)))))))) & 0x8080808080808080;
                  /* kuna: unstructured goto to label_100792230 */ panic!("kuna: unstructured goto to label_100792230");
                }
                /* kuna: unstructured goto to label_100793178 */ panic!("kuna: unstructured goto to label_100793178");
              }
              v2 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
              v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
              v67 = v61 + (v46 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v48) * -0x28;
              if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtB2_10EquivalentBq_E10equivalentCs8hsSsqM5tuH_9delta_app(&mut v29,v67 + -0x28) & 1 == 0 {
                v57 = v57 - 1 & v57;
                /* kuna: unstructured goto to label_100792230 */ panic!("kuna: unstructured goto to label_100792230");
              }
              v60 = __RINvXsd_NtCs3D23YHuNlAj_7deltadb19history_replicationNtB6_24ReplicatedTimelineUpdateNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(*((v67 + -8) as *mut u64),&mut v30);
              if v60 != 0 {
                *a0 = 10;
                *(&mut a0[2] as *mut i64) = v60;
                /* kuna: unstructured goto to label_1007931d0 */ panic!("kuna: unstructured goto to label_1007931d0");
              }
              if v58 == &mut v59[a4 * 4] {
                break;
              }
            }
          }
          if v44 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v44 << 5,8);
          }
          v18._8_8_ = v169 as u64;
          v18._0_8_ = v30 as u64;
          *(&mut a0[4] as *mut [u8; 16]) = v18._0_16_;
          *(&mut a0[8] as *mut u64) = v170;
          *(&mut a0[2] as *mut i64) = a4;
          *a0 = 0xffffffff;
// label_1007931f8:
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v27);
          /* kuna: unstructured goto to label_10079382c */ panic!("kuna: unstructured goto to label_10079382c");
        }
        *a0 = 10;
        *(&mut a0[2] as *mut *mut *const ()) = v9;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v27);
      }
    }
    if v44 == 0 {
      /* kuna: unstructured goto to label_10079382c */ panic!("kuna: unstructured goto to label_10079382c");
    }
    v44 <<= 5;
    v78 = v59;
  }
  else {
    v195 = 0;
    v27 = 1;
    v197 = ((v42[0xe] as u64) >> 8) as [u8; 7];
    v196 = v42[0xe] as u8;
    __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&mut v26,a1 + 0x88,0x10777dde5,0x55c,&mut v27,1);
    v77 = CONCAT44(v92,v26);
    v78 = CONCAT44(v93,v39) as *mut i64;
    if v77 == -1 {
      *a0 = 10;
      *(&mut a0[2] as *mut *mut i64) = v78;
      if 3 <= CONCAT44(v195,v27) {
        if (CONCAT44(v195,v27) != 3 && (CONCAT71(v197,v196) == -1)) {
          v44 = *(CONCAT44(v198,v41) as *mut i64) + -1;
          *(CONCAT44(v198,v41) as *mut i64) = v44;
          if v44 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v41);
          }
        }
        else if CONCAT71(v197,v196) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v198,v41),CONCAT71(v197,v196),1);
        }
      }
      /* kuna: unstructured goto to label_10079382c */ panic!("kuna: unstructured goto to label_10079382c");
    }
    v14._4_4_ = v95;
    v14._0_4_ = v94;
    v14._8_4_ = v96;
    v14._12_4_ = v97;
    if 3 <= CONCAT44(v195,v27) {
      if (CONCAT44(v195,v27) != 3 && (CONCAT71(v197,v196) == -1)) {
        v44 = *(CONCAT44(v198,v41) as *mut i64) + -1;
        *(CONCAT44(v198,v41) as *mut i64) = v44;
        if v44 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v41);
        }
      }
      else if CONCAT71(v197,v196) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v198,v41),CONCAT71(v197,v196),1);
      }
    }
    v65 = v14._0_8_;
    __RNvNtCs3D23YHuNlAj_7deltadb19history_replication50encode_history_replication_timeline_updates_prefix(&mut v26,v14._0_8_);
    v34 = CONCAT44(v92,v26);
    v79 = CONCAT44(v93,v39);
    if v34 != -1 {
      v80 = CONCAT44(v95,v94);
      v57 = v14._0_8_ as i64 * 0x28;
      v58 = &mut v78[v14._0_8_ as i64 * 5];
      v59 = v78; // branch-flip
      if v14._0_8_ != 0 {
        v66 = v78;
        loop {
          v66 = &mut v66[5];
          v57 -= 0x28;
          v44 = *v59;
          v81._0_16_ = *(&mut v59[1] as *mut [u8; 16]);
          v82 = *(*(&mut v59[3] as *mut [u8; 16]) as *mut i64);
          v83 = v59[4];
          v19._0_16_ = *(&mut v59[3] as *mut [u8; 16]);
          v59 = &mut v59[5];
          if v44 == -1 {
            /* kuna: unstructured goto to label_100793358 */ panic!("kuna: unstructured goto to label_100793358");
          }
          v195 = 1;
          v27 = 0x7770391;
          v197 = 0;
          v196 = 0xe;
          v32 = v44;
          v84._0_16_ = v81._0_16_;
          v35._0_16_ = v19._0_16_;
          if v83 == 0 {
// label_100792974:
            v92 = ((&mut v27 as u64) >> 0x20) as u32;
            v26 = &mut v27 as u32;
            v93 = 1;
            v39 = 0x12355c4;
            v68 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v26);
            /* kuna: unstructured goto to label_1007932bc */ panic!("kuna: unstructured goto to label_1007932bc");
          }
          v48 = 0;
          v44 = v83 * 0x18;
          v63 = (v82 + 0x20) as *mut i64;
          while  {
            (*v63 != 0xe || (*(v63[-1] as *mut i64) != 0x656e696c656d6974 || *((v63[-1] + 6) as *mut i64) != 0x726f7463615f656e))
          } {
            v48 += 1;
            v63 = &mut v63[3];
            v44 -= 0x18;
            if v44 == 0 {
              /* kuna: unstructured goto to label_100792974 */ panic!("kuna: unstructured goto to label_100792974");
            }
          }
          v84._8_8_ = SUB168(v81._0_16_,8);
          v15._0_16_ = v81._0_16_;
          if v84._8_8_ <= v48 {
// label_1007938b8:
            v84._0_16_ = v15._0_16_;
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v48,v84._8_8_,0x10953fbe8);
            /* kuna: unstructured goto to label_1007938c4 */ panic!("kuna: unstructured goto to label_1007938c4");
          }
          v84._0_8_ = SUB168(v81._0_16_,0);
          v44 = v84._0_8_ + v48 * 0x20;
          v19._0_16_ = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v44);
          v68 = SUB168(v19._0_16_,8);
          if SUB168(v19._0_16_,0) & 1 != 0 {
// label_1007932bc:
            *a0 = 10;
            *(&mut a0[2] as *mut u64) = v68;
// label_100793738:
            v44 = *(v35._0_8_ as *mut i64);
            *(v35._0_8_ as *mut i64) = v44 + -1;
            if v44 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v35);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v32);
            if v32 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84._0_8_,v32 << 5,8);
            }
            if v58 != v59 {
              v57 /= 0x28;
              loop {
                v59 = v66[3] as *mut i64;
                v44 = *v59 + -1;
                *v59 = v44;
                if v44 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v66[3]);
                }
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v66);
                if *v66 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66[1],*v66 << 5,8);
                }
                v66 = &mut v66[5];
                v57 -= 1;
                if !(v57 != 0) {
                  break;
                }
              }
            }
            if v77 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v77 * 0x28,8);
            }
            if v34 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v34,1);
            }
            /* kuna: unstructured goto to label_10079380c */ panic!("kuna: unstructured goto to label_10079380c");
          }
          v195 = 1;
          v27 = 0x777039f;
          v197 = 0;
          v196 = 0x12;
          if v35._8_8_ == 0 {
// label_1007929a8:
            v92 = ((&mut v27 as u64) >> 0x20) as u32;
            v26 = &mut v27 as u32;
            v93 = 1;
            v39 = 0x12355c4;
            v68 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v26);
            /* kuna: unstructured goto to label_1007932bc */ panic!("kuna: unstructured goto to label_1007932bc");
          }
          v48 = 0;
          v44 = v35._8_8_ * 0x18;
          v63 = (v35._0_8_ + 0x20) as *mut i64;
          while  {
            (*v63 != 0x12 || (v64 = v63[-1] as *mut i64, (*v64 != 0x656e696c656d6974 || v64[1] != 0x617473656d69745f) || *(&mut v64[2] as *mut i16) != 0x706d))
          } {
            v48 += 1;
            v63 = &mut v63[3];
            v44 -= 0x18;
            if v44 == 0 {
              /* kuna: unstructured goto to label_1007929a8 */ panic!("kuna: unstructured goto to label_1007929a8");
            }
          }
          v15._0_16_ = v84._0_16_;
          if v84._8_8_ <= v48 {
            /* kuna: unstructured goto to label_1007938b8 */ panic!("kuna: unstructured goto to label_1007938b8");
          }
          v15._0_16_ = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v84._0_8_ + v48 * 0x20);
          v68 = SUB168(v15._0_16_,8);
          if SUB168(v15._0_16_,0) == 1 {
            /* kuna: unstructured goto to label_1007932bc */ panic!("kuna: unstructured goto to label_1007932bc");
          }
          v179 = 0x10776b8;
          v29 = 0x50;
          v182 = 0;
          v181._0_6_ = 0;
          v180 = 0x10;
          if v35._8_8_ == 0 {
// label_100793228:
            v195 = ((&mut v29 as u64) >> 0x20) as u32;
            v27 = &mut v29 as u32;
            v197 = 0x1012355;
            v196 = 0xc4;
            v50 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v27);
// label_10079324c:
            *a0 = 10;
            *(&mut a0[2] as *mut u64) = v50;
            /* kuna: unstructured goto to label_100793738 */ panic!("kuna: unstructured goto to label_100793738");
          }
          v48 = 0;
          v44 = v35._8_8_ * 0x18;
          v63 = (v35._0_8_ + 0x20) as *mut i64;
          while  {
            (*v63 != 0x10 || (*(v63[-1] as *mut i64) != 0x656e696c656d6974 || (v63[-1] as *mut i64)[1] != 0x6e6f69737265765f))
          } {
            v48 += 1;
            v63 = &mut v63[3];
            v44 -= 0x18;
            if v44 == 0 {
              /* kuna: unstructured goto to label_100793228 */ panic!("kuna: unstructured goto to label_100793228");
            }
          }
          v15._0_16_ = v84._0_16_;
          if v84._8_8_ <= v48 {
            /* kuna: unstructured goto to label_1007938b8 */ panic!("kuna: unstructured goto to label_1007938b8");
          }
          __RNvXsr_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_12FromSqlValue14from_sql_value(&mut v26,v84._0_8_ + v48 * 0x20);
          v44 = CONCAT44(v92,v26);
          v50 = CONCAT44(v93,v39);
          if v44 == -1 {
            /* kuna: unstructured goto to label_10079324c */ panic!("kuna: unstructured goto to label_10079324c");
          }
          v12 = CONCAT44(v95,v94);
          v179 = 0x10777e3;
          v29 = 0x41;
          v182 = 0;
          v181._0_6_ = 0;
          v180 = 0xe;
          if v35._8_8_ == 0 {
// label_100793260:
            v195 = ((&mut v29 as u64) >> 0x20) as u32;
            v27 = &mut v29 as u32;
            v197 = 0x1012355;
            v196 = 0xc4;
            v51 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v27);
// label_100793284:
            *a0 = 10;
            *(&mut a0[2] as *mut u64) = v51;
// label_100793724:
            if v44 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v44,1);
            }
            /* kuna: unstructured goto to label_100793738 */ panic!("kuna: unstructured goto to label_100793738");
          }
          v48 = 0;
          v60 = v35._8_8_ * 0x18;
          v63 = (v35._0_8_ + 0x20) as *mut i64;
          while  {
            (*v63 != 0xe || (*(v63[-1] as *mut i64) != 0x765f66666f747563 || *((v63[-1] + 6) as *mut i64) != 0x6e6f69737265765f))
          } {
            v48 += 1;
            v63 = &mut v63[3];
            v60 -= 0x18;
            if v60 == 0 {
              /* kuna: unstructured goto to label_100793260 */ panic!("kuna: unstructured goto to label_100793260");
            }
          }
          v15._0_16_ = v84._0_16_;
          if v84._8_8_ <= v48 {
            /* kuna: unstructured goto to label_1007938b8 */ panic!("kuna: unstructured goto to label_1007938b8");
          }
          __RNvXsr_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_12FromSqlValue14from_sql_value(&mut v26,v84._0_8_ + v48 * 0x20);
          v60 = CONCAT44(v92,v26);
          v51 = CONCAT44(v93,v39);
          if v60 == -1 {
            /* kuna: unstructured goto to label_100793284 */ panic!("kuna: unstructured goto to label_100793284");
          }
          v49 = CONCAT44(v95,v94);
          v195 = 1;
          v27 = 0x77703ba;
          v197 = 0;
          v196 = 0xf;
          if v35._8_8_ == 0 {
// label_100793000:
            v92 = ((&mut v27 as u64) >> 0x20) as u32;
            v26 = &mut v27 as u32;
            v93 = 1;
            v39 = 0x12355c4;
            v61 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v26);
// label_1007932f8:
            *a0 = 10;
            *(&mut a0[2] as *mut i64) = v61;
            /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
          }
          v48 = 0;
          v61 = v35._8_8_ * 0x18;
          v63 = (v35._0_8_ + 0x20) as *mut i64;
          while  {
            (*v63 != 0xf || (*(v63[-1] as *mut i64) != 0x695f6e696769726f || *((v63[-1] + 7) as *mut i64) != 0x6e776f6e6b5f7369))
          } {
            v48 += 1;
            v63 = &mut v63[3];
            v61 -= 0x18;
            if v61 == 0 {
              /* kuna: unstructured goto to label_100793000 */ panic!("kuna: unstructured goto to label_100793000");
            }
          }
          v15._0_16_ = v84._0_16_;
          if v84._8_8_ <= v48 {
            /* kuna: unstructured goto to label_1007938b8 */ panic!("kuna: unstructured goto to label_1007938b8");
          }
          v15._0_16_ = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v84._0_8_ + v48 * 0x20);
          v61 = SUB168(v15._0_16_,8);
          if SUB168(v15._0_16_,0) == 1 {
            /* kuna: unstructured goto to label_1007932f8 */ panic!("kuna: unstructured goto to label_1007932f8");
          }
          if v61 == 0 {
            v74 = 2;
            /* kuna: unstructured goto to label_100792ba0 */ panic!("kuna: unstructured goto to label_100792ba0");
          }
          v195 = 1;
          v27 = 0x77703c9;
          v197 = 0;
          v196 = 0xc;
          if v35._8_8_ == 0 {
// label_1007932d0:
            v92 = ((&mut v27 as u64) >> 0x20) as u32;
            v26 = &mut v27 as u32;
            v93 = 1;
            v39 = 0x12355c4;
            v61 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v26);
            /* kuna: unstructured goto to label_1007932f8 */ panic!("kuna: unstructured goto to label_1007932f8");
          }
          v48 = 0;
          v63 = (v35._0_8_ + 0x20) as *mut i64;
          v61 = v35._8_8_ * 0x18;
          while  {
            (*v63 != 0xc || (*(v63[-1] as *mut i64) != 0x615f6e696769726f || *(&mut (v63[-1] as *mut i64)[1] as *mut i32) != 0x726f7463))
          } {
            v48 += 1;
            v63 = &mut v63[3];
            v61 -= 0x18;
            if v61 == 0 {
              /* kuna: unstructured goto to label_1007932d0 */ panic!("kuna: unstructured goto to label_1007932d0");
            }
          }
          v15._0_16_ = v84._0_16_;
          if v84._8_8_ <= v48 {
            /* kuna: unstructured goto to label_1007938b8 */ panic!("kuna: unstructured goto to label_1007938b8");
          }
          v67 = *((v84._0_8_ + v48 * 0x20) as *mut i64);
          if v67 != 0 {
            v15._0_16_ = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v84._0_8_ + v48 * 0x20);
            v61 = SUB168(v15._0_16_,8);
            if SUB168(v15._0_16_,0) & 1 != 0 {
              /* kuna: unstructured goto to label_1007932f8 */ panic!("kuna: unstructured goto to label_1007932f8");
            }
            if v35._8_8_ != 0 {
              v55 = v35._0_8_ + 0x10;
              v62 = v55 + v35._8_8_ * 0x18;
              v70 = v61;
              /* kuna: unstructured goto to label_100792a1c */ panic!("kuna: unstructured goto to label_100792a1c");
            }
// label_10079330c:
            v197 = 0;
            v196 = 0x10;
            v195 = 1;
            v27 = 0x776b870;
            v92 = ((&mut v27 as u64) >> 0x20) as u32;
            v26 = &mut v27 as u32;
            v93 = 1;
            v39 = 0x12355c4;
            v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&mut v26);
// label_100793334:
            *a0 = 10;
            *(&mut a0[2] as *mut u64) = v69;
// label_10079370c:
            if v60 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v60,1);
            }
            /* kuna: unstructured goto to label_100793724 */ panic!("kuna: unstructured goto to label_100793724");
          }
          v55 = v35._0_8_ + 0x10;
          v62 = v55 + v35._8_8_ * 0x18;
// label_100792a1c:
          v197 = 0;
          v196 = 0x10;
          v195 = 1;
          v27 = 0x776b870;
          v48 = 0;
          while  {
            (*((v55 + 0x10) as *mut i64) != 0x10 || (**((v55 + 8) as *mut *mut i64) != 0x745f6e696769726f || (*((v55 + 8) as *mut *mut i64))[1] != 0x706d617473656d69))
          } {
            v55 += 0x18;
            v48 += 1;
            if v55 == v62 {
              /* kuna: unstructured goto to label_10079330c */ panic!("kuna: unstructured goto to label_10079330c");
            }
          }
          v15._0_16_ = v84._0_16_;
          if v84._8_8_ <= v48 {
            /* kuna: unstructured goto to label_1007938b8 */ panic!("kuna: unstructured goto to label_1007938b8");
          }
          v61 = *((v84._0_8_ + v48 * 0x20) as *mut i64);
          if v61 != 0 {
            v15._0_16_ = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v84._0_8_ + v48 * 0x20);
            v69 = SUB168(v15._0_16_,8);
            if SUB168(v15._0_16_,0) & 1 != 0 {
              /* kuna: unstructured goto to label_100793334 */ panic!("kuna: unstructured goto to label_100793334");
            }
          }
          v15._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v26,&mut v32,0x1077703d5 as *mut u8,0xe);
          v62 = SUB168(v15._0_16_,8);
          v55 = CONCAT44(v92,v26);
          v53 = CONCAT44(v93,v39);
          if v55 == -2 {
            *a0 = 10;
            *(&mut a0[2] as *mut u64) = v53;
            /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
          }
          if v67 != 0 {
            v62 = v70;
            if v61 == 0 || v55 == -1 {
              /* kuna: unstructured goto to label_1007935a0 */ panic!("kuna: unstructured goto to label_1007935a0");
            }
            v13 = CONCAT44(v95,v94);
            __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&mut v26,&mut v42[2],v70,v69);
            v29 = (v94 >> 8) as u8;
            v180 = (v96 >> 8) as u8;
            if v26 != 0xffffffff { // branch-flip
              v183 = v98;
              v179 = (CONCAT17(v96 as u8,CONCAT43(v95,v94._1_3_)) >> 8) as [u8; 7];
              v182 = v43;
              v181._0_6_ = SUB76(CONCAT43(v97,v96._1_3_) >> 8,0);
              *(&mut a0[10] as *mut u64) = CONCAT71(v100,v99);
              *(&mut a0[0xc] as *mut u64) = CONCAT71(v102,v101);
              *(&mut a0[0xe] as *mut u64) = CONCAT71(v104,v103);
              *(&mut a0[0x10] as *mut u64) = v105;
              *(&mut a0[2] as *mut u64) = CONCAT44(v93,v39);
              *(&mut a0[4] as *mut u8) = v94 as u8;
              v19._1_7_ = v179;
              v19[0] = v29;
              v19[8] = v180;
              v19._9_6_ = v181._0_6_;
              v19[0xf] = v43;
              *((a0 as i64 + 0x11) as *mut [u8; 16]) = v19._0_16_;
              *(&mut a0[8] as *mut u64) = CONCAT71(v98,v43);
              *a0 = v26;
              a0[1] = v92;
            }
            else {
              v71 = CONCAT44(v93,v39);
              v74 = v94 & 0xff;
              v181._2_4_ = v97;
              v181._0_2_ = (v96 >> 0x10) as i16;
              v179 = CONCAT16(v96 as u8,(CONCAT43(v95,v94._1_3_) >> 8) as [u8; 6]);
              v183 = v98;
              v182 = v43;
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&mut v26,&mut v42[2],v53,v13);
              v196 = v96 as u8;
              if v26 == 0xffffffff {
                v85 = CONCAT44(v95,v94);
                v86 = CONCAT44(v97,v96);
                v195 = v95;
                v27 = v94;
                v197 = ((v86 as u64) >> 8) as [u8; 7];
                v87 = CONCAT71(v98,v43);
                v72 = CONCAT44(v93,v39);
                v73 = CONCAT71(v100,v99);
                v88 = CONCAT71(v179,v29);
                v89 = CONCAT61(v181._0_6_,v180);
                v91 = v183;
                v90 = v182;
                if v55 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v55,1);
                }
                /* kuna: unstructured goto to label_100792ba0 */ panic!("kuna: unstructured goto to label_100792ba0");
              }
              v15._4_4_ = v95;
              v15._0_4_ = v94;
              v15._8_4_ = v96;
              v15._12_4_ = v97;
              v197 = SUB167(v15._0_16_,9);
              v195 = v95;
              v27 = v94;
              v198 = ((v98 as [u8; 7]) >> 0x18) as u32;
              v41 = CONCAT71(v98,v43) as u32;
              *(&mut a0[0xc] as *mut u64) = CONCAT71(v102,v101);
              *(&mut a0[0xe] as *mut u64) = CONCAT71(v104,v103);
              *(&mut a0[0x10] as *mut u64) = v105;
              *(&mut a0[2] as *mut u64) = CONCAT44(v93,v39);
              *(&mut a0[4] as *mut [u8; 16]) = v15._0_16_;
              *(&mut a0[8] as *mut u64) = CONCAT71(v98,v43);
              *(&mut a0[10] as *mut u64) = CONCAT71(v100,v99);
              *a0 = v26;
              a0[1] = v92;
            }
            if v55 == 0 {
              /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
            }
// label_1007936fc:
            v68 = 1;
// label_100793708:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v55,v68);
            /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
          }
          if v61 != 0 || v55 != -1 {
// label_1007935a0:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(SUB168(v15._0_16_,0),v62);
            v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2d,1) as *mut u8;
            if v52 != core::ptr::null_mut__ {
              *(v52 as *mut u64) = s_10776f5c9._3733_8_;
              *(&mut v52[8] as *mut u64) = s_10776f5c9._3741_8_;
              *(&mut v52[0x10] as *mut u64) = s_10776f5c9._3749_8_;
              *(&mut v52[0x18] as *mut u64) = CONCAT35(s_10776f5c9._3762_3_,s_10776f5c9._3757_5_);
              v3[3] = s_10776f5c9[0xeb5];
              v3[4] = s_10776f5c9[0xeb6];
              v3[5] = s_10776f5c9[0xeb7];
              v3[6] = s_10776f5c9[0xeb8];
              v3[7] = s_10776f5c9[0xeb9];
              v3[8] = s_10776f5c9[0xeba];
              v3[9] = s_10776f5c9[0xebb];
              v3[10] = s_10776f5c9[0xebc];
              v3[0xb] = s_10776f5c9[0xebd];
              v3[0xc] = s_10776f5c9[0xebe];
              v3[0xd] = s_10776f5c9[0xebf];
              v3[0xe] = s_10776f5c9[0xec0];
              v3[0xf] = s_10776f5c9[0xec1];
              v3[0] = s_10776f5c9[0xeb2];
              v3[1] = s_10776f5c9[0xeb3];
              v3[2] = s_10776f5c9[0xeb4];
              *(&mut v52[0x1d] as *mut [u8; 16]) = v3._0_16_;
              *a0 = 2;
              a0[2] = 0x2d;
              a0[3] = 0;
              *(&mut a0[4] as *mut *mut u8) = v52;
              a0[6] = 0x2d;
              a0[7] = 0;
              if v55 <= 0 {
                /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
              }
              /* kuna: unstructured goto to label_1007936fc */ panic!("kuna: unstructured goto to label_1007936fc");
            }
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2d);
          }
          v74 = 2;
// label_100792ba0:
          __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&mut v27,&mut v42[2],SUB168(v19._0_16_,8),v68);
          if v27 != 0xffffffff {
            v20[4] = v196;
            v20._0_4_ = v195;
            v20._5_7_ = v197;
            v20._12_4_ = v41;
            v143 = v41;
            v142 = CONCAT71(v197,v196);
            v141 = v195;
            v145 = v199;
            v144 = v198;
            v147 = v201;
            *(&mut a0[10] as *mut u64) = CONCAT71(v203,v202);
            *(&mut a0[0xc] as *mut u64) = CONCAT71(v205,v204);
            *(&mut a0[0xe] as *mut u64) = CONCAT71(v207,v206);
            *(&mut a0[0x10] as *mut u64) = v208;
            *(&mut a0[1] as *mut [u8; 16]) = v20._0_16_;
            *(&mut a0[5] as *mut u64) = CONCAT44(v199,v198);
            *(&mut a0[7] as *mut u64) = CONCAT44(v28,v200);
            a0[9] = v201;
// label_10079343c:
            *a0 = v27;
// label_100793440:
            if (v74 == 2 || (v73 <= 1)) {
              /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
            }
            v53 = v72;
// label_100793528:
            v55 = v73 << 5;
            v68 = 8;
            /* kuna: unstructured goto to label_100793708 */ panic!("kuna: unstructured goto to label_100793708");
          }
          v142 = CONCAT71(v197,v196);
          v144 = v198;
          v143 = v41;
          v147 = v201;
          v146 = CONCAT44(v28,v200);
          v145 = v199;
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&mut v27,&mut v42[2],v50,v12);
          if v27 != 0xffffffff {
            v22._4_4_ = v198;
            v22._0_4_ = v41;
            v22._8_4_ = v199;
            v22._12_4_ = v200;
            *(&mut a0[0xc] as *mut u64) = CONCAT71(v205,v204);
            *(&mut a0[0xe] as *mut u64) = CONCAT71(v207,v206);
            *(&mut a0[0x10] as *mut u64) = v208;
            *(&mut a0[2] as *mut u64) = CONCAT71(v197,v196);
            *(&mut a0[4] as *mut [u8; 16]) = v22._0_16_;
            *(&mut a0[8] as *mut u64) = CONCAT44(v201,v28);
            *(&mut a0[10] as *mut u64) = CONCAT71(v203,v202);
            a0[1] = v195;
            /* kuna: unstructured goto to label_10079343c */ panic!("kuna: unstructured goto to label_10079343c");
          }
          v21._4_4_ = v198;
          v21._0_4_ = v41;
          v21._8_4_ = v199;
          v21._12_4_ = v200;
          v148 = CONCAT44(v201,v28);
          v53 = CONCAT71(v197,v196);
          v48 = CONCAT71(v203,v202);
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&mut v27,&mut v42[2],v51,v49);
          if v27 != 0xffffffff {
            v23._4_4_ = v198;
            v23._0_4_ = v41;
            v23._8_4_ = v199;
            v23._12_4_ = v200;
            v24._1_7_ = v205;
            v24[0] = v204;
            v24[8] = v206;
            v24._9_7_ = v207;
            *(&mut a0[0xc] as *mut [u8; 16]) = v24._0_16_;
            *(&mut a0[0x10] as *mut u64) = v208;
            *(&mut a0[2] as *mut u64) = CONCAT71(v197,v196);
            *(&mut a0[4] as *mut [u8; 16]) = v23._0_16_;
            *(&mut a0[8] as *mut u64) = CONCAT44(v201,v28);
            *(&mut a0[10] as *mut u64) = CONCAT71(v203,v202);
            *a0 = v27;
            a0[1] = v195;
            if 2 <= v48 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v48 << 5,8);
            }
            /* kuna: unstructured goto to label_100793440 */ panic!("kuna: unstructured goto to label_100793440");
          }
          v149._4_4_ = v198;
          v149._0_4_ = v41;
          v149._12_4_ = v200;
          v149._8_4_ = v199;
          v150 = CONCAT44(v201,v28);
          v68 = CONCAT71(v197,v196);
          v46 = CONCAT71(v203,v202);
          v152 = v88;
          v153 = v89;
          v155 = v91;
          v154 = v90;
          v6._8_8_ = v86;
          v6._0_8_ = v85;
          v151 = v87;
          __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs8hsSsqM5tuH_9delta_app(&mut v27,&mut v32,0x107770439 as *mut u8,0xd);
          v61 = CONCAT44(v195,v27);
          v12 = CONCAT71(v197,v196);
          if v61 == -2 {
            *a0 = 10;
            *(&mut a0[2] as *mut u64) = v12;
            if (v74 != 2 && (2 <= v73)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v73 << 5,8);
            }
// label_100793630:
            if 2 <= v46 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v46 << 5,8);
            }
            if v48 <= 1 {
              /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
            }
            v73 = v48;
            /* kuna: unstructured goto to label_100793528 */ panic!("kuna: unstructured goto to label_100793528");
          }
          if v61 != -1 { // branch-flip
            v29 = 0;
            v33[0] = v12;
            __RINvXs21_NtCs3D23YHuNlAj_7deltadb7historyNtB7_20TimelineForkMetadataNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECs8hsSsqM5tuH_9delta_app(&mut v27,v33,&mut v29);
            v1 = v196;
            v49 = CONCAT44(v195,v27);
            if v196 != 0x2 { // branch-flip
              v25._7_8_ = v208;
              v25._0_7_ = v207;
              v25[0xf] = v209;
              v183 = CONCAT43(v200,v199._1_3_);
              v179 = (CONCAT17(v41 as u8,v197) >> 8) as [u8; 7];
              v29 = v197 as u8;
              v181._0_6_ = SUB76(CONCAT43(v198,v41._1_3_) >> 8,0);
              v180 = (v41 >> 8) as u8;
              v186 = (CONCAT17(v202,CONCAT43(v201,v28._1_3_)) >> 8) as [u8; 7];
              v185 = ((v28 as u32) >> 8) as u8;
              v187 = CONCAT17(v204,v203);
              v188 = CONCAT17(v206,v205);
              v182 = v199 as u8;
              v184 = v28 as u8;
              v189 = v210;
              v190 = v211;
              v191 = v212;
              v192 = v213;
              v193 = v214;
              v194 = v215;
            }
            else {
              v36 = 0x10776755a;
              v216 = 0x26;
              v179 = ((&mut v36 as u64) >> 8) as [u8; 7];
              v29 = SUB81(&mut v36,0);
              v182 = 0;
              v181._0_6_ = 0x1012357;
              v180 = 0xb0;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v37,0x1093579e7,&mut v29);
              v179 = 0xffffffffffffff;
              v29 = 0xff;
              v217 = v49;
              v49 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs8hsSsqM5tuH_9delta_app(v37,&mut v29);
            }
            if v61 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v61,1);
            }
            v173 = v189;
            v174 = v190;
            v175 = v191;
            v176 = v192;
            v178 = v194;
            v177 = v193;
            v30 = CONCAT71(v179,v29) as *mut u8;
            v169 = CONCAT17(v182,CONCAT61(v181._0_6_,v180)) as *mut *const ();
            v170 = CONCAT17(v184,v183);
            v171 = CONCAT71(v186,v185);
            v172._0_16_ = v25._0_16_;
            if v1 == 0x2 {
              *a0 = 10;
              *(&mut a0[2] as *mut u64) = v49;
              if (v74 != 2 && (2 <= v73)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v73 << 5,8);
              }
              /* kuna: unstructured goto to label_100793630 */ panic!("kuna: unstructured goto to label_100793630");
            }
            v163 = v189;
            v164 = v190;
            v165 = v191;
            v166 = v192;
            v168 = v194;
            v167 = v193;
            v172._0_8_ = SUB168(v25._0_16_,0);
            v172._8_8_ = SUB168(v25._0_16_,8);
            v159 = v187;
            v160 = v188;
            v161 = v172._0_8_;
            v162 = v172._8_8_;
            v40 = v30;
            v156 = v169;
            v157 = v170;
            v158 = v171;
            v110 = v1;
          }
          else {
            v110 = 0x2;
            v49 = v54;
          }
          v121 = ((v161 as u64) >> 0x38) as u8;
          v120 = v161 as [u8; 7];
          v123 = ((v162 as u64) >> 0x38) as u8;
          v122 = v162 as [u8; 7];
          v124 = v163;
          v125 = v164;
          v127 = ((v165 as u64) >> 0x38) as u8;
          v126 = v165 as [u8; 7];
          v128 = v166;
          v17._8_8_ = v158;
          v17._0_8_ = v157;
          v111 = v40;
          v112 = v156;
          v130 = v168;
          v129 = v167;
          v115 = ((v158 as u64) >> 0x38) as u8;
          v114 = SUB168(v17._0_16_,7);
          v113 = v157 as [u8; 7];
          v117 = ((v159 as u64) >> 0x38) as u8;
          v116 = v159 as [u8; 7];
          v119 = ((v160 as u64) >> 0x38) as u8;
          v118 = v160 as [u8; 7];
          v92 = ((v142 as u64) >> 0x20) as u32;
          v26 = v142 as u32;
          v93 = v144;
          v39 = v143;
          v97 = v147;
          v96 = ((v146 as u64) >> 0x20) as u32;
          v95 = v146 as u32;
          v94 = v145;
          v132 = v21._0_8_;
          v133 = v21._8_8_;
          v134 = v148;
          v137 = v149._0_8_;
          v138 = v149._8_8_;
          v139 = v150;
          v98 = ((v71 as u64) >> 8) as [u8; 7];
          v43 = v71 as u8;
          v104 = v155;
          v101 = ((v152 as u64) >> 0x38) as u8;
          v100 = v152 as [u8; 7];
          v103 = v154;
          v102 = v153;
          v107 = v151;
          v106._0_16_ = v6._0_16_;
          v105 = v72;
          v108 = v73;
          v99 = v74 as u8;
          v109 = v49;
          v131 = v53;
          v135 = v48;
          v136 = v68;
          v140 = v46;
          v61 = __RINvXsd_NtCs3D23YHuNlAj_7deltadb19history_replicationNtB6_24ReplicatedTimelineUpdateNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(&mut v26,&mut v34);
          if v61 != 0 {
            *a0 = 10;
            *(&mut a0[2] as *mut i64) = v61;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb19history_replication24ReplicatedTimelineUpdateECs8hsSsqM5tuH_9delta_app(&mut v26);
            /* kuna: unstructured goto to label_10079370c */ panic!("kuna: unstructured goto to label_10079370c");
          }
          if 2 <= v135 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,v135 << 5,8);
          }
          if 2 <= v140 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v140 << 5,8);
          }
          if v99 != 0x2 {
            if 2 <= v108 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,v108 << 5,8);
            }
          }
          if v110 != 0x2 {
            if 2 <= CONCAT71(v128,v127) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v122,v121),CONCAT71(v128,v127) << 5,8);
            }
            (**((v114 + 0x20) as *mut *mut *const ()))(CONCAT71(v120,v119),CONCAT71(v116,v115),CONCAT71(v118,v117));
          }
          if v60 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v60,1);
          }
          if v44 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v44,1);
          }
          v44 = *(v35._0_8_ as *mut i64);
          *(v35._0_8_ as *mut i64) = v44 + -1;
          if v44 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v35);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v32);
          if v32 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84._0_8_,v32 << 5,8);
          }
          if !(v59 != v58) {
            break;
          }
        }
      }
      else {
// label_100793358:
        if v58 as i64 - v59 as i64 != 0 {
          v57 = (v58 as i64 - v59 as i64) as u64 / 0x28;
          loop {
            v58 = v59[3] as *mut i64;
            v44 = *v58 + -1;
            *v58 = v44;
            if v44 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v59[3]);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v59);
            if *v59 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59[1],*v59 << 5,8);
            }
            v59 = &mut v59[5];
            v57 -= 1;
            if !(v57 != 0) {
              break;
            }
          }
        }
      }
      if v77 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v77 * 0x28,8);
      }
      v5._8_8_ = v79;
      v5._0_8_ = v34;
      *(&mut a0[4] as *mut [u8; 16]) = v5._0_16_;
      *(&mut a0[8] as *mut u64) = v80;
      *(&mut a0[2] as *mut [u8; 8]) = v65;
      *a0 = 0xffffffff;
// label_10079380c:
      v44 = *v38[0];
      *v38[0] = v44 + -1;
      if v44 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v38);
      }
      /* kuna: unstructured goto to label_10079382c */ panic!("kuna: unstructured goto to label_10079382c");
    }
    *a0 = 10;
    *(&mut a0[2] as *mut u64) = v79;
    v44 = *v38[0];
    *v38[0] = v44 + -1;
    if v44 + -1 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v38);
    }
    if v14._0_8_ != 0 {
      v59 = v78;
      v65 = v14._0_8_;
      loop {
        v58 = v59[3] as *mut i64;
        v44 = *v58 + -1;
        *v58 = v44;
        if v44 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v59[3]);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v59);
        if *v59 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59[1],*v59 << 5,8);
        }
        v59 = &mut v59[5];
        v65 = (v65 as i64 + -1) as i64;
        if !(v65 != 0) {
          break;
        }
      }
    }
    if v77 == 0 {
      /* kuna: unstructured goto to label_10079382c */ panic!("kuna: unstructured goto to label_10079382c");
    }
    v44 = v77 * 0x28;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v44,8);
// label_10079382c:
  v44 = *v42;
  *v42 = v44 + -1;
  LORelease();
  if v44 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&mut v42);
  return;
}
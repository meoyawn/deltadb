// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10507b32c; symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6locate

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6locate(mut a0: *mut [u8; 16], mut a1: i64, mut a2: *mut (), mut a3: u64, mut a4: *mut i64, mut a5: *mut i64, mut a6: u32) // return-dupe
{
  let mut v1: i64; // x8
  let mut v2: bool; // tmpzr | w8 | zr
  let mut v3: *mut i64; // stack - 0x6b90 | stack - 0x6ba8 | stack - 0xa4a0 | stack - 0xa4c8 | stack - 0xa568 | x10 | x19 | x20 | x22 | x9
  let mut v4: [u8; 16]; // q1 | stack - 0x65f8 | w19 | w8
  let mut v5: [u8; 16]; // q0 | stack - 0x65e8 | stack - 0x6d48 | stack - 0x6d50
  let mut v6: [u8; 16]; // q1 | stack - 0x6d28 | stack - 0x6d30 | stack - 0xa450
  let mut v7: [u8; 16]; // q2 | stack - 0x6658 | stack - 0x6cc8 | stack - 0x6cd0
  let mut v8: [u8; 16]; // q1 | stack - 0x6a40 | stack - 0x6b08 | stack - 0x6b0d | stack - 0x6b0e | stack - 0x6b10 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0x6a30 | stack - 0x6af8 | stack - 0x6b00 | x8
  let mut v10: [u8; 16]; // d1 | d3 | q0 | q1 | q3 | stack - 0x64b4 | stack - 0x64b8 | stack - 0x64c0 | stack - 0x6ae0 | stack - 0x6ca8 | stack - 0x6cb0
  let mut v11: [u8; 16]; // q4 | x1:x0
  let mut v12: [u8; 16]; // d0 | q0 | q1 | stack - 0x6468 | stack - 0x6470 | stack - 0xa418 | stack - 0xa420
  let mut v13: [u8; 16]; // d2 | q2 | stack - 0x6458 | stack - 0x6460 | stack - 0xa408 | stack - 0xa410
  let mut v14: *mut (); // stack - 0x7160 | stack - 0xa508 | x2 | x20
  let mut v15: [u8; 5]; // stack - 0x6b0d
  let mut v16: [u8; 112]; // stack - 0xa680
  let mut v17: [u64; 16]; // stack - 0x6f60
  let mut v18: u8; // stack - 0x68b0 | w8
  let mut v19: [u8; 8]; // stack - 0x6598 | w8
  let mut v20: [i64; 2]; // stack - 0x684f
  let mut v21: [u64; 16]; // stack - 0x3098
  let mut v22: u16; // stack - 0x3013
  let mut v23: [u8; 44]; // stack - 0x67d0
  let mut v24: *mut i64; // d0 | d1 | d4 | stack - 0x32b0 | stack - 0x64d0 | stack - 0x6c70 | stack - 0xa4d0 | stack - 0xa4f0 | w8 | w9 | x19 | x8 | x9
  let mut v25: *mut i64; // d0 | d2 | d4 | stack - 0x3120 | stack - 0x32b0 | stack - 0x64d0 | stack - 0x6d60 | stack - 0x7158 | stack - 0xa480 | stack - 0xa488 | x19 | x22 | x5 | x8 | x9
  let mut v26: u64; // d0 | d1 | stack - 0xa380 | x8 | x9
  let mut v27: i64; // stack - 0xa3d0 | stack - 0xa500 | x8 | x9
  let mut v28: *mut i64; // stack - 0x7158 | stack - 0xa488 | x10 | x19 | x22 | x23 | x5
  let mut v29: u64; // stack - 0xa3c8 | x20 | x8
  let mut v30: *mut i64; // stack - 0x6be8 | stack - 0xa4d8 | x10
  let mut v31: u16; // stack - 0x6b10 | stack - 0xa3fb | w8 | w9
  let mut v32: [u8; 8]; // stack - 0x6f68
  let mut v33: *mut i64; // d0 | d1 | stack - 0x32b0 | stack - 0x6ad0 | stack - 0x6ca0
  let mut v34: [u8; 16]; // q1 | stack - 0x3120
  let mut v35: i64; // stack - 0x6d78 | x8
  let mut v36: [u8; 72]; // stack - 0x68a8
  let mut v37: *mut i64; // stack - 0x6788 | stack - 0xa4f0 | x19 | x8
  let mut v38: *mut i64; // d0 | d2 | stack - 0x6d60 | stack - 0xa480
  let mut v39: [u8; 16]; // q0 | ram 0x1098a9780 | stack - 0xa3f0 | x19 | x23 | x24 | x9
  let mut v40: *mut i64; // stack - 0xa3a0 | x8
  let mut v41: [u8; 16]; // q0 | stack - 0x6d70 | stack - 0x6d78 | stack - 0xa3c0 | x22 | x26 | x28 | x8
  let mut v42: bool; // tmpzr | w8 | zr
  let mut v43: u32; // w0 | w22 | w8
  let mut v44: *mut i64; // stack - 0x32a8 | stack - 0x6b90 | stack - 0xa4a0 | stack - 0xa4c8 | stack - 0xa568 | x10 | x19 | x20 | x22 | x8 | x9
  let mut v45: *mut i64; // stack - 0x32b0 | stack - 0x7158 | stack - 0xa488 | stack - 0xa4a0 | stack - 0xa4c8 | stack - 0xa4d0 | stack - 0xa4f0 | x1 | x19 | x22 | x23 | x5 | x8 | x9
  let mut v46: u8; // b8 | d8 | h8 | s8 | w20 | w9
  let mut v47: u8; // b8 | d8 | h8 | h9 | s8 | w22 | w9
  let mut v48: u64; // stack - 0x6bd8 | stack - 0xa598 | x19 | x20 | x26 | x28 | x8 | x9
  let mut v49: u64; // d0 | stack - 0x6bb8 | stack - 0xa498 | stack - 0xa5a8 | x19 | x20 | x22 | x24 | x25 | x27 | x8 | x9
  let mut v50: u64; // stack - 0xa5f8 | x10 | x20 | x9
  let mut v51: *mut u64; // x9
  let mut v52: u64; // d0 | stack - 0x6f88 | stack - 0xa3c8 | stack - 0xa5f8 | x0 | x10 | x19 | x20 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8
  let mut v53: *mut u64; // stack - 0x6d90 | x20 | x26
  let mut v54: u32; // stack - 0x3230 | w22
  let mut v55: *mut u64; // x22
  let mut v56: *mut *mut i64; // x24
  let mut v57: u64; // x19 | x24 | x8
  let mut v58: i64; // stack - 0x6b88 | stack - 0xa490 | stack - 0xa510 | stack - 0xa5a0 | x10 | x20 | x23 | x26 | x27 | x28 | x8
  let mut v59: i64; // stack - 0x6b88 | stack - 0x6ba0 | stack - 0xa490 | stack - 0xa4b8 | x0 | x23 | x24 | x26 | x27 | x9
  let mut v60: i64; // x27
  let mut v61: i64; // d0 | d9 | stack - 0x6b10 | stack - 0x6b88 | stack - 0x6d68 | stack - 0xa3b8 | stack - 0xa3d0 | stack - 0xa490 | stack - 0xa4a8 | stack - 0xa4b8 | stack - 0xa4e8 | stack - 0xa510 | x0 | x1 | x11 | x19 | x21 | x22 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v62: u64; // d9 | stack - 0xa3b8 | stack - 0xa3f0 | x19 | x22 | x24 | x26 | x28
  let mut v63: u64; // d9
  let mut v64: u64; // d9 | stack - 0xa3e8 | x23
  let mut v65: u8; // h9 | stack - 0x65f8 | w19 | w20 | w8
  let mut v66: u8; // h9 | s9
  let mut v67: u8; // s9
  let mut v68: u8; // s9
  let mut v69: u8; // s9
  let mut v70: u8; // d9 | s9
  let mut v71: u8; // d9
  let mut v72: u8; // d9
  let mut v73: u8; // d9
  let mut v74: u8; // d9
  let mut v75: u8; // d9
  let mut v76: u8; // d9
  let mut v77: u8; // d9
  let mut v78: *mut i64; // stack - 0xa610 | x11 | x13 | x8
  let mut v79: *mut i64; // stack - 0xa608 | x11 | x12 | x9
  let mut v80: *mut [u8; 16]; // stack - 0xa600 | x0 | x9
  let mut v81: u64; // stack - 0xa5f8 | x10 | x20
  let mut v82: u64; // stack - 0xa5f0 | x10 | x9
  let mut v83: *mut u8; // stack - 0xa5e8 | x8
  let mut v84: u32; // stack - 0xa5dc | w6 | w9
  let mut v85: *mut i64; // stack - 0xa5d8 | x4 | x8
  let mut v86: *mut u64; // stack - 0xa5d0 | x8 | x9
  let mut v87: i64; // stack - 0xa5c8 | x8
  let mut v88: *mut u8; // stack - 0xa5c0 | x10 | x11
  let mut v89: u64; // stack - 0xa5b8 | x3
  let mut v90: *mut i64; // stack - 0x7158 | stack - 0xa488 | stack - 0xa5b0 | x1 | x19 | x22 | x5 | x8 | x9
  let mut v91: u64; // stack - 0xa5a8 | x10 | x8
  let mut v92: i64; // stack - 0xa5a0 | x10 | x27 | x8
  let mut v93: u64; // stack - 0xa598 | x19 | x9
  let mut v94: *mut u16; // stack - 0xa590 | x8 | x9
  let mut v95: *mut u64; // stack - 0xa588 | x11
  let mut v96: i64; // stack - 0x6fa0 | stack - 0xa580 | x10 | x8
  let mut v97: *mut i64; // stack - 0xa4e0 | stack - 0xa578 | x11 | x9
  let mut v98: u64; // stack - 0xa4b0 | stack - 0xa570 | x8 | x9
  let mut v99: *mut i64; // stack - 0x6b90 | stack - 0xa4c8 | stack - 0xa568 | x10 | x19 | x20 | x22 | x8 | x9
  let mut v100: u64; // stack - 0xa4b0 | stack - 0xa560 | x8 | x9
  let mut v101: *mut i64; // stack - 0xa4d8 | stack - 0xa558 | x10 | x8 | x9
  let mut v102: *mut i64; // stack - 0xa4d8 | stack - 0xa550 | x10 | x8 | x9
  let mut v103: *mut i64; // stack - 0xa4e0 | stack - 0xa548 | x11 | x8 | x9
  let mut v104: *mut i64; // stack - 0xa4d0 | stack - 0xa540 | x10 | x19 | x9
  let mut v105: i64; // stack - 0xa538 | x8 | x9
  let mut v106: i64; // stack - 0xa530 | x8 | x9
  let mut v107: i64; // stack - 0xa528 | x10 | x11 | x9
  let mut v108: *mut i64; // stack - 0xa4d8 | stack - 0xa4e0 | stack - 0xa520 | x10 | x11 | x8 | x9
  let mut v109: u64; // stack - 0x6b98 | stack - 0xa518 | x8
  let mut v110: i64; // stack - 0x6be0 | stack - 0xa510 | x28 | x8 | x9
  let mut v111: *mut (); // stack - 0x7160 | stack - 0xa508 | x0 | x1 | x2 | x20
  let mut v112: i64; // stack - 0xa500 | x8 | x9
  let mut v113: *mut u8; // stack - 0xa4f8 | x8
  let mut v114: *mut i64; // stack - 0x32b0 | stack - 0xa4d0 | stack - 0xa4f0 | x12 | x19 | x8 | x9
  let mut v115: i64; // stack - 0xa4e8 | x1 | x19 | x20
  let mut v116: *mut i64; // stack - 0x6bc8 | stack - 0xa4e0 | x11 | x8 | x9
  let mut v117: *mut i64; // stack - 0x6be8 | stack - 0xa4d8 | x10 | x8
  let mut v118: *mut i64; // stack - 0x6bd0 | stack - 0xa4d0 | x19 | x8 | x9
  let mut v119: *mut i64; // stack - 0x6b90 | stack - 0xa4c8 | x22 | x8 | x9
  let mut v120: u64; // stack - 0x6bb0 | stack - 0xa4c0 | x1 | x8 | x9
  let mut v121: i64; // stack - 0x6ba0 | stack - 0xa4b8 | x0 | x8 | x9
  let mut v122: u64; // stack - 0x6bc0 | stack - 0xa4b0 | x10 | x8
  let mut v123: i64; // stack - 0xa4a8 | x8
  let mut v124: *mut i64; // stack - 0x6ba8 | stack - 0xa4a0 | x8 | x9
  let mut v125: u64; // stack - 0x6bb8 | stack - 0xa498 | x24 | x27
  let mut v126: i64; // stack - 0x6b88 | stack - 0xa490 | x0 | x23 | x8
  let mut v127: *mut i64; // q0 | q2 | stack - 0x6d58 | stack - 0xa478
  let mut v128: u64; // d0 | d1 | stack - 0x6d50 | stack - 0xa470
  let mut v129: u64; // q0 | q1 | stack - 0x64b8 | stack - 0x6d48 | stack - 0xa468
  let mut v130: [u8; 16]; // d0 | q0 | stack - 0x6d38 | stack - 0x6d40 | stack - 0xa460
  let mut v131: *mut i64; // d0 | d1 | stack - 0x6d20 | stack - 0xa440
  let mut v132: *mut i64; // q0 | q1 | stack - 0x6d18 | stack - 0xa438
  let mut v133: u64; // d0 | d1 | stack - 0x6d10 | stack - 0xa430
  let mut v134: u64; // q0 | q1 | stack - 0x6d08 | stack - 0xa428
  let mut v135: u64; // d0 | stack - 0x6d00 | stack - 0xa420
  let mut v136: u64; // q0 | stack - 0x6cf8 | stack - 0xa418
  let mut v137: u64; // d1 | d2 | stack - 0x6cf0 | stack - 0xa410
  let mut v138: u64; // q1 | q2 | stack - 0x6ce8 | stack - 0xa408
  let mut v139: u32; // stack - 0xa400 | w9
  let mut v140: u8; // stack - 0xa3fc | w8
  let mut v141: u16; // stack - 0xa3fb | w9
  let mut v142: u8; // stack - 0xa3f9 | w9
  let mut v143: [u8; 16]; // d0 | q0 | q1 | ram 0x1098a9790 | stack - 0xa3d8 | stack - 0xa3e0 | x8 | x9
  let mut v144: i64; // stack - 0x6d68 | stack - 0xa3b0 | x10 | x8
  let mut v145: *mut i64; // stack - 0xa398 | stack - 0xa5d8 | x4 | x8
  let mut v146: *mut *mut i64; // stack - 0xa390 | x8
  let mut v147: *mut u64; // stack - 0xa388 | x8
  let mut v148: u64; // q0 | q1 | stack - 0xa378
  let mut v149: u64; // d0 | stack - 0xa370
  let mut v150: u64; // q0 | stack - 0xa368 | w19
  let mut v151: u64; // d0 | stack - 0xa360
  let mut v152: u64; // q0 | stack - 0xa358
  let mut v153: u64; // d0 | d1 | stack - 0xa350
  let mut v154: u64; // q0 | q1 | stack - 0xa348
  let mut v155: u64; // d0 | d1 | stack - 0xa340
  let mut v156: u64; // q0 | q1 | stack - 0xa338
  let mut v157: u64; // d0 | stack - 0xa330
  let mut v158: u64; // q0 | stack - 0xa328
  let mut v159: u64; // d0 | stack - 0xa320
  let mut v160: u64; // q0 | stack - 0xa318
  let mut v161: u64; // d0 | d1 | stack - 0xa310
  let mut v162: u64; // q0 | q1 | stack - 0xa308
  let mut v163: u32; // stack - 0xa300 | w10
  let mut v164: u64; // stack - 0xa070
  let mut v165: *mut (); // stack - 0x7160 | stack - 0xa508 | x2 | x20
  let mut v166: *mut i64; // stack - 0x7158 | stack - 0xa488 | x19 | x22 | x5 | x8
  let mut v167: i64; // stack - 0x6b10 | stack - 0x6fa0 | x10 | x8
  let mut v168: i64; // stack - 0x6f98 | x10
  let mut v169: i64; // stack - 0x6f90 | x11
  let mut v170: u64; // stack - 0x6f88 | x23
  let mut v171: *mut u64; // stack - 0x6f80 | x8
  let mut v172: u64; // stack - 0x6f78
  let mut v173: u64; // stack - 0x6f70
  let mut v174: u64; // stack - 0x6ee0 | x9
  let mut v175: *mut u64; // stack - 0x6d90 | x26
  let mut v176: i64; // stack - 0x6d70 | x8
  let mut v177: i64; // stack - 0x6d68 | stack - 0xa3b0 | x22 | x8
  let mut v178: *mut i64; // d0 | d4 | stack - 0x3120 | stack - 0x32b0 | stack - 0x64d0 | stack - 0x6d60
  let mut v179: *mut i64; // q0 | q4 | stack - 0x3118 | stack - 0x32a8 | stack - 0x64c8 | stack - 0x6d58
  let mut v180: u64; // d0 | d1 | d5 | stack - 0x3110 | stack - 0x32a0 | stack - 0x64c0 | stack - 0x6d50
  let mut v181: u64; // q0 | q1 | stack - 0x3108 | stack - 0x64b8 | stack - 0x6d48
  let mut v182: i64; // d0 | d1 | d2 | d6 | stack - 0x3290 | stack - 0x64b0 | stack - 0x6d40
  let mut v183: i64; // q0 | q1 | q2 | q6 | stack - 0x3288 | stack - 0x64a8 | stack - 0x6d38
  let mut v184: u64; // d0 | d1 | d3 | stack - 0x64a0 | stack - 0x6d30
  let mut v185: u64; // q0 | q1 | q3 | stack - 0x6498 | stack - 0x6d28
  let mut v186: *mut i64; // d0 | d1 | stack - 0x3270 | stack - 0x6490 | stack - 0x6d20
  let mut v187: *mut i64; // q0 | q1 | stack - 0x3268 | stack - 0x6488 | stack - 0x6d18
  let mut v188: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x3258 | stack - 0x3260 | stack - 0x6478 | stack - 0x6480 | stack - 0x6d08 | stack - 0x6d10
  let mut v189: u64; // d0 | d1 | d2 | stack - 0x3250 | stack - 0x6470 | stack - 0x6d00
  let mut v190: u64; // q0 | q1 | q2 | stack - 0x3248 | stack - 0x6468 | stack - 0x6cf8
  let mut v191: u64; // d0 | d1 | d3 | stack - 0x3240 | stack - 0x6460 | stack - 0x6cf0
  let mut v192: u64; // q0 | q1 | q3 | stack - 0x3238 | stack - 0x6458 | stack - 0x6ce8
  let mut v193: u64; // d0 | d1 | stack - 0x6ce0
  let mut v194: i64; // q0 | q1 | stack - 0x6b08 | stack - 0x6cd8
  let mut v195: i64; // d1 | d2 | stack - 0x3180 | stack - 0x6b00 | stack - 0x6cd0
  let mut v196: u64; // q1 | q2 | stack - 0x3178 | stack - 0x6af8 | stack - 0x6cc8
  let mut v197: u64; // d1 | d2 | stack - 0x6af0 | stack - 0x6cc0
  let mut v198: u64; // q1 | q2 | stack - 0x6ae8 | stack - 0x6cb8
  let mut v199: u64; // d0 | d3 | stack - 0x6ae0 | stack - 0x6cb0
  let mut v200: u64; // q0 | q3 | stack - 0x6ad8 | stack - 0x6ca8
  let mut v201: *mut i64; // d0 | d1 | stack - 0x6ad0 | stack - 0x6ca0
  let mut v202: *mut i64; // q0 | q1 | stack - 0x6ac8 | stack - 0x6c98
  let mut v203: u64; // d1 | d2 | stack - 0x6ac0 | stack - 0x6c90
  let mut v204: u64; // q1 | q2 | stack - 0x6ab8 | stack - 0x6c88
  let mut v205: i64; // stack - 0x6ab0 | stack - 0x6c80 | x8 | x9
  let mut v206: *mut i64; // d0 | d1 | d4 | stack - 0x32b0 | stack - 0x64d0 | stack - 0x6c70
  let mut v207: *mut i64; // q0 | q1 | q4 | stack - 0x32a8 | stack - 0x64c8 | stack - 0x6c68
  let mut v208: u64; // d0 | d1 | d5 | stack - 0x32a0 | stack - 0x64c0 | stack - 0x6c60
  let mut v209: u64; // q0 | q1 | q5 | stack - 0x3298 | stack - 0x64b8 | stack - 0x6c58
  let mut v210: u64; // d0 | d1 | stack - 0x3290 | stack - 0x6c50
  let mut v211: u64; // q0 | q1 | stack - 0x3288 | stack - 0x6c48
  let mut v212: u64; // d0 | d1 | stack - 0x3280 | stack - 0x6c40
  let mut v213: u64; // q0 | q1 | stack - 0x3278 | stack - 0x6c38
  let mut v214: *mut i64; // d0 | d1 | stack - 0x3270 | stack - 0x6490 | stack - 0x6c30
  let mut v215: *mut i64; // q0 | q1 | stack - 0x3268 | stack - 0x6488 | stack - 0x6c28
  let mut v216: u64; // d0 | d1 | stack - 0x3260 | stack - 0x6480 | stack - 0x6c20
  let mut v217: u64; // q0 | q1 | stack - 0x3258 | stack - 0x6478 | stack - 0x6c18
  let mut v218: u64; // d0 | d1 | d2 | stack - 0x3250 | stack - 0x6470 | stack - 0x6c10
  let mut v219: u64; // q0 | q1 | q2 | stack - 0x3248 | stack - 0x6468 | stack - 0x6c08
  let mut v220: u64; // d0 | d1 | d3 | stack - 0x3240 | stack - 0x6460 | stack - 0x6c00
  let mut v221: u64; // q0 | q1 | q3 | stack - 0x3238 | stack - 0x6458 | stack - 0x6bf8
  let mut v222: i64; // stack - 0x6be0 | x9
  let mut v223: u64; // stack - 0x6bd8 | x28
  let mut v224: *mut i64; // stack - 0x6bd0 | stack - 0xa4d0 | x9
  let mut v225: *mut i64; // stack - 0x6bc8 | stack - 0xa4e0 | x9
  let mut v226: u64; // stack - 0x6bc0 | stack - 0xa4b0 | x10
  let mut v227: u64; // stack - 0x6bb8 | x24 | x27
  let mut v228: u64; // stack - 0x6bb0 | stack - 0xa4c0 | x9
  let mut v229: *mut i64; // stack - 0x6ba8 | stack - 0xa4a0 | x9
  let mut v230: i64; // stack - 0x6ba0 | stack - 0xa4b8 | x9
  let mut v231: u64; // stack - 0x6b98 | x8
  let mut v232: *mut i64; // stack - 0x6b90 | x22
  let mut v233: i64; // stack - 0x6b88 | x23
  let mut v234: u64; // d1 | stack - 0x6b80
  let mut v235: u64; // q1 | stack - 0x6b78
  let mut v236: [u8; 16]; // q2 | stack - 0x6b70
  let mut v237: u64; // d1 | stack - 0x6b60
  let mut v238: u64; // q1 | stack - 0x6b58
  let mut v239: u64; // d0 | stack - 0x6b50
  let mut v240: u64; // q0 | stack - 0x6b48
  let mut v241: u64; // d1 | stack - 0x6b40
  let mut v242: u64; // q1 | stack - 0x6b38
  let mut v243: u64; // d2 | stack - 0x6b30
  let mut v244: u64; // q2 | stack - 0x6b28
  let mut v245: u64; // d1 | stack - 0x6b20
  let mut v246: u64; // q1 | stack - 0x6b18
  let mut v247: u8; // stack - 0x6b0e | stack - 0xa3f9 | w8 | w9
  let mut v248: [u8; 5]; // stack - 0x6b0d
  let mut v249: i64; // q0 | stack - 0x6b08 | stack - 0x6cd8 | stack - 0x6f98 | x10
  let mut v250: i64; // d1 | stack - 0x6b00 | stack - 0x6cd0 | stack - 0x6f90 | x11
  let mut v251: u64; // q1 | stack - 0x6af8 | stack - 0x6cc8 | stack - 0x6f88 | x23
  let mut v252: [u8; 16]; // d0 | d2 | q0 | q1 | q2 | stack - 0x6af0 | stack - 0x6cb8 | stack - 0x6cc0 | x8
  let mut v253: *mut i64; // q0 | q1 | stack - 0x32a8 | stack - 0x6ac8 | stack - 0x6c98
  let mut v254: u64; // d0 | d1 | stack - 0x32a0 | stack - 0x6ac0 | stack - 0x6c90
  let mut v255: u64; // q0 | q1 | stack - 0x3298 | stack - 0x6ab8 | stack - 0x6c88
  let mut v256: i64; // d0 | stack - 0x3290 | stack - 0x6ab0 | stack - 0x6c80 | x8 | x9
  let mut v257: u64; // q0 | stack - 0x3288 | stack - 0x6aa8
  let mut v258: u64; // d1 | stack - 0x3280 | stack - 0x6aa0
  let mut v259: u64; // q1 | stack - 0x3278 | stack - 0x6a98
  let mut v260: *mut i64; // d0 | d1 | stack - 0x3270 | stack - 0x6a90
  let mut v261: *mut i64; // q0 | q1 | stack - 0x3268 | stack - 0x6a88
  let mut v262: u64; // d0 | d1 | stack - 0x3260 | stack - 0x6a80
  let mut v263: u64; // q0 | q1 | stack - 0x3258 | stack - 0x6a78
  let mut v264: u64; // d0 | stack - 0x3250 | stack - 0x6a70
  let mut v265: u64; // q0 | stack - 0x3248 | stack - 0x6a68
  let mut v266: u64; // d1 | stack - 0x3240 | stack - 0x6a60
  let mut v267: u64; // q1 | stack - 0x3238 | stack - 0x6a58
  let mut v268: u64; // stack - 0x6a50 | stack - 0x6ee0 | x8 | x9
  let mut v269: i64; // d0 | stack - 0x6a20 | stack - 0x6af0 | x8
  let mut v270: u64; // q0 | stack - 0x6a18 | stack - 0x6ae8
  let mut v271: u64; // d1 | stack - 0x6a10 | stack - 0x6ae0
  let mut v272: u64; // q1 | stack - 0x6a08 | stack - 0x6ad8
  let mut v273: *mut i64; // d1 | stack - 0x6a00 | stack - 0x6ad0
  let mut v274: *mut i64; // q1 | stack - 0x69f8 | stack - 0x6ac8
  let mut v275: u64; // d0 | stack - 0x69f0 | stack - 0x6ac0
  let mut v276: u64; // q0 | stack - 0x69e8 | stack - 0x6ab8
  let mut v277: i64; // d0 | stack - 0x69e0 | stack - 0x6ab0
  let mut v278: u64; // q0 | stack - 0x69d8 | stack - 0x6aa8
  let mut v279: u64; // d1 | stack - 0x69d0 | stack - 0x6aa0
  let mut v280: u64; // q1 | stack - 0x69c8 | stack - 0x6a98
  let mut v281: *mut i64; // d1 | stack - 0x69c0 | stack - 0x6a90
  let mut v282: *mut i64; // q1 | stack - 0x69b8 | stack - 0x6a88
  let mut v283: u64; // d0 | stack - 0x69b0 | stack - 0x6a80
  let mut v284: u64; // q0 | stack - 0x69a8 | stack - 0x6a78
  let mut v285: u64; // d0 | stack - 0x69a0 | stack - 0x6a70
  let mut v286: u64; // q0 | stack - 0x6998 | stack - 0x6a68
  let mut v287: u64; // d1 | stack - 0x6990 | stack - 0x6a60
  let mut v288: u64; // q1 | stack - 0x6988 | stack - 0x6a58
  let mut v289: u64; // stack - 0x6980 | stack - 0x6a50 | x8
  let mut v290: u64; // stack - 0x6978 | stack - 0x6bd8 | x28
  let mut v291: *mut i64; // stack - 0x6970 | stack - 0x6bd0 | stack - 0xa4d0 | x8 | x9
  let mut v292: *mut i64; // stack - 0x6968 | stack - 0x6bc8 | stack - 0xa4e0 | x8 | x9
  let mut v293: u64; // stack - 0x6960 | stack - 0x6bc0 | stack - 0xa4b0 | x10 | x8
  let mut v294: u64; // stack - 0x6958 | stack - 0x6bb8 | stack - 0xa498 | x24 | x27
  let mut v295: u64; // stack - 0x6950 | stack - 0x6bb0 | stack - 0xa4c0 | x8 | x9
  let mut v296: *mut i64; // stack - 0x6948 | stack - 0x6ba8 | stack - 0xa4a0 | x8 | x9
  let mut v297: i64; // stack - 0x6940 | stack - 0x6ba0 | stack - 0xa4b8 | x8 | x9
  let mut v298: u64; // stack - 0x6938 | stack - 0x6b98 | stack - 0xa518 | x8
  let mut v299: *mut i64; // stack - 0x6930 | stack - 0x6b90 | stack - 0xa4c8 | x22 | x8
  let mut v300: i64; // stack - 0x6928 | stack - 0x6b88 | stack - 0xa490 | x0 | x23
  let mut v301: u64; // d1 | stack - 0x6920 | stack - 0x6b80
  let mut v302: u64; // q1 | stack - 0x6918 | stack - 0x6b78
  let mut v303: [u8; 16]; // q2 | stack - 0x6910 | stack - 0x6b70
  let mut v304: u64; // d1 | stack - 0x6900 | stack - 0x6b60
  let mut v305: u64; // q1 | stack - 0x68f8 | stack - 0x6b58
  let mut v306: u64; // d0 | stack - 0x68f0 | stack - 0x6b50
  let mut v307: u64; // q0 | stack - 0x68e8 | stack - 0x6b48
  let mut v308: u64; // d1 | stack - 0x68e0 | stack - 0x6b40
  let mut v309: u64; // q1 | stack - 0x68d8 | stack - 0x6b38
  let mut v310: u64; // d2 | stack - 0x68d0 | stack - 0x6b30
  let mut v311: u64; // q2 | stack - 0x68c8 | stack - 0x6b28
  let mut v312: u64; // d1 | stack - 0x68c0 | stack - 0x6b20
  let mut v313: u64; // q1 | stack - 0x68b8 | stack - 0x6b18
  let mut v314: u8; // stack - 0x68af | w9
  let mut v315: i64; // stack - 0x6860 | x9
  let mut v316: i64; // stack - 0x6858 | x9
  let mut v317: u8; // stack - 0x6850 | w9
  let mut v318: u8; // stack - 0x6838 | w9
  let mut v319: i32; // stack - 0x6830 | w8
  let mut v320: u8; // stack - 0x682c | w8
  let mut v321: u8; // stack - 0x67a4
  let mut v322: *mut u64; // stack - 0x67a0 | stack - 0x6d90 | x26
  let mut v323: *mut i64; // stack - 0x6798 | stack - 0x6be8 | stack - 0xa4d8 | x10 | x8
  let mut v324: i64; // stack - 0x6790 | stack - 0x6be0 | stack - 0xa510 | x8 | x9
  let mut v325: *mut i64; // stack - 0x6780 | stack - 0xa578 | x9
  let mut v326: u64; // stack - 0x6778 | stack - 0xa570 | x8
  let mut v327: u64; // stack - 0x6770
  let mut v328: *mut i64; // d0 | stack - 0x6748 | stack - 0x6c70
  let mut v329: *mut i64; // q0 | stack - 0x6740 | stack - 0x6c68
  let mut v330: u64; // d1 | stack - 0x6738 | stack - 0x6c60
  let mut v331: u64; // q1 | stack - 0x6730 | stack - 0x6c58
  let mut v332: u64; // d0 | stack - 0x6728 | stack - 0x6c50
  let mut v333: u64; // q0 | stack - 0x6720 | stack - 0x6c48
  let mut v334: u64; // d1 | stack - 0x6718 | stack - 0x6c40
  let mut v335: u64; // q1 | stack - 0x6710 | stack - 0x6c38
  let mut v336: *mut i64; // d0 | stack - 0x6708 | stack - 0x6c30
  let mut v337: *mut i64; // q0 | stack - 0x6700 | stack - 0x6c28
  let mut v338: u64; // d1 | stack - 0x66f8 | stack - 0x6c20
  let mut v339: u64; // q1 | stack - 0x66f0 | stack - 0x6c18
  let mut v340: u64; // d0 | stack - 0x66e8 | stack - 0x6c10
  let mut v341: u64; // q0 | stack - 0x66e0 | stack - 0x6c08
  let mut v342: u64; // d1 | stack - 0x66d8 | stack - 0x6c00
  let mut v343: u64; // q1 | stack - 0x66d0 | stack - 0x6bf8
  let mut v344: *mut i64; // stack - 0x66c8 | stack - 0xa550 | x8
  let mut v345: *mut i64; // stack - 0x66c0 | stack - 0xa540 | x10
  let mut v346: *mut i64; // stack - 0x66b8 | stack - 0xa548 | x8
  let mut v347: u64; // stack - 0x66b0 | stack - 0xa560 | x8
  let mut v348: u64; // stack - 0x66a8
  let mut v349: i64; // stack - 0x6680 | stack - 0xa528 | x10
  let mut v350: i64; // stack - 0x6678 | stack - 0xa530 | x8
  let mut v351: i64; // stack - 0x6670 | stack - 0xa538 | x8
  let mut v352: u64; // d1 | stack - 0x6668 | stack - 0x6ce0
  let mut v353: i64; // q1 | stack - 0x6660 | stack - 0x6cd8
  let mut v354: u64; // d1 | stack - 0x6648 | stack - 0x6cc0
  let mut v355: u64; // q1 | stack - 0x6640 | stack - 0x6cb8
  let mut v356: u64; // d0 | stack - 0x6638 | stack - 0x6cb0
  let mut v357: u64; // q0 | stack - 0x6630 | stack - 0x6ca8
  let mut v358: *mut i64; // d1 | stack - 0x6628 | stack - 0x6ca0
  let mut v359: *mut i64; // q1 | stack - 0x6620 | stack - 0x6c98
  let mut v360: u64; // d2 | stack - 0x6618 | stack - 0x6c90
  let mut v361: u64; // q2 | stack - 0x6610 | stack - 0x6c88
  let mut v362: i64; // stack - 0x6608 | stack - 0x6c80 | x8
  let mut v363: *mut i64; // stack - 0x6600 | stack - 0xa558 | x8
  let mut v364: i64; // d1 | stack - 0x65d8 | stack - 0x6d40
  let mut v365: i64; // q1 | stack - 0x65d0 | stack - 0x6d38
  let mut v366: u64; // d0 | stack - 0x65c8 | stack - 0x6d30
  let mut v367: u64; // q0 | stack - 0x65c0 | stack - 0x6d28
  let mut v368: *mut i64; // d1 | stack - 0x65b8 | stack - 0x6d20
  let mut v369: *mut i64; // q1 | stack - 0x65b0 | stack - 0x6d18
  let mut v370: i64; // d0 | stack - 0x65a8 | stack - 0x6d10 | x8
  let mut v371: i64; // q0 | stack - 0x65a0 | stack - 0x6d08 | x8
  let mut v372: u64; // q1 | stack - 0x6590 | stack - 0x6cf8
  let mut v373: u64; // d0 | stack - 0x6588 | stack - 0x6cf0
  let mut v374: u64; // q0 | stack - 0x6580 | stack - 0x6ce8 | w8
  let mut v375: u32; // stack - 0x6578
  let mut v376: u8; // stack - 0x6574
  let mut v377: u8; // stack - 0x64ec
  let mut v378: *mut i64; // stack - 0x64e8 | stack - 0xa568 | x8
  let mut v379: *mut i64; // stack - 0x64e0 | stack - 0xa520 | x8
  let mut v380: *mut i64; // stack - 0x64d8 | stack - 0xa520 | x8
  let mut v381: *mut i64; // q0 | q2 | q4 | stack - 0x3118 | stack - 0x32a8 | stack - 0x64c8 | stack - 0x6d58 | stack - 0xa478
  let mut v382: u64; // d0 | d1 | d5 | stack - 0x3110 | stack - 0x32a0 | stack - 0x64c0 | stack - 0x6d50 | stack - 0xa470
  let mut v383: u32; // stack - 0x64b8 | w19
  let mut v384: u32; // stack - 0x64b4
  let mut v385: i64; // d0 | d1 | d2 | d6 | stack - 0x3290 | stack - 0x64b0 | stack - 0x6d40 | stack - 0xa460
  let mut v386: i64; // q0 | q1 | q2 | q6 | stack - 0x3288 | stack - 0x64a8 | stack - 0x6d38 | stack - 0xa458
  let mut v387: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q3 | stack - 0x64a0 | stack - 0x6d28 | stack - 0x6d30 | stack - 0xa450
  let mut v388: *mut i64; // d0 | d1 | stack - 0x3270 | stack - 0x6490 | stack - 0x6d20 | stack - 0xa440
  let mut v389: *mut i64; // q0 | q1 | stack - 0x3268 | stack - 0x6488 | stack - 0x6d18 | stack - 0xa438
  let mut v390: u64; // d0 | d1 | stack - 0x3260 | stack - 0x6480 | stack - 0x6d10 | stack - 0xa430
  let mut v391: u64; // q0 | q1 | stack - 0x3258 | stack - 0x6478 | stack - 0x6d08 | stack - 0xa428
  let mut v392: u64; // d0 | d1 | d2 | stack - 0x3250 | stack - 0x6470 | stack - 0x6d00 | stack - 0xa420
  let mut v393: u64; // q0 | q1 | q2 | stack - 0x3248 | stack - 0x6468 | stack - 0x6cf8 | stack - 0xa418
  let mut v394: u64; // d0 | d1 | d2 | d3 | stack - 0x3240 | stack - 0x6460 | stack - 0x6cf0 | stack - 0xa410
  let mut v395: u64; // q0 | q1 | q2 | q3 | stack - 0x3238 | stack - 0x6458 | stack - 0x6ce8 | stack - 0xa408
  let mut v396: u32; // stack - 0x6450 | stack - 0xa400 | w9
  let mut v397: u32; // stack - 0x644c
  let mut v398: *mut i64; // q0 | q1 | q4 | stack - 0x32a8 | stack - 0x64c8 | stack - 0x6c68 | stack - 0xa578 | x11 | x8 | x9
  let mut v399: u64; // d0 | d1 | d5 | stack - 0x32a0 | stack - 0x64c0 | stack - 0x6c60 | stack - 0xa570 | stack - 0xa5f0 | x10 | x8 | x9
  let mut v400: u64; // q0 | q1 | q5 | stack - 0x3298 | stack - 0x64b8 | stack - 0x6c58
  let mut v401: [u8; 16]; // d0 | q0 | stack - 0x3290 | stack - 0x6c48 | stack - 0x6c50
  let mut v402: [u8; 16]; // d1 | q1 | stack - 0x3280 | stack - 0x6c38 | stack - 0x6c40
  let mut v403: *mut i64; // d0 | d1 | stack - 0x3270 | stack - 0x6490 | stack - 0x6c30 | stack - 0x6c70
  let mut v404: *mut i64; // q0 | q1 | stack - 0x3268 | stack - 0x6488 | stack - 0x6c28 | stack - 0x6c68
  let mut v405: u64; // d0 | d1 | stack - 0x3260 | stack - 0x6480 | stack - 0x6c20 | stack - 0x6c60
  let mut v406: u64; // q0 | q1 | stack - 0x3258 | stack - 0x6478 | stack - 0x6c18 | stack - 0x6c58
  let mut v407: u64; // d0 | d1 | d2 | stack - 0x3250 | stack - 0x6470 | stack - 0x6c10 | stack - 0x6c50
  let mut v408: u64; // q0 | q1 | q2 | stack - 0x3248 | stack - 0x6468 | stack - 0x6c08 | stack - 0x6c48
  let mut v409: u64; // d0 | d1 | d3 | stack - 0x3240 | stack - 0x6460 | stack - 0x6c00 | stack - 0x6c40
  let mut v410: u64; // q0 | q1 | q3 | stack - 0x3238 | stack - 0x6458 | stack - 0x6bf8 | stack - 0x6c38
  let mut v411: *mut i64; // d0 | d1 | stack - 0x3230 | stack - 0x6c30 | x8
  let mut v412: *mut i64; // q0 | q1 | stack - 0x3228 | stack - 0x6c28
  let mut v413: u64; // d0 | d1 | stack - 0x3220 | stack - 0x6c20
  let mut v414: u64; // q0 | q1 | stack - 0x3218 | stack - 0x6c18
  let mut v415: u64; // d0 | d1 | stack - 0x3210 | stack - 0x6c10
  let mut v416: u64; // q0 | q1 | stack - 0x3208 | stack - 0x6c08
  let mut v417: u64; // d0 | d1 | stack - 0x3200 | stack - 0x6c00
  let mut v418: u64; // q0 | q1 | stack - 0x31f8 | stack - 0x6bf8
  let mut v419: *mut i64; // stack - 0x31f0 | stack - 0xa550 | x8 | x9
  let mut v420: *mut i64; // stack - 0x31e8 | stack - 0xa540 | x10 | x9
  let mut v421: *mut i64; // stack - 0x31e0 | stack - 0xa548 | x8 | x9
  let mut v422: u64; // stack - 0x31d8 | stack - 0xa560 | x8 | x9
  let mut v423: u64; // stack - 0x31d0
  let mut v424: i64; // stack - 0x31a8 | stack - 0xa528 | x10 | x11
  let mut v425: i64; // stack - 0x31a0 | stack - 0xa530 | x8 | x9
  let mut v426: i64; // stack - 0x3198 | stack - 0xa538 | x8 | x9
  let mut v427: u64; // d1 | stack - 0x3190 | stack - 0x6ce0
  let mut v428: i64; // q1 | stack - 0x3188 | stack - 0x6cd8
  let mut v429: [u8; 16]; // d2 | q2 | stack - 0x3178 | stack - 0x3180 | stack - 0x6cc8 | stack - 0x6cd0
  let mut v430: u64; // d1 | stack - 0x3170 | stack - 0x6cc0
  let mut v431: u64; // q1 | stack - 0x3168 | stack - 0x6cb8
  let mut v432: u64; // d0 | stack - 0x3160 | stack - 0x6cb0
  let mut v433: u64; // q0 | stack - 0x3158 | stack - 0x6ca8
  let mut v434: *mut i64; // d1 | stack - 0x3150 | stack - 0x6ca0
  let mut v435: *mut i64; // q1 | stack - 0x3148 | stack - 0x6c98
  let mut v436: u64; // d2 | stack - 0x3140 | stack - 0x6c90
  let mut v437: u64; // q2 | stack - 0x3138 | stack - 0x6c88
  let mut v438: i64; // stack - 0x3130 | stack - 0x6c80 | x8 | x9
  let mut v439: *mut i64; // stack - 0x3128 | stack - 0xa558 | x8 | x9
  let mut v440: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x3108 | stack - 0x3110 | stack - 0x64b8 | stack - 0x6d48 | stack - 0x6d50
  let mut v441: i64; // d0 | d1 | stack - 0x3100 | stack - 0x6d40
  let mut v442: i64; // q0 | q1 | stack - 0x30f8 | stack - 0x6d38
  let mut v443: u64; // d0 | d1 | stack - 0x30f0 | stack - 0x6d30
  let mut v444: u64; // q0 | q1 | stack - 0x30e8 | stack - 0x6d28
  let mut v445: *mut i64; // d0 | d1 | stack - 0x30e0 | stack - 0x6d20
  let mut v446: *mut i64; // q0 | q1 | stack - 0x30d8 | stack - 0x6d18
  let mut v447: u64; // d0 | d1 | stack - 0x30d0 | stack - 0x6d10
  let mut v448: u64; // q0 | q1 | stack - 0x30c8 | stack - 0x6d08
  let mut v449: u64; // d0 | d1 | stack - 0x30c0 | stack - 0x6d00
  let mut v450: u64; // q0 | q1 | stack - 0x30b8 | stack - 0x6cf8
  let mut v451: u64; // d0 | d1 | stack - 0x30b0 | stack - 0x6cf0
  let mut v452: u64; // q0 | q1 | stack - 0x30a8 | stack - 0x6ce8
  let mut v453: u32; // stack - 0x30a0
  let mut v454: u8; // stack - 0x309c
  let mut v455: u8; // stack - 0x3014 | stack - 0xa3fc | w8
  let mut v456: *mut i64; // stack - 0x3010 | stack - 0xa568 | x8 | x9
  let mut v457: *mut i64; // stack - 0x3008 | stack - 0xa520 | x8 | x9
  let mut v458: *mut i64; // stack - 0x3000 | stack - 0xa520 | x8 | x9
  
  v164 = 0;
  v91 = a6 as u64;
  v113 = v16;
  v112 = a4[3];
  v86 = v17;
  v88 = &mut v18;
  v79 = &mut v19[1] as *mut i64;
  v78 = v20;
  v95 = v21;
  v94 = &mut v22;
  v92 = *a4;
  v93 = a4[1];
  v82 = a2 as i64 + 0x198;
  v83 = v23;
  v80 = a0;
  v84 = a6;
  v85 = a4;
  v89 = a3;
  v111 = a2;
  v115 = a1;
  v28 = a5;
// label_10507b414:
  v45 = v28;
  v14 = v111;
  if v91 != 0 {
    v44 = *((v111 as i64 + 0x1b8) as *mut *mut i64);
    if *((v111 as i64 + 0x1a0) as *mut i64) != 0 { // branch-flip
      if v44 != core::ptr::null_mut__ {
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v24 = core::ptr::null_mut__;
      v44 = (v111 as i64 + 0x1a0) as *mut i64;
    }
    else {
      v24 = 0x1 as *mut i64;
      if v44 == core::ptr::null_mut__ {
        v24 = 0x2 as *mut i64;
      }
    }
    v400 &= 0xffffffff00000000;
    v399 = v82;
    v25 = v28;
    v398 = v44;
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1b_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2E_16transcript_index17TranscriptSummaryENtB3y_10SeekPrefixNtNtB8_9allocator11RcAllocatorE17seek_forward_withNtB3y_16OffsetSeekTargetNtB19_14BufferSnapshotEB2E_(&mut v24,&mut v25,0,v111);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4prevB2D_(&mut v24);
    memcpy(&mut v26,&mut v24,0x3220);
    v165 = v14;
    v166 = v45;
    v49 = v91;
    while  {
      v49 -= 1;
      v49 != 0
    } {
      loop {
        v52 = v150 & 0xffffffff;
        if v150 as i32 == 0 {
          /* kuna: unstructured goto to label_10507b604 */ panic!("kuna: unstructured goto to label_10507b604");
        }
        v45 = *((&mut v113[(v150 & 0xffffffff) * 800] as i64 + 8) as *mut *mut i64);
        if (*v45 != 1 || (v48 = *(&mut v113[(v150 & 0xffffffff) * 800] as *mut u64), *(&mut v45[2] as *mut u32) <= v48)) {
          /* kuna: unstructured goto to label_10507b5a4 */ panic!("kuna: unstructured goto to label_10507b5a4");
        }
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4prevB2D_(&mut v26);
        v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(v165,&mut v45[v48 * 0xfe + 0xea]);
        if !(SUB168(v11._0_16_,0) != 1 || v166 <= SUB168(v11._0_16_,8)) {
          break;
        }
      }
    }
    loop {
      v52 = v150 & 0xffffffff;
      if v150 as i32 == 0 {
        /* kuna: unstructured goto to label_10507b604 */ panic!("kuna: unstructured goto to label_10507b604");
      }
      v45 = *((&mut v113[(v150 & 0xffffffff) * 800] as i64 + 8) as *mut *mut i64);
      if (*v45 != 1 || (v49 = *(&mut v113[(v150 & 0xffffffff) * 800] as *mut u64), *(&mut v45[2] as *mut u32) <= v49)) {
        /* kuna: unstructured goto to label_10507b5a4 */ panic!("kuna: unstructured goto to label_10507b5a4");
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4prevB2D_(&mut v26);
      v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(v165,&mut v45[v49 * 0xfe + 0xea]);
      if !(SUB168(v11._0_16_,0) != 1 || v166 <= SUB168(v11._0_16_,8)) {
        break;
      }
    }
    v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v111,&mut v45[v49 * 0xfe + 0xea]);
    v45 = SUB168(v11._0_16_,8);
    if SUB168(v11._0_16_,0) & 1 == 0 {
      v45 = core::ptr::null_mut__;
    }
    v52 = v150 & 0xffffffff;
    if v150 as i32 != 0 {
      /* kuna: unstructured goto to label_10507b5a8 */ panic!("kuna: unstructured goto to label_10507b5a8");
    }
    /* kuna: unstructured goto to label_10507b608 */ panic!("kuna: unstructured goto to label_10507b608");
  }
  v90 = v28;
  /* kuna: unstructured goto to label_10507b60c */ panic!("kuna: unstructured goto to label_10507b60c");
// label_10507b604:
  v45 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_10507b608 */ panic!("kuna: unstructured goto to label_10507b608");
// label_10507b5a4:
  v45 = core::ptr::null_mut__;
// label_10507b5a8:
  v53 = &mut v26;
  loop {
    if *(&mut v53[6] as *mut u8) != 0xff {
      (**((v53[0x16] + 0x20) as *mut *mut *const ()))(v53[0x19],v53[0x17],v53[0x18]);
    }
    if v53[99] != 0xffffffffffffffff && 2 <= v53[99] {
      (**((v53[100] + 0x20) as *mut *mut *const ()))(v53[0x67],v53[0x65],v53[0x66]);
    }
    v53 = &mut v53[100];
    v52 -= 1;
    if !(v52 != 0) {
      break;
    }
  }
// label_10507b608:
  a1 = v115;
  v90 = v45;
// label_10507b60c:
  v140 = 0x2;
  v39._0_16_ = dat_1098a9780;
  v143._0_16_ = dat_1098a9790;
  v27 = v112;
  v29 = 0;
  v40 = &mut v27;
  v145 = v85;
  v146 = &mut v28;
  v147 = &mut v29;
  __RNvMsc_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24source_items_from_offset(&mut v26,v111,v90);
  v35 = 0;
  v176 = 8;
  v177 = 0;
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v30,&mut v26);
  if v223 != 0xffffffffffffffff {
    v45 = 0xffffffffffffffff as *mut i64;
    loop {
      v49 = v227;
      v48 = v223;
      v53 = v175;
      v52 = v170;
      v61 = 2;
      if 2 <= v223 {
        v61 = v223 - 2;
      }
      v44 = v232; // branch-flip
      v58 = v233;
      if v61 != 0 {
        v117 = v30;
        v118 = v224;
        v116 = v225;
        v120 = v228;
        v124 = v229;
        v121 = v230;
        v122 = v226;
        if v61 != 1 { // branch-flip
          v59 = v230;
          v3 = v229;
          if v175 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10507c1d4 */ panic!("kuna: unstructured goto to label_10507c1d4");
          }
          v126 = v233;
          v109 = v231;
          v110 = v222;
          v119 = v232;
          v96 = v167;
          v114 = v45;
          if v167 != 2 { // branch-flip
            v403 = v86[8] as *mut i64;
            v404 = v86[9] as *mut i64;
            v405 = v86[10];
            v406 = v86[0xb];
            v407 = v86[0xc];
            v408 = v86[0xd];
            v409 = v86[0xe];
            v410 = v86[0xf];
            v24 = *v86 as *mut i64;
            v398 = v86[1] as *mut i64;
            v399 = v86[2];
            v400 = v86[3];
            v401._0_16_ = *(&mut v86[4] as *mut [u8; 16]);
            v402._0_16_ = *(&mut v86[6] as *mut [u8; 16]);
            v123 = v61;
            if v170 == 2 {
              (*(*v171 as *mut *const ()))(&mut v25,v32,v172,v173);
            }
            v260 = v403;
            v261 = v404;
            v262 = v405;
            v263 = v406;
            v264 = v407;
            v265 = v408;
            v266 = v409;
            v267 = v410;
            v33 = v24;
            v253 = v398;
            v254 = v399;
            v255 = v400;
            v256 = v401._0_8_;
            v257 = v401._8_8_;
            v258 = v402._0_8_;
            v259 = v402._8_8_;
            v10._8_4_ = v383;
            v10._0_8_ = v382;
            v10._12_4_ = v384;
            v252._8_8_ = v381 as u64;
            v252._0_8_ = v25 as u64;
            v248 = ((v167 as u64) >> 0x18) as [u8; 5];
            v247 = ((v167 as u64) >> 0x10) as u8;
            v31 = v167 as u16;
            v249 = v168;
            v250 = v169;
            v251 = v52;
            v268 = v174;
            __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v24,v111,&mut v33);
            if v24 != 0xffffffffffffffff as *mut i64 {
              memcpy(&mut v25,&mut v24,0x3220);
              v57 = v383 as u64;
              if v383 != 0 {
                v45 = *((&mut v83[v383 as u64 * 800] as i64 + 8) as *mut *mut i64);
                if (*v45 != 1 || (v50 = *(&mut v83[v383 as u64 * 800] as *mut u64), *(&mut v45[2] as *mut u32) <= v50)) {
                  v55 = core::ptr::null_mut__;
                }
                else {
                  v55 = &mut v45[v50 * 0xfe + 4] as *mut u64;
                }
                v56 = &mut v25;
                loop {
                  if *(&mut v56[6] as *mut u8) != 0xff {
                    (*(v56[0x16][4] as *mut *const ()))(v56[0x19],v56[0x17],v56[0x18]);
                  }
                  if v56[99] != 0xffffffffffffffff as *mut i64 && (0x2 as *mut i64) <= v56[99] {
                    (*(v56[100][4] as *mut *const ()))(v56[0x67],v56[0x65],v56[0x66]);
                  }
                  v56 = &mut v56[100];
                  v57 -= 1;
                  if !(v57 != 0) {
                    break;
                  }
                }
                if v55 != core::ptr::null_mut__ {
                  v57 = 0xf;
                  if 0xf <= *v55 {
                    v57 = *v55 - 0xf;
                  }
                  if v57 <= 0xd && 1 << (v57 & 0x3f) & 0x2c00 != 0 {
                    v61 = v123;
                    v45 = v114;
                    v44 = v119;
                    v58 = v126;
                    v59 = v121;
                    v3 = v124;
                    if 2 <= v52 {
// label_10507c4e4:
                      (**((v252._0_8_ + 0x20) as *mut *mut *const ()))(v10._8_8_,v252._8_8_,v10._0_8_);
                      v61 = v123;
                      v45 = v114;
                      v44 = v119;
                      v58 = v126;
                      v59 = v121;
                      v3 = v124;
                    }
                    /* kuna: unstructured goto to label_10507c1d4 */ panic!("kuna: unstructured goto to label_10507c1d4");
                  }
                }
              }
            }
          }
          else {
            v248 = 0;
            v247 = 0;
            v31 = 2;
            v123 = v61;
          }
          v125 = v49;
          if *((a1 + 0x1628) as *mut i64) != 0 {
            v24 = core::ptr::null_mut__;
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v53[0xe6],&mut v24);
            v87 = 0;
            v52 = *((a1 + 0x1618) as *mut u64);
            v61 = *((a1 + 0x1610) as *mut i64);
            v46 = ((v24 as u64) >> 0x39) as u8;
            v57 = v24 as u64 & v52;
            v62 = *((v61 + v57) as *mut u64);
            v49 = CONCAT17(-(((v62 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v62 as u64) >> 8) as u8 == v46),-(v62 as u8 == v46))))))));
            v50 = v81;
            loop {
              v49 &= 0x8080808080808080;
              v81 = v50;
              if v49 != 0 {
                v65 = *(&mut v53[0xe6] as *mut u8);
                v81 = v52;
                if v65 != 0x2 { // branch-flip
                  loop {
                    v52 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                    v52 = (v52 & 0xffff0000ffff0000) >> 0x10 | (v52 & 0xffff0000ffff) << 0x10;
                    v58 = v61 + (v57 + ((LZCOUNT(v52 >> 0x20 | v52 << 0x20) as u64) >> 3) & v81) * -0x80;
                    if (v65 == *((v58 + -0x80) as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v53[0xe7],v58 + -0x78) & 1 != 0)) {
                      /* kuna: unstructured goto to label_10507c4c0 */ panic!("kuna: unstructured goto to label_10507c4c0");
                    }
                    v49 = v49 - 1 & v49;
                    v52 = v81;
                    if !(v49 != 0) {
                      break;
                    }
                  }
                }
                else {
                  loop {
                    v81 = v50;
                    v50 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                    v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                    v58 = v61 + (v57 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v52) * -0x80;
                    if (((*((v58 + -0x80) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v53[0xe7],v58 + -0x78) != 0)) && (*(&mut v53[0xf5] as *mut u8) == *((v58 + -8) as *mut u8))) && ((v53[0xf1] == *((v58 + -0x28) as *mut u64) && (*(&mut v53[0xf2] as *mut u8) == *((v58 + -0x20) as *mut u8))))) {
                      if *(&mut v53[0xf2] as *mut u8) != b'\0' { // branch-flip
                        if *((v53 as i64 + 0x799) as *mut i64) == *((v58 + -0x17) as *mut i64) && *((v53 as i64 + 0x791) as *mut i64) == *((v58 + -0x1f) as *mut i64) {
// label_10507c3d4:
                          if (v53[0xf0] == *((v58 + -0x30) as *mut u64) && (*((v53 as i64 + 0x731) as *mut u8) == *((v58 + -0x7f) as *mut u8))) {
                            /* kuna: unstructured goto to label_10507c4c0 */ panic!("kuna: unstructured goto to label_10507c4c0");
                          }
                        }
                      }
                      else if (*((v53 as i64 + 0x791) as *mut i64) == *((v58 + -0x1f) as *mut i64) && *((v53 as i64 + 0x799) as *mut i64) == *((v58 + -0x17) as *mut i64)) && *((v53 as i64 + 0x7a1) as *mut i32) == *((v58 + -0xf) as *mut i32) {
                        /* kuna: unstructured goto to label_10507c3d4 */ panic!("kuna: unstructured goto to label_10507c3d4");
                      }
                    }
                    v49 = v49 - 1 & v49;
                    v50 = v81;
                    if !(v49 != 0) {
                      break;
                    }
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(((v62 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v62 as u64) >> 8) as u8 == 0xff),-(v62 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v87 += 8;
              v57 = v57 + v87 & v52;
              v62 = *((v61 + v57) as *mut u64);
              v49 = CONCAT17(-(((v62 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v62 as u64) >> 8) as u8 == v46),-(v62 as u8 == v46))))))));
              v50 = v81;
            }
          }
          if 2 <= v48 { // branch-flip
            v43 = 0;
          }
          else {
            v49 = 0xf;
            if 0xf <= *v53 {
              v49 = *v53 - 0xf;
            }
            v43 = 0x13fc >> ((v49 as u32 & 0x1f) as u64);
            if 0xe <= v49 {
              v43 = 1;
            }
          }
          v403 = v53[0xee] as *mut i64;
          v404 = v53[0xef] as *mut i64;
          v405 = v53[0xf0];
          v406 = v53[0xf1];
          v407 = v53[0xf2];
          v408 = v53[0xf3];
          v409 = v53[0xf4];
          v410 = v53[0xf5];
          v24 = v53[0xe6] as *mut i64;
          v398 = v53[0xe7] as *mut i64;
          v399 = v53[0xe8];
          v400 = v53[0xe9];
          v401._0_16_ = *(&mut v53[0xea] as *mut [u8; 16]);
          v402._0_16_ = *(&mut v53[0xec] as *mut [u8; 16]);
          v411 = (CONCAT44(CONCAT31(v411._5_3_,v43 as u8),1) & 0xffffff01ffffffff) as *mut i64;
          if v143._8_8_ != 0 {
            v54 = 1;
            v64 = v39._8_8_;
            v62 = v39._0_8_;
// label_10507c624:
            v25 = core::ptr::null_mut__;
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v24,&mut v25);
            v61 = 0;
            v49 = v43 as u64 & 1 ^ ((v25 as u64) >> 0x3b | (v25 as i64) << 5);
            v49 = (v54 as u64 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v46 = (v49 >> 0x39) as u8;
            loop {
              v49 &= v64;
              v63 = *((v62 + v49) as *mut u64);
              v47 = ((v63 as u64) >> 8) as u8;
              v66 = ((v63 as u64) >> 0x10) as u8;
              v68 = ((v63 as u64) >> 0x18) as u8;
              v70 = ((v63 as u64) >> 0x20) as u8;
              v72 = ((v63 as u64) >> 0x28) as u8;
              v74 = ((v63 as u64) >> 0x30) as u8;
              v76 = ((v63 as u64) >> 0x38) as u8;
              v52 = CONCAT17(-(v76 == v46),CONCAT16(-(v74 == v46),CONCAT15(-(v72 == v46),CONCAT14(-(v70 == v46),CONCAT13(-(v68 == v46),CONCAT12(-(v66 == v46),CONCAT11(-(v47 == v46),-(v63 as u8 == v46)))))))) & 0x8080808080808080;
              while v52 != 0 {
                v57 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
                v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
                if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(&mut v24,v62 + (v49 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v64) * -0x88 + -0x88) & 1 != 0 {
                  v54 += 1;
                  v411 = CONCAT44(v411._4_4_,v54) as *mut i64;
                  /* kuna: unstructured goto to label_10507c624 */ panic!("kuna: unstructured goto to label_10507c624");
                }
                v52 = v52 - 1 & v52;
              }
              if NEON_umaxv(CONCAT17(-(v76 == 0xff),CONCAT16(-(v74 == 0xff),CONCAT15(-(v72 == 0xff),CONCAT14(-(v70 == 0xff),CONCAT13(-(v68 == 0xff),CONCAT12(-(v66 == 0xff),CONCAT11(-(v47 == 0xff),-(v63 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v61 += 8;
              v49 += v61;
            }
          }
          v61 = v126;
          v49 = v125;
          a1 = v115;
          *(&mut v88[0x60] as *mut u64) = v407;
          *(&mut v88[0x68] as *mut u64) = v408;
          *(&mut v88[0x70] as *mut u64) = v409;
          *(&mut v88[0x78] as *mut u64) = v410;
          *(&mut v88[0x80] as *mut *mut i64) = v411;
          *(&mut v88[0x20] as *mut u64) = v401._0_8_;
          *(&mut v88[0x28] as *mut u64) = v401._8_8_;
          *(&mut v88[0x30] as *mut u64) = v402._0_8_;
          *(&mut v88[0x38] as *mut u64) = v402._8_8_;
          *(&mut v88[0x40] as *mut *mut i64) = v403;
          *(&mut v88[0x48] as *mut *mut i64) = v404;
          *(&mut v88[0x50] as *mut u64) = v405;
          *(&mut v88[0x58] as *mut u64) = v406;
          *(v88 as *mut *mut i64) = v24;
          *(&mut v88[8] as *mut *mut i64) = v398;
          *(&mut v88[0x10] as *mut u64) = v399;
          *(&mut v88[0x18] as *mut u64) = v400;
          v291 = v118;
          v292 = v116;
          v293 = v122;
          v294 = v125;
          v295 = v120;
          v296 = v124;
          v297 = v121;
          v298 = v109;
          v299 = v119;
          v300 = v126;
          v308 = v241;
          v309 = v242;
          v310 = v243;
          v311 = v244;
          v312 = v245;
          v313 = v246;
          v301 = v234;
          v302 = v235;
          v303._0_16_ = v236._0_16_;
          v304 = v237;
          v305 = v238;
          v306 = v239;
          v307 = v240;
          v285 = v264;
          v286 = v265;
          v287 = v266;
          v288 = v267;
          v290 = v48;
          v289 = v268;
          v277 = v256;
          v278 = v257;
          v279 = v258;
          v280 = v259;
          v281 = v260;
          v282 = v261;
          v283 = v262;
          v284 = v263;
          v269 = v252._0_8_;
          v270 = v252._8_8_;
          v271 = v10._0_8_;
          v272 = v10._8_8_;
          v273 = v33;
          v274 = v253;
          v275 = v254;
          v276 = v255;
          v8[2] = v247;
          v8._0_2_ = v31;
          v8._3_5_ = v248;
          v8._8_8_ = v249;
          v9._8_8_ = v251;
          v9._0_8_ = v250;
          v322 = v53;
          v323 = v117;
          v324 = v110;
          v321 = 2;
          v52 = __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector14is_projectable(v115,v111,v89,v8);
          v45 = v114;
          if v52 & 1 != 0 { // branch-flip
            if v114 != 0xffffffffffffffff as *mut i64 {
              v37 = v114;
              v325 = v97;
              v326 = v98;
              v327 = 0;
              v336 = v214;
              v337 = v215;
              v338 = v216;
              v339 = v217;
              v340 = v218;
              v341 = v219;
              v342 = v220;
              v343 = v221;
              v328 = v206;
              v329 = v207;
              v330 = v208;
              v331 = v209;
              v332 = v210;
              v333 = v211;
              v334 = v212;
              v335 = v213;
              v344 = v102;
              v345 = v104;
              v346 = v103;
              v347 = v100;
              v348 = 0;
              v349 = v107;
              v350 = v106;
              v351 = v105;
              v358 = v201;
              v359 = v202;
              v360 = v203;
              v361 = v204;
              v362 = v205;
              v7._8_8_ = v196;
              v7._0_8_ = v195;
              v352 = v193;
              v353 = v194;
              v354 = v197;
              v355 = v198;
              v356 = v199;
              v357 = v200;
              v363 = v101;
              v19._0_8_ = v189 as [u8; 8];
              v372 = v190;
              v373 = v191;
              v374 = v192;
              v368 = v186;
              v369 = v187;
              v370 = v188._0_8_;
              v371 = v188._8_8_;
              v364 = v182;
              v365 = v183;
              v366 = v184;
              v367 = v185;
              v5._8_8_ = v181;
              v5._0_8_ = v180;
              v4._8_8_ = v179 as u64;
              v4._0_8_ = v178 as u64;
              v375 = 1;
              v376 = 0;
              v377 = 2;
              v378 = v99;
              v379 = v108;
              v380 = v108;
              if (v320 & 1 == 0 && (v319 == 1)) {
                v4[0] = v178 as u8;
                v65 = v4[0];
                v42 = v4[0] == v18;
                if v42 {
                  v43 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v4[8],v36);
                  if (v65 != 0x2 || (v43 == 0)) {
                    v43 ^= 1;
                    if v65 == 0x2 {
                      v43 = 1;
                    }
                    if v43 & 1 == 0 {
                      /* kuna: unstructured goto to label_10507ca38 */ panic!("kuna: unstructured goto to label_10507ca38");
                    }
                  }
                  else if (v374 as u8 == v318 && ((v371 == v316 && (v19[0] == v317)))) {
                    if v19[0] != b'\0' { // branch-flip
                      if v79[1] == v78[1] && *v79 == *v78 {
// label_10507ca88:
                        if (v370 == v315 && (v4[1] == v314)) {
                          /* kuna: unstructured goto to label_10507ca38 */ panic!("kuna: unstructured goto to label_10507ca38");
                        }
                      }
                    }
                    else if (*v79 == *v78 && v79[1] == v78[1]) && *(&mut v79[2] as *mut i32) == *(&mut v78[2] as *mut i32) {
                      /* kuna: unstructured goto to label_10507ca88 */ panic!("kuna: unstructured goto to label_10507ca88");
                    }
                  }
                }
              }
              if __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector6locates_0EB4_(&mut v37,&mut v38,v39,&mut v35,&mut v40) != 0 {
                v41._8_8_ = v176;
                v41._0_8_ = v35;
                v144 = v177;
                if v123 != 2 { // branch-flip
                  if v123 != 1 { // branch-flip
                    if ((v123 == 0 && (v49 != 2)) && (v119 != core::ptr::null_mut__)) {
                      v45 = v119;
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v45 as i64 * 0x15,1); // crossjump-dupe
                    }
                  }
                  else if v124 != core::ptr::null_mut__ {
                    v61 = v121;
                    v45 = v124;
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v45 as i64 * 0x15,1);
                  }
                }
                else if 2 <= v122 {
                  (**((v49 + 0x20) as *mut *mut *const ()))(v121,v120,v124);
                }
                if (v8._0_8_ != 2 && (2 <= (v9._8_8_ as u64))) {
                  (**((v269 + 0x20) as *mut *mut *const ()))(v272,v270,v271);
                }
                /* kuna: unstructured goto to label_10507cc2c */ panic!("kuna: unstructured goto to label_10507cc2c");
              }
            }
// label_10507ca38:
            if __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector6locates_0EB4_(v8,&mut v38,v39,&mut v35,&mut v40) & 1 != 0 {
              /* kuna: unstructured goto to label_10507cc14 */ panic!("kuna: unstructured goto to label_10507cc14");
            }
            v45 = 0xffffffffffffffff as *mut i64;
          }
          else {
            if v123 != 2 { // branch-flip
              if v123 != 1 { // branch-flip
                if ((v123 == 0 && (v49 != 2)) && (v119 != core::ptr::null_mut__)) {
                  v44 = v119;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v44 as i64 * 0x15,1); // crossjump-dupe
                }
              }
              else if v124 != core::ptr::null_mut__ {
                v61 = v121;
                v44 = v124;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v44 as i64 * 0x15,1);
              }
            }
            else if 2 <= v122 {
              (**((v49 + 0x20) as *mut *mut *const ()))(v121,v120,v124);
            }
            if (v8._0_8_ != 2 && (2 <= (v9._8_8_ as u64))) {
              (**((v269 + 0x20) as *mut *mut *const ()))(v272,v270,v271);
            }
          }
        }
        else {
          v125 = v227;
          v126 = v233;
          v123 = v61;
          if v45 != 0xffffffffffffffff as *mut i64 {
            if v140 != 0x2 {
              v390 = v133;
              v391 = v134;
              v392 = v135;
              v393 = v136;
              v394 = v137;
              v395 = v138;
              v382 = v128;
              v384 = ((v129 as u64) >> 0x20) as u32;
              v383 = v129 as u32;
              v385 = v130._0_8_;
              v386 = v130._8_8_;
              v387._0_16_ = v6._0_16_;
              v388 = v131;
              v389 = v132;
              v396 = v139;
              v25 = v38;
              v381 = v127;
              v31 = v141;
              v247 = v142;
            }
            v119 = v232;
            v445 = v186;
            v446 = v187;
            v447 = v188._0_8_;
            v448 = v188._8_8_;
            v449 = v189;
            v450 = v190;
            v451 = v191;
            v452 = v192;
            v34._8_8_ = v179 as u64;
            v34._0_8_ = v178 as u64;
            v440._8_8_ = v181;
            v440._0_8_ = v180;
            v441 = v182;
            v442 = v183;
            v443 = v184;
            v444 = v185;
            v453 = 1;
            v454 = 0;
            v457 = v108;
            v458 = v108;
            v421 = v103;
            v422 = v100;
            v423 = 0;
            v424 = v107;
            v425 = v106;
            v426 = v105;
            v434 = v201;
            v435 = v202;
            v436 = v203;
            v437 = v204;
            v438 = v205;
            v427 = v193;
            v428 = v194;
            v429._8_8_ = v196;
            v429._0_8_ = v195;
            v430 = v197;
            v431 = v198;
            v432 = v199;
            v433 = v200;
            v456 = v99;
            v439 = v101;
            v398 = v97;
            v399 = v98;
            v400 = 0;
            v407 = v210;
            v408 = v211;
            v409 = v212;
            v410 = v213;
            v403 = v206;
            v404 = v207;
            v405 = v208;
            v406 = v209;
            v415 = v218;
            v416 = v219;
            v417 = v220;
            v418 = v221;
            v411 = v214;
            v412 = v215;
            v413 = v216;
            v414 = v217;
            v420 = v104;
            v419 = v102;
            v11._8_8_ = v389 as u64;
            v11._0_8_ = v388 as u64;
            v95[4] = v385;
            v95[5] = v386;
            *(&mut v95[6] as *mut [u8; 16]) = v387._0_16_;
            *v95 = v25 as u64;
            v95[1] = v381 as u64;
            v95[2] = v382;
            v95[3] = CONCAT44(v384,v383);
            v12._8_8_ = v393;
            v12._0_8_ = v392;
            v13._8_8_ = v395;
            v13._0_8_ = v394;
            *(&mut v95[0x10] as *mut u32) = v396;
            *(&mut v95[0xc] as *mut [u8; 16]) = v12._0_16_;
            *(&mut v95[0xe] as *mut [u8; 16]) = v13._0_16_;
            *(&mut v95[8] as *mut [u8; 16]) = v11._0_16_;
            v95[10] = v390;
            v95[0xb] = v391;
            v455 = v140;
            *v94 = v31;
            *(&mut v94[1] as *mut u8) = v247;
            v388 = v186;
            v389 = v187;
            v390 = v188._0_8_;
            v391 = v188._8_8_;
            v392 = v189;
            v393 = v190;
            v394 = v191;
            v395 = v192;
            v25 = v178;
            v381 = v179;
            v382 = v180;
            v384 = ((v181 as u64) >> 0x20) as u32;
            v383 = v181 as u32;
            v385 = v182;
            v386 = v183;
            v387._8_8_ = v185;
            v387._0_8_ = v184;
            v396 = 1;
            v397 &= 0xffffff00;
            v248 = 0;
            v247 = 0;
            v31 = 0;
            v24 = v45;
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v25,&mut v31);
            v15 = v248;
            v61 = CONCAT53(v248,CONCAT12(v247,v31));
            if v143._0_8_ == 0 {
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v39,1,&mut v27,1);
            }
            v42 = 0;
            v58 = 0;
            v52 = (v15 >> 0x23) as u64 | v61 << 5;
            v48 = ((v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0) ^ 1) * 0x517cc1b727220a95;
            v62 = v39._0_8_;
            v64 = v39._8_8_;
            v46 = (v48 >> 0x38) as u8;
            v47 = v46 >> 1;
            v48 &= v39._8_8_;
            v61 = *((v39._0_8_ + v48) as *mut i64);
            v52 = CONCAT17(-(((v61 as u64) >> 0x38) as u8 == v47),CONCAT16(-(((v61 as u64) >> 0x30) as u8 == v47),CONCAT15(-(((v61 as u64) >> 0x28) as u8 == v47),CONCAT14(-(((v61 as u64) >> 0x20) as u8 == v47),CONCAT13(-(((v61 as u64) >> 0x18) as u8 == v47),CONCAT12(-(((v61 as u64) >> 0x10) as u8 == v47),CONCAT11(-(((v61 as u64) >> 8) as u8 == v47),-(v61 as u8 == v47)))))))) & 0x8080808080808080;
// label_10507b988:
            if v52 != 0 {
              v57 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
              v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
              if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(&mut v25,(v62 + ((v48 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v64) * -0x11 + -0x11) * 8) as *mut i64) & 1 == 0 {
                v52 = v52 - 1 & v52;
                /* kuna: unstructured goto to label_10507b988 */ panic!("kuna: unstructured goto to label_10507b988");
              }
              /* kuna: unstructured goto to label_10507bc30 */ panic!("kuna: unstructured goto to label_10507bc30");
            }
            v65 = ((v61 as u64) >> 8) as u8;
            v67 = ((v61 as u64) >> 0x10) as u8;
            v69 = ((v61 as u64) >> 0x18) as u8;
            v71 = ((v61 as u64) >> 0x20) as u8;
            v73 = ((v61 as u64) >> 0x28) as u8;
            v75 = ((v61 as u64) >> 0x30) as u8;
            if !v42 {
              v52 = CONCAT17(-(v61 < 0),CONCAT16(-(v75 < b'\0'),CONCAT15(-(v73 < b'\0'),CONCAT14(-(v71 < b'\0'),CONCAT13(-(v69 < b'\0'),CONCAT12(-(v67 < b'\0'),CONCAT11(-(v65 < b'\0'),-((v61 as u8) < b'\0'))))))));
              if v52 != 0 {
                v49 = (v52 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v52 & 0x5555555555555555) << 1;
                v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
                v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
                v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
                v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
                v49 = v48 + ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) & v64;
                /* kuna: unstructured goto to label_10507b9ec */ panic!("kuna: unstructured goto to label_10507b9ec");
              }
              v42 = 0;
// label_10507ba0c:
              v58 += 8;
              v48 = v58 + v48 & v64;
              v61 = *((v62 + v48) as *mut i64);
              v52 = CONCAT17(-(((v61 as u64) >> 0x38) as u8 == v47),CONCAT16(-(((v61 as u64) >> 0x30) as u8 == v47),CONCAT15(-(((v61 as u64) >> 0x28) as u8 == v47),CONCAT14(-(((v61 as u64) >> 0x20) as u8 == v47),CONCAT13(-(((v61 as u64) >> 0x18) as u8 == v47),CONCAT12(-(((v61 as u64) >> 0x10) as u8 == v47),CONCAT11(-(((v61 as u64) >> 8) as u8 == v47),-(v61 as u8 == v47)))))))) & 0x8080808080808080;
              /* kuna: unstructured goto to label_10507b988 */ panic!("kuna: unstructured goto to label_10507b988");
            }
// label_10507b9ec:
            if NEON_umaxv(CONCAT17(-(((v61 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(v75 == 0xff),CONCAT15(-(v73 == 0xff),CONCAT14(-(v71 == 0xff),CONCAT13(-(v69 == 0xff),CONCAT12(-(v67 == 0xff),CONCAT11(-(v65 == 0xff),-(v61 as u8 == 0xff)))))))),1) & 1 == 0 {
              v42 = 1;
              /* kuna: unstructured goto to label_10507ba0c */ panic!("kuna: unstructured goto to label_10507ba0c");
            }
            v52 = *((v62 + v49) as *mut u8) as u64;
            if b'\0' <= *((v62 + v49) as *mut u8) {
              v61 = *(v62 as *mut i64);
              v49 = CONCAT17(-(v61 < 0),CONCAT16(-((((v61 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v61 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v61 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v61 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v61 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v61 as u64) >> 8) as u8) < b'\0'),-((v61 as u8) < b'\0'))))))));
              v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
              v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
              v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
              v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
              v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
              v49 = (LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3;
              v52 = *((v62 + v49) as *mut u8) as u64;
            }
            *((v62 + v49) as *mut u8) = v46 >> 1;
            *((v62 + (v49 - 8 & v64) + 8) as *mut u8) = v46 >> 1;
            v143._8_8_ += 1;
            v143._0_8_ -= v52 & 1;
            *((v62 + (v49 * -0x11 + -0x11) * 8) as *mut *mut i64) = v25;
            *((v62 + (v49 * -0x11 + -0x10) * 8) as *mut *mut i64) = v381;
            *((v62 + (v49 * -0x11 + -0xf) * 8) as *mut u64) = v382;
            *((v62 + (v49 * -0x11 + -0xe) * 8) as *mut i64) = CONCAT44(v384,v383);
            *((v62 + (v49 * -0x11 + -9) * 8) as *mut *mut i64) = v388;
            *((v62 + (v49 * -0x11 + -8) * 8) as *mut *mut i64) = v389;
            *((v62 + (v49 * -0x11 + -0xb) * 8) as *mut u64) = v387._0_8_;
            *((v62 + (v49 * -0x11 + -10) * 8) as *mut u64) = v387._8_8_;
            *((v62 + (v49 * -0x11 + -0xd) * 8) as *mut i64) = v385;
            *((v62 + (v49 * -0x11 + -0xc) * 8) as *mut i64) = v386;
            *((v62 + (v49 * -0x11 + -7) * 8) as *mut u64) = v390;
            *((v62 + (v49 * -0x11 + -6) * 8) as *mut u64) = v391;
            *((v62 + (v49 * -0x11 + -1) * 8) as *mut i64) = CONCAT44(v397,v396);
            *((v62 + (v49 * -0x11 + -3) * 8) as *mut u64) = v394;
            *((v62 + (v49 * -0x11 + -2) * 8) as *mut u64) = v395;
            *((v62 + (v49 * -0x11 + -5) * 8) as *mut u64) = v392;
            *((v62 + (v49 * -0x11 + -4) * 8) as *mut u64) = v393;
// label_10507bc30:
            v131 = v186;
            v132 = v187;
            v133 = v188._0_8_;
            v134 = v188._8_8_;
            v135 = v189;
            v136 = v190;
            v137 = v191;
            v138 = v192;
            v38 = v178;
            v127 = v179;
            v128 = v180;
            v129 = v181;
            v130._8_8_ = v183;
            v130._0_8_ = v182;
            v6._8_8_ = v185;
            v6._0_8_ = v184;
            v139 = 1;
            v140 = b'\0';
            if v112 != 0 { // branch-flip
              v25 = core::ptr::null_mut__;
              __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v34,&mut v25);
              v49 = v125;
              v61 = 0;
              v52 = v454 as u64 ^ ((v25 as u64) >> 0x3b | (v25 as i64) << 5);
              v48 = (v453 as u64 ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
              v46 = (v48 >> 0x39) as u8;
              v48 &= v93;
              v62 = *((v92 + v48) as *mut u64);
              v52 = CONCAT17(-(((v62 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v62 as u64) >> 8) as u8 == v46),-(v62 as u8 == v46)))))))) & 0x8080808080808080;
// label_10507bcf0:
              if v52 == 0 {
                if NEON_umaxv(CONCAT17(-(((v62 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v62 as u64) >> 8) as u8 == 0xff),-(v62 as u8 == 0xff)))))))),1) & 1 == 0 {
                  v61 += 8;
                  v48 = v48 + v61 & v93;
                  v62 = *((v92 + v48) as *mut u64);
                  v52 = CONCAT17(-(((v62 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v62 as u64) >> 8) as u8 == v46),-(v62 as u8 == v46)))))))) & 0x8080808080808080;
                  /* kuna: unstructured goto to label_10507bcf0 */ panic!("kuna: unstructured goto to label_10507bcf0");
                }
                /* kuna: unstructured goto to label_10507bdb4 */ panic!("kuna: unstructured goto to label_10507bdb4");
              }
              v57 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
              v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
              v58 = v92 + (v48 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v93) * -0x88;
              if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(v34,v58 + -0x88) & 1 == 0 {
                v52 = v52 - 1 & v52;
                /* kuna: unstructured goto to label_10507bcf0 */ panic!("kuna: unstructured goto to label_10507bcf0");
              }
              v27 -= 1;
// label_10507bdb4:
              v61 = v27;
              v58 = v126;
              if v27 == 0 {
                /* kuna: unstructured goto to label_10507bdc8 */ panic!("kuna: unstructured goto to label_10507bdc8");
              }
// label_10507bdb8:
              if v28 < v457 {
                /* kuna: unstructured goto to label_10507bdc8 */ panic!("kuna: unstructured goto to label_10507bdc8");
              }
              v48 = 0;
              v52 = v29;
              v61 = v177;
              if v177 == v35 {
                /* kuna: unstructured goto to label_10507bdec */ panic!("kuna: unstructured goto to label_10507bdec");
              }
            }
            else {
              v61 = v27;
              v58 = v126;
              v49 = v125;
              if v27 != 0 {
                /* kuna: unstructured goto to label_10507bdb8 */ panic!("kuna: unstructured goto to label_10507bdb8");
              }
// label_10507bdc8:
              v48 = (v61 == 0) as u64;
              v29 += 1;
              v52 = v29;
              v61 = v177;
              if v177 == v35 {
// label_10507bdec:
                v61 = v177;
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateE8grow_oneBQ_(&mut v35);
              }
            }
            memmove((v176 + v61 * 0x2b8) as *mut (),&mut v24,0x2b8);
            v177 = v61 + 1;
            a1 = v115;
            v44 = v119;
            if v48 < v52 {
              v41._8_8_ = v176;
              v41._0_8_ = v35;
              v144 = v177;
              if v124 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v121,v124 as i64 * 0x15,1);
              }
              /* kuna: unstructured goto to label_10507cc2c */ panic!("kuna: unstructured goto to label_10507cc2c");
            }
          }
          if *v44 != 0xf { // branch-flip
            v45 = 0xffffffffffffffff as *mut i64;
          }
          else {
            if *((a1 + 0x1628) as *mut i64) != 0 {
              v24 = core::ptr::null_mut__;
              __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v44[0xe6],&mut v24);
              v61 = 0;
              v48 = *((a1 + 0x1618) as *mut u64);
              v59 = *((a1 + 0x1610) as *mut i64);
              v46 = ((v24 as u64) >> 0x39) as u8;
              v114 = (v44 as i64 + 0x791) as *mut i64;
              v52 = v24 as u64 & v48;
              v62 = *((v59 + v52) as *mut u64);
              v49 = CONCAT17(-(((v62 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v62 as u64) >> 8) as u8 == v46),-(v62 as u8 == v46))))))));
              v58 = v110;
              loop {
                v49 &= 0x8080808080808080;
                v110 = v58;
                if v49 != 0 {
                  v65 = *(&mut v44[0xe6] as *mut u8);
                  v110 = v61;
                  if v65 != 0x2 { // branch-flip
                    loop {
                      v110 = v58;
                      v57 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                      v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
                      v58 = v59 + (v52 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v48) * -0x80;
                      if (v65 == *((v58 + -0x80) as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v44[0xe7],v58 + -0x78) & 1 != 0)) {
                        v45 = 0xffffffffffffffff as *mut i64;
                        a1 = v115;
                        v58 = v126;
                        /* kuna: unstructured goto to label_10507c124 */ panic!("kuna: unstructured goto to label_10507c124");
                      }
                      v49 = v49 - 1 & v49;
                      v58 = v110;
                      if !(v49 != 0) {
                        break;
                      }
                    }
                  }
                  else {
                    loop {
                      v57 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                      v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
                      v61 = v59 + (v52 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v48) * -0x80;
                      if (((*((v61 + -0x80) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v44[0xe7],v61 + -0x78) != 0)) && (*(&mut v44[0xf5] as *mut u8) == *((v61 + -8) as *mut u8))) && ((v44[0xf1] == *((v61 + -0x28) as *mut i64) && (*(&mut v44[0xf2] as *mut u8) == *((v61 + -0x20) as *mut u8))))) {
                        if *(&mut v44[0xf2] as *mut u8) != b'\0' { // branch-flip
                          v42 = v114[1] == *((v61 + -0x17) as *mut i64) && *v114 == *((v61 + -0x1f) as *mut i64);
                        }
                        else {
                          v42 = 0;
                          if *v114 == *((v61 + -0x1f) as *mut i64) && v114[1] == *((v61 + -0x17) as *mut i64) {
                            v42 = *(&mut v114[2] as *mut i32) == *((v61 + -0xf) as *mut i32);
                          }
                        }
                        if ((v42 && (v44[0xf0] == *((v61 + -0x30) as *mut i64))) && (*((v44 as i64 + 0x731) as *mut u8) == *((v61 + -0x7f) as *mut u8))) {
                          v45 = 0xffffffffffffffff as *mut i64;
                          a1 = v115;
                          v58 = v126;
                          /* kuna: unstructured goto to label_10507c124 */ panic!("kuna: unstructured goto to label_10507c124");
                        }
                      }
                      v49 = v49 - 1 & v49;
                      v61 = v110;
                      if !(v49 != 0) {
                        break;
                      }
                    }
                  }
                }
                a1 = v115;
                if NEON_umaxv(CONCAT17(-(((v62 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v62 as u64) >> 8) as u8 == 0xff),-(v62 as u8 == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v61 += 8;
                v52 = v52 + v61 & v48;
                v62 = *((v59 + v52) as *mut u64);
                v49 = CONCAT17(-(((v62 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v62 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v62 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v62 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v62 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v62 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v62 as u64) >> 8) as u8 == v46),-(v62 as u8 == v46))))))));
                v58 = v110;
              }
            }
            if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_ECsd3o7nXBhynO_6thread(a1 + 0x1478,&mut v44[0xe6]) != 0 { // branch-flip
              v108 = v116;
              if v118 as u64 & 1 == 0 {
                v108 = v117;
              }
              v388 = v44[0xee] as *mut i64;
              v389 = v44[0xef] as *mut i64;
              v390 = v44[0xf0];
              v391 = v44[0xf1];
              v392 = v44[0xf2];
              v393 = v44[0xf3];
              v394 = v44[0xf4];
              v395 = v44[0xf5];
              v25 = v44[0xe6] as *mut i64;
              v381 = v44[0xe7] as *mut i64;
              v382 = v44[0xe8];
              v400 = v44[0xe9];
              v385 = *(*(&mut v44[0xea] as *mut [u8; 16]) as *mut i64);
              v386 = v44[0xeb];
              v401._0_16_ = *(&mut v44[0xea] as *mut [u8; 16]);
              v387._0_16_ = *(&mut v44[0xec] as *mut [u8; 16]);
              v402._0_16_ = *(&mut v44[0xec] as *mut [u8; 16]);
              v384 = (v400 >> 0x20) as u32;
              v383 = v400 as u32;
              v107 = v44[0xe6];
              v106 = v44[0xe7];
              v105 = v44[0xe8];
              v104 = v118;
              v33 = v44[0xf1] as *mut i64;
              v253 = v44[0xf2] as *mut i64;
              v254 = v44[0xf3];
              v255 = v44[0xf4];
              v256 = v44[0xf5];
              v61 = v44[0xe9];
              v249 = v44[0xea];
              v250 = v44[0xeb];
              v251 = v44[0xec];
              v248 = ((v61 as u64) >> 0x18) as [u8; 5];
              v247 = ((v61 as u64) >> 0x10) as u8;
              v31 = v61 as u16;
              v102 = v117;
              v103 = v116;
              v252._0_16_ = *(&mut v44[0xed] as *mut [u8; 16]);
              v10._0_16_ = *(&mut v44[0xef] as *mut [u8; 16]);
              v97 = v116;
              v98 = v122;
              v100 = v122;
              v101 = v117;
              v45 = v118;
              v99 = v44;
              v24 = v25;
              v398 = v381;
              v399 = v382;
              v403 = v388;
              v404 = v389;
              v405 = v390;
              v406 = v391;
              v407 = v392;
              v408 = v393;
              v409 = v394;
              v410 = v395;
            }
            else {
              v45 = 0xffffffffffffffff as *mut i64;
            }
            v58 = v126;
// label_10507c124:
            v49 = v125;
          }
          v193 = CONCAT53(v248,CONCAT12(v247,v31));
          v181 = CONCAT44(v384,v383);
          v188._8_8_ = v391;
          v188._0_8_ = v390;
          v61 = v123;
          v59 = v121;
          v3 = v124;
          v178 = v25;
          v179 = v381;
          v180 = v382;
          v182 = v385;
          v183 = v386;
          v184 = v387._0_8_;
          v185 = v387._8_8_;
          v186 = v388;
          v187 = v389;
          v189 = v392;
          v190 = v393;
          v191 = v394;
          v192 = v395;
          v194 = v249;
          v195 = v250;
          v196 = v251;
          v197 = v252._0_8_;
          v198 = v252._8_8_;
          v199 = v10._0_8_;
          v200 = v10._8_8_;
          v201 = v33;
          v202 = v253;
          v203 = v254;
          v204 = v255;
          v205 = v256;
          v206 = v24;
          v207 = v398;
          v208 = v399;
          v209 = v400;
          v210 = v401._0_8_;
          v211 = v401._8_8_;
          v212 = v402._0_8_;
          v213 = v402._8_8_;
          v214 = v403;
          v215 = v404;
          v216 = v405;
          v217 = v406;
          v218 = v407;
          v219 = v408;
          v220 = v409;
          v221 = v410;
// label_10507c1d4:
          v121 = v59;
          v124 = v3;
          if v61 != 2 { // branch-flip
            if v61 != 1 { // branch-flip
              if v61 == 0 {
                /* kuna: unstructured goto to label_10507c1e4 */ panic!("kuna: unstructured goto to label_10507c1e4");
              }
            }
            else if v3 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10507b690 */ panic!("kuna: unstructured goto to label_10507b690");
            }
          }
          else if 2 <= v122 {
            (**((v49 + 0x20) as *mut *mut *const ()))(v59,v120,v3);
          }
        }
      }
      else {
// label_10507c1e4:
        v59 = v58;
        if v49 != 2 {
          if v44 != core::ptr::null_mut__ {
            v3 = v44;
// label_10507b690:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v3 as i64 * 0x15,1);
          }
        }
      }
      __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v30,&mut v26);
      if !(v223 != 0xffffffffffffffff) {
        break;
      }
    }
    if v45 != 0xffffffffffffffff as *mut i64 {
      v398 = v97;
      v399 = v98;
      v400 = 0;
      v411 = v214;
      v412 = v215;
      v413 = v216;
      v414 = v217;
      v415 = v218;
      v416 = v219;
      v417 = v220;
      v418 = v221;
      v403 = v206;
      v404 = v207;
      v405 = v208;
      v406 = v209;
      v407 = v210;
      v408 = v211;
      v409 = v212;
      v410 = v213;
      v419 = v102;
      v420 = v104;
      v421 = v103;
      v422 = v100;
      v423 = 0;
      v424 = v107;
      v425 = v106;
      v426 = v105;
      v434 = v201;
      v435 = v202;
      v436 = v203;
      v437 = v204;
      v438 = v205;
      v429._8_8_ = v196;
      v429._0_8_ = v195;
      v427 = v193;
      v428 = v194;
      v430 = v197;
      v431 = v198;
      v432 = v199;
      v433 = v200;
      v449 = v189;
      v450 = v190;
      v451 = v191;
      v452 = v192;
      v445 = v186;
      v446 = v187;
      v447 = v188._0_8_;
      v448 = v188._8_8_;
      v441 = v182;
      v442 = v183;
      v443 = v184;
      v444 = v185;
      v440._8_8_ = v181;
      v440._0_8_ = v180;
      v34._8_8_ = v179 as u64;
      v34._0_8_ = v178 as u64;
      v453 = 1;
      v454 = 0;
      v455 = 0x2;
      v439 = v101;
      v456 = v99;
      v457 = v108;
      v458 = v108;
      v24 = v45;
      __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector6locates_0EB4_(&mut v24,&mut v38,v39,&mut v35,&mut v40);
    }
  }
// label_10507cc14:
  v41._8_8_ = v176;
  v41._0_8_ = v35;
  v144 = v177;
// label_10507cc2c:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkEBF_(&mut v26);
  if v144 == 0 {
    /* kuna: unstructured goto to label_10507d1a8 */ panic!("kuna: unstructured goto to label_10507d1a8");
  }
  v45 = v28;
  v62 = v41._8_8_;
  v61 = v144 * 0x2b8;
  if v112 != 0 { // branch-flip
    v58 = 0;
    v126 = v41._8_8_ + v61;
    v61 = v41._8_8_;
    loop {
      v59 = v61 + 0x2b8;
      v26 = 0;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v61 + 400,&mut v26);
      v60 = 0;
      v49 = *((v61 + 0x214) as *mut u8) as u64 ^ (v26 >> 0x3b | v26 << 5);
      v52 = (*((v61 + 0x210) as *mut u32) as u64 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v46 = (v52 >> 0x39) as u8;
      v52 &= v93;
      v64 = *((v92 + v52) as *mut u64);
      v49 = CONCAT17(-(((v64 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v64 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v64 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v64 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v64 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v64 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v64 as u64) >> 8) as u8 == v46),-(v64 as u8 == v46)))))))) & 0x8080808080808080;
// label_10507cccc:
      if v49 != 0 {
        v48 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
        v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
        v1 = v92 + (v52 + ((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) & v93) * -0x88;
        if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(v61 + 400,v1 + -0x88) & 1 == 0 {
          v49 = v49 - 1 & v49;
          /* kuna: unstructured goto to label_10507cccc */ panic!("kuna: unstructured goto to label_10507cccc");
        }
        /* kuna: unstructured goto to label_10507cd7c */ panic!("kuna: unstructured goto to label_10507cd7c");
      }
      if NEON_umaxv(CONCAT17(-(((v64 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v64 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v64 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v64 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v64 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v64 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v64 as u64) >> 8) as u8 == 0xff),-(v64 as u8 == 0xff)))))))),1) & 1 == 0 {
        v60 += 8;
        v52 = v52 + v60 & v93;
        v64 = *((v92 + v52) as *mut u64);
        v49 = CONCAT17(-(((v64 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v64 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v64 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v64 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v64 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v64 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v64 as u64) >> 8) as u8 == v46),-(v64 as u8 == v46)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_10507cccc */ panic!("kuna: unstructured goto to label_10507cccc");
      }
      if v45 <= *((v61 + 0x2a8) as *mut *mut i64) {
        /* kuna: unstructured goto to label_10507cd7c */ panic!("kuna: unstructured goto to label_10507cd7c");
      }
      v42 = 0;
      v58 += 1;
      v61 = v59;
      if !(v59 != v126) {
        break;
      }
    }
  }
  else {
    v58 = 0;
    v51 = (v41._8_8_ + 0x2a8) as *mut u64;
    loop {
      if v28 <= (*v51 as *mut i64) {
        /* kuna: unstructured goto to label_10507cd7c */ panic!("kuna: unstructured goto to label_10507cd7c");
      }
      v51 = &mut v51[0x57];
      v58 += 1;
      v61 -= 0x2b8;
      if !(v61 != 0) {
        break;
      }
    }
    v42 = 0;
  }
// label_10507cd84:
  if v84 & 1 == 0 {
    if v112 != 0 {
      v26 = 0;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v62 + 400,&mut v26);
      v61 = 0;
      v46 = *((v62 + 0x214) as *mut u8);
      v49 = v46 as u64 ^ (v26 >> 0x3b | v26 << 5);
      v43 = *((v62 + 0x210) as *mut u32);
      v49 = (v43 as u64 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v47 = (v49 >> 0x39) as u8;
      loop {
        v48 = v93;
        v58 = v92;
        v49 &= v93;
        v64 = *((v92 + v49) as *mut u64);
        v66 = ((v64 as u64) >> 8) as u8;
        v68 = ((v64 as u64) >> 0x10) as u8;
        v70 = ((v64 as u64) >> 0x18) as u8;
        v72 = ((v64 as u64) >> 0x20) as u8;
        v74 = ((v64 as u64) >> 0x28) as u8;
        v76 = ((v64 as u64) >> 0x30) as u8;
        v77 = ((v64 as u64) >> 0x38) as u8;
        v52 = CONCAT17(-(v77 == v47),CONCAT16(-(v76 == v47),CONCAT15(-(v74 == v47),CONCAT14(-(v72 == v47),CONCAT13(-(v70 == v47),CONCAT12(-(v68 == v47),CONCAT11(-(v66 == v47),-(v64 as u8 == v47)))))))) & 0x8080808080808080;
        while v52 != 0 {
          v57 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
          v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
          if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(v62 + 400,v58 + (v49 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v48) * -0x88 + -0x88) & 1 != 0 {
            v61 = v115;
            if *((v115 + 0x16c8) as *mut i64) == 0 {
              /* kuna: unstructured goto to label_10507d0dc */ panic!("kuna: unstructured goto to label_10507d0dc");
            }
            v26 = 0;
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v62 + 400,&mut v26);
            v58 = 0;
            v49 = v46 as u64 ^ (v26 >> 0x3b | v26 << 5);
            v52 = (v43 as u64 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v48 = *((v61 + 0x16b8) as *mut u64);
            v61 = *((v61 + 0x16b0) as *mut i64);
            v46 = (v52 >> 0x39) as u8;
            v52 &= v48;
            v64 = *((v61 + v52) as *mut u64);
            v49 = CONCAT17(-(((v64 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v64 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v64 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v64 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v64 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v64 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v64 as u64) >> 8) as u8 == v46),-(v64 as u8 == v46)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_10507d06c */ panic!("kuna: unstructured goto to label_10507d06c");
          }
          v52 = v52 - 1 & v52;
        }
        if NEON_umaxv(CONCAT17(-(v77 == 0xff),CONCAT16(-(v76 == 0xff),CONCAT15(-(v74 == 0xff),CONCAT14(-(v72 == 0xff),CONCAT13(-(v70 == 0xff),CONCAT12(-(v68 == 0xff),CONCAT11(-(v66 == 0xff),-(v64 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v61 += 8;
        v49 += v61;
      }
    }
    /* kuna: unstructured goto to label_10507d1a8 */ panic!("kuna: unstructured goto to label_10507d1a8");
  }
  v2 = 0;
  if v90 != core::ptr::null_mut__ {
    v2 = v42;
  }
  if !v2 {
    /* kuna: unstructured goto to label_10507d1a8 */ panic!("kuna: unstructured goto to label_10507d1a8");
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(v41);
  if v41._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v41._0_8_ * 0x2b8,8);
  }
  a1 = v115;
  if (v39._8_8_ != 0 && (v61 = v39._8_8_ * 0x89 + 0x91, v61 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39._0_8_ + v39._8_8_ * -0x88 + -0x88,v61,8);
  }
  v91 <<= 2;
  /* kuna: unstructured goto to label_10507b414 */ panic!("kuna: unstructured goto to label_10507b414");
// label_10507c4c0:
  v61 = v123;
  v45 = v114;
  a1 = v115;
  v44 = v119;
  v58 = v126;
  v49 = v125;
  v59 = v121;
  v3 = v124;
  if (v96 == 2 || (v251 <= 1)) {
    /* kuna: unstructured goto to label_10507c1d4 */ panic!("kuna: unstructured goto to label_10507c1d4");
  }
  /* kuna: unstructured goto to label_10507c4e4 */ panic!("kuna: unstructured goto to label_10507c4e4");
// label_10507cd7c:
  v42 = v58 == 0;
  /* kuna: unstructured goto to label_10507cd84 */ panic!("kuna: unstructured goto to label_10507cd84");
// label_10507d06c:
  if v49 == 0 {
    if NEON_umaxv(CONCAT17(-(((v64 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v64 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v64 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v64 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v64 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v64 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v64 as u64) >> 8) as u8 == 0xff),-(v64 as u8 == 0xff)))))))),1) & 1 == 0 {
      v58 += 8;
      v52 = v52 + v58 & v48;
      v64 = *((v61 + v52) as *mut u64);
      v49 = CONCAT17(-(((v64 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v64 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v64 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v64 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v64 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v64 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v64 as u64) >> 8) as u8 == v46),-(v64 as u8 == v46)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_10507d06c */ panic!("kuna: unstructured goto to label_10507d06c");
    }
// label_10507d0dc:
    v65 = 0x2;
// label_10507d15c:
    *((v62 + 0x298) as *mut u32) = v163;
    *((v62 + 0x278) as *mut u64) = v159;
    *((v62 + 0x280) as *mut u64) = v160;
    *((v62 + 0x288) as *mut u64) = v161;
    *((v62 + 0x290) as *mut u64) = v162;
    *((v62 + 0x238) as *mut u64) = v151;
    *((v62 + 0x240) as *mut u64) = v152;
    *((v62 + 0x248) as *mut u64) = v153;
    *((v62 + 0x250) as *mut u64) = v154;
    *((v62 + 600) as *mut u64) = v155;
    *((v62 + 0x260) as *mut u64) = v156;
    *((v62 + 0x268) as *mut u64) = v157;
    *((v62 + 0x270) as *mut u64) = v158;
    *((v62 + 0x218) as *mut u64) = v26;
    *((v62 + 0x220) as *mut u64) = v148;
    *((v62 + 0x228) as *mut u64) = v149;
    *((v62 + 0x230) as *mut u64) = v150;
    *((v62 + 0x29c) as *mut u8) = v65;
    *((v62 + 0x29d) as *mut u16) = v24 as u16;
    *((v62 + 0x29f) as *mut u8) = v24._2_1_;
// label_10507d1a8:
    *v80 = v41._0_16_;
    *(v80[1] as *mut i64) = v144;
    *(&mut v80[1][8] as *mut *mut i64) = v90;
    v61 = v39._8_8_ * 0x89 + 0x91;
    if !(v39._8_8_ == 0 || v61 == 0) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39._0_8_ + v39._8_8_ * -0x88 + -0x88,v61,8);
      return;
    }
    return;
  }
  v57 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
  v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
  v59 = v61 + (v52 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v48) * -0x3d8;
  if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(v62 + 400,v59 + -0x3d8) & 1 != 0 {
    v65 = *((v59 + -0x244) as *mut u8);
    if v65 != 0x2 {
      v157 = *((v59 + -0x278) as *mut u64);
      v158 = *((v59 + -0x270) as *mut u64);
      v159 = *((v59 + -0x268) as *mut u64);
      v160 = *((v59 + -0x260) as *mut u64);
      v161 = *((v59 + -600) as *mut u64);
      v162 = *((v59 + -0x250) as *mut u64);
      v163 = *((v59 + -0x248) as *mut u32);
      v149 = *((v59 + -0x2b8) as *mut u64);
      v150 = *((v59 + -0x2b0) as *mut u64);
      v151 = *((v59 + -0x2a8) as *mut u64);
      v152 = *((v59 + -0x2a0) as *mut u64);
      v153 = *((v59 + -0x298) as *mut u64);
      v154 = *((v59 + -0x290) as *mut u64);
      v155 = *((v59 + -0x288) as *mut u64);
      v156 = *((v59 + -0x280) as *mut u64);
      v26 = *((v59 + -0x2c8) as *mut u64);
      v148 = *((v59 + -0x2c0) as *mut u64);
      v24 = CONCAT53(v24._3_5_,*((v59 + -0x243) as *mut [u8; 3])) as *mut i64;
    }
    /* kuna: unstructured goto to label_10507d15c */ panic!("kuna: unstructured goto to label_10507d15c");
  }
  v49 = v49 - 1 & v49;
  /* kuna: unstructured goto to label_10507d06c */ panic!("kuna: unstructured goto to label_10507d06c");
}
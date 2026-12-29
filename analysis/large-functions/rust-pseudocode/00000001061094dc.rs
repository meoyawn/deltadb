// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1061094dc
// Symbol: __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client12history_sync
// Demangled: <deltadb::client::Client>::history_sync

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client12history_sync(mut a0: *mut u64, mut a1: *mut [u8; 16]) -> *mut i64
{
  let mut v1: *mut *const (); // q0 | stack - 0x6c48 | stack - 0xa2f8 | stack - 0xa31f | stack - 0xa346 | stack - 0xa36d | stack - 0xa394 | stack - 0xa4a8 | x0
  let mut v2: u64; // x14 | x15
  let mut v3: bool; // tmp
  let mut v4: u8; // tmp_ldwn | w8
  let mut v5: u64; // d1 | stack - 0x6c40 | stack - 0xa2f0 | stack - 0xa317 | stack - 0xa33e | stack - 0xa365 | stack - 0xa38c | stack - 0xa4c0 | x9
  let mut v6: u64; // x10
  let mut v7: u64; // tmp
  let mut v8: *mut i64; // d0 | stack - 0xa2e0
  let mut v9: [u8; 16]; // q0 | stack - 0xa420
  let mut v10: [u8; 16]; // q0 | q1 | ram 0x1099441f0 | stack - 0x6c40 | stack - 0xa4c0 | stack - 0xb0
  let mut v11: [u8; 16]; // q0 | stack - 0x25d0
  let mut v12: [u8; 16]; // q0 | stack - 0x4e50
  let mut v13: [u8; 16]; // q0 | stack - 0xa3e0
  let mut v14: *mut *const (); // d1 | stack - 0x6c48 | stack - 0xa4a0 | x0
  let mut v15: [u8; 7]; // stack - 0x6c38
  let mut v16: u8; // stack - 0x6c31
  let mut v17: [u8; 7]; // stack - 0x6c30
  let mut v18: u8; // stack - 0x6c10
  let mut v19: *mut [u8; 16]; // stack - 0x25b8 | stack - 0x4e38
  let mut v20: u8; // stack - 0x4e18
  let mut v21: u64; // stack - 0x25c0 | stack - 0x4e40
  let mut v22: *mut [u8; 16]; // stack - 0x25b8
  let mut v23: u8; // stack - 0x2598
  let mut v24: u8; // stack - 0x78
  let mut v25: u64; // stack - 0x25c0
  let mut v26: *mut i64; // stack - 0xa2e0 | x26
  let mut v27: *mut i64; // stack - 0xa2e0 | x24
  let mut v28: *mut i64; // tmp
  let mut v29: *mut i64; // tmp
  let mut v30: u64; // d0 | d2 | stack - 0x6ce0
  let mut v31: *mut i64; // d0 | d1 | stack - 0x6c50 | stack - 0xa300 | stack - 0xa327 | stack - 0xa34e | stack - 0xa375 | stack - 0xa39c | stack - 0xa4b0 | stack - 0xa4e0 | x0 | x25 | x8 | x9
  let mut v32: [u8; 16]; // d1 | q0 | q1 | q2 | ram 0x1099441e0 | stack - 0x6c50 | stack - 0xa480 | stack - 0xa4b0
  let mut v33: *mut i64; // d0 | d1 | stack - 0xa2e0 | x0 | x20 | x24 | x26 | x8
  let mut v34: [u8; 16]; // d0 | q0 | stack - 0xa400
  let mut v35: *mut i64; // d0 | d1 | stack - 0x6c80 | x8
  let mut v36: *mut *const (); // q0 | q1 | stack - 0x6c48 | stack - 0x6c78 | stack - 0x6ca8 | stack - 0x6cd8 | stack - 0xa2d8 | x8
  let mut v37: u64; // d0 | d2 | stack - 0x6cb0
  let mut v38: *mut i64; // d0 | stack - 0x6c50 | stack - 0x9d00 | stack - 0xa278 | stack - 0xa2b8 | stack - 0xa2e0 | stack - 0xa4d8 | stack - 0xa520 | x0 | x1 | x10 | x20
  let mut v39: *mut [u8; 16]; // stack - 0x4e38 | x0 | x1 | x19 | x21 | x22
  let mut v40: *mut [u8; 16]; // x1
  let mut v41: *mut i64; // stack - 0x6c50 | stack - 0xa2b8 | stack - 0xa4d8 | x0 | x1 | x10 | x20 | x8 | x9
  let mut v42: *mut i64; // stack - 0xa2b8 | stack - 0xa4d8 | stack - 0xa520 | x1 | x10 | x20 | x8
  let mut v43: u64; // x1
  let mut v44: u64; // x1
  let mut v45: u64; // x1
  let mut v46: u64; // x1
  let mut v47: u64; // x1
  let mut v48: u64; // x1
  let mut v49: u64; // x1
  let mut v50: u64; // x1
  let mut v51: u64; // x1
  let mut v52: u64; // x1
  let mut v53: u64; // x1
  let mut v54: u64; // x1
  let mut v55: u64; // x1
  let mut v56: u64; // stack - 0x4e40 | x1
  let mut v57: i64; // stack - 0x6c40 | stack - 0xa2f0 | stack - 0xa490 | tmp_ldxn | x0 | x1 | x11 | x21 | x22 | x24 | x8
  let mut v58: i64; // q1 | stack - 0x6c40 | stack - 0xa498 | tmp_ldxn | x10 | x11 | x8
  let mut v59: u64; // x11 | x14
  let mut v60: i64; // x12
  let mut v61: u8; // b0 | d0 | h0 | s0 | w13 | w14
  let mut v62: u64; // x11 | x13
  let mut v63: i64; // x15 | x16
  let mut v64: *mut u64; // stack - 0xa518 | x21
  let mut v65: *mut u64; // stack - 0xa518 | x21
  let mut v66: *mut *const (); // stack - 0x9cf8 | stack - 0xa270 | stack - 0xa2d8 | x0 | x23
  let mut v67: u8; // wzr
  let mut v68: u8; // wzr
  let mut v69: [u8; 16]; // d0 | q0 | q1 | q2 | ram 0x1099441e0 | stack - 0x25d0 | stack - 0x6c50 | stack - 0xa4b0 | x1:x0
  let mut v70: [u8; 16]; // d0 | q0 | stack - 0x4e50 | x1:x0
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0
  let mut v73: [u8; 16]; // d1 | q1
  let mut v74: [u8; 16]; // d2 | q2 | x1:x0
  let mut v75: [u8; 16]; // d2 | q2 | x1:x0
  let mut v76: [u8; 16]; // d2 | q2 | x1:x0
  let mut v77: [u8; 16]; // d2 | q2
  let mut v78: *mut i64; // stack - 0xa2c0 | stack - 0xa520 | x20 | x9
  let mut v79: *mut u64; // stack - 0xa518 | x21
  let mut v80: u64; // stack - 0xa510 | x9
  let mut v81: *mut i64; // stack - 0xa508 | x9
  let mut v82: u64; // stack - 0xa500 | x1 | x9
  let mut v83: u64; // stack - 0xa4f8 | x10 | x9
  let mut v84: *mut i64; // stack - 0xa2e0 | stack - 0xa4f0 | x8 | x9
  let mut v85: [u8; 16]; // d2 | q0 | q1 | q2 | ram 0x1099441f0 | stack - 0x6c40 | stack - 0xa470 | stack - 0xa4c0
  let mut v86: *mut *const (); // d0 | d1 | stack - 0xa2d8 | stack - 0xa460
  let mut v87: *mut i64; // q0 | q1 | stack - 0xa2d0 | stack - 0xa458
  let mut v88: i64; // stack - 0xa2c8 | stack - 0xa450 | x8
  let mut v89: *mut *const (); // d0 | stack - 0xa2d8 | stack - 0xa440
  let mut v90: *mut i64; // q0 | stack - 0xa2d0 | stack - 0xa438
  let mut v91: i64; // stack - 0xa2c8 | stack - 0xa430 | x8 | x9
  let mut v92: u64; // stack - 0xa2c8 | stack - 0xa410 | x8 | x9
  let mut v93: i64; // stack - 0x6c40 | stack - 0xa3f0 | w8 | x8 | x9
  let mut v94: i64; // stack - 0x6c40 | stack - 0xa3d0 | x8
  let mut v95: [u8; 16]; // d0 | q0 | stack - 0x6c40 | stack - 0xa3c0
  let mut v96: i64; // stack - 0xa3b0 | x8 | x9
  let mut v97: [u8; 7]; // stack - 0xa3a3
  let mut v98: u8; // stack - 0xa300 | stack - 0xa327 | stack - 0xa34e | stack - 0xa375 | stack - 0xa39c
  let mut v99: [u8; 7]; // stack - 0xa2ff | stack - 0xa326 | stack - 0xa34d | stack - 0xa374 | stack - 0xa39b
  let mut v100: u8; // stack - 0xa2f8 | stack - 0xa31f | stack - 0xa346 | stack - 0xa36d | stack - 0xa394
  let mut v101: [u8; 7]; // stack - 0xa2f7 | stack - 0xa31e | stack - 0xa345 | stack - 0xa36c | stack - 0xa393
  let mut v102: u8; // stack - 0xa317 | stack - 0xa33e | stack - 0xa365 | stack - 0xa38c
  let mut v103: [u8; 7]; // stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v104: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v105: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v106: [u8; 7]; // stack - 0xa37c
  let mut v107: u8; // stack - 0xa300 | stack - 0xa327 | stack - 0xa34e | stack - 0xa375 | stack - 0xa39c
  let mut v108: [u8; 7]; // stack - 0xa2ff | stack - 0xa326 | stack - 0xa34d | stack - 0xa374 | stack - 0xa39b
  let mut v109: u8; // stack - 0xa2f8 | stack - 0xa31f | stack - 0xa346 | stack - 0xa36d | stack - 0xa394
  let mut v110: [u8; 7]; // stack - 0xa2f7 | stack - 0xa31e | stack - 0xa345 | stack - 0xa36c | stack - 0xa393
  let mut v111: u8; // stack - 0xa317 | stack - 0xa33e | stack - 0xa365 | stack - 0xa38c
  let mut v112: [u8; 7]; // stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v113: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v114: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v115: [u8; 7]; // stack - 0xa355
  let mut v116: u8; // stack - 0xa300 | stack - 0xa327 | stack - 0xa34e | stack - 0xa375 | stack - 0xa39c
  let mut v117: [u8; 7]; // stack - 0xa2ff | stack - 0xa326 | stack - 0xa34d | stack - 0xa374 | stack - 0xa39b
  let mut v118: u8; // stack - 0xa2f8 | stack - 0xa31f | stack - 0xa346 | stack - 0xa36d | stack - 0xa394
  let mut v119: [u8; 7]; // stack - 0xa2f7 | stack - 0xa31e | stack - 0xa345 | stack - 0xa36c | stack - 0xa393
  let mut v120: u8; // stack - 0xa317 | stack - 0xa33e | stack - 0xa365 | stack - 0xa38c
  let mut v121: [u8; 7]; // stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v122: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v123: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v124: [u8; 7]; // stack - 0xa32e
  let mut v125: u8; // stack - 0xa300 | stack - 0xa327 | stack - 0xa34e | stack - 0xa375 | stack - 0xa39c
  let mut v126: [u8; 7]; // stack - 0xa2ff | stack - 0xa326 | stack - 0xa34d | stack - 0xa374 | stack - 0xa39b
  let mut v127: u8; // stack - 0xa2f8 | stack - 0xa31f | stack - 0xa346 | stack - 0xa36d | stack - 0xa394
  let mut v128: [u8; 7]; // stack - 0xa2f7 | stack - 0xa31e | stack - 0xa345 | stack - 0xa36c | stack - 0xa393
  let mut v129: u8; // stack - 0xa317 | stack - 0xa33e | stack - 0xa365 | stack - 0xa38c
  let mut v130: [u8; 7]; // stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v131: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v132: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v133: [u8; 7]; // stack - 0xa307
  let mut v134: u8; // stack - 0xa300
  let mut v135: [u8; 7]; // stack - 0xa2ff
  let mut v136: u8; // stack - 0xa2f8
  let mut v137: [u8; 7]; // stack - 0xa2f7
  let mut v138: i64; // q0 | stack - 0xa2f0 | stack - 0xa490 | x8
  let mut v139: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v140: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v141: *mut *const (); // d0 | q0 | q1 | stack - 0x6c48 | stack - 0x6c78 | stack - 0x6ca8 | stack - 0x6cd8 | stack - 0x9cf8 | stack - 0xa270 | stack - 0xa2d8 | x0 | x23
  let mut v142: *mut i64; // d1 | d2 | q0 | stack - 0xa2d0
  let mut v143: [u8; 16]; // q0 | q2 | stack - 0xa2c8 | x8
  let mut v144: *mut i64; // stack - 0xa2b8 | stack - 0xa4d8 | x1 | x10 | x20
  let mut v145: u64; // stack - 0xa2b0 | stack - 0xa4e8 | x1 | x9
  let mut v146: u64; // d0 | stack - 0xa280
  let mut v147: *mut i64; // q0 | stack - 0x9d00 | stack - 0xa278 | stack - 0xa2b8 | stack - 0xa2e0 | stack - 0xa4d8 | stack - 0xa520 | x0 | x1 | x10 | x20
  let mut v148: *mut *const (); // stack - 0x9cf8 | stack - 0xa270 | stack - 0xa2d8 | x0 | x23
  let mut v149: u8; // stack - 0xa267
  let mut v150: u64; // stack - 0xa240 | stack - 0xa4f8 | x10 | x9
  let mut v151: u64; // stack - 0xa238 | stack - 0xa500 | x1 | x9
  let mut v152: u64; // stack - 0xa230 | stack - 0xa510 | x9
  let mut v153: u64; // stack - 0xa060
  let mut v154: u8; // stack - 0xa030
  let mut v155: [u8; 16]; // q0 | stack - 0x9d18 | stack - 0xa420
  let mut v156: u64; // stack - 0x9d08 | stack - 0xa410 | x9
  let mut v157: *mut i64; // stack - 0x9d00 | stack - 0xa278 | stack - 0xa2b8 | stack - 0xa2e0 | stack - 0xa4d8 | stack - 0xa520 | x0 | x1 | x10 | x20
  let mut v158: *mut *const (); // stack - 0x9cf8 | stack - 0xa270 | stack - 0xa2d8 | x0 | x23
  let mut v159: *mut i64; // stack - 0x9cf0 | stack - 0xa2e0 | stack - 0xa4f0 | x8 | x9
  let mut v160: *mut i64; // stack - 0x9ce8 | stack - 0xa508 | x9
  let mut v161: u8; // stack - 0x9cd1
  let mut v162: [u8; 16]; // d0 | q0 | stack - 0x6d20
  let mut v163: i64; // stack - 0x6c40 | stack - 0x6d10 | x8
  let mut v164: [u8; 16]; // d0 | q0 | stack - 0x6c40 | stack - 0x6d00
  let mut v165: i64; // stack - 0x6cf0 | x8
  let mut v166: *mut *const (); // q0 | q2 | stack - 0x6c48 | stack - 0x6c78 | stack - 0x6ca8 | stack - 0x6cd8 | stack - 0xa2d8
  let mut v167: u64; // d1 | stack - 0x6cd0
  let mut v168: [u8; 7]; // stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v169: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v170: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v171: *mut *const (); // q0 | q2 | stack - 0x6c48 | stack - 0x6c78 | stack - 0x6ca8 | stack - 0x6cd8 | stack - 0xa2d8
  let mut v172: u64; // d1 | stack - 0x6ca0
  let mut v173: [u8; 7]; // stack - 0x6c98 | stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v174: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v175: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v176: u64; // d1 | d2 | stack - 0x6c70 | x8
  let mut v177: [u8; 7]; // stack - 0x6c68 | stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v178: u8; // stack - 0x6c31 | stack - 0x6c61 | stack - 0x6c91 | stack - 0x6cc1 | stack - 0xa2e8 | stack - 0xa30f | stack - 0xa336 | stack - 0xa35d | stack - 0xa384
  let mut v179: [u8; 7]; // stack - 0x6c30 | stack - 0x6c60 | stack - 0x6c90 | stack - 0x6cc0 | stack - 0xa2e7 | stack - 0xa30e | stack - 0xa335 | stack - 0xa35c | stack - 0xa383
  let mut v180: *mut *const (); // d1 | q0 | q1 | stack - 0x6c48 | stack - 0xa2f8 | stack - 0xa31f | stack - 0xa346 | stack - 0xa36d | stack - 0xa394 | stack - 0xa4a0 | stack - 0xa4a8
  let mut v181: i64; // d1 | d2 | q1 | stack - 0x6c40 | stack - 0xa2f0 | stack - 0xa317 | stack - 0xa33e | stack - 0xa365 | stack - 0xa38c | stack - 0xa498 | stack - 0xa4c0 | x8
  let mut v182: [u8; 7]; // stack - 0x6c38 | stack - 0x6cc8 | stack - 0xa2c8 | stack - 0xa316 | stack - 0xa33d | stack - 0xa364 | stack - 0xa38b
  let mut v183: u8; // stack - 0x6c31
  let mut v184: [u8; 7]; // stack - 0x6c30
  let mut v185: u8; // stack - 0x6c10
  let mut v186: [u8; 16]; // stack - 0x4e50
  let mut v187: u64; // stack - 0x4e40 | stack - 0x6c70 | x8
  let mut v188: *mut [u8; 16]; // stack - 0x4e38 | x0 | x21
  let mut v189: u8; // stack - 0x4e18
  let mut v190: [u8; 16]; // stack - 0x25d0
  let mut v191: u64; // stack - 0x25c0 | stack - 0x6c70 | x8
  let mut v192: *mut [u8; 16]; // stack - 0x25b8 | x0 | x21
  let mut v193: u8; // stack - 0x2598
  let mut v194: [u8; 16]; // stack - 0xb0
  let mut v195: u8; // stack - 0x78
  
  v153 = 0;
  v78 = core::ptr::null_mut__;
  v66 = *a0 as *mut *const ();
  if v66[0x3e0] != 0 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[0x3e0],a1,0xffffffff);
    v57 = *(&mut v66[0x400] as *mut i64);
  }
  else {
    v66[0x3e0] = 0x1;
    v57 = *(&mut v66[0x400] as *mut i64);
  }
  if v57 != 0 {
    v57 = 0;
    v5 = *(*a1 as *mut i64);
    v6 = *((*a1 as i64 + 8) as *mut u64);
    v62 = (v6 ^ (((v5 * 0x517cc1b727220a95) as u64) >> 0x3b | v5 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v59 = *(&mut v66[0x3f0] as *mut u64);
    v60 = *(&mut v66[1000] as *mut i64);
    v61 = (v62 >> 0x39) as u8;
    v62 &= v59;
    v74._0_8_ = *((v60 + v62) as *mut u64);
    v74._8_8_ = 0;
    v2 = CONCAT17(-((v74._0_8_ >> 0x38) as u8 == v61),CONCAT16(-((v74._0_8_ >> 0x30) as u8 == v61),CONCAT15(-((v74._0_8_ >> 0x28) as u8 == v61),CONCAT14(-((v74._0_8_ >> 0x20) as u8 == v61),CONCAT13(-((v74._0_8_ >> 0x18) as u8 == v61),CONCAT12(-((v74._0_8_ >> 0x10) as u8 == v61),CONCAT11(-((v74._0_8_ >> 8) as u8 == v61),-(v74._0_8_ as u8 == v61)))))))) & 0x8080808080808080;
    loop {
      if v2 != 0 {
        v7 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
        v63 = v60 + (v62 + ((LZCOUNT(v7 >> 0x20 | v7 << 0x20) as u64) >> 3) & v59) * -0x10;
        if v6 != *((v63 + -8) as *mut u64) || v5 != *((v63 + -0x10) as *mut i64) {
          v2 = v2 - 1 & v2;
          continue;
        }
        v38 = __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels5inert(&mut v66[0x2e0]) as *mut i64;
        v66 = &mut v66[0x3e0];
        /* kuna: unstructured goto to label_106109660 */ panic!("kuna: unstructured goto to label_106109660");
      }
      if NEON_umaxv(CONCAT17(-(SUB161(v75._0_16_,7) == 0xff),CONCAT16(-(SUB161(v75._0_16_,6) == 0xff),CONCAT15(-(SUB161(v75._0_16_,5) == 0xff),CONCAT14(-(SUB161(v75._0_16_,4) == 0xff),CONCAT13(-(SUB161(v75._0_16_,3) == 0xff),CONCAT12(-(SUB161(v75._0_16_,2) == 0xff),CONCAT11(-(SUB161(v75._0_16_,1) == 0xff),-(SUB161(v75._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v57 += 8;
      v62 = v62 + v57 & v59;
      v75._0_8_ = *((v60 + v62) as *mut u64);
      v75._8_8_ = 0;
      v2 = CONCAT17(-((v75._0_8_ >> 0x38) as u8 == v61),CONCAT16(-((v75._0_8_ >> 0x30) as u8 == v61),CONCAT15(-((v75._0_8_ >> 0x28) as u8 == v61),CONCAT14(-((v75._0_8_ >> 0x20) as u8 == v61),CONCAT13(-((v75._0_8_ >> 0x18) as u8 == v61),CONCAT12(-((v75._0_8_ >> 0x10) as u8 == v61),CONCAT11(-((v75._0_8_ >> 8) as u8 == v61),-(v75._0_8_ as u8 == v61)))))))) & 0x8080808080808080;
    }
  }
  v64 = *(&mut v66[0x558] as *mut *mut u64);
  if *(&mut v64[2] as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v64[2],v39,0xffffffff);
    if v66[0x3e0] == 1 {
      v66[0x3e0] = v68;
      /* kuna: unstructured goto to label_106109644 */ panic!("kuna: unstructured goto to label_106109644");
    }
// label_1061096c0:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[0x3e0],0);
    v4 = v66[0x6e1] as u8;
  }
  else {
    *(&mut v64[2] as *mut u8) = 0x1;
    if v66[0x3e0] != 1 {
      /* kuna: unstructured goto to label_1061096c0 */ panic!("kuna: unstructured goto to label_1061096c0");
    }
    v66[0x3e0] = v68;
// label_106109644:
    v4 = v66[0x6e1] as u8;
  }
  if v4 != b'\0' {
    v38 = __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels5inert(&mut v66[0x2e0]) as *mut i64;
// label_10610965c:
    v66 = &mut v64[2] as *mut *const ();
// label_106109660:
    if *v66 != 1 { // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v66,0);
    }
    else {
      *v66 = v68;
    }
    return v38;
  }
  if v64[6] != 0 {
    v58 = 0;
    v5 = *(*a1 as *mut i64);
    v6 = *((*a1 as i64 + 8) as *mut u64);
    v59 = (v6 ^ (((v5 * 0x517cc1b727220a95) as u64) >> 0x3b | v5 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v60 = v64[3];
    v62 = v64[4];
    v61 = (v59 >> 0x39) as u8;
    v59 &= v62;
    v76._0_8_ = *((v60 + v59) as *mut u64);
    v76._8_8_ = 0;
    v2 = CONCAT17(-((v76._0_8_ >> 0x38) as u8 == v61),CONCAT16(-((v76._0_8_ >> 0x30) as u8 == v61),CONCAT15(-((v76._0_8_ >> 0x28) as u8 == v61),CONCAT14(-((v76._0_8_ >> 0x20) as u8 == v61),CONCAT13(-((v76._0_8_ >> 0x18) as u8 == v61),CONCAT12(-((v76._0_8_ >> 0x10) as u8 == v61),CONCAT11(-((v76._0_8_ >> 8) as u8 == v61),-(v76._0_8_ as u8 == v61)))))))) & 0x8080808080808080;
// label_10610972c:
    if v2 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v77._0_16_,7) == 0xff),CONCAT16(-(SUB161(v77._0_16_,6) == 0xff),CONCAT15(-(SUB161(v77._0_16_,5) == 0xff),CONCAT14(-(SUB161(v77._0_16_,4) == 0xff),CONCAT13(-(SUB161(v77._0_16_,3) == 0xff),CONCAT12(-(SUB161(v77._0_16_,2) == 0xff),CONCAT11(-(SUB161(v77._0_16_,1) == 0xff),-(SUB161(v77._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v58 += 8;
        v59 = v59 + v58 & v62;
        v77._0_8_ = *((v60 + v59) as *mut u64);
        v77._8_8_ = 0;
        v2 = CONCAT17(-((v77._0_8_ >> 0x38) as u8 == v61),CONCAT16(-((v77._0_8_ >> 0x30) as u8 == v61),CONCAT15(-((v77._0_8_ >> 0x28) as u8 == v61),CONCAT14(-((v77._0_8_ >> 0x20) as u8 == v61),CONCAT13(-((v77._0_8_ >> 0x18) as u8 == v61),CONCAT12(-((v77._0_8_ >> 0x10) as u8 == v61),CONCAT11(-((v77._0_8_ >> 8) as u8 == v61),-(v77._0_8_ as u8 == v61)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_10610972c */ panic!("kuna: unstructured goto to label_10610972c");
      }
      /* kuna: unstructured goto to label_1061097cc */ panic!("kuna: unstructured goto to label_1061097cc");
    }
    v7 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
    v63 = v60 + (v59 + ((LZCOUNT(v7 >> 0x20 | v7 << 0x20) as u64) >> 3) & v62) * -0x18;
    if v6 != *((v63 + -0x10) as *mut u64) || v5 != *((v63 + -0x18) as *mut i64) {
      v2 = v2 - 1 & v2;
      /* kuna: unstructured goto to label_10610972c */ panic!("kuna: unstructured goto to label_10610972c");
    }
    v38 = *((v63 + -8) as *mut *mut i64);
    if v38 != 0xffffffffffffffff as *mut i64 {
      v58 = *v38;
      /* kuna: unstructured goto to label_1061097a8 */ panic!("kuna: unstructured goto to label_1061097a8");
    }
  }
// label_1061097cc:
  v70._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtNtCs3D23YHuNlAj_7deltadb6client18HistorySyncRequestEBS_();
  v41 = SUB168(v70._0_16_,8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
  v38 = v41; // branch-flip
  if v39 != core::ptr::null_mut__ {
    v69._8_8_ = 1;
    v69._0_8_ = 1;
    v65 = &mut v30;
    *v39 = v69._0_16_;
    *(v39[1] as *mut u64) = 1;
    *(&mut v39[9][8] as *mut u64) = 0;
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyNtNtBK_9allocator12ArcAllocatorEEB1L_(&mut v31);
    v58 = v181;
    v14 = v180;
    v28 = v31 as *mut i64;
    v10._0_16_ = dat_1099441f0;
    v69._0_16_ = dat_1099441e0;
    v57 = CONCAT17(v183,v182);
    v32._0_16_ = dat_1099441e0;
    v85._0_16_ = dat_1099441f0;
    __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBO_6client19TimelineResetSignalINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB26_5clone5Clone5cloneBO_(&mut v31,v32);
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB1E_6client19TimelineResetSignalINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB1E_(&mut v33,&mut v31);
    v26 = v33;
    v86 = v141;
    v87 = v142;
    v88 = v143._0_8_;
    v180 = SUB168(v69._0_16_,8);
    v1 = v180;
    v31 = SUB168(v69._0_16_,0);
    v38 = v31 as *mut i64;
    v183 = SUB161(v10._0_16_,0xf);
    v16 = v183;
    v182 = SUB167(v10._0_16_,8);
    v15 = v182;
    v181 = SUB168(v10._0_16_,0);
    v5 = v181;
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB1E_(&mut v33,&mut v31);
    v89 = v141;
    v90 = v142;
    v84 = v33;
    v91 = v143._0_8_;
    v31 = v38 as *mut u8;
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB1E_(&mut v33,&mut v31);
    v27 = v33;
    v9._8_8_ = v142 as u64;
    v9._0_8_ = v141 as u64;
    v92 = v143._0_8_;
    __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs3D23YHuNlAj_7deltadb(&mut v31,1);
    v34._8_8_ = v180 as u64;
    v34._0_8_ = v31 as u64;
    v83 = CONCAT17(v183,v182);
    v93 = v181;
    __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs3D23YHuNlAj_7deltadb(&mut v31,1);
    v13._8_8_ = v180 as u64;
    v13._0_8_ = v31 as u64;
    v42 = CONCAT17(v183,v182) as *mut i64;
    v94 = v181;
    v74._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtNtCs3D23YHuNlAj_7deltadb6client24HistoryRemoteSyncRequestEBS_();
    v82 = SUB168(v74._0_16_,8);
    v33 = 0xffffffffffffffff as *mut i64;
    __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEB1l_(&mut v31,&mut v33);
    v29 = v31 as *mut i64;
    v95._8_8_ = v181;
    v95._0_8_ = v180 as u64;
    v96 = CONCAT17(v183,v182);
    if v93 as u8 != 0x2 {
      __RNvMsg_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_18BoundedSenderInneruE8try_sendCs3D23YHuNlAj_7deltadb(v34);
    }
    v75._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEEB1p_();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
    v38 = v42;
    v79 = v64;
    if v39 != core::ptr::null_mut__ {
      v73._8_8_ = 1;
      v73._0_8_ = 1;
      *v39 = v73._0_16_;
      v39[1] = v69._0_16_;
      v39[2] = v10._0_16_;
      __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEEB2c_(&mut v31);
      v164._8_8_ = v181;
      v164._0_8_ = v180 as u64;
      v81 = v31 as *mut i64;
      v165 = CONCAT17(v183,v182);
      __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs3D23YHuNlAj_7deltadb(&mut v31,1);
      v162._8_8_ = v180 as u64;
      v162._0_8_ = v31 as u64;
      v80 = CONCAT17(v183,v182);
      v163 = v181;
      v76._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtNtCs3D23YHuNlAj_7deltadb15history_records18RecordNotificationEBS_();
      v185 = 0;
      v38 = SUB168(v76._0_16_,8);
      __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCNvMNtCs3D23YHuNlAj_7deltadb15history_recordsNtB1t_21HistoryRecordChannels3new0EB1v_(&mut v33,&mut v66[0x2e0],2,&mut v31,0x10994d3c8);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v33);
      v99 = SUB167(v69._0_16_,1);
      v98 = SUB161(v69._0_16_,0);
      v101 = SUB167(v69._0_16_,9);
      v100 = SUB161(v69._0_16_,8);
      v103 = SUB167(v10._0_16_,1);
      v102 = SUB161(v10._0_16_,0);
      v105 = SUB167(v10._0_16_,9);
      v104 = SUB161(v10._0_16_,8);
      v38 = CONCAT17(v98,v97) as *mut i64;
      v141 = SUB168(v69._0_16_,1);
      v5 = CONCAT17(v102,v101);
      v182 = v103;
      v8 = CONCAT17(v98,v106) as *mut i64;
      v142 = CONCAT17(v102,v101) as *mut i64;
      v143._0_15_ = SUB1615(v10._0_16_,1);
      v35 = CONCAT17(v98,v115) as *mut i64;
      v176 = CONCAT17(v102,v101);
      v177 = v103;
      v37 = CONCAT17(v98,v124);
      v172 = CONCAT17(v102,v101);
      v173 = v103;
      v30 = CONCAT17(v98,v133);
      v167 = CONCAT17(v102,v101);
      v137 = ((v58 as u64) >> 8) as [u8; 7];
      v136 = v58 as u8;
      v135 = ((v14 as u64) >> 8) as [u8; 7];
      v134 = SUB81(v14,0);
      v107 = v98;
      v108 = v99;
      v109 = v100;
      v110 = v101;
      v111 = v102;
      v112 = v103;
      v113 = v104;
      v114 = v105;
      v116 = v98;
      v117 = v99;
      v118 = v100;
      v119 = v101;
      v120 = v102;
      v121 = v103;
      v122 = v104;
      v123 = v105;
      v125 = v98;
      v126 = v99;
      v127 = v100;
      v128 = v101;
      v129 = v102;
      v130 = v103;
      v131 = v104;
      v132 = v105;
      v138 = v57;
      v139 = v104;
      v140 = v105;
      v33 = v8;
      v166 = v141;
      v168 = v103;
      v169 = v104;
      v170 = v105;
      v171 = v141;
      v174 = v104;
      v175 = v105;
      v36 = v141;
      v178 = v104;
      v179 = v105;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v69._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e8,8);
      v56 = SUB168(v69._0_16_,8);
      v38 = SUB168(v69._0_16_,0);
      v78 = v42;
      if v38 != core::ptr::null_mut__ {
        *v38 = 1;
        v38[1] = 1;
        *(&mut v38[2] as *mut u8) = 0;
        v38[7] = -1;
        v38[10] = dat_106fe71c0;
        v38[0xb] = dat_106fe71c8;
        v38[0x10] = v29 as i64;
        v38[0x11] = 0;
        v38[0x12] = 0;
        v38[0x13] = v26 as i64;
        v38[0x14] = v32._0_8_;
        v38[0x15] = v32._8_8_;
        v38[0x16] = v85._0_8_;
        v38[0x17] = v85._8_8_;
        v38[0x18] = 0;
        v38[0x19] = v27 as i64;
        *(&mut v38[0x1a] as *mut u8) = 0;
        v38[0x1b] = 0;
        v38[0x1f] = 0;
        v38[0x23] = 0;
        v38[0x24] = SUB168(v76._0_16_,0);
        v38[0x25] = SUB168(v70._0_16_,0);
        *(&mut v38[0x26] as *mut u8) = 0;
        *((v38 as i64 + 0x131) as *mut *mut u8) = v31;
        *((v38 as i64 + 0x139) as *mut *mut *const ()) = v180;
        *((v38 as i64 + 0x141) as *mut i64) = v181;
        *((v38 as i64 + 0x149) as *mut u64) = CONCAT17(v183,v182);
        v38[0x2a] = CONCAT71(v184,v183);
        *(&mut v38[0x2b] as *mut u8) = 0;
        *((v38 as i64 + 0x159) as *mut *mut i64) = v33;
        *((v38 as i64 + 0x161) as *mut *mut *const ()) = v141;
        *((v38 as i64 + 0x169) as *mut *mut i64) = v142;
        *((v38 as i64 + 0x171) as *mut u64) = v143._0_8_;
        v38[0x2f] = v143._7_8_;
        *(&mut v38[0x30] as *mut u8) = 0;
        *((v38 as i64 + 0x181) as *mut *mut i64) = v35;
        *((v38 as i64 + 0x189) as *mut *mut *const ()) = v36;
        *((v38 as i64 + 0x191) as *mut u64) = v176;
        *((v38 as i64 + 0x199) as *mut u64) = CONCAT17(v178,v177);
        v38[0x34] = CONCAT71(v179,v178);
        *(&mut v38[0x35] as *mut u8) = 0;
        v38[0x39] = CONCAT71(v175,v174);
        *((v38 as i64 + 0x1a9) as *mut u64) = v37;
        *((v38 as i64 + 0x1b1) as *mut *mut *const ()) = v171;
        *((v38 as i64 + 0x1b9) as *mut u64) = v172;
        *((v38 as i64 + 0x1c1) as *mut u64) = CONCAT17(v174,v173);
        *(&mut v38[0x3a] as *mut u8) = 0;
        v38[0x3e] = CONCAT71(v170,v169);
        *((v38 as i64 + 0x1d1) as *mut u64) = v30;
        *((v38 as i64 + 0x1d9) as *mut *mut *const ()) = v166;
        *((v38 as i64 + 0x1e1) as *mut u64) = v167;
        *((v38 as i64 + 0x1e9) as *mut u64) = CONCAT17(v169,v168);
        v38[0x3f] = SUB168(v75._0_16_,0);
        v38[0x40] = SUB168(v74._0_16_,0);
        v38[0x41] = 0;
        v38[0x42] = 0;
        v38[0x43] = 0;
        *(&mut v38[0x44] as *mut u8) = 0xff;
        v38[0x46] = CONCAT71(v137,v136);
        v38[0x47] = v138;
        v38[0x48] = v86 as i64;
        v38[0x49] = v87 as i64;
        *((v38 as i64 + 0x221) as *mut u64) = CONCAT17(v134,v133);
        *((v38 as i64 + 0x229) as *mut u64) = CONCAT17(v136,v135);
        v38[0x4a] = v88;
        v38[0x4d] = v91;
        v38[0x4b] = v89 as i64;
        v38[0x4c] = v90 as i64;
        v38[0x50] = v165;
        v38[0x4e] = v164._0_8_;
        v38[0x4f] = v164._8_8_;
        v38[0x53] = v96;
        v38[0x51] = v95._0_8_;
        v38[0x52] = v95._8_8_;
        v38[0x56] = v163;
        v38[0x54] = v162._0_8_;
        v38[0x55] = v162._8_8_;
        v38[0x59] = v93;
        v38[0x57] = v34._0_8_;
        v38[0x58] = v34._8_8_;
        v38[0x5c] = v94;
        *(&mut v38[0x5a] as *mut [u8; 16]) = v13._0_16_;
        loop {
          v57 = v38[1];
          while v57 != -1 {
            if v57 < 0 {
              /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
            }
            v5 = v57 + 1;
            v58 = v38[1];
            v3 = v58 == v57;
            v57 = v58;
            if v3 {
              v38[1] = v5;
              /* kuna: unstructured goto to label_106109cc8 */ panic!("kuna: unstructured goto to label_106109cc8");
            }
          }
          InstructionSynchronizationBarrier();
        }
      }
      /* kuna: unstructured goto to label_106109ea8 */ panic!("kuna: unstructured goto to label_106109ea8");
    }
  }
  else {
// label_106109e90:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
    v65 = v64;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
  v42 = v38;
// label_106109ea8:
  v38 = v42;
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2e8);
  v56 = v45;
// label_106109eb4:
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[400],v56,0xffffffff);
// label_106109d34:
  v41 = (*(&mut v66[0x198] as *mut i64) + 0x10) as *mut i64;
  v70._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs3D23YHuNlAj_7deltadb(&mut v31);
  v42 = SUB168(v70._0_16_,8);
  v41 = SUB168(v70._0_16_,0);
  v57 = v41[2];
  v180 = core::ptr::null_mut__;
  if (v42 != core::ptr::null_mut__ && (*v42 as *mut i64 == &mut v41[2])) {
    *v42 = 3;
  }
  else {
    v58 = *v41;
    *v41 = v58 + -1;
    LORelease();
    if v58 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v31,v57);
    }
  }
  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&mut v35,&mut v66[0x198],v57);
  if v66[400] != 1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[400],0);
    v4 = v66[0x90] as u8;
    if v4 == b'\0' {
      v66[0x90] = 0x1;
    }
  }
  else {
    v66[400] = v68;
    v4 = v66[0x90] as u8;
    if v4 == b'\0' {
      v66[0x90] = 0x1;
    }
  }
  if v4 != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[0x90],v56,0xffffffff);
    v4 = v66[0x6e0] as u8;
  }
  else {
    v4 = v66[0x6e0] as u8;
  }
  if v4 == b'\0' {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v39 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10610a6d4 */ panic!("kuna: unstructured goto to label_10610a6d4");
    }
    v70._8_8_ = 1;
    v70._0_8_ = 1;
    *v39 = v70._0_16_;
    *(v39[1] as *mut u64) = 0;
    v39[2][0] = 0;
    *(&mut v39[2][8] as *mut u64) = 0;
    v39[3][8] = 0;
    *(v39[4] as *mut u16) = 0;
    v39[4][2] = 0;
    v57 = *(*v39 as *mut i64);
    *(*v39 as *mut i64) = v57 + 1;
    if 0 <= v57 {
      v57 = *(&mut v66[0xa8] as *mut i64);
      if v57 == *(&mut v66[0x98] as *mut i64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v66[0x98]);
      }
      *((*(&mut v66[0xa0] as *mut i64) + v57 * 8) as *mut *mut [u8; 16]) = v39;
      *(&mut v66[0xa8] as *mut i64) = v57 + 1;
      memcpy(&mut v31,&mut v33,0x35c0);
      v10._8_8_ = v36 as u64;
      v10._0_8_ = v35 as u64;
      v65[0xd88] = v176;
      v65[0xd89] = v39 as u64;
      v195 = 0;
      __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB1x_6Client28spawn_closeable_history_taskNCNvB1x_20run_history_requests0E0EB1z_(&mut v37,&mut v66[0x2e0],2,&mut v31,0x109944230);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v37);
      if v66[0x90] != 1 {
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[0x90],0);
        v56 = v48;
        /* kuna: unstructured goto to label_106109ff8 */ panic!("kuna: unstructured goto to label_106109ff8");
      }
      v66[0x90] = v68;
      v56 = v47;
      /* kuna: unstructured goto to label_106109ff8 */ panic!("kuna: unstructured goto to label_106109ff8");
    }
    v38 = (*(SoftwareBreakpoint(1,0x10610a71c) as *mut *const ()))() as *mut i64; // jump-as-call, return-dupe
    return v38;
  }
  if v66[0x90] == 1 {
    v66[0x90] = v68;
    /* kuna: unstructured goto to label_106109dfc */ panic!("kuna: unstructured goto to label_106109dfc");
  }
// label_10610a6e0:
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[0x90],0);
// label_106109dfc:
  __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v35);
  v57 = *v35;
  *v35 = v57 + -1;
  LORelease();
  if v57 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v35);
  }
  v57 = *(v36 as *mut i64);
  *(v36 as *mut i64) = v57 + -1;
  LORelease();
  if v57 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v36);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCs3D23YHuNlAj_7deltadb6client20run_history_requests0EBH_(&mut v33);
  v56 = v44;
// label_106109ff8:
  loop {
    v57 = v38[1];
    while v57 != -1 {
      if v57 < 0 {
        /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
      }
      v5 = v57 + 1;
      v58 = v38[1];
      v3 = v58 == v57;
      v57 = v58;
      if v3 {
        v38[1] = v5;
        /* kuna: unstructured goto to label_10610a02c */ panic!("kuna: unstructured goto to label_10610a02c");
      }
    }
    InstructionSynchronizationBarrier();
  }
  loop {
    if v58 < 0 {
      v31 = s_1099426f0;
      v180 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&mut v31,0x109942768);
      /* kuna: unstructured goto to label_106109e90 */ panic!("kuna: unstructured goto to label_106109e90");
    }
    v5 = v58 + 1;
    v3 = *v38 == v58;
    v58 = *v38;
    if v3 {
      break;
    }
// label_1061097a8:
    if v58 == 0 {
      /* kuna: unstructured goto to label_1061097cc */ panic!("kuna: unstructured goto to label_1061097cc");
    }
  }
  *v38 = v5;
  /* kuna: unstructured goto to label_10610965c */ panic!("kuna: unstructured goto to label_10610965c");
// label_106109cc8:
  v57 = *(&mut v66[8] as *mut i64);
  while v57 != -1 {
    if v57 < 0 {
      /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
    }
    v5 = v57 + 1;
    v58 = *(&mut v66[8] as *mut i64);
    v3 = v58 == v57;
    v57 = v58;
    if v3 {
      *(&mut v66[8] as *mut i64) = v5;
      v143._0_16_ = *a1;
      v142 = v28;
      v154 = 0;
      v33 = v38;
      v141 = v66;
      v144 = v41;
      v145 = SUB168(v75._0_16_,8);
      if v66[400] != 0 {
        /* kuna: unstructured goto to label_106109eb4 */ panic!("kuna: unstructured goto to label_106109eb4");
      }
      v66[400] = 0x1;
      /* kuna: unstructured goto to label_106109d34 */ panic!("kuna: unstructured goto to label_106109d34");
    }
  }
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_106109cc8 */ panic!("kuna: unstructured goto to label_106109cc8");
// label_10610a02c:
  v57 = *(&mut v66[8] as *mut i64);
  while v57 != -1 {
    if v57 < 0 {
      /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
    }
    v5 = v57 + 1;
    v58 = *(&mut v66[8] as *mut i64);
    v3 = v58 == v57;
    v57 = v58;
    if v3 {
      *(&mut v66[8] as *mut i64) = v5;
      v146 = *(*a1 as *mut u64);
      v147 = *((*a1 as i64 + 8) as *mut *mut i64);
      v150 = v83;
      v151 = v82;
      v159 = v84;
      v160 = v81;
      v155._0_16_ = v9._0_16_;
      v156 = v92;
      v152 = v80;
      v161 = 0;
      v157 = v38; // branch-flip
      v158 = v66;
      if v66[400] != 0 {
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[400],v56,0xffffffff);
      }
      else {
        v66[400] = 0x1;
      }
      v41 = (*(&mut v66[0x198] as *mut i64) + 0x10) as *mut i64;
      v70._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs3D23YHuNlAj_7deltadb(&mut v31);
      v42 = SUB168(v70._0_16_,8);
      v41 = SUB168(v70._0_16_,0);
      v57 = v41[2];
      v180 = core::ptr::null_mut__;
      if (v42 != core::ptr::null_mut__ && (*v42 as *mut i64 == &mut v41[2])) {
        *v42 = 3;
      }
      else {
        v58 = *v41;
        *v41 = v58 + -1;
        LORelease();
        if v58 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v31,v57);
        }
      }
      __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&mut v35,&mut v66[0x198],v57);
      if v66[400] != 1 { // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[400],0);
        v56 = v51;
        if v66[0x90] == 0 {
          v66[0x90] = 0x1;
          /* kuna: unstructured goto to label_10610a168 */ panic!("kuna: unstructured goto to label_10610a168");
        }
// label_10610a218:
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[0x90],v56,0xffffffff);
        v4 = v66[0x6e0] as u8;
      }
      else {
        v66[400] = v68;
        v56 = v49;
        if v66[0x90] != 0 {
          /* kuna: unstructured goto to label_10610a218 */ panic!("kuna: unstructured goto to label_10610a218");
        }
        v66[0x90] = 0x1;
// label_10610a168:
        v4 = v66[0x6e0] as u8;
      }
      if v4 != b'\0' { // branch-flip
        if v66[0x90] != 1 { // branch-flip
          __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[0x90],0);
        }
        else {
          v66[0x90] = v68;
        }
        __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v35);
        v57 = *v35;
        *v35 = v57 + -1;
        LORelease();
        if v57 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v35);
        }
        v57 = *(v36 as *mut i64);
        *(v36 as *mut i64) = v57 + -1;
        LORelease();
        if v57 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v36);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCs3D23YHuNlAj_7deltadb6client23run_history_remote_sync0EBH_(&mut v33);
        v56 = v50;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        if v39 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10610a6d4 */ panic!("kuna: unstructured goto to label_10610a6d4");
        }
        v71._8_8_ = 1;
        v71._0_8_ = 1;
        *v39 = v71._0_16_;
        *(v39[1] as *mut u64) = 0;
        v39[2][0] = 0;
        *(&mut v39[2][8] as *mut u64) = 0;
        v39[3][8] = 0;
        *(v39[4] as *mut u16) = 0;
        v39[4][2] = 0;
        v57 = *(*v39 as *mut i64);
        *(*v39 as *mut i64) = v57 + 1;
        if v57 < 0 {
          v38 = (*(SoftwareBreakpoint(1,0x10610a71c) as *mut *const ()))() as *mut i64;
          return v38;
        }
        v57 = *(&mut v66[0xa8] as *mut i64);
        if v57 == *(&mut v66[0x98] as *mut i64) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v66[0x98]);
        }
        *((*(&mut v66[0xa0] as *mut i64) + v57 * 8) as *mut *mut [u8; 16]) = v39;
        *(&mut v66[0xa8] as *mut i64) = v57 + 1;
        memcpy(&mut v31,&mut v33,0x2330);
        v11._8_8_ = v36 as u64;
        v11._0_8_ = v35 as u64;
        v191 = v176;
        v192 = v39;
        v193 = 0;
        __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB1x_6Client28spawn_closeable_history_taskNCNvB1x_23run_history_remote_sync0E0EB1z_(&mut v37,&mut v66[0x2e0],2,&mut v31,0x109944230);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v37);
        if v66[0x90] != 1 { // branch-flip
          __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[0x90],0);
          v56 = v53;
        }
        else {
          v66[0x90] = v68;
          v56 = v52;
        }
      }
      /* kuna: unstructured goto to label_10610a32c */ panic!("kuna: unstructured goto to label_10610a32c");
    }
  }
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_10610a02c */ panic!("kuna: unstructured goto to label_10610a02c");
// label_10610a32c:
  v57 = v38[1];
  while v57 != -1 {
    if v57 < 0 {
      /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
    }
    v5 = v57 + 1;
    v58 = v38[1];
    v3 = v58 == v57;
    v57 = v58;
    if v3 {
      v38[1] = v5;
      /* kuna: unstructured goto to label_10610a360 */ panic!("kuna: unstructured goto to label_10610a360");
    }
  }
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_10610a32c */ panic!("kuna: unstructured goto to label_10610a32c");
// label_10610a360:
  v57 = *(&mut v66[8] as *mut i64);
  while v57 != -1 {
    if v57 < 0 {
      /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
    }
    v5 = v57 + 1;
    v58 = *(&mut v66[8] as *mut i64);
    v3 = v58 == v57;
    v57 = v58;
    if v3 {
      *(&mut v66[8] as *mut i64) = v5;
      v141 = SUB168(*a1,8);
      v33 = SUB168(*a1,0);
      v143._8_8_ = v78 as u64;
      v149 = 0;
      v147 = v38; // branch-flip
      v148 = v66;
      if v66[400] != 0 {
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[400],v56,0xffffffff);
      }
      else {
        v66[400] = 0x1;
      }
      v41 = (*(&mut v66[0x198] as *mut i64) + 0x10) as *mut i64;
      v70._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs3D23YHuNlAj_7deltadb(&mut v31);
      v42 = SUB168(v70._0_16_,8);
      v41 = SUB168(v70._0_16_,0);
      v57 = v41[2];
      v180 = core::ptr::null_mut__;
      if (v42 != core::ptr::null_mut__ && (*v42 as *mut i64 == &mut v41[2])) {
        *v42 = 3;
      }
      else {
        v58 = *v41;
        *v41 = v58 + -1;
        LORelease();
        if v58 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v31,v57);
        }
      }
      __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&mut v35,&mut v66[0x198],v57);
      if v66[400] != 1 { // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v66[400],0);
        v56 = v55;
        if v66[0x90] == 0 {
          v66[0x90] = 0x1;
          /* kuna: unstructured goto to label_10610a468 */ panic!("kuna: unstructured goto to label_10610a468");
        }
// label_10610a518:
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v66[0x90],v56,0xffffffff);
        v4 = v66[0x6e0] as u8;
      }
      else {
        v66[400] = v68;
        v56 = v54;
        if v66[0x90] != 0 {
          /* kuna: unstructured goto to label_10610a518 */ panic!("kuna: unstructured goto to label_10610a518");
        }
        v66[0x90] = 0x1;
// label_10610a468:
        v4 = v66[0x6e0] as u8;
      }
      if v4 != b'\0' { // branch-flip
        v1 = &mut v66[0x90];
        if *v1 != 1 { // branch-flip
          __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
        }
        else {
          *v1 = v68;
        }
        __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v35);
        v57 = *v35;
        *v35 = v57 + -1;
        LORelease();
        if v57 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v35);
        }
        v57 = *(v36 as *mut i64);
        *(v36 as *mut i64) = v57 + -1;
        LORelease();
        if v57 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v36);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCs3D23YHuNlAj_7deltadb6client16run_history_push0EBH_(&mut v33);
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        if v39 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10610a6d4 */ panic!("kuna: unstructured goto to label_10610a6d4");
        }
        v72._8_8_ = 1;
        v72._0_8_ = 1;
        *v39 = v72._0_16_;
        *(v39[1] as *mut u64) = 0;
        v39[2][0] = 0;
        *(&mut v39[2][8] as *mut u64) = 0;
        v39[3][8] = 0;
        *(v39[4] as *mut u16) = 0;
        v39[4][2] = 0;
        v57 = *(*v39 as *mut i64);
        *(*v39 as *mut i64) = v57 + 1;
        if v57 < 0 {
          v38 = (*(SoftwareBreakpoint(1,0x10610a71c) as *mut *const ()))() as *mut i64;
          return v38;
        }
        v57 = *(&mut v66[0xa8] as *mut i64);
        if v57 == *(&mut v66[0x98] as *mut i64) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&mut v66[0x98]);
        }
        *((*(&mut v66[0xa0] as *mut i64) + v57 * 8) as *mut *mut [u8; 16]) = v39;
        *(&mut v66[0xa8] as *mut i64) = v57 + 1;
        memcpy(&mut v31,&mut v33,0xef0);
        v12._8_8_ = v36 as u64;
        v12._0_8_ = v35 as u64;
        v187 = v176;
        v188 = v39;
        v189 = 0;
        __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB1x_6Client28spawn_closeable_history_taskNCNvB1x_16run_history_push0E0EB1z_(&mut v37,&mut v66[0x2e0],2,&mut v31,0x109944230);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v37);
        v14 = &mut v66[0x90];
        if *v14 != 1 { // branch-flip
          __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v14,0);
        }
        else {
          *v14 = v68;
        }
      }
      /* kuna: unstructured goto to label_10610a624 */ panic!("kuna: unstructured goto to label_10610a624");
    }
  }
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_10610a360 */ panic!("kuna: unstructured goto to label_10610a360");
// label_10610a624:
  v57 = v38[1];
  while v57 != -1 {
    if v57 < 0 {
      /* kuna: unstructured goto to label_10610a6a0 */ panic!("kuna: unstructured goto to label_10610a6a0");
    }
    v5 = v57 + 1;
    v58 = v38[1];
    v3 = v58 == v57;
    v57 = v58;
    if v3 {
      v38[1] = v5;
      v180 = SUB168(*a1,8);
      v31 = SUB168(*a1,0);
      v57 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync4WeakNtNtBR_6client19HistorySyncChannelsEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v79[3],&mut v31,v38);
      v64 = v79;
      if ((v57 - 1) as u64) <= 0xfffffffffffffffd {
        v58 = *((v57 + 8) as *mut i64);
        *((v57 + 8) as *mut i64) = v58 + -1;
        LORelease();
        if v58 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,0x2e8,8);
        }
      }
      /* kuna: unstructured goto to label_10610965c */ panic!("kuna: unstructured goto to label_10610965c");
    }
  }
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_10610a624 */ panic!("kuna: unstructured goto to label_10610a624");
// label_10610a6a0:
  v31 = s_1099426f0;
  v180 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&mut v31,0x109942700);
// label_10610a6d4:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  /* kuna: unstructured goto to label_10610a6e0 */ panic!("kuna: unstructured goto to label_10610a6e0");
}
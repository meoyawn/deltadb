// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1029d2790; symbol: __RNvMs3_NtCs8IpwkmZUuEM_11thread_view15cursor_presenceNtB5_21RemoteCursorSyncInner8snapshot

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCs8IpwkmZUuEM_11thread_view15cursor_presenceNtB5_21RemoteCursorSyncInner8snapshot(mut a0: i64, mut a1: *mut *mut u8) -> [u8; 16]
{
  let mut v1: u32; // w8
  let mut v2: *mut *mut *mut u8; // x8 | x9
  let mut v3: u8; // w8
  let mut v4: u64; // tmp
  let mut v5: u8; // stack - 0x488 | w8 | w9
  let mut v6: [u8; 16]; // q3 | stack - 0x270 | stack - 0x290 | stack - 0x2b0 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0
  let mut v7: [u8; 7]; // stack - 0x2af | stack - 0x4b7 | stack - 0x4ff | stack - 0x727
  let mut v8: [u8; 16]; // q2 | stack - 0x280 | stack - 0x4e3 | stack - 0x6f3 | stack - 0x6f7 | stack - 0x6f8 | stack - 0x770
  let mut v9: [u8; 16]; // q1 | stack - 0x4e3 | stack - 0x4e8 | stack - 0x4eb | stack - 0x4ef | stack - 0x4f0 | stack - 0x810
  let mut v10: [u8; 16]; // q1 | stack - 0x2a4 | stack - 0x700 | stack - 0x790
  let mut v11: [u8; 16]; // q0 | stack - 0x750
  let mut v12: [u8; 12]; // tmp
  let mut v13: u32; // stack - 0x2b8 | stack - 0x708
  let mut v14: [u8; 7]; // stack - 0x2bf | stack - 0x4ff
  let mut v15: [u8; 7]; // stack - 0x2af | stack - 0x4f7 | stack - 0x6ff
  let mut v16: [u8; 3]; // stack - 0x4eb | stack - 0x6f3
  let mut v17: [u8; 5]; // stack - 0x4e8
  let mut v18: [u8; 3]; // stack - 0x4e3 | stack - 0x6f3
  let mut v19: [u8; 5]; // stack - 0x4e0
  let mut v20: [u8; 3]; // stack - 0x4db | stack - 0x4e3 | stack - 0x4eb
  let mut v21: *mut *mut *mut *mut u8; // stack - 0x4d0 | stack - 0x778 | stack - 0x798 | stack - 0x898 | stack - 0x8c0 | x27 | x4
  let mut v22: *mut *mut *mut *mut u8; // stack - 0x4c0 | stack - 0x4c8 | stack - 0x4d8 | stack - 0x800
  let mut v23: *mut *mut *mut *mut u8; // stack - 0x4b0 | stack - 0x4c0 | stack - 0x4d0 | stack - 0x7f8
  let mut v24: *mut *mut *mut *mut u8; // stack - 0x4a8 | stack - 0x4b0 | stack - 0x4c8 | stack - 0x7e0
  let mut v25: [u8; 7]; // stack - 0x2af | stack - 0x487 | stack - 0x4b7 | stack - 0x4f7 | stack - 0x6ff
  let mut v26: u64; // stack - 0x478 | stack - 0x480 | stack - 0x818
  let mut v27: u64; // stack - 0x470 | stack - 0x478 | stack - 0x718
  let mut v28: u8; // stack - 0x410
  let mut v29: u64; // stack - 0x408 | stack - 0x470 | stack - 0x510
  let mut v30: u8; // stack - 0x3c8
  let mut v31: u8; // stack - 0x398
  let mut v32: [u8; 7]; // stack - 0x397 | stack - 0x4b7 | stack - 0x4f7 | stack - 0x4ff
  let mut v33: u64; // stack - 0x390 | stack - 0x408 | stack - 0x480
  let mut v34: u64; // stack - 0x388 | stack - 0x390 | stack - 0x478
  let mut v35: u64; // stack - 0x380 | stack - 0x388 | stack - 0x470
  let mut v36: [u8; 7]; // stack - 0x2bf | stack - 0x487 | stack - 0x4b7 | stack - 0x4f7
  let mut v37: u32; // stack - 0x2b8 | stack - 0x708
  let mut v38: u32; // stack - 0x2b4 | stack - 0x704
  let mut v39: [u8; 7]; // stack - 0x2af | stack - 0x397 | stack - 0x487 | stack - 0x4b7
  let mut v40: i32; // stack - 0x2a8 | w0 | w23
  let mut v41: *mut *mut *mut *mut u8; // stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c0 | stack - 0x7d8
  let mut v42: *mut *mut *mut *mut u8; // stack - 0x298 | stack - 0x2a0 | stack - 0x4b0 | stack - 0x7c0
  let mut v43: *mut *mut *mut *mut u8; // stack - 0x280 | stack - 0x298 | stack - 0x4a8 | stack - 0x7b8
  let mut v44: *mut *mut *mut *mut u8; // stack - 0x278 | stack - 0x280 | stack - 0x2a0 | stack - 0x7a0 | stack - 0x8c8 | x5
  let mut v45: *mut *mut *mut *mut u8; // stack - 0x270 | stack - 0x278 | stack - 0x298 | stack - 0x798 | stack - 0x8c0 | x4
  let mut v46: *mut *mut *mut *mut u8; // stack - 0x268 | stack - 0x270 | stack - 0x280 | stack - 0x780
  let mut v47: *mut *mut *mut *mut u8; // stack - 0x260 | stack - 0x268 | stack - 0x278 | stack - 0x778
  let mut v48: *mut *mut *mut *mut u8; // stack - 0x258 | stack - 0x260 | stack - 0x270 | stack - 0x760
  let mut v49: *mut *mut *mut *mut u8; // stack - 0x250 | stack - 0x258 | stack - 0x268 | stack - 0x758
  let mut v50: *mut *mut *mut *mut u8; // stack - 0x248 | stack - 0x250 | stack - 0x260 | stack - 0x4d8
  let mut v51: *mut *mut *mut *mut u8; // stack - 0x240 | stack - 0x248 | stack - 0x258 | stack - 0x4d0
  let mut v52: *mut *mut *mut *mut u8; // stack - 0x238 | stack - 0x240 | stack - 0x250 | stack - 0x4c8
  let mut v53: u64; // stack - 0x230 | stack - 0x380 | stack - 0x408
  let mut v54: u64; // stack - 0x228 | stack - 0x230 | stack - 0x390
  let mut v55: *mut *mut *mut *mut u8; // stack - 0x220 | stack - 0x238 | stack - 0x248 | stack - 0x4c0
  let mut v56: *mut *mut *mut *mut u8; // stack - 0x218 | stack - 0x220 | stack - 0x240 | stack - 0x4b0
  let mut v57: u64; // stack - 0x210 | stack - 0x228 | stack - 0x388
  let mut v58: u64; // stack - 0x208 | stack - 0x210 | stack - 0x380
  let mut v59: u8; // stack - 0xe0
  let mut v60: u8; // stack - 0x90
  let mut v61: bool; // tmpzr | zr
  let mut v62: [u8; 3]; // stack - 0x4db | stack - 0x4e3
  let mut v63: [u8; 7]; // stack - 0x2bf | stack - 0x397 | stack - 0x487
  let mut v64: u8; // stack - 0x320 | stack - 0x3a0 | stack - 0x4b8
  let mut v65: u8; // stack - 0x2c0 | stack - 0x320 | stack - 0x490
  let mut v66: [u8; 7]; // stack - 0x2af | stack - 0x2bf | stack - 0x397
  let mut v67: u32; // stack - 0x2b4 | stack - 0x2b8 | stack - 0x704 | stack - 0x708
  let mut v68: u8; // stack - 0x2b0 | stack - 0x2c0 | stack - 0x3a0
  let mut v69: [u8; 7]; // stack - 0x2af | stack - 0x2bf
  let mut v70: u32; // stack - 0x2a4 | stack - 0x2b4 | stack - 0x704
  let mut v71: *mut *mut *mut *mut u8; // stack - 0x218 | stack - 0x238 | stack - 0x4a8
  let mut v72: *mut *mut u8; // stack - 0x738 | stack - 0x8a0 | x0
  let mut v73: u8; // stack - 0x6f8
  let mut v74: [u8; 16]; // stack - 0x6d0
  let mut v75: [u8; 16]; // stack - 0x6c0
  let mut v76: [u8; 3]; // stack - 0x4db
  let mut v77: *mut i64; // stack - 0x4a0
  let mut v78: u64; // stack - 0x460
  let mut v79: u64; // stack - 0x3e8
  let mut v80: *mut i64; // stack - 0x3b0
  let mut v81: u64; // stack - 0x370
  let mut v82: u8; // stack - 0x2b0 | stack - 0x320
  let mut v83: *mut *mut *mut *mut u8; // d0 | stack - 0x220 | stack - 0x710 | stack - 0x8a0 | x17
  let mut v84: u8; // stack - 0x2c0
  let mut v85: u32; // stack - 0x2b4 | stack - 0x704
  let mut v86: u8; // stack - 0x2b0
  let mut v87: [u8; 7]; // stack - 0x2af
  let mut v88: u32; // stack - 0x2a4
  let mut v89: *mut *mut *mut *mut u8; // stack - 0x218 | stack - 0x2a0
  let mut v90: *mut *mut *mut *mut u8; // stack - 0x298
  let mut v91: [u8; 16]; // stack - 0x290
  let mut v92: *mut *mut *mut *mut u8; // stack - 0x280
  let mut v93: *mut *mut *mut *mut u8; // stack - 0x278
  let mut v94: *mut *mut *mut *mut u8; // stack - 0x270
  let mut v95: *mut *mut *mut *mut u8; // stack - 0x268
  let mut v96: *mut *mut *mut *mut u8; // stack - 0x260
  let mut v97: *mut *mut *mut *mut u8; // stack - 0x258
  let mut v98: *mut *mut *mut *mut u8; // stack - 0x250
  let mut v99: *mut *mut *mut *mut u8; // stack - 0x248
  let mut v100: *mut *mut *mut *mut u8; // stack - 0x240
  let mut v101: *mut *mut *mut *mut u8; // stack - 0x238
  let mut v102: u64; // stack - 0x208 | stack - 0x230
  let mut v103: u64; // stack - 0x228
  let mut v104: *mut *mut *mut *mut u8; // stack - 0x220
  let mut v105: *mut *mut *mut *mut u8; // stack - 0x218
  let mut v106: u64; // stack - 0x210
  let mut v107: u64; // stack - 0x208
  let mut v108: u8; // stack - 0x6f8
  let mut v109: u32; // stack - 0x6f7
  let mut v110: *mut *const (); // pc
  let mut v111: u8; // stack - 0x2c0 | stack - 0x500 | stack - 0x728 | w8 | w9
  let mut v112: u32; // stack - 0x2b8 | stack - 0x708
  let mut v113: *mut i64; // stack - 0x2c0 | stack - 0x828 | x0 | x21
  let mut v114: *mut i64; // stack - 0x830 | x0 | x22 | x8
  let mut v115: *mut *mut *mut u8; // stack - 0x4ff | stack - 0x500 | stack - 0x8b0 | w16 | w8
  let mut v116: *mut *mut *mut *mut u8; // d0 | stack - 0x2c0 | stack - 0x710 | stack - 0x8a0 | x17 | x8 | x9
  let mut v117: *mut *mut *mut *mut u8; // d0 | stack - 0x2c0 | stack - 0x800 | x8
  let mut v118: u8; // stack - 0x2c0 | stack - 0x728 | w8
  let mut v119: u8; // stack - 0x4f8
  let mut v120: [u8; 16]; // d0 | q0 | q1 | q2 | ram 0x109652698 | stack - 0x258 | stack - 0x270 | stack - 0x278 | stack - 0x2b8 | stack - 0x500 | stack - 0x6d0 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x710 | stack - 0x870
  let mut v121: *mut *mut *mut *mut u8; // d0 | stack - 0x7a0 | stack - 0x8c8 | x5
  let mut v122: *mut *mut u8; // d0 | stack - 0x2c0 | stack - 0x740 | x10 | x17 | x27
  let mut v123: *mut *mut *mut *mut u8; // d0 | stack - 0x760 | x10
  let mut v124: *mut *mut *mut *mut u8; // d0 | stack - 0x780 | stack - 0x8d8 | x11
  let mut v125: [*mut i64; 2]; // stack - 0x4a0 | x8
  let mut v126: u8; // stack - 0x2b0 | stack - 0x4b8 | stack - 0x4f0 | stack - 0x4f8 | stack - 0x700
  let mut v127: [*mut i64; 2]; // stack - 0x3b0 | x8
  let mut v128: [u8; 16]; // stack - 0x520
  let mut v129: [u8; 5]; // stack - 0x4e0
  let mut v130: i64; // d0 | stack - 0x2c0 | tmp_ldxn | x1 | x20 | x21 | x23 | x8 | x9
  let mut v131: *mut *mut u8; // d0 | stack - 0x740 | tmp_ldxn | x17 | x27 | x8
  let mut v132: i32; // stack - 0x2a8 | stack - 0x4ef | w0 | w13 | w23
  let mut v133: u32; // stack - 0x2a4 | stack - 0x87c | w0
  let mut v134: [u8; 16]; // stack - 0x6e0 | x1:x0
  let mut v135: *mut *mut *mut *mut u8; // d0 | q0 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x4d8 | stack - 0x710 | stack - 0x780 | stack - 0x7a0 | stack - 0x8a0 | stack - 0x8c8 | stack - 0x8d8 | x0 | x11 | x17 | x5 | x9
  let mut v136: *mut *mut *mut *mut *mut u8; // x0
  let mut v137: *mut (); // stack - 0x8a0 | x0 | x15 | x27
  let mut v138: *mut *mut *mut *mut u8; // d0 | stack - 0x2b8 | stack - 0x4c8 | stack - 0x710 | stack - 0x898 | stack - 0x8a0 | x0 | x10 | x14 | x17 | x25 | x27
  let mut v139: u64; // stack - 0x3e8 | stack - 0x878 | x0 | x1 | x9
  let mut v140: *mut (); // x1
  let mut v141: *mut (); // x1
  let mut v142: *mut (); // x1
  let mut v143: i64; // x1
  let mut v144: u8; // b1 | d1 | h1 | s1 | stack - 0x2b0 | stack - 0x4f0 | stack - 0x4f8 | stack - 0x700 | w2
  let mut v145: i64; // stack - 0x8b8 | x13 | x17 | x3
  let mut v146: u8; // b8 | d1 | d8 | h8 | s1 | s2 | s8 | stack - 0x2b0 | stack - 0x490 | stack - 0x500 | stack - 0x8b0 | w16 | w8
  let mut v147: u64; // stack - 0x3e8 | stack - 0x8a8 | stack - 0x8b0 | x1 | x10 | x11 | x2 | x27 | x8 | x9
  let mut v148: u64; // d0 | stack - 0x370 | stack - 0x8e8 | x1 | x11 | x12 | x25 | x27 | x8
  let mut v149: *mut u8; // x24 | x25 | x28 | x8
  let mut v150: *mut u64; // stack - 0x888 | x9
  let mut v151: *mut *mut *mut u8; // x9
  let mut v152: u8; // b0 | d0 | h0 | s0 | stack - 0x2c0 | stack - 0x500 | w10 | w9
  let mut v153: *mut *mut *mut u8; // stack - 0x6e8 | x10 | x16 | x25 | x27
  let mut v154: u64; // d0 | d2 | stack - 0x370 | stack - 0x460 | stack - 0x8b0 | stack - 0x8c8 | x0 | x10 | x11 | x12 | x2 | x25 | x8 | x9
  let mut v155: u8; // b0 | d0 | h0 | h1 | s0 | s1 | s2 | stack - 0x2c0 | stack - 0x4b8 | stack - 0x500 | stack - 0x700 | stack - 0x8b0 | w11 | w15 | w16 | w25 | w8
  let mut v156: u8; // b0 | d0 | h0 | h2 | s0 | s1 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x4b8 | stack - 0x4f0 | stack - 0x4f8 | stack - 0x708 | w11 | w14 | w8 | w9
  let mut v157: *mut i64; // stack - 0x4a0 | stack - 0x830 | x1 | x11 | x12 | x26 | x8
  let mut v158: *mut i64; // stack - 0x3b0 | stack - 0x828 | x10 | x12
  let mut v159: *mut i64; // stack - 0x720 | x12
  let mut v160: *mut *mut *mut *mut u8; // stack - 0x2b0 | stack - 0x8d0 | x0 | x13 | x27
  let mut v161: u64; // stack - 0x460 | x15 | x23 | x27 | x9
  let mut v162: *mut *mut *mut u8; // stack - 0x2c0 | stack - 0x6f0 | stack - 0x8d8 | x15 | x2 | x25 | x27
  let mut v163: *mut *mut *mut u8; // stack - 0x6e8 | stack - 0x8b0 | x0 | x10 | x11 | x16 | x25 | x27
  let mut v164: i64; // x0 | x19
  let mut v165: *mut *mut u8; // stack - 0x2b0 | x1 | x20
  let mut v166: *mut *mut u8; // x20
  let mut v167: u32; // stack - 0x6f7 | w13 | w21
  let mut v168: *mut i64; // stack - 0x2c0 | stack - 0x828 | x0 | x21
  let mut v169: *mut i64; // stack - 0x830 | x0 | x22
  let mut v170: *mut u8; // stack - 0x2a8 | x24 | x25
  let mut v171: *mut u8; // x21 | x24 | x25 | x28
  let mut v172: *mut *mut u8; // stack - 0x2c0 | stack - 0x838 | stack - 0x850 | x0 | x20 | x23 | x25
  let mut v173: *mut [u8; 16]; // x25 | x8
  let mut v174: u64; // stack - 0x8e0 | x25 | x7
  let mut v175: *mut i64; // stack - 0x2b8 | x24 | x26
  let mut v176: i64; // x28
  let mut v177: i64; // d0 | d1 | stack - 0x870 | stack - 0x8b8 | stack - 0x8d8 | tmp_ldxn | x1 | x10 | x14 | x16 | x23 | x3 | x6 | x8 | x9
  let mut v178: *mut u8; // d0
  let mut v179: i64; // d0 | q1 | stack - 0x2a8 | stack - 0x8c0 | stack - 0x8e0 | tmp_ldxn | x10 | x14 | x17 | x3 | x8
  let mut v180: u64; // q0 | stack - 0x480 | stack - 0x4e3 | stack - 0x510 | stack - 0x820
  let mut v181: [u8; 16]; // d1 | q0 | q1 | stack - 0x2c0 | stack - 0x6d0 | stack - 0x6e0 | stack - 0x810 | x1:x0
  let mut v182: [u8; 16]; // d1 | q1 | stack - 0x6c0 | stack - 0x6d0 | stack - 0x6f0
  let mut v183: [u8; 16]; // d1 | q1 | stack - 0x290 | stack - 0x6e0 | stack - 0x7d0
  let mut v184: [u8; 16]; // d1 | q1 | stack - 0x7b0
  let mut v185: u8; // d1 | d2 | s1 | stack - 0x3a0 | stack - 0x4f8 | stack - 0x500 | stack - 0x728
  let mut v186: u8; // d1 | d2 | stack - 0x320 | stack - 0x4f0 | stack - 0x4f8 | stack - 0x700
  let mut v187: u8; // d1 | d2 | stack - 0x2c0 | stack - 0x4b8 | stack - 0x4f0 | stack - 0x500 | w8
  let mut v188: u8; // d1 | d2 | stack - 0x2b0 | stack - 0x490 | stack - 0x4b8 | stack - 0x4f8
  let mut v189: u8; // d1 | stack - 0x3a0 | stack - 0x490 | stack - 0x4f0
  let mut v190: u64; // d0 | d1 | d2 | d9 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x4eb | stack - 0x510 | x8
  let mut v191: [u8; 16]; // d3 | q1 | q3 | stack - 0x268 | stack - 0x290 | stack - 0x2a8 | stack - 0x6c0 | stack - 0x6e0 | stack - 0x700 | stack - 0x7f0
  let mut v192: *mut (); // stack - 0x2b0 | stack - 0x8a0 | stack - 0x8a8 | x0 | x1 | x12 | x15 | x27 | x8
  let mut v193: [u8; 16]; // d0 | d1 | q0 | q1 | q2 | ram 0x109652698 | stack - 0x250 | stack - 0x258 | stack - 0x270 | stack - 0x278 | stack - 0x288 | stack - 0x290 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x4b8 | stack - 0x4c0 | stack - 0x4d8 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x500 | stack - 0x6c8 | stack - 0x6d0 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x708 | stack - 0x710 | stack - 0x868 | stack - 0x870 | x10 | x14 | x8
  let mut v194: *mut *mut *mut *mut u8; // d1 | d2 | ram 0x1096526a8 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4f0 | stack - 0x6c0 | stack - 0x6e0 | stack - 0x700 | stack - 0x860 | x10 | x14 | x8
  let mut v195: *mut *mut *mut *mut u8; // q1 | q2 | ram 0x1096526b0 | stack - 0x260 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c8 | stack - 0x4e8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6f8 | stack - 0x858
  let mut v196: *mut *mut u8; // stack - 0x708 | stack - 0x850 | x0 | x20 | x22 | x25 | x8
  let mut v197: u32; // stack - 0x844 | w17 | w9
  let mut v198: *mut *mut u8; // stack - 0x840 | x10 | x16 | x9
  let mut v199: *mut *mut u8; // stack - 0x838 | x23 | x25
  let mut v200: u64; // d0 | stack - 0x820
  let mut v201: u64; // q0 | stack - 0x818
  let mut v202: *mut *mut *mut *mut u8; // q0 | stack - 0x2b8 | stack - 0x7f8
  let mut v203: *mut *mut *mut *mut u8; // d0 | stack - 0x7e0
  let mut v204: *mut *mut *mut *mut u8; // q0 | stack - 0x7d8
  let mut v205: [u8; 16]; // q3 | stack - 0x270 | stack - 0x290 | stack - 0x2b0 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0
  let mut v206: *mut *mut *mut *mut u8; // d0 | stack - 0x7c0
  let mut v207: *mut *mut *mut *mut u8; // q0 | stack - 0x7b8
  let mut v208: [u8; 16]; // d1 | q1 | q3 | stack - 0x270 | stack - 0x290 | stack - 0x2b0 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0
  let mut v209: *mut *mut *mut *mut u8; // q0 | stack - 0x798 | stack - 0x8c0 | x4
  let mut v210: [u8; 16]; // d1 | q1 | q3 | stack - 0x270 | stack - 0x290 | stack - 0x2b0 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0 | x8
  let mut v211: *mut *mut *mut *mut u8; // q0 | stack - 0x778 | stack - 0x898 | x27
  let mut v212: [u8; 16]; // d1 | q1 | q3 | stack - 0x270 | stack - 0x290 | stack - 0x2b0 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0 | x8
  let mut v213: *mut *mut *mut *mut u8; // q0 | stack - 0x758 | x9
  let mut v214: [u8; 16]; // d1 | q1 | q3 | stack - 0x270 | stack - 0x290 | stack - 0x2b0 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0 | x8
  let mut v215: *mut *mut u8; // q0 | stack - 0x2b8 | stack - 0x738 | stack - 0x8a0 | x0 | x9
  let mut v216: [u8; 7]; // stack - 0x2bf | stack - 0x727
  let mut v217: *mut i64; // stack - 0x720 | x8
  let mut v218: u64; // stack - 0x2b0 | stack - 0x718 | x8
  let mut v219: u32; // stack - 0x2b8 | stack - 0x708 | w14 | w8
  let mut v220: u32; // stack - 0x2b4 | stack - 0x704 | w10
  let mut v221: u8; // stack - 0x2b0 | stack - 0x4f0 | stack - 0x700
  let mut v222: [u8; 7]; // stack - 0x2af | stack - 0x6ff
  let mut v223: u8; // stack - 0x6f8
  let mut v224: u32; // stack - 0x6f7 | w13
  let mut v225: [u8; 3]; // stack - 0x4e3 | stack - 0x6f3
  let mut v226: [u8; 16]; // d1 | q1 | q3 | stack - 0x260 | stack - 0x268 | stack - 0x288 | stack - 0x2a0 | stack - 0x6e0
  let mut v227: [u8; 16]; // q0 | q2 | ram 0x109652698 | stack - 0x250 | stack - 0x258 | stack - 0x278 | stack - 0x2b8 | stack - 0x500 | stack - 0x6d0 | stack - 0x6f0 | stack - 0x710 | stack - 0x870
  let mut v228: u64; // stack - 0x510 | stack - 0x718 | x8
  let mut v229: [u8; 7]; // stack - 0x4f7
  let mut v230: u8; // stack - 0x4f0
  let mut v231: i32; // stack - 0x4ef | w13
  let mut v232: [u8; 3]; // stack - 0x4eb
  let mut v233: [u8; 5]; // stack - 0x4e8
  let mut v234: [u8; 3]; // stack - 0x4e3
  let mut v235: [u8; 3]; // stack - 0x4db
  let mut v236: *mut *mut *mut *mut u8; // stack - 0x4d8 | x8
  let mut v237: *mut *mut *mut *mut u8; // d1 | d2 | ram 0x1096526a8 | stack - 0x268 | stack - 0x288 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4f0 | stack - 0x6c0 | stack - 0x6e0 | stack - 0x700 | stack - 0x860 | x10 | x14 | x8
  let mut v238: *mut *mut *mut *mut u8; // q1 | q2 | ram 0x1096526b0 | stack - 0x260 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c8 | stack - 0x4e8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6f8 | stack - 0x858
  let mut v239: *mut *mut *mut *mut u8; // stack - 0x4c0
  let mut v240: u8; // stack - 0x4b8 | w8
  let mut v241: [u8; 7]; // stack - 0x4b7
  let mut v242: *mut *mut *mut *mut u8; // d1 | d2 | ram 0x1096526a8 | stack - 0x268 | stack - 0x288 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4f0 | stack - 0x6c0 | stack - 0x6e0 | stack - 0x700 | stack - 0x860 | x10 | x14 | x8
  let mut v243: *mut *mut *mut *mut u8; // q1 | q2 | ram 0x1096526b0 | stack - 0x260 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c8 | stack - 0x4e8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6f8 | stack - 0x858
  let mut v244: u8; // stack - 0x490 | w8
  let mut v245: u8; // stack - 0x488 | w8
  let mut v246: [u8; 7]; // stack - 0x487
  let mut v247: u64; // stack - 0x480
  let mut v248: u64; // stack - 0x478
  let mut v249: u64; // stack - 0x470
  let mut v250: u64; // stack - 0x460 | x8
  let mut v251: u8; // stack - 0x410 | w8
  let mut v252: u64; // stack - 0x408
  let mut v253: u64; // stack - 0x3e8 | x8
  let mut v254: u8; // stack - 0x3c8 | w8
  let mut v255: u8; // stack - 0x3a0 | w8
  let mut v256: u8; // stack - 0x398 | w8
  let mut v257: [u8; 7]; // stack - 0x397
  let mut v258: u64; // stack - 0x390
  let mut v259: u64; // stack - 0x388
  let mut v260: u64; // stack - 0x380
  let mut v261: u64; // stack - 0x370 | x8
  let mut v262: u8; // stack - 0x320 | w8
  let mut v263: [u8; 7]; // stack - 0x2bf | stack - 0x4ff | stack - 0x727
  let mut v264: u32; // stack - 0x2b4 | stack - 0x704 | w10
  let mut v265: [u8; 7]; // stack - 0x2af | stack - 0x4b7 | stack - 0x4f7 | stack - 0x6ff
  let mut v266: i32; // stack - 0x2a8 | w0 | w23
  let mut v267: u32; // stack - 0x2a4
  let mut v268: *mut *mut *mut *mut u8; // d0 | stack - 0x2a0 | stack - 0x7e0
  let mut v269: *mut *mut *mut *mut u8; // q0 | stack - 0x298 | stack - 0x7d8
  let mut v270: [u8; 16]; // d1 | q0 | q1 | q2 | q3 | ram 0x109652698 | stack - 0x250 | stack - 0x258 | stack - 0x270 | stack - 0x278 | stack - 0x288 | stack - 0x290 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x4b8 | stack - 0x4d8 | stack - 0x4f8 | stack - 0x500 | stack - 0x6c8 | stack - 0x6d0 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x708 | stack - 0x710 | stack - 0x750 | stack - 0x770 | stack - 0x790 | stack - 0x7b0 | stack - 0x7d0 | stack - 0x7f0 | stack - 0x868 | stack - 0x870
  let mut v271: *mut *mut *mut *mut u8; // d0 | q1 | q2 | ram 0x1096526b0 | stack - 0x260 | stack - 0x280 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c8 | stack - 0x4e8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6f8 | stack - 0x7c0 | stack - 0x858
  let mut v272: *mut *mut *mut *mut u8; // q0 | stack - 0x278 | stack - 0x7b8
  let mut v273: *mut *mut *mut *mut u8; // d1 | d2 | ram 0x1096526a8 | stack - 0x268 | stack - 0x270 | stack - 0x288 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4f0 | stack - 0x6c0 | stack - 0x6e0 | stack - 0x700 | stack - 0x860 | x10 | x14 | x8
  let mut v274: *mut *mut *mut *mut u8; // d1 | d2 | q1 | q2 | ram 0x1096526a8 | ram 0x1096526b0 | stack - 0x260 | stack - 0x268 | stack - 0x288 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4b0 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x4e8 | stack - 0x4f0 | stack - 0x6b8 | stack - 0x6c0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x6f8 | stack - 0x700 | stack - 0x858 | stack - 0x860 | x10 | x14 | x8
  let mut v275: *mut *mut *mut *mut u8; // d0 | d1 | d2 | q1 | q2 | ram 0x1096526a8 | ram 0x1096526b0 | stack - 0x260 | stack - 0x268 | stack - 0x288 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4b0 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x4e8 | stack - 0x4f0 | stack - 0x6b8 | stack - 0x6c0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x6f8 | stack - 0x700 | stack - 0x7a0 | stack - 0x858 | stack - 0x860 | x10 | x14 | x8
  let mut v276: *mut *mut *mut *mut u8; // q0 | q1 | q2 | ram 0x1096526b0 | stack - 0x258 | stack - 0x260 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c8 | stack - 0x4e8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6f8 | stack - 0x798 | stack - 0x858
  let mut v277: *mut *mut *mut *mut u8; // d1 | stack - 0x250
  let mut v278: *mut *mut *mut *mut u8; // d1 | d2 | q1 | ram 0x1096526a8 | stack - 0x248 | stack - 0x268 | stack - 0x288 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4f0 | stack - 0x6c0 | stack - 0x6e0 | stack - 0x700 | stack - 0x860 | x10 | x14 | x8
  let mut v279: *mut *mut *mut *mut u8; // d0 | d1 | d2 | q1 | q2 | ram 0x1096526a8 | ram 0x1096526b0 | stack - 0x240 | stack - 0x260 | stack - 0x268 | stack - 0x288 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4b0 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x4e8 | stack - 0x4f0 | stack - 0x6b8 | stack - 0x6c0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x6f8 | stack - 0x700 | stack - 0x780 | stack - 0x858 | stack - 0x860 | x10 | x14 | x8
  let mut v280: *mut *mut *mut *mut u8; // q0 | q1 | q2 | ram 0x1096526b0 | stack - 0x238 | stack - 0x260 | stack - 0x2a0 | stack - 0x4a8 | stack - 0x4c8 | stack - 0x4e8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6f8 | stack - 0x778 | stack - 0x858
  let mut v281: u64; // d1 | stack - 0x230 | stack - 0x770
  let mut v282: u64; // q1 | stack - 0x228 | stack - 0x768
  let mut v283: *mut *mut *mut *mut u8; // d0 | stack - 0x220 | stack - 0x760
  let mut v284: *mut *mut *mut *mut u8; // q0 | stack - 0x218 | stack - 0x758
  let mut v285: u64; // d1 | stack - 0x210 | stack - 0x750
  let mut v286: u64; // q1 | stack - 0x208 | stack - 0x748
  let mut v287: u8; // stack - 0xe0 | w8
  let mut v288: u8; // stack - 0x90 | w8
  let mut v289: [u8; 416]; // stack - 0x6c0
  
  if *((a0 + 0x1450) as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1029d41c8 */ panic!("kuna: unstructured goto to label_1029d41c8");
  }
  *((a0 + 0x1450) as *mut u64) = 0xffffffffffffffff;
  v130 = *((a0 + 0x1458) as *mut i64) + 0x10;
  v263 = ((v130 as u64) >> 8) as [u8; 7];
  v111 = v130 as u8;
  v181._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs8IpwkmZUuEM_11thread_view(&mut v111);
  v157 = SUB168(v181._0_16_,8);
  v168 = SUB168(v181._0_16_,0);
  if v157 != core::ptr::null_mut__ {
    v130 = *v168;
    *v168 = v130 + 1;
    if v130 < 0 {
      v110 = SoftwareBreakpoint(1,0x1029d4228) as *mut *const (); // jump-as-call, return-dupe
      return (*v110)();
    }
    v158 = *v157 as *mut i64;
    if v158 == &mut v168[2] {
      *v157 = 3;
    }
    if v158 != &mut v168[2] {
      v263 = SUB167(v181._0_16_,1);
      v111 = SUB161(v181._0_16_,0);
      v130 = *v168;
      *v168 = v130 + -1;
      LORelease();
      if v130 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2n_(&mut v111);
      }
    }
  }
  *((a0 + 0x1468) as *mut i64) = v168[6];
  *((a0 + 0x1450) as *mut i64) = *((a0 + 0x1450) as *mut i64) + 1;
  v169 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread15actor_locations(a0) as *mut i64;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v111,a0);
  v165 = a1;
  if *((a0 + 0x1470) as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1029d41d4 */ panic!("kuna: unstructured goto to label_1029d41d4");
  }
  v152 = v111;
  v197 = v111 as u32;
  v198 = CONCAT17(v126,CONCAT43(v264,v112._1_3_)) as *mut *mut u8;
  v199 = CONCAT17(v112 as u8,v263) as *mut *mut u8;
  *((a0 + 0x1470) as *mut u64) = 0xffffffffffffffff;
  v181._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut a1[5],*((a0 + 0x1420) as *mut u32),*((a0 + 0x1424) as *mut u32));
  v196 = SUB168(v181._0_16_,0);
  if (v196 == core::ptr::null_mut__ || ((**((SUB168(v181._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v111), CONCAT44(v264,v112) != -0x5163a711ec642c27 || CONCAT71(v263,v111) != -0x58713a7d42ee8aab)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread::actor_cache::ActorCacheinternal_error__entered_unreachable_code__timeline_free_common_ancestor_does_not_access_storageentity_releasedattempt_to_join_into_collection_with_len___usize::MAX_,4,_thread::actor_cache::ActorCacheinternal_error__entered_unreachable_code__timeline_free_common_ancestor_does_not_access_storageentity_releasedattempt_to_join_into_collection_with_len___usize::MAX_,0x1f,0x109651fc8);
    v110 = SoftwareBreakpoint(1,0x1029d4228) as *mut *const ();
    return (*v110)();
  }
  v114 = v169;
  v113 = v168;
  if *((a0 + 0x1568) as *mut u8) != 2 {
    if *((a0 + 0x1478) as *mut *mut i64) == v169 {
      v130 = *((*((a0 + 0x1480) as *mut i64) + 0x28) as *mut i64);
      if v130 == v168[5] {
        if v130 != 0 { // branch-flip
          v157 = *((*((a0 + 0x1480) as *mut i64) + 0x10) as *mut *mut i64);
          v158 = &mut v157[1];
          v177 = *v157;
          v161 = CONCAT17(-(0 <= v177),CONCAT16(-(b'\0' <= (((v177 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v177 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v177 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v177 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v177 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v177 as u64) >> 8) as u8)),-(b'\0' <= (v177 as u8))))))))) & 0x8080808080808080;
// label_1029d29c0:
          while v161 == 0 {
            v159 = &mut v158[1];
            v177 = *v158;
            v157 = &mut v157[-0x10];
            v161 = CONCAT17(-(0 <= v177),CONCAT16(-(b'\0' <= (((v177 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v177 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v177 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v177 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v177 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v177 as u64) >> 8) as u8)),-(b'\0' <= (v177 as u8))))))))) & 0x8080808080808080;
          }
          v177 = 0;
          v139 = (v161 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v161 >> 7 & 0xff00ff00ff00ff) << 8;
          v139 = (v139 & 0xffff0000ffff0000) >> 0x10 | (v139 & 0xffff0000ffff) << 0x10;
          v161 = v161 - 1 & v161;
          v139 = LZCOUNT(v139 >> 0x20 | v139 << 0x20) & 0x78;
          v179 = *((v157 as i64 + v139 * -2 + -0x10) as *mut i64);
          v154 = *((v157 as i64 + v139 * -2 + -8) as *mut u64);
          v139 = (v154 ^ (((v179 * 0x517cc1b727220a95) as u64) >> 0x3b | v179 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v144 = (v139 >> 0x39) as u8;
          v130 -= 1;
          loop {
            v139 &= v168[3];
            v190 = *((v168[2] + v139) as *mut u64);
            v156 = ((v190 as u64) >> 8) as u8;
            v155 = ((v190 as u64) >> 0x10) as u8;
            v146 = ((v190 as u64) >> 0x18) as u8;
            v185 = ((v190 as u64) >> 0x20) as u8;
            v186 = ((v190 as u64) >> 0x28) as u8;
            v187 = ((v190 as u64) >> 0x30) as u8;
            v188 = ((v190 as u64) >> 0x38) as u8;
            v147 = CONCAT17(-(v188 == v144),CONCAT16(-(v187 == v144),CONCAT15(-(v186 == v144),CONCAT14(-(v185 == v144),CONCAT13(-(v146 == v144),CONCAT12(-(v155 == v144),CONCAT11(-(v156 == v144),-(v190 as u8 == v144)))))))) & 0x8080808080808080;
            while v147 != 0 {
              v148 = (v147 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v147 >> 7 & 0xff00ff00ff00ff) << 8;
              v148 = (v148 & 0xffff0000ffff0000) >> 0x10 | (v148 & 0xffff0000ffff) << 0x10;
              v145 = v168[2] + (v139 + ((LZCOUNT(v148 >> 0x20 | v148 << 0x20) as u64) >> 3) & v168[3]) * -0x10;
              if v154 == *((v145 + -8) as *mut u64) && v179 == *((v145 + -0x10) as *mut i64) {
                if v130 != 0 {
                  /* kuna: unstructured goto to label_1029d29c0 */ panic!("kuna: unstructured goto to label_1029d29c0");
                }
                /* kuna: unstructured goto to label_1029d2a1c */ panic!("kuna: unstructured goto to label_1029d2a1c");
              }
              v147 = v147 - 1 & v147;
            }
            if NEON_umaxv(CONCAT17(-(v188 == 0xff),CONCAT16(-(v187 == 0xff),CONCAT15(-(v186 == 0xff),CONCAT14(-(v185 == 0xff),CONCAT13(-(v146 == 0xff),CONCAT12(-(v155 == 0xff),CONCAT11(-(v156 == 0xff),-(v190 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v177 += 8;
            v139 += v177;
          }
        }
        else {
// label_1029d2a1c:
          if *((a0 + 0x1568) as *mut u8) & 1 != 0 { // branch-flip
            if (v152 & 1 == 0 || (*((a0 + 0x1571) as *mut *mut *mut u8) != v198 || *((a0 + 0x1569) as *mut *mut *mut u8) != v199)) {
              /* kuna: unstructured goto to label_1029d2cc4 */ panic!("kuna: unstructured goto to label_1029d2cc4");
            }
          }
          else if v152 & 1 != 0 {
            /* kuna: unstructured goto to label_1029d2cc4 */ panic!("kuna: unstructured goto to label_1029d2cc4");
          }
          v130 = *((a0 + 0x14a0) as *mut i64);
          if v130 == v169[5] {
            if v130 == 0 {
// label_1029d2c24:
              v176 = a0 + 0x1000;
              v165 = 0xffffffffffffffff as *mut *mut u8;
              v130 = *v168;
              *v168 = v130 + -1;
              LORelease();
              if v130 != 1 { // branch-flip
                v130 = *v114;
                *v114 = v130 + -1;
                LORelease();
              }
              else {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2n_(&mut v113);
                v130 = *v114;
                *v114 = v130 + -1;
                LORelease();
              }
              if v130 != 1 { // branch-flip
                v3 = *((a0 + 0x1568) as *mut u8);
              }
              else {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsd3o7nXBhynO_6thread13ActorLocationINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEE9drop_slowB2j_(&mut v114);
                v3 = *((a0 + 0x1568) as *mut u8);
              }
              if v3 == 0x2 {
                /* kuna: unstructured goto to label_1029d41b0 */ panic!("kuna: unstructured goto to label_1029d41b0");
              }
              v134._8_8_ = a0 + 0x1470; // return-dupe
              v134._0_8_ = a0 + 0x14a8;
              return v134._0_16_;
            }
            v170 = v169[2] as *mut u8;
            v179 = *(v170 as *mut i64);
            v194 = *((a0 + 0x1490) as *mut *mut *mut *mut *mut u8);
            v177 = *((a0 + 0x1488) as *mut i64);
            v193._0_8_ = v177;
            v161 = CONCAT17(-(0 <= v179),CONCAT16(-(b'\0' <= (((v179 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v179 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v179 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v179 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v179 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v179 as u64) >> 8) as u8)),-(b'\0' <= (v179 as u8))))))))) & 0x8080808080808080;
            v149 = &mut v170[8];
            v175 = 0xffffffffffffe540 as *mut i64;
            loop {
              if v130 == 0 {
                v168 = v113;
                v172 = v196;
                /* kuna: unstructured goto to label_1029d2c24 */ panic!("kuna: unstructured goto to label_1029d2c24");
              }
              while v161 == 0 {
                v171 = &mut v149[8];
                v179 = *(v149 as *mut i64);
                v149 = &mut v170[-0x1ac0];
                v161 = CONCAT17(-(0 <= v179),CONCAT16(-(b'\0' <= (((v179 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v179 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v179 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v179 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v179 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v179 as u64) >> 8) as u8)),-(b'\0' <= (v179 as u8))))))))) & 0x8080808080808080;
              }
              v179 = 0;
              v139 = (v161 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v161 >> 7 & 0xff00ff00ff00ff) << 8;
              v139 = (v139 & 0xffff0000ffff0000) >> 0x10 | (v139 & 0xffff0000ffff) << 0x10;
              v161 = v161 - 1 & v161;
              v132 = ((LZCOUNT(v139 >> 0x20 | v139 << 0x20) as u64) >> 3) as i32;
              v171 = &mut v170[(-v132 as i64 * 0x6b + -0x6b) * 8];
              v139 = (*(&mut v170[(-v132 as i64 * 0x6b + -0x6a) * 8] as *mut u64) ^ (((*(v171 as *mut i64) * 0x517cc1b727220a95) as u64) >> 0x3b | *(v171 as *mut i64) * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
              v152 = (v139 >> 0x39) as u8;
              v130 -= 1;
              loop {
                v139 &= v194 as u64;
                v190 = *((v177 + v139) as *mut u64);
                v144 = ((v190 as u64) >> 8) as u8;
                v156 = ((v190 as u64) >> 0x10) as u8;
                v155 = ((v190 as u64) >> 0x18) as u8;
                v146 = ((v190 as u64) >> 0x20) as u8;
                v185 = ((v190 as u64) >> 0x28) as u8;
                v186 = ((v190 as u64) >> 0x30) as u8;
                v187 = ((v190 as u64) >> 0x38) as u8;
                v154 = CONCAT17(-(v187 == v152),CONCAT16(-(v186 == v152),CONCAT15(-(v185 == v152),CONCAT14(-(v146 == v152),CONCAT13(-(v155 == v152),CONCAT12(-(v156 == v152),CONCAT11(-(v144 == v152),-(v190 as u8 == v152)))))))) & 0x8080808080808080;
                if v154 != 0 {
                  loop {
                    v147 = (v154 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v154 >> 7 & 0xff00ff00ff00ff) << 8;
                    v147 = (v147 & 0xffff0000ffff0000) >> 0x10 | (v147 & 0xffff0000ffff) << 0x10;
                    v145 = v177 + (v139 + ((LZCOUNT(v147 >> 0x20 | v147 << 0x20) as u64) >> 3) & v194 as u64) * -0x30;
                    if *(&mut v170[(-v132 as i64 * 0x6b + -0x6a) * 8] as *mut i64) == *((v145 + -0x28) as *mut i64) && *(v171 as *mut i64) == *((v145 + -0x30) as *mut i64) {
                      v169 = (v145 + -0x20) as *mut i64;
                      /* kuna: unstructured goto to label_1029d2b9c */ panic!("kuna: unstructured goto to label_1029d2b9c");
                    }
                    v154 = v154 - 1 & v154;
                    if !(v154 != 0) {
                      break;
                    }
                  }
                }
                if NEON_umaxv(CONCAT17(-(v187 == 0xff),CONCAT16(-(v186 == 0xff),CONCAT15(-(v185 == 0xff),CONCAT14(-(v146 == 0xff),CONCAT13(-(v155 == 0xff),CONCAT12(-(v156 == 0xff),CONCAT11(-(v144 == 0xff),-(v190 as u8 == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v179 += 8;
                v139 += v179;
              }
              v169 = core::ptr::null_mut__;
// label_1029d2b9c:
              v132 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache11color_index(v196,v171);
              __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache17participant_label(&mut v111,v196,v171);
              v266 = v132;
              if (v169 != core::ptr::null_mut__ && (*(&mut v169[3] as *mut i32) == v132)) {
                v167 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v169,&mut v111) ^ 1;
              }
              else {
                v167 = 1;
              }
              if 0x19 <= v111 {
                v179 = *(CONCAT44(v264,v112) as *mut i64);
                *(CONCAT44(v264,v112) as *mut i64) = v179 + -1;
                LORelease();
                if v179 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v112);
                }
              }
              if !(v167 == 0) {
                break;
              }
            }
            v168 = v113;
            v169 = v114;
          }
        }
      }
    }
  }
// label_1029d2cc4:
  v176 = a0 + 0x1000;
  v172 = v169[2] as *mut *mut u8;
  v170 = (v172 as i64 + v169[3] + 1) as *mut u8;
  v165 = &mut v172[1];
  v178 = *v172;
  v175 = (CONCAT17(-(0 <= (v178 as i64)),CONCAT16(-(b'\0' <= (((v178 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v178 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v178 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v178 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v178 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v178 as u64) >> 8) as u8)),-(b'\0' <= (v178 as u8))))))))) & 0x8080808080808080) as *mut i64;
  v130 = v169[5];
  v193._0_16_ = dat_109652698;
  v194 = dat_1096526a8;
  v195 = dat_1096526b0;
  v229 = SUB167(dat_109652698,9);
  v119 = SUB161(dat_109652698,8);
  v115._1_7_ = SUB167(dat_109652698,1);
  v115._0_1_ = SUB161(dat_109652698,0);
  v232 = ((dat_1096526a8 as u64) >> 0x28) as [u8; 3];
  v231 = ((dat_1096526a8 as u64) >> 8) as i32;
  v230 = dat_1096526a8 as u8;
  v234 = ((dat_1096526b0 as u64) >> 0x28) as [u8; 3];
  v233 = SUB85(dat_1096526b0,0);
  if v130 != 0 {
    /* kuna: unstructured goto to label_1029d41e0 */ panic!("kuna: unstructured goto to label_1029d41e0");
  }
// label_1029d2d00:
  v116 = &mut v115;
  v220 = ((v196 as u64) >> 0x20) as u32;
  v219 = SUB84(v196,0);
  v117 = &mut v116 as *mut *mut *mut *mut u8;
  v263 = ((v172 as u64) >> 8) as [u8; 7];
  v111 = v172 as u8;
  v264 = ((v175 as u64) >> 0x20) as u32;
  v112 = SUB84(v175,0);
  v265 = ((v165 as u64) >> 8) as [u8; 7];
  v126 = v165 as u8;
  v267 = ((v170 as u64) >> 0x20) as u32;
  v266 = v170 as i32;
  __RINvMsi_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_12RawIterRangeTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsd3o7nXBhynO_6thread13ActorLocationEE9fold_implNCINvXsG_NtB8_3mapINtB2y_4IterBV_B1B_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvXsJ_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB4b_4KeysBV_B1B_EB31_4folduNCINvNtNtB37_8adapters3map8map_foldRBV_TBV_NtNtCs8IpwkmZUuEM_11thread_view15cursor_presence17ActorPresentationEuNCNvMs7_B68_NtB68_25RemoteCursorSnapshotCache6updates_0NCINvNvB31_8for_each4callB62_NCINvXs1i_B2y_INtB2y_7HashMapBV_B66_INtNtB39_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB35_7collect6ExtendB62_E6extendINtB5u_3MapB4V_B7d_EE0E0E0E0E0uEB6a_(&mut v111,v130,&mut v117);
  v200 = CONCAT71(v115._1_7_,v115 as u8);
  v201 = CONCAT71(v229,v119);
  v9._1_4_ = v231;
  v9[0] = v230;
  v9._5_3_ = v232;
  v9._8_5_ = v233;
  v9._13_3_ = v234;
  v6._8_8_ = v195 as u64;
  v6._0_8_ = v194 as u64;
  v263 = SUB167(v193._0_16_,1);
  v14 = v263;
  v111 = SUB161(v193._0_16_,0);
  v152 = v111;
  v264 = SUB164(v193._0_16_,0xc);
  v38 = v264;
  v112 = SUB164(v193._0_16_,8);
  v37 = v112;
  v267 = ((v195 as u64) >> 0x20) as u32;
  v266 = v195 as i32;
  v265 = ((v194 as u64) >> 8) as [u8; 7];
  v15 = v265;
  v126 = v194 as u8;
  v144 = v126;
  v268 = v193._0_8_ as *mut *mut *mut *mut u8;
  v269 = v193._8_8_ as *mut *mut *mut *mut u8;
  v271 = v193._0_8_ as *mut *mut *mut *mut u8;
  v272 = v193._8_8_ as *mut *mut *mut *mut u8;
  v274 = v195;
  v273 = v194;
  v117 = v193._0_8_ as *mut *mut *mut *mut u8;
  v202 = v193._8_8_ as *mut *mut *mut *mut u8;
  v203 = v193._0_8_ as *mut *mut *mut *mut u8;
  v204 = v193._8_8_ as *mut *mut *mut *mut u8;
  v206 = v193._0_8_ as *mut *mut *mut *mut u8;
  v207 = v193._8_8_ as *mut *mut *mut *mut u8;
  v121 = v193._0_8_ as *mut *mut *mut *mut u8;
  v209 = v193._8_8_ as *mut *mut *mut *mut u8;
  v124 = v193._0_8_ as *mut *mut *mut *mut u8;
  v211 = v193._8_8_ as *mut *mut *mut *mut u8;
  v123 = v193._0_8_ as *mut *mut *mut *mut u8;
  v213 = v193._8_8_ as *mut *mut *mut *mut u8;
  v165 = v169[5] as *mut *mut u8;
  v205._0_16_ = v6._0_16_;
  v208._0_16_ = v6._0_16_;
  v210._0_16_ = v6._0_16_;
  v212._0_16_ = v6._0_16_;
  v214._0_16_ = v6._0_16_;
  if v165 != core::ptr::null_mut__ {
    v175 = v169[2] as *mut i64;
    v149 = &mut v175[1] as *mut u8;
    v130 = *v175;
    v161 = CONCAT17(-(0 <= v130),CONCAT16(-(b'\0' <= (((v130 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v130 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v130 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v130 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v130 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v130 as u64) >> 8) as u8)),-(b'\0' <= (v130 as u8))))))))) & 0x8080808080808080;
    if v168[5] != 0 {
      v150 = (&mut v115 as u64 | 1) as *mut u64;
      v130 = v168[2];
      v139 = v168[3];
// label_1029d3dd8:
      while v161 == 0 {
        v149 = &mut v170[8];
        v177 = *(v170 as *mut i64);
        v157 = &mut v175[-0x358];
        v161 = CONCAT17(-(0 <= v177),CONCAT16(-(b'\0' <= (((v177 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v177 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v177 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v177 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v177 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v177 as u64) >> 8) as u8)),-(b'\0' <= (v177 as u8))))))))) & 0x8080808080808080;
      }
      v154 = (v161 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v161 >> 7 & 0xff00ff00ff00ff) << 8;
      v154 = (v154 & 0xffff0000ffff0000) >> 0x10 | (v154 & 0xffff0000ffff) << 0x10;
      v132 = ((LZCOUNT(v154 >> 0x20 | v154 << 0x20) as u64) >> 3) as i32;
      v157 = &mut v175[-v132 as i64 * 0x6b + -0x6b];
      v122 = *v157 as *mut *mut u8;
      v215 = v175[-v132 as i64 * 0x6b + -0x6a] as *mut *mut u8;
      if v197 == 0 {
// label_1029d3e38:
        v177 = 0;
        v154 = (v175[-v132 as i64 * 0x6b + -0x6a] ^ (((*v157 * 0x517cc1b727220a95) as u64) >> 0x3b | *v157 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v156 = (v154 >> 0x39) as u8;
        loop {
          v154 &= v139;
          v190 = *((v130 + v154) as *mut u64);
          v155 = ((v190 as u64) >> 8) as u8;
          v146 = ((v190 as u64) >> 0x10) as u8;
          v185 = ((v190 as u64) >> 0x18) as u8;
          v186 = ((v190 as u64) >> 0x20) as u8;
          v187 = ((v190 as u64) >> 0x28) as u8;
          v188 = ((v190 as u64) >> 0x30) as u8;
          v189 = ((v190 as u64) >> 0x38) as u8;
          v147 = CONCAT17(-(v189 == v156),CONCAT16(-(v188 == v156),CONCAT15(-(v187 == v156),CONCAT14(-(v186 == v156),CONCAT13(-(v185 == v156),CONCAT12(-(v146 == v156),CONCAT11(-(v155 == v156),-(v190 as u8 == v156)))))))) & 0x8080808080808080;
          if v147 != 0 {
            break;
          }
// label_1029d2e28:
          if NEON_umaxv(CONCAT17(-(v189 == 0xff),CONCAT16(-(v188 == 0xff),CONCAT15(-(v187 == 0xff),CONCAT14(-(v186 == 0xff),CONCAT13(-(v185 == 0xff),CONCAT12(-(v146 == 0xff),CONCAT11(-(v155 == 0xff),-(v190 as u8 == 0xff)))))))),1) & 1 != 0 {
            /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
          }
          v177 += 8;
          v154 += v177;
        }
// label_1029d2df8:
        v148 = (v147 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v147 >> 7 & 0xff00ff00ff00ff) << 8;
        v148 = (v148 & 0xffff0000ffff0000) >> 0x10 | (v148 & 0xffff0000ffff) << 0x10;
        v179 = v130 + (v154 + ((LZCOUNT(v148 >> 0x20 | v148 << 0x20) as u64) >> 3) & v139) * -0x10;
        if v175[-v132 as i64 * 0x6b + -0x6a] != *((v179 + -8) as *mut i64) || *v157 != *((v179 + -0x10) as *mut i64) {
          /* kuna: unstructured goto to label_1029d2e1c */ panic!("kuna: unstructured goto to label_1029d2e1c");
        }
        if *((v175 as i64 + -v132 as i64 * 0x358 + -0x17) as *mut u8) != 0x2 {
          /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
        }
        if *(&mut v175[-v132 as i64 * 0x6b + -3] as *mut u8) != 0x1 {
          /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
        }
        v156 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x1c) as *mut u8);
        v5 = v156 - 3;
        if v156 <= 2 {
          v5 = 0x2;
        }
        if v5 != b'\0' { // branch-flip
          if v5 == 0x1 {
            v156 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x33) as *mut u8);
            /* kuna: unstructured goto to label_1029d2ea4 */ panic!("kuna: unstructured goto to label_1029d2ea4");
          }
          if v5 == 0x4 {
            v156 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x5b) as *mut u8);
            /* kuna: unstructured goto to label_1029d2ea4 */ panic!("kuna: unstructured goto to label_1029d2ea4");
          }
        }
        else {
          v156 = *((v175 as i64 + -v132 as i64 * 0x358 + -99) as *mut u8);
// label_1029d2ea4:
          if v156 & 1 != 0 {
            /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
          }
        }
        v173 = &mut v175[-v132 as i64 * 0x6b + -100] as *mut [u8; 16];
        v133 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache11color_index(v196,&mut v175[-v132 as i64 * 0x6b + -0x6b]);
        __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache17participant_label(&mut v118,v196,&mut v175[-v132 as i64 * 0x6b + -0x6b]);
        v7 = v265;
        v146 = v126;
        v16 = v225;
        v167 = v224;
        v73 = v223;
        v155 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x1c) as *mut u8);
        v156 = v155 - 3;
        if v155 <= 2 {
          v156 = 2;
        }
        v1 = v156 as u32;
        v126 = SUB161(v193._0_16_,8);
        v156 = v126;
        v265 = SUB167(v193._0_16_,9);
        v25 = v265;
        v223 = SUB81(v195,0);
        v108 = v223;
        v225 = ((v195 as u64) >> 0x28) as [u8; 3];
        v18 = v225;
        v224 = ((v195 as u64) >> 8) as u32;
        v109 = v224;
        v223 = v73;
        v224 = v167;
        v225 = v16;
        if 2 < v1 {
          if (3 <= v1 - 5 && (v1 != 3)) {
            __RNvMs3_NtCsjU9zNRQX3kr_7editor68positionNtB5_17DocumentSelection21from_cursor_selection(&mut v111,&mut v175[-v132 as i64 * 0x6b + -0x53]);
            if v288 == 0xff {
              /* kuna: unstructured goto to label_1029d315c */ panic!("kuna: unstructured goto to label_1029d315c");
            }
            memcpy(&mut v115,&mut v111,0x238);
            v177 = 0;
            v162 = *(*v173 as *mut *mut *mut *mut u8);
            v148 = v162 as i64 * 0x517cc1b727220a95;
            v155 = (v148 >> 0x39) as u8;
            v147 = v148 & v213 as u64;
            v181._0_8_ = *((v123 as i64 + v147) as *mut u64);
            v181._8_8_ = 0;
            v154 = CONCAT17(-((v181._0_8_ >> 0x38) as u8 == v155),CONCAT16(-((v181._0_8_ >> 0x30) as u8 == v155),CONCAT15(-((v181._0_8_ >> 0x28) as u8 == v155),CONCAT14(-((v181._0_8_ >> 0x20) as u8 == v155),CONCAT13(-((v181._0_8_ >> 0x18) as u8 == v155),CONCAT12(-((v181._0_8_ >> 0x10) as u8 == v155),CONCAT11(-((v181._0_8_ >> 8) as u8 == v155),-(v181._0_8_ as u8 == v155)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1029d30ec */ panic!("kuna: unstructured goto to label_1029d30ec");
          }
          if v118 <= 0x18 {
            /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
          }
// label_1029d316c:
          v177 = *v217;
          *v217 = v177 + -1;
          LORelease();
          if v177 != 1 {
            /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
          }
          DataMemoryBarrier(2,1);
          v149 = &mut v118;
          /* kuna: unstructured goto to label_1029d3188 */ panic!("kuna: unstructured goto to label_1029d3188");
        }
        if v1 == 0 {
          __RNvMs3_NtCsjU9zNRQX3kr_7editor68positionNtB5_17DocumentSelection21from_cursor_selection(&mut v111,&mut v175[-v132 as i64 * 0x6b + -0x54]);
          if v288 != 0xff {
            memcpy(&mut v115,&mut v111,0x238);
            v264 = ((v217 as u64) >> 0x20) as u32;
            v112 = SUB84(v217,0);
            v265 = ((v218 as u64) >> 8) as [u8; 7];
            v126 = v218 as u8;
            v136 = &mut v117;
            /* kuna: unstructured goto to label_1029d35dc */ panic!("kuna: unstructured goto to label_1029d35dc");
          }
// label_1029d315c:
          if 0x19 <= v118 {
            /* kuna: unstructured goto to label_1029d316c */ panic!("kuna: unstructured goto to label_1029d316c");
          }
          /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
        }
        if v1 != 1 {
          __RNvMs0_Cs88Z6P1B9tES_9diff_viewNtB5_17DiffViewSelection21from_cursor_selection(&mut v111,&mut v175[-v132 as i64 * 0x6b + -0x5f]);
          if v287 == 0xff {
            /* kuna: unstructured goto to label_1029d315c */ panic!("kuna: unstructured goto to label_1029d315c");
          }
          memcpy(&mut v116,&mut v111,0x1e8);
          v155 = (*v173)[0];
          if 3 <= v155 {
            if v155 != 3 { // branch-flip
              if v155 != 4 { // branch-flip
                (**(v175[-v132 as i64 * 0x6b + -99] as *mut *mut *const ()))(&mut v119,&mut v175[-v132 as i64 * 0x6b + -0x60],v175[-v132 as i64 * 0x6b + -0x62],v175[-v132 as i64 * 0x6b + -0x61]);
              }
              else {
                __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8IpwkmZUuEM_11thread_view(&mut v119,&mut v175[-v132 as i64 * 0x6b + -99]);
              }
            }
            else {
              v190 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x30b) as *mut u64);
              v180 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x303) as *mut u64);
              v233 = ((v190 as u64) >> 0x18) as [u8; 5];
              v232 = v190 as [u8; 3];
              v129 = ((v180 as u64) >> 0x18) as [u8; 5];
              v234 = v180 as [u8; 3];
              v190 = *((v175 as i64 + -v132 as i64 * 0x358 + -799) as *mut u64);
              v180 = *((v175 as i64 + -v132 as i64 * 0x358 + -0x317) as *mut u64);
              *(&mut v150[2] as *mut u32) = *((v175 as i64 + -v132 as i64 * 0x358 + -0x30f) as *mut u32);
              *v150 = v190;
              v150[1] = v180;
            }
          }
          v137 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread17DiffCursorContextECs8IpwkmZUuEM_11thread_view(&mut v123,&mut v115) as *mut ();
          v155 = v115 as u8;
          v21 = v211;
          v135 = v124;
          v177 = 0;
          v146 = ((v137 as u64) >> 0x39) as u8;
          v162 = CONCAT35(v234,v233) as *mut *mut *mut u8;
          v192 = CONCAT35(v232,CONCAT41(v231,v230)) as *mut ();
          v145 = CONCAT53(v129,v234);
          v179 = CONCAT53(v233,v232);
          v147 = v137 as u64 & v211 as u64;
          v190 = *((v124 as i64 + v147) as *mut u64);
          v154 = CONCAT17(-(((v190 as u64) >> 0x38) as u8 == v146),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == v146),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == v146),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == v146),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == v146),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == v146),CONCAT11(-(((v190 as u64) >> 8) as u8 == v146),-(v190 as u8 == v146)))))))) & 0x8080808080808080;
          if v154 == 0 {
            /* kuna: unstructured goto to label_1029d37d0 */ panic!("kuna: unstructured goto to label_1029d37d0");
          }
          /* kuna: unstructured goto to label_1029d36b0 */ panic!("kuna: unstructured goto to label_1029d36b0");
        }
        __RNvMs3_NtCsjU9zNRQX3kr_7editor68positionNtB5_17DocumentSelection21from_cursor_selection(&mut v175[-v132 as i64 * 0x6b + -0x4e]);
        if v288 == 0xff {
          /* kuna: unstructured goto to label_1029d315c */ panic!("kuna: unstructured goto to label_1029d315c");
        }
        memcpy(&mut v115,&mut v111,0x238);
        v21 = v209;
        v135 = v121;
        v181._0_16_ = *v173;
        v190 = *(*(&mut v175[-v132 as i64 * 0x6b + -0x62] as *mut [u8; 12]) as *mut u64);
        v179 = v175[-v132 as i64 * 0x6b + -0x61];
        v12 = *(&mut v175[-v132 as i64 * 0x6b + -0x62] as *mut [u8; 12]);
        v265 = ((v190 as u64) >> 8) as [u8; 7];
        v126 = v190 as u8;
        v267 = ((v179 as u64) >> 0x20) as u32;
        v266 = v179 as i32;
        v264 = SUB164(v181._0_16_,0xc);
        v112 = SUB164(v181._0_16_,8);
        v263 = SUB167(v181._0_16_,1);
        v111 = SUB161(v181._0_16_,0);
        v173 = &mut v175[-v132 as i64 * 0x6b + -0x60] as *mut [u8; 16];
        v177 = **(*v173 as *mut *mut i64);
        **(*v173 as *mut *mut i64) = v177 + 1;
        if v177 <= -1 {
          v110 = SoftwareBreakpoint(1,0x1029d4228) as *mut *const ();
          return (*v110)();
        }
        v162 = *(*v173 as *mut *mut *mut *mut u8);
        v163 = v175[-v132 as i64 * 0x6b + -0x5f] as *mut *mut *mut u8;
        v182._0_16_ = *v173;
        v138 = SUB168(v181._0_16_,0);
        v10._12_4_ = v267;
        v10._0_12_ = v12;
        v225 = ((v179 as u64) >> 0x28) as [u8; 3];
        v224 = SUB164(v10._0_16_,9);
        v223 = SUB121(v12,8);
        v222 = SUB127(v12,1);
        v221 = SUB121(v12,0);
        v155 = v221;
        v219._0_1_ = SUB161(v181._0_16_,8);
        v156 = v219 as u8;
        v147 = SUB168(v181._0_16_,8) & 0xff ^ (((v138 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v138 as i64 * 0x2f9836e4e44152a0);
        v7 = SUB167(v181._0_16_,9);
        v154 = SUB128(v12,1);
        if v219 as u8 != 1 { // branch-flip
          v147 = (v147 * 0x517cc1b727220a95 >> 0x3b | v147 * 0x2f9836e4e44152a0) ^ 0x14;
          v147 = CONCAT17(v221,v7) ^ (v147 * 0x517cc1b727220a95 >> 0x3b | v147 * 0x2f9836e4e44152a0);
          v148 = v154 ^ (v147 * 0x517cc1b727220a95 >> 0x3b | v147 * 0x2f9836e4e44152a0);
          v147 = v224 as u64;
        }
        else {
          v148 = CONCAT17(v221,v7) ^ (v147 * 0x517cc1b727220a95 >> 0x3b | v147 * 0x2f9836e4e44152a0);
          v147 = v154;
        }
        v147 ^= v148 * 0x517cc1b727220a95 >> 0x3b | v148 * 0x2f9836e4e44152a0;
        v2 = &mut v162[2];
        while  {
          v148 = v147 * 0x517cc1b727220a95;
          (0x8 as *mut *mut *mut u8) <= v153
        } {
          v151 = &mut v2[1];
          v147 = *v2 as u64 ^ (v148 >> 0x3b | v147 * 0x2f9836e4e44152a0);
          v153 = &mut v153[-1];
        }
        if (0x4 as *mut *mut *mut u8) <= v153 {
          v151 = (v2 as i64 + 4) as *mut *mut *mut u8;
          v148 = (*(v2 as *mut u32) as u64 ^ (v148 >> 0x3b | v147 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v153 = (v153 as i64 - 4) as *mut *mut *mut u8;
        }
        while v153 != core::ptr::null_mut__ {
          v151 = (v2 as i64 + 1) as *mut *mut *mut u8;
          v148 = (*(v2 as *mut u8) as u64 ^ (v148 >> 0x3b | v148 << 5)) * 0x517cc1b727220a95;
          v153 = (v153 as i64 - 1) as *mut *mut *mut u8;
        }
        v147 = ((v148 >> 0x3b | v148 << 5) ^ 0xff) * 0x517cc1b727220a95;
        v146 = (v147 >> 0x39) as u8;
        v177 = CONCAT17(v221,v7);
        if v219 as u8 & 1 == 0 {
          v177 = 0;
          v174 = v147 & v209 as u64;
          v190 = *((v121 as i64 + v174) as *mut u64);
          v148 = CONCAT17(-(((v190 as u64) >> 0x38) as u8 == v146),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == v146),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == v146),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == v146),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == v146),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == v146),CONCAT11(-(((v190 as u64) >> 8) as u8 == v146),-(v190 as u8 == v146))))))));
          loop {
            v148 &= 0x8080808080808080;
            while v148 != 0 {
              v4 = (v148 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v148 >> 7 & 0xff00ff00ff00ff) << 8;
              v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
              v160 = &mut v135[(v174 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v21 as u64) * -0x12];
              if ((v160[-0x12] as *mut *mut *mut *mut u8 == v138 && (*(&mut v160[-0x11] as *mut u8) & 1 == 0)) && (v219._1_3_ = ((v219 as u32) >> 8) as [u8; 3], v7 = CONCAT43(v220,v219._1_3_), (*((v160 as i64 + -0x87) as *mut i64) == CONCAT17(v221,v7) && *((v160 as i64 + -0x7f) as *mut i64) == CONCAT17(v223,v222)) && *((v160 as i64 + -0x77) as *mut u32) == v224)) {
                v2 = v160[-0xe];
                if v2 != v162 && v160[-0xd] == v163 { // branch-flip
                  if memcmp(&mut v2[2],&mut v162[2],v163 as u64) != 0 {
                    /* kuna: unstructured goto to label_1029d3448 */ panic!("kuna: unstructured goto to label_1029d3448");
                  }
                }
                else if v2 != v162 || v160[-0xd] != v163 {
                  /* kuna: unstructured goto to label_1029d3448 */ panic!("kuna: unstructured goto to label_1029d3448");
                }
                /* kuna: unstructured goto to label_1029d348c */ panic!("kuna: unstructured goto to label_1029d348c");
              }
// label_1029d3448:
              v148 = v148 - 1 & v148;
            }
            if NEON_umaxv(CONCAT17(-(((v190 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v190 as u64) >> 8) as u8 == 0xff),-(v190 as u8 == 0xff)))))))),1) & 1 != 0 {
              /* kuna: unstructured goto to label_1029d34b4 */ panic!("kuna: unstructured goto to label_1029d34b4");
            }
            v177 += 8;
            v174 = v174 + v177 & v21 as u64;
            v190 = *((v135 as i64 + v174) as *mut u64);
            v148 = CONCAT17(-(((v190 as u64) >> 0x38) as u8 == v146),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == v146),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == v146),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == v146),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == v146),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == v146),CONCAT11(-(((v190 as u64) >> 8) as u8 == v146),-(v190 as u8 == v146))))))));
          }
        }
        v179 = 0;
        v174 = v147 & v209 as u64;
        v190 = *((v121 as i64 + v174) as *mut u64);
        v148 = CONCAT17(-(((v190 as u64) >> 0x38) as u8 == v146),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == v146),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == v146),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == v146),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == v146),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == v146),CONCAT11(-(((v190 as u64) >> 8) as u8 == v146),-(v190 as u8 == v146)))))))) & 0x8080808080808080;
        loop {
          if v148 == 0 {
            if NEON_umaxv(CONCAT17(-(((v190 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v190 as u64) >> 8) as u8 == 0xff),-(v190 as u8 == 0xff)))))))),1) & 1 == 0 {
              v179 += 8;
              v174 = v174 + v179 & v21 as u64;
              v190 = *((v135 as i64 + v174) as *mut u64);
              v148 = CONCAT17(-(((v190 as u64) >> 0x38) as u8 == v146),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == v146),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == v146),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == v146),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == v146),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == v146),CONCAT11(-(((v190 as u64) >> 8) as u8 == v146),-(v190 as u8 == v146)))))))) & 0x8080808080808080;
              continue;
            }
            /* kuna: unstructured goto to label_1029d34b4 */ panic!("kuna: unstructured goto to label_1029d34b4");
          }
          v4 = (v148 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v148 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v160 = &mut v135[(v174 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v21 as u64) * -0x12];
          if ((v160[-0x12] as *mut *mut *mut *mut u8 == v138 && (*(&mut v160[-0x11] as *mut u8) != 0)) && (*((v160 as i64 + -0x7f) as *mut u64) == v154 && *((v160 as i64 + -0x87) as *mut i64) == v177)) {
            v2 = v160[-0xe];
            if v2 == v162 || v160[-0xd] != v163 {
              if !(v2 != v162 || v160[-0xd] != v163) {
                /* kuna: unstructured goto to label_1029d348c */ panic!("kuna: unstructured goto to label_1029d348c");
              }
              /* kuna: unstructured goto to label_1029d3314 */ panic!("kuna: unstructured goto to label_1029d3314");
            }
            if memcmp(&mut v2[2],&mut v162[2],v163 as u64) != 0 {
              /* kuna: unstructured goto to label_1029d3314 */ panic!("kuna: unstructured goto to label_1029d3314");
            }
// label_1029d348c:
            v131 = *v162;
            *v162 = (v131 as i64 + -1) as *mut *mut u8;
            LORelease();
            if v131 == 0x1 as *mut *mut u8 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v120);
            }
            /* kuna: unstructured goto to label_1029d3540 */ panic!("kuna: unstructured goto to label_1029d3540");
          }
// label_1029d3314:
          v148 = v148 - 1 & v148;
        }
      }
      if v215 != v198 || v122 != v199 {
        /* kuna: unstructured goto to label_1029d3e38 */ panic!("kuna: unstructured goto to label_1029d3e38");
      }
      /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
    }
    while v161 == 0 {
      v149 = &mut v170[8];
      v130 = *(v170 as *mut i64);
      v161 = CONCAT17(-(0 <= v130),CONCAT16(-(b'\0' <= (((v130 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v130 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v130 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v130 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v130 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v130 as u64) >> 8) as u8)),-(b'\0' <= (v130 as u8))))))))) & 0x8080808080808080;
    }
  }
  /* kuna: unstructured goto to label_1029d3e90 */ panic!("kuna: unstructured goto to label_1029d3e90");
// label_1029d2e1c:
  v147 = v147 - 1 & v147;
  if v147 == 0 {
    /* kuna: unstructured goto to label_1029d2e28 */ panic!("kuna: unstructured goto to label_1029d2e28");
  }
  /* kuna: unstructured goto to label_1029d2df8 */ panic!("kuna: unstructured goto to label_1029d2df8");
// label_1029d30ec:
  if v154 == 0 {
    if NEON_umaxv(CONCAT17(-(SUB161(v182._0_16_,7) == 0xff),CONCAT16(-(SUB161(v182._0_16_,6) == 0xff),CONCAT15(-(SUB161(v182._0_16_,5) == 0xff),CONCAT14(-(SUB161(v182._0_16_,4) == 0xff),CONCAT13(-(SUB161(v182._0_16_,3) == 0xff),CONCAT12(-(SUB161(v182._0_16_,2) == 0xff),CONCAT11(-(SUB161(v182._0_16_,1) == 0xff),-(SUB161(v182._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v177 += 8;
      v147 = v147 + v177 & v213 as u64;
      v182._0_8_ = *((v123 as i64 + v147) as *mut u64);
      v182._8_8_ = 0;
      v154 = CONCAT17(-((v182._0_8_ >> 0x38) as u8 == v155),CONCAT16(-((v182._0_8_ >> 0x30) as u8 == v155),CONCAT15(-((v182._0_8_ >> 0x28) as u8 == v155),CONCAT14(-((v182._0_8_ >> 0x20) as u8 == v155),CONCAT13(-((v182._0_8_ >> 0x18) as u8 == v155),CONCAT12(-((v182._0_8_ >> 0x10) as u8 == v155),CONCAT11(-((v182._0_8_ >> 8) as u8 == v155),-(v182._0_8_ as u8 == v155)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1029d30ec */ panic!("kuna: unstructured goto to label_1029d30ec");
    }
    if v214._0_8_ == 0 {
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1B_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1G_(&mut v123,1,&mut v122,1);
    }
    v191._8_8_ = v195 as u64;
    v191._0_8_ = v194 as u64;
    v120._0_16_ = v193._0_16_;
    v227._0_16_ = v193._0_16_;
    v226._0_8_ = v194 as u64;
    v226._8_8_ = v195 as u64;
    v269 = v193._0_8_ as *mut *mut *mut *mut u8;
    v270._8_8_ = v194 as u64;
    v270._0_8_ = v193._8_8_;
    v271 = v195;
    v263 = ((v162 as u64) >> 8) as [u8; 7];
    v111 = v162 as u8;
    v264 = SUB164(v193._0_16_,4);
    v112 = SUB164(v193._0_16_,0);
    v267 = ((v194 as u64) >> 0x20) as u32;
    v266 = v194 as i32;
    v116 = v193._0_8_ as *mut *mut *mut *mut u8;
    v219 = v37;
    v220 = v38;
    v221 = v144;
    v222 = v15;
    v223 = v108;
    v224 = v109;
    v225 = v18;
    v135 = __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionEEE14insert_no_growB1F_(&mut v123,v148,&mut v111) as *mut *mut *mut *mut u8;
// label_1029d35c4:
    v136 = &mut v135[-0xc] as *mut *mut *mut *mut *mut u8;
    v264 = ((v217 as u64) >> 0x20) as u32;
    v112 = SUB84(v217,0);
    v265 = ((v218 as u64) >> 8) as [u8; 7];
    v126 = v218 as u8;
// label_1029d35dc:
    __RNvMs6_NtCs8IpwkmZUuEM_11thread_view15cursor_presenceINtB5_16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionE6insertB7_(v136,&mut v122,&mut v115,v133,&mut v111);
    /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
  }
  v174 = (v154 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v154 >> 7 & 0xff00ff00ff00ff) << 8;
  v174 = (v174 & 0xffff0000ffff0000) >> 0x10 | (v174 & 0xffff0000ffff) << 0x10;
  v135 = &mut v123[(v147 + ((LZCOUNT(v174 >> 0x20 | v174 << 0x20) as u64) >> 3) & v213 as u64) * -0xd];
  if v135[-0xd] == v162 {
    /* kuna: unstructured goto to label_1029d35c4 */ panic!("kuna: unstructured goto to label_1029d35c4");
  }
  v154 = v154 - 1 & v154;
  /* kuna: unstructured goto to label_1029d30ec */ panic!("kuna: unstructured goto to label_1029d30ec");
// label_1029d36b0:
  v148 = (v154 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v154 >> 7 & 0xff00ff00ff00ff) << 8;
  v148 = (v148 & 0xffff0000ffff0000) >> 0x10 | (v148 & 0xffff0000ffff) << 0x10;
  v138 = &mut v135[(v147 + ((LZCOUNT(v148 >> 0x20 | v148 << 0x20) as u64) >> 3) & v21 as u64) * -0x11];
  if *(&mut v138[-0x11] as *mut u8) == v155 {
    if v155 != 5 { // branch-flip
      if v155 != 4 { // branch-flip
        if (v155 != 3 || ((*((v138 as i64 + -0x6b) as *mut i64) == v145 && *((v138 as i64 + -0x73) as *mut i64) == v179 && ((*((v138 as i64 + -0x87) as *mut i64) == CONCAT17(v119,v115._1_7_) && *((v138 as i64 + -0x7f) as *mut i64) == CONCAT17(v230,v229)) && *((v138 as i64 + -0x77) as *mut i32) == v231)))) {
          /* kuna: unstructured goto to label_1029d38ec */ panic!("kuna: unstructured goto to label_1029d38ec");
        }
      }
      else if (v138[-0xe] == v162 && (v163 = v138[-0xf], __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8IpwkmZUuEM_11thread_view(v163,v192,v162) != 0)) {
        v192 = SUB168(__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v119),8);
        if CONCAT71(v229,v119) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v232,CONCAT41(v231,v230)),CONCAT71(v229,v119) * 0xa0,8);
          v192 = v140;
        }
        /* kuna: unstructured goto to label_1029d38ec */ panic!("kuna: unstructured goto to label_1029d38ec");
      }
    }
    else if (v138[-0xe] == v162 && (v163 = v138[-0xf], memcmp(v163,v192,v162 as u64) == 0)) {
      /* kuna: unstructured goto to label_1029d38d4 */ panic!("kuna: unstructured goto to label_1029d38d4");
    }
  }
  v154 = v154 - 1 & v154;
  if v154 == 0 {
// label_1029d37d0:
    loop {
      if NEON_umaxv(CONCAT17(-(((v190 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v190 as u64) >> 8) as u8 == 0xff),-(v190 as u8 == 0xff)))))))),1) & 1 != 0 {
        if v212._0_8_ != 0 { // branch-flip
          v138 = CONCAT71(v229,v119) as *mut *mut *mut *mut u8;
        }
        else {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCsd3o7nXBhynO_6thread17DiffCursorContextINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtCs88Z6P1B9tES_9diff_view17DiffViewSelectionEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1w_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1B_(&mut v124,1,&mut v123,1);
          v192 = CONCAT35(v232,CONCAT41(v231,v230)) as *mut ();
          v138 = CONCAT71(v229,v119) as *mut *mut *mut *mut u8;
        }
        if v155 != 0xff {
          *((&mut v111 as u64 | 1) as *mut u32) = *(v150 as *mut u32);
          *((((&mut v111 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32) = *((v150 as i64 + 3) as *mut u32);
          v135 = CONCAT35(v62,v19) as *mut *mut *mut *mut u8;
          v267 = (CONCAT35(v20,v17) >> 0x20) as u32;
          v266 = v17 as i32;
          v232 = ((v194 as u64) >> 0x28) as [u8; 3];
          v231 = ((v194 as u64) >> 8) as i32;
          v233 = SUB85(v195,0);
          v235 = SUB163(v193._0_16_,5);
          v129 = SUB165(v193._0_16_,0);
          v236 = v193._8_8_ as *mut *mut *mut *mut u8;
          v237 = v194;
          v238 = v195;
          v239 = v193._0_8_ as *mut *mut *mut *mut u8;
          v242 = v194;
          v243 = v195;
          v264 = ((v138 as u64) >> 0x20) as u32;
          v112 = SUB84(v138,0);
          v265 = ((v192 as u64) >> 8) as [u8; 7];
          v126 = v192 as u8;
          v271 = v195;
          v269 = v193._0_8_ as *mut *mut *mut *mut u8;
          v270._8_8_ = v194 as u64;
          v270._0_8_ = v193._8_8_;
          v279 = v195;
          v278 = v194;
          v275 = v195;
          v274 = v194;
          v273 = v193._8_8_ as *mut *mut *mut *mut u8;
          v272 = v193._0_8_ as *mut *mut *mut *mut u8;
          v138 = __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCsd3o7nXBhynO_6thread17DiffCursorContextINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtCs88Z6P1B9tES_9diff_view17DiffViewSelectionEEE14insert_no_growB1A_(&mut v124,v137,&mut v111) as *mut *mut *mut *mut u8;
          v192 = v137;
        }
        /* kuna: unstructured goto to label_1029d38ec */ panic!("kuna: unstructured goto to label_1029d38ec");
      }
      v177 += 8;
      v147 = v147 + v177 & v21 as u64;
      v190 = *((v135 as i64 + v147) as *mut u64);
      v154 = CONCAT17(-(((v190 as u64) >> 0x38) as u8 == v146),CONCAT16(-(((v190 as u64) >> 0x30) as u8 == v146),CONCAT15(-(((v190 as u64) >> 0x28) as u8 == v146),CONCAT14(-(((v190 as u64) >> 0x20) as u8 == v146),CONCAT13(-(((v190 as u64) >> 0x18) as u8 == v146),CONCAT12(-(((v190 as u64) >> 0x10) as u8 == v146),CONCAT11(-(((v190 as u64) >> 8) as u8 == v146),-(v190 as u8 == v146)))))))) & 0x8080808080808080;
      if !(v154 == 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1029d36b0 */ panic!("kuna: unstructured goto to label_1029d36b0");
// label_1029d38d4:
  (**((CONCAT71(v229,v119) + 0x20) as *mut *mut *const ()))(CONCAT35(v235,v129));
  v192 = v141;
// label_1029d38ec:
  v72 = v215;
  v131 = v122;
  v228 = v218;
  if v138[-10] == core::ptr::null_mut__ {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCs88Z6P1B9tES_9diff_view17DiffViewSelectionEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1w_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs8IpwkmZUuEM_11thread_view(&mut v138[-0xc],1,&mut v138[-8],1);
    v192 = v142;
  }
  v61 = 0;
  v177 = 0;
  v147 = (v72 as u64 ^ (((v131 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v131 as i64 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v162 = v138[-0xc];
  v163 = v138[-0xb];
  v156 = (v147 >> 0x38) as u8;
  v155 = v156 >> 1;
  v147 &= v163 as u64;
  v183._0_8_ = *((v162 as i64 + v147) as *mut u64);
  v183._8_8_ = 0;
  v154 = CONCAT17(-((v183._0_8_ >> 0x38) as u8 == v155),CONCAT16(-((v183._0_8_ >> 0x30) as u8 == v155),CONCAT15(-((v183._0_8_ >> 0x28) as u8 == v155),CONCAT14(-((v183._0_8_ >> 0x20) as u8 == v155),CONCAT13(-((v183._0_8_ >> 0x18) as u8 == v155),CONCAT12(-((v183._0_8_ >> 0x10) as u8 == v155),CONCAT11(-((v183._0_8_ >> 8) as u8 == v155),-(v183._0_8_ as u8 == v155)))))))) & 0x8080808080808080;
  loop {
    if v154 == 0 {
      loop {
        if v61 {
// label_1029d39b0:
          if NEON_umaxv(CONCAT17(-(SUB161(v184._0_16_,7) == 0xff),CONCAT16(-(SUB161(v184._0_16_,6) == 0xff),CONCAT15(-(SUB161(v184._0_16_,5) == 0xff),CONCAT14(-(SUB161(v184._0_16_,4) == 0xff),CONCAT13(-(SUB161(v184._0_16_,3) == 0xff),CONCAT12(-(SUB161(v184._0_16_,2) == 0xff),CONCAT11(-(SUB161(v184._0_16_,1) == 0xff),-(SUB161(v184._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
            v154 = *((v162 as i64 + v192 as i64) as *mut u8) as u64;
            if b'\0' <= *((v162 as i64 + v192 as i64) as *mut u8) {
              v131 = *v162;
              v154 = CONCAT17(-((v131 as i64) < 0),CONCAT16(-((((v131 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v131 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v131 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v131 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v131 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v131 as u64) >> 8) as u8) < b'\0'),-((v131 as u8) < b'\0'))))))));
              v154 = (v154 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v154 & 0x5555555555555555) << 1;
              v154 = (v154 & 0xcccccccccccccccc) >> 2 | (v154 & 0x3333333333333333) << 2;
              v154 = (v154 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v154 & 0xf0f0f0f0f0f0f0f) << 4;
              v154 = (v154 & 0xff00ff00ff00ff00) >> 8 | (v154 & 0xff00ff00ff00ff) << 8;
              v154 = (v154 & 0xffff0000ffff0000) >> 0x10 | (v154 & 0xffff0000ffff) << 0x10;
              v192 = ((LZCOUNT(v154 >> 0x20 | v154 << 0x20) as u64) >> 3) as *mut ();
              v154 = *((v162 as i64 + v192 as i64) as *mut u8) as u64;
            }
            v263 = ((v122 as u64) >> 8) as [u8; 7];
            v111 = v122 as u8;
            v264 = ((v215 as u64) >> 0x20) as u32;
            v112 = SUB84(v215,0);
            memcpy(&mut v126,&mut v116,0x1e8);
            v156 >>= 1;
            *((v162 as i64 + v192 as i64) as *mut u8) = v156;
            *((v162 as i64 + (v163 as u64 & v192 as i64 - 8) + 8) as *mut u8) = v156;
            v181._0_16_ = *(&mut v138[-10] as *mut [u8; 16]);
            v138[-10] = (SUB168(v181._0_16_,0) - (v154 & 1)) as *mut *mut *mut u8;
            v138[-9] = (SUB168(v181._0_16_,8) + 1) as *mut *mut *mut u8;
            memcpy(&mut v162[v192 as i64 * -0x3f + -0x3f],&mut v111,0x1f8);
            /* kuna: unstructured goto to label_1029d3c38 */ panic!("kuna: unstructured goto to label_1029d3c38");
          }
          v61 = 1;
        }
        else {
          v154 = CONCAT17(-(SUB161(v184._0_16_,7) < b'\0'),CONCAT16(-(SUB161(v184._0_16_,6) < b'\0'),CONCAT15(-(SUB161(v184._0_16_,5) < b'\0'),CONCAT14(-(SUB161(v184._0_16_,4) < b'\0'),CONCAT13(-(SUB161(v184._0_16_,3) < b'\0'),CONCAT12(-(SUB161(v184._0_16_,2) < b'\0'),CONCAT11(-(SUB161(v184._0_16_,1) < b'\0'),-(SUB161(v184._0_16_,0) < b'\0'))))))));
          v61 = 0;
          if v154 != 0 {
            v154 = (v154 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v154 & 0x5555555555555555) << 1;
            v154 = (v154 & 0xcccccccccccccccc) >> 2 | (v154 & 0x3333333333333333) << 2;
            v154 = (v154 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v154 & 0xf0f0f0f0f0f0f0f) << 4;
            v154 = (v154 & 0xff00ff00ff00ff00) >> 8 | (v154 & 0xff00ff00ff00ff) << 8;
            v154 = (v154 & 0xffff0000ffff0000) >> 0x10 | (v154 & 0xffff0000ffff) << 0x10;
            v192 = (v147 + ((LZCOUNT(v154 >> 0x20 | v154 << 0x20) as u64) >> 3) & v163 as u64) as *mut ();
            /* kuna: unstructured goto to label_1029d39b0 */ panic!("kuna: unstructured goto to label_1029d39b0");
          }
        }
        v177 += 8;
        v147 = v177 + v147 & v163 as u64;
        v184._0_8_ = *((v162 as i64 + v147) as *mut u64);
        v184._8_8_ = 0;
        v154 = CONCAT17(-((v184._0_8_ >> 0x38) as u8 == v155),CONCAT16(-((v184._0_8_ >> 0x30) as u8 == v155),CONCAT15(-((v184._0_8_ >> 0x28) as u8 == v155),CONCAT14(-((v184._0_8_ >> 0x20) as u8 == v155),CONCAT13(-((v184._0_8_ >> 0x18) as u8 == v155),CONCAT12(-((v184._0_8_ >> 0x10) as u8 == v155),CONCAT11(-((v184._0_8_ >> 8) as u8 == v155),-(v184._0_8_ as u8 == v155)))))))) & 0x8080808080808080;
        if !(v154 == 0) {
          break;
        }
      }
    }
    v148 = (v154 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v154 >> 7 & 0xff00ff00ff00ff) << 8;
    v148 = (v148 & 0xffff0000ffff0000) >> 0x10 | (v148 & 0xffff0000ffff) << 0x10;
    v148 = v147 + ((LZCOUNT(v148 >> 0x20 | v148 << 0x20) as u64) >> 3) & v163 as u64;
    if v72 == v162[v148 * -0x3f + -0x3e] && v131 == v162[v148 * -0x3f + -0x3f] {
      /* kuna: unstructured goto to label_1029d39f0 */ panic!("kuna: unstructured goto to label_1029d39f0");
    }
    v154 = v154 - 1 & v154;
  }
// label_1029d39f0:
  memcpy(&mut v115,&mut v162[v148 * -0x3f + -0x3d],0x1e8);
  memcpy(&mut v162[v148 * -0x3f + -0x3d],&mut v116,0x1e8);
  if (v262 != 0xff && (v262 <= 1)) {
    if v240 != 2 {
      v177 = *v125[0];
      *v125[0] = v177 + -1;
      LORelease();
      if v177 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v125);
      }
    }
    if (v115 as u8 == 1 && ((0x2 as *mut *mut *mut *mut u8) <= v236)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v229,v119),(v236 as i64) << 5,8);
    }
    v154 = v244 as u64 - 2;
    if v244 <= 2 {
      v154 = 0;
    }
    if 2 <= v154 {
      if v154 != 2 { // branch-flip
        (**((CONCAT71(v246,v245) + 0x20) as *mut *mut *const ()))(v249,v247,v248);
      }
      else if (v245 != b'\0' && (2 <= v250)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v247,v250 << 5,8);
      }
    }
    if v254 != 0x2 {
      v177 = *v127[0];
      *v127[0] = v177 + -1;
      LORelease();
      if v177 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v127);
      }
    }
    if (v251 == 0x1 && (2 <= v253)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v252,v253 << 5,8);
    }
    v154 = v255 as u64 - 2;
    if v255 <= 2 {
      v154 = 0;
    }
    if 2 <= v154 {
      if v154 != 2 { // branch-flip
        (**((CONCAT71(v257,v256) + 0x20) as *mut *mut *const ()))(v260,v258,v259);
      }
      else if (v256 != b'\0' && (2 <= v261)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v258,v261 << 5,8);
      }
    }
  }
// label_1029d3c38:
  v264 = ((v215 as u64) >> 0x20) as u32;
  v112 = SUB84(v215,0);
  v263 = ((v122 as u64) >> 8) as [u8; 7];
  v111 = v122 as u8;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidmINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v138[-8],&mut v111,v133);
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v111,&mut v138[-4],&mut v122,v128);
  if v111 != 0xff {
    if 0x19 <= v111 {
      v177 = *(CONCAT44(v264,v112) as *mut i64);
      *(CONCAT44(v264,v112) as *mut i64) = v177 + -1;
      LORelease();
      if v177 == 1 {
        DataMemoryBarrier(2,1);
        v149 = &mut v111;
// label_1029d3188:
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v149[8]);
      }
    }
  }
// label_1029d3e24:
  v161 = v161 - 1 & v161;
  v166 = (v166 as i64 + -1) as *mut *mut u8;
  if v166 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1029d3e34 */ panic!("kuna: unstructured goto to label_1029d3e34");
  }
  /* kuna: unstructured goto to label_1029d3dd8 */ panic!("kuna: unstructured goto to label_1029d3dd8");
// label_1029d34b4:
  if v210._0_8_ != 0 { // branch-flip
    v160 = (v155 as u64 | v154 << 8) as *mut *mut *mut *mut u8;
    v190 = CONCAT35(v225,CONCAT41(v224,v223));
  }
  else {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCse3SEa0eTeop_9selection7DiffKeyINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1o_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1t_(&mut v121,1,&mut v124,1);
    v160 = CONCAT71(v222,v221) as *mut *mut *mut *mut u8;
    if v219 as u8 == 2 {
      /* kuna: unstructured goto to label_1029d3540 */ panic!("kuna: unstructured goto to label_1029d3540");
    }
    v190 = CONCAT35(v225,CONCAT41(v224,v223));
  }
  v135 = v116;
  v264 = v220;
  v268 = v120._0_8_ as *mut *mut *mut *mut u8;
  v269 = v120._8_8_ as *mut *mut *mut *mut u8;
  v116 = v193._0_8_ as *mut *mut *mut *mut u8;
  v120._0_16_ = v193._0_16_;
  v226._8_8_ = v195 as u64;
  v226._0_8_ = v194 as u64;
  v227._0_16_ = v193._0_16_;
  v289._8_8_ = v195 as u64;
  v289._0_8_ = v194 as u64;
  v263 = ((v135 as u64) >> 8) as [u8; 7];
  v111 = v135 as u8;
  v13 = CONCAT31(((v219 as u32) >> 8) as [u8; 3],v156);
  v265 = ((v160 as u64) >> 8) as [u8; 7];
  v126 = v160 as u8;
  v267 = ((v190 as u64) >> 0x20) as u32;
  v266 = v190 as i32;
  v8[8] = v108;
  v8._0_8_ = v194 as u64;
  v8._9_4_ = v109;
  v8._13_3_ = v18;
  v270._0_16_ = v193._0_16_;
  v278 = v193._8_8_ as *mut *mut *mut *mut u8;
  v277 = v193._0_8_ as *mut *mut *mut *mut u8;
  v279 = v194;
  v280 = v195;
  v274 = v193._8_8_ as *mut *mut *mut *mut u8;
  v273 = v193._0_8_ as *mut *mut *mut *mut u8;
  v276 = v195;
  v275 = v194;
  v272 = SUB168(v8._0_16_,8);
  v219 = v37;
  v220 = v38;
  v221 = v144;
  v222 = v15;
  v223 = v108;
  v224 = v109;
  v225 = v18;
  v160 = __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCse3SEa0eTeop_9selection7DiffKeyINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionEEE14insert_no_growB1s_(&mut v121,v147,&mut v111) as *mut *mut *mut *mut u8;
// label_1029d3540:
  v264 = ((v217 as u64) >> 0x20) as u32;
  v112 = SUB84(v217,0);
  v263 = v216;
  v111 = v118;
  v265 = ((v218 as u64) >> 8) as [u8; 7];
  v126 = v218 as u8;
  __RNvMs6_NtCs8IpwkmZUuEM_11thread_view15cursor_presenceINtB5_16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionE6insertB7_(&mut v160[-0xc],&mut v122,&mut v115,v133,&mut v111);
  /* kuna: unstructured goto to label_1029d3e24 */ panic!("kuna: unstructured goto to label_1029d3e24");
// label_1029d3e34:
  v176 = a0 + 0x1000;
  v165 = core::ptr::null_mut__;
  v168 = v113;
  v169 = v114;
// label_1029d3e90:
  v279 = v124;
  v280 = v211;
  v281 = v212._0_8_;
  v282 = v212._8_8_;
  v283 = v123;
  v284 = v213;
  v285 = v214._0_8_;
  v286 = v214._8_8_;
  v271 = v206;
  v272 = v207;
  v273 = v208._0_8_ as *mut *mut *mut *mut u8;
  v274 = v208._8_8_ as *mut *mut *mut *mut u8;
  v275 = v121;
  v276 = v209;
  v277 = v210._0_8_ as *mut *mut *mut *mut u8;
  v278 = v210._8_8_ as *mut *mut *mut *mut u8;
  v263 = ((v117 as u64) >> 8) as [u8; 7];
  v111 = v117 as u8;
  v264 = ((v202 as u64) >> 0x20) as u32;
  v112 = SUB84(v202,0);
  v265 = SUB167(v6._0_16_,1);
  v126 = SUB161(v6._0_16_,0);
  v267 = SUB164(v6._0_16_,0xc);
  v266 = SUB164(v6._0_16_,8);
  v268 = v203;
  v269 = v204;
  v270._0_16_ = v205._0_16_;
  v229 = ((v201 as u64) >> 8) as [u8; 7];
  v119 = v201 as u8;
  v115._1_7_ = ((v200 as u64) >> 8) as [u8; 7];
  v115._0_1_ = v200 as u8;
  v234 = SUB163(v9._0_16_,0xd);
  v233 = SUB165(v9._0_16_,8);
  v232 = SUB163(v9._0_16_,5);
  v231 = SUB164(v9._0_16_,1);
  v230 = SUB161(v9._0_16_,0);
  if *((v176 + 0x568) as *mut u8) == 0x2 {
    /* kuna: unstructured goto to label_1029d4130 */ panic!("kuna: unstructured goto to label_1029d4130");
  }
  v130 = **((a0 + 0x1478) as *mut *mut i64);
  **((a0 + 0x1478) as *mut *mut i64) = v130 + -1;
  LORelease();
  if v130 != 1 { // branch-flip
    v130 = **((a0 + 0x1480) as *mut *mut i64);
    **((a0 + 0x1480) as *mut *mut i64) = v130 + -1;
    LORelease();
    if v130 == 1 {
      /* kuna: unstructured goto to label_1029d3f48 */ panic!("kuna: unstructured goto to label_1029d3f48");
    }
// label_1029d3f20:
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs8IpwkmZUuEM_11thread_view15cursor_presence17ActorPresentationEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1z_(a0 + 0x1488);
    v130 = *((a0 + 0x14b0) as *mut i64);
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsd3o7nXBhynO_6thread13ActorLocationINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEE9drop_slowB2j_(a0 + 0x1478);
    v130 = **((a0 + 0x1480) as *mut *mut i64);
    **((a0 + 0x1480) as *mut *mut i64) = v130 + -1;
    LORelease();
    if v130 != 1 {
      /* kuna: unstructured goto to label_1029d3f20 */ panic!("kuna: unstructured goto to label_1029d3f20");
    }
// label_1029d3f48:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2n_(a0 + 0x1480);
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs8IpwkmZUuEM_11thread_view15cursor_presence17ActorPresentationEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1z_(a0 + 0x1488);
    v130 = *((a0 + 0x14b0) as *mut i64);
  }
  if v130 != 0 {
    v177 = v130 * 0x249 + 0x251;
    if v177 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x14a8) as *mut i64) + v130 * -0x248 + -0x248,v177,8);
    }
  }
  v130 = *((a0 + 0x14d0) as *mut i64);
  if v130 != 0 {
    v161 = v130 * 0x14 + 0x1b & 0xfffffffffffffff8;
    v130 = v130 + v161 + 9;
    if v130 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x14c8) as *mut i64) - v161,v130,8);
    }
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(a0 + 0x14e8);
  v130 = *((a0 + 0x1510) as *mut i64);
  if v130 != 0 {
    v177 = *((a0 + 0x1520) as *mut i64);
    if v177 != 0 {
      v171 = *((a0 + 0x1508) as *mut *mut u8);
      v149 = &mut v171[8];
      v179 = *(v171 as *mut i64);
      v161 = CONCAT17(-(0 <= v179),CONCAT16(-(b'\0' <= (((v179 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v179 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v179 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v179 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v179 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v179 as u64) >> 8) as u8)),-(b'\0' <= (v179 as u8))))))))) & 0x8080808080808080;
      v175 = 0x90 as *mut i64;
      loop {
        while v161 == 0 {
          v171 = &mut v149[8];
          v179 = *(v149 as *mut i64);
          v149 = &mut v170[-0x480];
          v161 = CONCAT17(-(0 <= v179),CONCAT16(-(b'\0' <= (((v179 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v179 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v179 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v179 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v179 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v179 as u64) >> 8) as u8)),-(b'\0' <= (v179 as u8))))))))) & 0x8080808080808080;
        }
        v139 = (v161 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v161 >> 7 & 0xff00ff00ff00ff) << 8;
        v139 = (v139 & 0xffff0000ffff0000) >> 0x10 | (v139 & 0xffff0000ffff) << 0x10;
        v161 = v161 - 1 & v161;
        v177 -= 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCse3SEa0eTeop_9selection7DiffKeyINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionEEEB1f_(&mut v170[(-(((LZCOUNT(v139 >> 0x20 | v139 << 0x20) as u64) >> 3) as i32) as i64 * 0x12 + -0x12) * 8]);
        if !(v177 != 0) {
          break;
        }
      }
    }
    v177 = v130 * 0x91 + 0x99;
    if v177 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1508) as *mut i64) + v130 * -0x90 + -0x90,v177,8);
    }
  }
  v165 = *((a0 + 0x1530) as *mut *mut *mut u8);
  if v165 != core::ptr::null_mut__ {
    v130 = *((a0 + 0x1540) as *mut i64);
    if v130 != 0 {
      v171 = *((a0 + 0x1528) as *mut *mut u8);
      v149 = &mut v171[8];
      v177 = *(v171 as *mut i64);
      v161 = CONCAT17(-(0 <= v177),CONCAT16(-(b'\0' <= (((v177 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v177 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v177 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v177 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v177 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v177 as u64) >> 8) as u8)),-(b'\0' <= (v177 as u8))))))))) & 0x8080808080808080;
      v175 = 0x88 as *mut i64;
      loop {
        while v161 == 0 {
          v171 = &mut v149[8];
          v177 = *(v149 as *mut i64);
          v149 = &mut v170[-0x440];
          v161 = CONCAT17(-(0 <= v177),CONCAT16(-(b'\0' <= (((v177 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v177 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v177 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v177 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v177 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v177 as u64) >> 8) as u8)),-(b'\0' <= (v177 as u8))))))))) & 0x8080808080808080;
        }
        v139 = (v161 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v161 >> 7 & 0xff00ff00ff00ff) << 8;
        v139 = (v139 & 0xffff0000ffff0000) >> 0x10 | (v139 & 0xffff0000ffff) << 0x10;
        v161 = v161 - 1 & v161;
        v130 -= 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCsd3o7nXBhynO_6thread17DiffCursorContextINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtCs88Z6P1B9tES_9diff_view17DiffViewSelectionEEEB1n_(&mut v170[(-(((LZCOUNT(v139 >> 0x20 | v139 << 0x20) as u64) >> 3) as i32) as i64 * 0x11 + -0x11) * 8]);
        if !(v130 != 0) {
          break;
        }
      }
    }
    v130 = v165 as i64 * 0x89 + 0x91;
    if v130 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1528) as *mut i64) + v165 as i64 * -0x88 + -0x88,v130,8);
    }
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdINtNtCs8IpwkmZUuEM_11thread_view15cursor_presence16RemoteSelectionsNtNtCsjU9zNRQX3kr_7editor68position17DocumentSelectionEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1F_(a0 + 0x1548);
// label_1029d4130:
  *((a0 + 0x1478) as *mut *mut i64) = v169;
  *((a0 + 0x1480) as *mut *mut i64) = v168;
  *((a0 + 0x1488) as *mut u64) = CONCAT71(v115._1_7_,v115 as u8);
  *((a0 + 0x1490) as *mut u64) = CONCAT71(v229,v119);
  *((a0 + 0x1498) as *mut u64) = CONCAT35(v232,CONCAT41(v231,v230));
  *((a0 + 0x14a0) as *mut u64) = CONCAT35(v234,v233);
  *((a0 + 0x1528) as *mut *mut *mut *mut *mut u8) = v279;
  *((a0 + 0x1530) as *mut *mut *mut *mut *mut u8) = v280;
  *((a0 + 0x1538) as *mut u64) = v281;
  *((a0 + 0x1540) as *mut u64) = v282;
  *((a0 + 0x1548) as *mut *mut *mut *mut *mut u8) = v283;
  *((a0 + 0x1550) as *mut *mut *mut *mut *mut u8) = v284;
  *((a0 + 0x1558) as *mut u64) = v285;
  *((a0 + 0x1560) as *mut u64) = v286;
  *((a0 + 0x14e8) as *mut *mut *mut *mut *mut u8) = v271;
  *((a0 + 0x14f0) as *mut *mut *mut *mut *mut u8) = v272;
  *((a0 + 0x14f8) as *mut *mut *mut *mut *mut u8) = v273;
  *((a0 + 0x1500) as *mut *mut *mut *mut *mut u8) = v274;
  *((a0 + 0x1508) as *mut *mut *mut *mut *mut u8) = v275;
  *((a0 + 0x1510) as *mut *mut *mut *mut *mut u8) = v276;
  *((a0 + 0x1518) as *mut *mut *mut *mut *mut u8) = v277;
  *((a0 + 0x1520) as *mut *mut *mut *mut *mut u8) = v278;
  *((a0 + 0x14a8) as *mut u64) = CONCAT71(v263,v111);
  *((a0 + 0x14b0) as *mut u64) = CONCAT44(v264,v112);
  *((a0 + 0x14b8) as *mut u64) = CONCAT71(v265,v126);
  *((a0 + 0x14c0) as *mut u64) = CONCAT44(v267,v266);
  v11._8_8_ = v269 as u64;
  v11._0_8_ = v268 as u64;
  *((a0 + 0x14c8) as *mut [u8; 16]) = v11._0_16_;
  *((a0 + 0x14d8) as *mut u64) = v270._0_8_;
  *((a0 + 0x14e0) as *mut u64) = v270._8_8_;
  *((v176 + 0x568) as *mut u8) = v197 as u8;
  *((v176 + 0x569) as *mut *mut *mut u8) = v199;
  *((v176 + 0x571) as *mut *mut *mut u8) = v198;
  v172 = v199;
  if v197 & 0xff != 2 {
    v134._8_8_ = a0 + 0x1470;
    v134._0_8_ = a0 + 0x14a8;
    return v134._0_16_;
  }
// label_1029d41b0:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107e52b23,0x1d,0x109652e20);
  v164 = a0;
// label_1029d41c8:
  a0 = v164;
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096530f8);
// label_1029d41d4:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096530e0);
  v130 = v143;
// label_1029d41e0:
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs8IpwkmZUuEM_11thread_view15cursor_presence17ActorPresentationEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1w_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1A_(&mut v115,v130,&mut v129,1);
  /* kuna: unstructured goto to label_1029d2d00 */ panic!("kuna: unstructured goto to label_1029d2d00");
}
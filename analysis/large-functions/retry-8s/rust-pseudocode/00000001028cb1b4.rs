// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1028cb1b4; symbol: __RNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshot

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshot(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: *mut *const (), mut a4: *mut *const (), mut a5: *mut [u8; 16], mut a6: *mut [u8; 16], mut a7: *mut [u8; 16], mut a8: *mut u64) // return-dupe x2
{
  let mut v1: *mut u64; // x21 | x27
  let mut v2: i64; // x11
  let mut v3: u8; // stack - 0x7074 | w10 | w19 | w8 | w9
  let mut v4: u64; // tmp
  let mut v5: bool; // tmp
  let mut v6: [u8; 16]; // q0 | stack - 0x6f30
  let mut v7: [u8; 16]; // q0
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x140 | stack - 0x147 | stack - 0x148 | stack - 0x208 | stack - 0x6ee0
  let mut v9: [u8; 16]; // q0 | q1 | stack - 0x130 | stack - 0x138 | stack - 0x200 | stack - 0x6ed0
  let mut v10: u8; // tmp
  let mut v11: *mut u64; // stack + 0x0 | stack - 0x250 | stack - 0x6fd8 | x10 | x23 | x8
  let mut v12: *mut [u8; 16]; // stack - 0x280 | x23
  let mut v13: *mut [u8; 16]; // stack - 0x278 | stack - 0x6ff8 | x11 | x8 | x9
  let mut v14: *mut [u8; 16]; // stack - 0x268 | stack - 0x7010 | x8
  let mut v15: *mut [u8; 16]; // stack - 0x260 | x22
  let mut v16: *mut [u8; 16]; // stack - 0x258 | stack - 0x6fb8 | x25 | x8 | x9
  let mut v17: *mut [u8; 16]; // stack - 0x230 | x25
  let mut v18: *mut [u8; 16]; // stack - 0x228 | stack - 0x6ff0 | x8 | x9
  let mut v19: *mut u8; // stack - 0x220 | stack - 0x7020 | x0 | x8
  let mut v20: i64; // stack - 0x6f88 | x8
  let mut v21: [u8; 17]; // stack - 0x71
  let mut v22: i64; // stack - 0x6f70 | x8
  let mut v23: i64; // stack - 0x6f58 | x8
  let mut v24: [u8; 16]; // q0 | ram 0x109652698 | stack - 0x3880 | stack - 0x6f38 | stack - 0x6f40 | x11 | x12 | x13 | x9
  let mut v25: i64; // stack - 0x6f90 | x11 | x8 | x9
  let mut v26: *mut [u8; 16]; // stack - 0x6e80 | x1 | x19
  let mut v27: [u8; 16]; // q0 | q1 | ram 0x106fe71f8 | ram 0x109652698 | stack - 0x3878 | stack - 0x3880 | stack - 0x6f98 | x0
  let mut v28: *mut [u8; 16]; // stack - 0x280 | x19 | x23 | x8 | x9
  let mut v29: *mut [u8; 16]; // stack - 0x6f18 | x8
  let mut v30: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x270 | stack - 0x6fc8 | x13 | x19 | x8 | x9
  let mut v31: *mut [u8; 16]; // stack - 0x7030 | stack - 0xe0 | x10 | x24 | x26 | x8 | x9
  let mut v32: *mut u8; // stack - 0x170 | stack - 0x238 | stack - 0x7000 | x0 | x8
  let mut v33: *mut [u8; 16]; // q0 | stack - 0x160 | stack - 0x228 | stack - 0x278 | stack - 0x3828 | stack - 0x6ef8 | stack - 0x6ff0 | stack - 0x7030 | x10 | x22 | x24 | x25 | x26 | x8 | x9
  let mut v34: *mut [u8; 16]; // q0 | stack - 0x160 | stack - 0x228 | stack - 0x6ef8 | stack - 0x6ff0 | x8 | x9
  let mut v35: *mut [u8; 16]; // d0 | stack - 0x168 | stack - 0x230 | stack - 0x6f00 | w8 | w9 | x25
  let mut v36: *mut [u8; 16]; // d0 | ram 0x106fe71f0 | stack - 0x1a0 | stack - 0x268 | stack - 0x3878 | stack - 0x6fa0 | stack - 0x7010 | stack - 0xe0 | x0 | x1 | x11 | x8
  let mut v37: *mut [u8; 16]; // d0 | stack - 0x168 | stack - 0x198 | stack - 0x230 | stack - 0x3828 | stack - 0x6f00 | stack - 0x7030 | w19 | w8 | x10 | x22 | x24 | x25 | x26 | x9
  let mut v38: [u8; 13592]; // stack - 0x3798
  let mut v39: [u8; 16]; // q0 | ram 0x106fe7120 | stack - 0x3860 | stack - 0x6fb0
  let mut v40: bool; // cy | tmpcy | tmpzr | zr
  let mut v41: u32; // w0 | w10 | w8
  let mut v42: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x6e78 | stack - 0x6e80 | stack - 0x7030 | stack - 0x7050 | stack - 0x90 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x8 | x9
  let mut v43: i64; // x0 | x19 | x22 | x9
  let mut v44: *mut [u8; 16]; // x1
  let mut v45: *mut [u8; 16]; // x1
  let mut v46: *mut [u8; 16]; // x1
  let mut v47: *mut [u8; 16]; // x1
  let mut v48: *mut [u8; 16]; // x1
  let mut v49: u64; // x1
  let mut v50: *mut [u8; 16]; // x1
  let mut v51: *mut [u8; 16]; // x1
  let mut v52: *mut [u8; 16]; // stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x228 | stack - 0x240 | stack - 0x37b0 | stack - 0x6e70 | stack - 0x6e78 | stack - 0x6f18 | stack - 0x6f48 | stack - 0x6f80 | stack - 0x6fd0 | stack - 0x6ff0 | stack - 0x7040 | stack - 0x7068 | stack - 0x70a0 | stack - 0xd0 | x0 | x1 | x11 | x19 | x2 | x20 | x21 | x23 | x24 | x25 | x27 | x7 | x8 | x9
  let mut v53: u32; // w0 | w10 | w8
  let mut v54: *mut [u8; 16]; // stack - 0x7080 | x10 | x8
  let mut v55: *mut i64; // x0 | x15 | x8
  let mut v56: u8; // stack - 0x6f00 | stack - 0x7074 | w10 | w19 | w8 | w9
  let mut v57: *mut [u8; 16]; // stack - 0x198 | stack - 0x1a8 | stack - 0x280 | stack - 0x6e70 | stack - 0x6e78 | stack - 0x6f48 | stack - 0x6fb0 | stack - 0x7048 | stack - 0x7050 | stack - 0x7070 | stack - 0x70a0 | stack - 0xc8 | x0 | x1 | x10 | x19 | x2 | x20 | x21 | x22 | x23 | x26 | x7 | x8 | x9
  let mut v58: i64; // x9
  let mut v59: i64; // stack - 0x6f28 | stack - 0x6f50 | stack - 0x6fc0 | stack - 0x98 | x1 | x10 | x11 | x19 | x27 | x8 | x9
  let mut v60: *mut [u8; 16]; // x10
  let mut v61: i64; // x10
  let mut v62: i64; // x0 | x11 | x20 | x25
  let mut v63: i64; // x13 | x15 | x16 | x20 | x25 | x8
  let mut v64: u8; // b0 | d0 | h0 | s0 | stack - 0x7094 | w14 | w15 | w8 | w9
  let mut v65: i64; // stack - 0x6f50 | stack - 0x6fc8 | x10 | x11 | x14 | x20 | x21 | x24 | x8 | x9
  let mut v66: u64; // x13 | x14
  let mut v67: i64; // x1 | x11 | x15 | x16 | x19 | x22 | x27 | x8 | x9
  let mut v68: i64; // x16
  let mut v69: i64; // stack - 0x6fb8 | x11 | x17 | x21
  let mut v70: *mut [u8; 16]; // stack - 0x258 | stack - 0x278 | stack - 0x6fb8 | stack - 0x6ff8 | stack - 0x7008 | stack - 0x7028 | stack - 0x7038 | stack - 0x7060 | x1 | x10 | x11 | x19 | x2 | x23 | x25 | x26 | x3 | x8 | x9
  let mut v71: *mut [u8; 16]; // stack - 0x7050 | x19 | x20 | x22 | x26 | x9
  let mut v72: *mut [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x7050 | stack - 0x7088 | stack - 0xe8 | x0 | x1 | x19 | x20 | x22 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v73: u64; // stack - 0x6f60 | x14 | x15 | x20 | x8
  let mut v74: *mut u8; // stack - 0x220 | stack - 0x238 | stack - 0x6f78 | stack - 0x7000 | stack - 0x7020 | x0 | x2 | x21 | x23 | x8
  let mut v75: *mut u64; // stack - 0x6f68 | x21 | x27
  let mut v76: *mut *const (); // x21 | x24 | x8
  let mut v77: *mut u8; // stack - 0xa8 | x22
  let mut v78: *mut [u8; 16]; // stack - 0x228 | stack - 0x240 | stack - 0x6f48 | stack - 0x6fd0 | stack - 0x6ff0 | stack - 0x7028 | stack - 0x70a8 | x0 | x21 | x23 | x26 | x8 | x9
  let mut v79: *mut [u8; 16]; // d0 | ram 0x106fe71f0 | stack - 0x278 | stack - 0x3828 | stack - 0x6e70 | stack - 0x6e80 | stack - 0x6ef8 | stack - 0x6f18 | stack - 0x6f78 | stack - 0x6f80 | stack - 0x6fa0 | stack - 0x7030 | stack - 0xe0 | x1 | x10 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x6 | x8 | x9
  let mut v80: *mut [u8; 16]; // q0 | stack - 0x150 | stack - 0x1b0 | stack - 0x280 | stack - 0x3828 | stack - 0x6f78 | stack - 0x6f80 | stack - 0x6fc0 | stack - 0x7088 | stack - 0x70b0 | stack - 0xe8 | x1 | x10 | x19 | x2 | x20 | x21 | x22 | x23 | x24 | x25 | x27 | x28 | x8 | x9
  let mut v81: u64; // q1 | stack - 0xa0 | x26
  let mut v82: *mut [u8; 16]; // stack - 0x150 | stack - 0x3828 | x21 | x25 | x28 | x8
  let mut v83: [u8; 16]; // d1 | q1
  let mut v84: [u8; 16]; // d1 | q0 | q1 | ram 0x106fe7120 | stack - 0x6f40 | stack - 0x6fb0 | x1:x0
  let mut v85: [u8; 16]; // d1 | q1
  let mut v86: [u8; 16]; // d1 | q1
  let mut v87: u64; // d1 | d2 | q0 | ram 0x106fe71f8 | stack - 0x248 | stack - 0x6f98 | stack - 0x6fe0 | x0 | x1 | x8
  let mut v88: *mut [u8; 16]; // stack - 0x280 | stack - 0x70b0 | x23 | x8
  let mut v89: *mut [u8; 16]; // q0 | stack - 0x150 | stack - 0x1b0 | stack - 0x280 | stack - 0x6fc0 | stack - 0x7088 | stack - 0x70b0 | stack - 0xe8 | x19 | x20 | x23 | x8
  let mut v90: *mut [u8; 16]; // stack - 0x7048 | stack - 0x7070 | stack - 0xc8 | x0 | x1 | x10 | x8 | x9
  let mut v91: *mut [u8; 16]; // stack - 0x7040 | stack - 0x7068 | stack - 0xd0 | x11 | x2 | x8
  let mut v92: *mut [u8; 16]; // stack - 0x7038 | stack - 0x7060 | x1 | x10 | x23 | x3 | x9
  let mut v93: *mut [u8; 16]; // stack - 0x7048 | stack - 0x7070 | stack - 0xc8 | x0 | x1 | x10 | x8 | x9
  let mut v94: *mut [u8; 16]; // stack - 0x7040 | stack - 0x7068 | stack - 0xd0 | x11 | x2 | x8
  let mut v95: *mut [u8; 16]; // stack - 0x7038 | stack - 0x7060 | stack - 0x70a0 | x1 | x10 | x19 | x21 | x23 | x3 | x7 | x8 | x9
  let mut v96: *mut [u8; 16]; // stack - 0x7030 | x10 | x24 | x26 | x8 | x9
  let mut v97: *mut [u8; 16]; // stack - 0x7010 | stack - 0x7018 | stack - 0xe0 | x10 | x22 | x26 | x8 | x9
  let mut v98: *mut [u8; 16]; // stack - 0x7010 | stack - 0x7018 | stack - 0xe0 | x10 | x22 | x26 | x8 | x9
  let mut v99: *mut [u8; 16]; // stack - 0x270 | stack - 0x6fc8 | x13 | x8 | x9
  let mut v100: *mut [u8; 16]; // q0 | stack - 0x150 | stack - 0x1b0 | stack - 0x280 | stack - 0x6fc0 | stack - 0x7088 | stack - 0x70b0 | stack - 0xe8 | x10 | x19 | x20 | x23 | x25 | x28 | x8 | x9
  let mut v101: *mut [u8; 16]; // stack - 0x258 | stack - 0x6fb8 | stack - 0x7008 | x10 | x19 | x25 | x8 | x9
  let mut v102: [u8; 16]; // q0 | ram 0x106fe7120 | stack - 0x3870 | stack - 0x6fb0 | x1 | x8
  let mut v103: *mut [u8; 16]; // d0 | ram 0x106fe71f0 | stack - 0x1a0 | stack - 0x3878 | stack - 0x6fa0 | x0 | x11 | x8
  let mut v104: *mut [u8; 16]; // stack - 0x6f80 | x1 | x19 | x21 | x24 | x25
  let mut v105: *mut [u8; 16]; // stack - 0x6f78 | x2 | x20 | x25
  let mut v106: *mut u64; // stack - 0x6f68 | x19 | x21
  let mut v107: u64; // stack - 0x6f60 | x20
  let mut v108: i64; // stack - 0x6f50 | stack - 0x6fc0 | x10 | x27 | x9
  let mut v109: *mut [u8; 16]; // stack - 0x6f48 | x1 | x23
  let mut v110: [u8; 16]; // q1 | ram 0x1096526a8 | stack - 0x3870 | stack - 0x6f30 | x10 | x9
  let mut v111: *mut u8; // stack - 0x6f10 | x9
  let mut v112: *mut i64; // stack - 0x6f08 | x8
  let mut v113: *mut u8; // d1 | stack - 0x158 | stack - 0x220 | stack - 0x6ef0 | stack - 0x7020 | x0 | x8
  let mut v114: *mut [u8; 16]; // d0 | q1 | stack - 0x150 | stack - 0x218 | stack - 0x6ee8
  let mut v115: u64; // d0 | stack - 0x128 | stack - 0x6ec0
  let mut v116: u64; // d0 | q0 | stack - 0x120 | stack - 0x1e8 | stack - 0x6eb8
  let mut v117: i64; // d1 | q0 | stack - 0x118 | stack - 0x1e0 | stack - 0x6eb0 | x8 | x9
  let mut v118: i64; // d0 | q1 | stack - 0x110 | stack - 0x1d8 | stack - 0x6ea8 | x8 | x9
  let mut v119: u8; // stack - 0x108 | stack - 0x6ea0 | w8 | w9
  let mut v120: [u8; 7]; // stack - 0x107 | stack - 0x6e9f
  let mut v121: u8; // stack - 0x100 | stack - 0x6e98
  let mut v122: [u8; 7]; // stack - 0x6e97 | stack - 0xff
  let mut v123: u8; // stack - 0x6e90 | stack - 0xf8
  let mut v124: i32; // stack - 0x6e8f | stack - 0xf7 | w12 | w13
  let mut v125: [u8; 3]; // stack - 0x6e8b | stack - 0xf3
  let mut v126: u64; // d0 | q1 | stack - 0x1b8 | stack - 0x6e88 | stack - 0xf0 | w8
  let mut v127: *mut [u8; 16]; // stack - 0x6e78 | x0 | x20 | x21 | x8
  let mut v128: *mut [u8; 16]; // stack - 0x6e70 | x20 | x24 | x8 | x9
  let mut v129: [u8; 16]; // q1 | ram 0x1096526a8 | stack - 0x3870 | stack - 0x6fb0 | x1 | x8
  let mut v130: *mut [u8; 16]; // stack - 0x3850 | x21 | x22 | x8
  let mut v131: *mut [u8; 16]; // stack - 0x3848 | x20 | x24 | x9
  let mut v132: u64; // stack - 0x3840
  let mut v133: u64; // stack - 0x3838
  let mut v134: *mut [u8; 16]; // stack - 0x150 | stack - 0x3828 | x24 | x25 | x28 | x8
  let mut v135: u8; // stack - 0x3820
  let mut v136: u64; // stack - 0x37f8
  let mut v137: *mut [u8; 16]; // stack - 0x37b0 | x19 | x25
  let mut v138: *mut [u8; 16]; // stack - 0x37a8
  let mut v139: *mut [u8; 16]; // stack - 0x37a0
  let mut v140: *mut [u8; 16]; // stack - 0x278 | stack - 0x3828 | stack - 0x6ef8 | stack - 0x6ff8 | stack - 0x7030 | x10 | x11 | x22 | x24 | x25 | x26 | x8 | x9
  let mut v141: *mut [u8; 16]; // stack - 0x270 | stack - 0x6fc8 | x8 | x9
  let mut v142: *mut [u8; 16]; // stack - 0x268 | stack - 0x7010 | x8
  let mut v143: *mut [u8; 16]; // stack - 0x260 | x22
  let mut v144: *mut [u8; 16]; // stack - 0x258 | stack - 0x6fb8 | x25 | x8 | x9
  let mut v145: *mut u64; // stack - 0x250 | stack - 0x6fd8 | x10 | x8
  let mut v146: u64; // stack - 0x248 | stack - 0x6fe0 | x1 | x8
  let mut v147: *mut [u8; 16]; // stack - 0x240 | stack - 0x6fd0 | x8 | x9
  let mut v148: *mut u8; // stack - 0x238 | stack - 0x7000 | x0 | x8
  let mut v149: *mut [u8; 16]; // stack - 0x230 | x25
  let mut v150: *mut [u8; 16]; // stack - 0x228 | stack - 0x6ff0 | x8 | x9
  let mut v151: *mut u8; // stack - 0x220 | stack - 0x7020 | x0 | x8
  let mut v152: *mut [u8; 16]; // d0 | stack - 0x218
  let mut v153: u64; // q0 | stack - 0x148 | stack - 0x210
  let mut v154: u64; // d0 | stack - 0x208
  let mut v155: u64; // q0 | stack - 0x200
  let mut v156: [u8; 16]; // q0 | stack - 0x130 | stack - 0x1f8
  let mut v157: u64; // d0 | stack - 0x1e8
  let mut v158: i64; // q0 | stack - 0x1e0
  let mut v159: i64; // d0 | stack - 0x1d8
  let mut v160: u64; // q0 | stack - 0x108 | stack - 0x1d0
  let mut v161: u64; // d0 | stack - 0x100 | stack - 0x1c8
  let mut v162: u64; // q0 | stack - 0x1c0 | stack - 0xf8
  let mut v163: u64; // d0 | stack - 0x1b8
  let mut v164: *mut [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x7088 | stack - 0xe8 | x8
  let mut v165: *mut [u8; 16]; // stack - 0x198 | stack - 0x260 | stack - 0x6f00 | stack - 0x6fb0 | x1 | x10 | x20 | x22 | x8
  let mut v166: *mut [u8; 16]; // stack - 0x190 | stack - 0x258 | stack - 0x6fb8 | stack - 0xd0 | x25 | x8 | x9
  let mut v167: *mut u64; // stack - 0x188 | stack - 0x250 | stack - 0x6fd8 | x10 | x8
  let mut v168: u64; // stack - 0x180 | stack - 0x248 | stack - 0x6fe0 | x1 | x8
  let mut v169: *mut [u8; 16]; // stack - 0x178 | stack - 0x240 | stack - 0x6fd0 | x8 | x9
  let mut v170: *mut u8; // d1 | stack - 0x158 | stack - 0x220 | stack - 0x6ef0 | stack - 0x7020 | x0 | x8
  let mut v171: *mut [u8; 16]; // d0 | q0 | q1 | stack - 0x150 | stack - 0x1b0 | stack - 0x218 | stack - 0x280 | stack - 0x6ee8 | stack - 0x6fc0 | stack - 0x7088 | stack - 0x70b0 | stack - 0xe8 | x19 | x20 | x23 | x28 | x8
  let mut v172: u8; // stack - 0x148
  let mut v173: [u8; 7]; // stack - 0x147
  let mut v174: u64; // d0 | stack - 0x140 | stack - 0x208
  let mut v175: u64; // q0 | stack - 0x138 | stack - 0x200
  let mut v176: u64; // stack - 0x130
  let mut v177: u64; // d0 | stack - 0x128 | stack - 0x6ec0
  let mut v178: u64; // d0 | q0 | stack - 0x120 | stack - 0x1e8 | stack - 0x6eb8
  let mut v179: i64; // d1 | q0 | stack - 0x118 | stack - 0x1e0 | stack - 0x6eb0 | x9
  let mut v180: i64; // d0 | q1 | stack - 0x110 | stack - 0x1d8 | stack - 0x6ea8 | x9
  let mut v181: u8; // stack - 0x108 | stack - 0x6ea0 | w9
  let mut v182: [u8; 7]; // stack - 0x107 | stack - 0x6e9f
  let mut v183: u8; // stack - 0x100 | stack - 0x6e98
  let mut v184: [u8; 7]; // stack - 0x6e97 | stack - 0xff
  let mut v185: u8; // stack - 0x6e90 | stack - 0xf8
  let mut v186: i32; // stack - 0x6e8f | stack - 0xf7 | w13
  let mut v187: [u8; 3]; // stack - 0x6e8b | stack - 0xf3
  let mut v188: u64; // d0 | q1 | stack - 0x1b8 | stack - 0x6e88 | stack - 0xf0 | w9
  let mut v189: *mut [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x7088 | stack - 0xe8 | x25 | x8
  let mut v190: *mut [u8; 16]; // stack - 0xd8 | x9
  let mut v191: *mut [u8; 16]; // stack - 0xd0 | x1 | x11 | x8
  let mut v192: *mut [u8; 16]; // stack - 0x6fe8 | stack - 0xc8 | x2 | x8 | x9
  let mut v193: u64; // stack - 0xc0
  let mut v194: *mut u8; // stack - 0xa8 | x22
  let mut v195: u64; // stack - 0xa0 | x26
  let mut v196: i64; // stack - 0x98 | x19
  let mut v197: *mut [u8; 16]; // stack - 0x7050 | stack - 0x90 | x19 | x20 | x22 | x26 | x9
  let mut v198: *mut [u8; 16]; // stack - 0x88 | stack - 0xe8 | x25
  let mut v199: u8; // stack - 0x80
  
  v92 = core::ptr::null_mut__;
  if (a4 <= a3 || (a7 == core::ptr::null_mut__)) {
    *(*a0 as *mut u64) = 0;
    *(&mut (*a0)[8] as *mut u64) = 1;
    *(a0[1] as *mut u64) = 0;
    return;
  }
  v25 = 0;
  if a6 != core::ptr::null_mut__ {
    if a6 != 0x1 as *mut [u8; 16] { // branch-flip
      v59 = 0;
      v79 = a6;
      loop {
        v25 = ((v79 as u64) >> 1) + v59;
        if a3 <= *(a5[v25 * 4 + 3] as *mut *mut [u8; 16]) {
          v25 = v59;
        }
        v79 = (v79 as i64 - ((v79 as u64) >> 1)) as *mut [u8; 16];
        v59 = v25;
        if !((0x1 as *mut [u8; 16]) < v79) {
          break;
        }
      }
    }
    else {
      v25 = 0;
    }
    if *(a5[v25 * 4 + 3] as *mut *mut [u8; 16]) < a3 {
      v25 += 1;
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread26delivered_comments_by_turn(&mut v20,a1);
  v79 = v104;
  v74 = v105 as *mut u8;
  v78 = a4 as *mut [u8; 16];
  if v105 != core::ptr::null_mut__ {
    v74 = core::ptr::null_mut__;
    v52 = v104;
// label_1028cb29c:
    v42 = &mut v52[2];
    if a3 <= *(&mut v52[1][8] as *mut *mut [u8; 16]) && *(&mut v52[1][8] as *mut *mut [u8; 16]) < a4 {
      /* kuna: unstructured goto to label_1028cb2ac */ panic!("kuna: unstructured goto to label_1028cb2ac");
    }
    if *(*v52 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v52)[8] as *mut u64),*(*v52 as *mut i64) << 4,1);
      v80 = v105;
    }
    if (&mut (*(v74 as *mut [u8; 16]))[1] as *mut [u8; 16]) < v105 {
      v76 = &mut (*v105)[!(v74 as u64)] as *mut *const ();
      loop {
        if a3 <= *(&mut v42[1][8] as *mut *mut [u8; 16]) && *(&mut v42[1][8] as *mut *mut [u8; 16]) < a4 { // branch-flip
          v87 = *(v42[1] as *mut u64);
          v81 = *(&mut v42[1][8] as *mut u64);
          v52 = &mut v79[v74 as i64 * 2];
          *v52 = *v42;
          *(v52[1] as *mut u64) = v87;
          *(&mut v52[1][8] as *mut u64) = v81;
          v74 = &mut (*(v74 as *mut [u8; 16]))[1];
        }
        else if *(*v42 as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v42)[8] as *mut u64),*(*v42 as *mut i64) << 4,1);
          v80 = v79;
        }
        v42 = &mut v42[2];
        v76 = &mut v76[-1];
        if !(v76 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    v27._0_8_ = v21 as u64;
    /* kuna: unstructured goto to label_1028cb2cc */ panic!("kuna: unstructured goto to label_1028cb2cc");
  }
// label_1028cb2d0:
  v11 = a8;
  v95 = a7;
  __RNvMs_NtCsd3o7nXBhynO_6thread16request_messagesNtB6_6Thread27summary_comment_transcripts(&mut v22,a1,v79,v74,a7,0x19,a7);
  v73 = v107;
  v75 = v106;
  v27._0_8_ = v21 as u64;
  if 2 <= v107 {
    if 0x15 <= v107 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTjNtNtCshxvaOLs88l5_5alloc6string6StringENCINvMNtB15_5sliceSBZ_11sort_by_keyjNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots1_0E0INtNtB15_3vec3VecBZ_EEB2k_(v106,v107,v27);
    }
    else {
      v95 = &mut v27;
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTjNtNtCshxvaOLs88l5_5alloc6string6StringENCINvMNtB1s_5sliceSB1m_11sort_by_keyjNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots1_0E0EB2I_(v106,v107,1);
    }
  }
  v23 = 0;
  v108 = 8;
  v109 = core::ptr::null_mut__;
  v27._0_16_ = dat_109652698;
  v129._0_16_ = dat_1096526a8;
  if a6 != core::ptr::null_mut__ {
    v95 = 0x1 as *mut [u8; 16];
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTjjEE14reserve_rehashNCINvNtB8_3map11make_hasherjjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs8IpwkmZUuEM_11thread_view(v27,a6,v39);
    a5 = &mut a5[3];
    loop {
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapjjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(v27,*(*a5 as *mut u64),*(&mut a5[-1][8] as *mut u64));
      a5 = &mut a5[4];
      a6 = &mut a6[-1][0xf] as *mut [u8; 16];
      if !(a6 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v24._0_16_ = v27._0_16_;
  v110._0_16_ = v129._0_16_;
  v29 = &mut v23 as *mut [u8; 16];
  v111 = v24;
  v112 = &mut v25;
  v1 = &mut v75[v73 * 4];
  v79 = *v11 as *mut [u8; 16];
  v59 = v11[1];
  v37 = CONCAT71(v37._1_7_,0xff) as *mut [u8; 16];
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17items_from_offset(&mut v26,a2,a3);
  v52 = 0x3600 as *mut [u8; 16];
  memcpy(v27,&mut v26,0x3600);
  v64 = *((v11 as i64 + 0x11) as *mut u8);
  v3 = *(&mut v11[2] as *mut u8);
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v28,v27);
  if v141 != 0xffffffffffffffff as *mut [u8; 16] {
    v42 = core::ptr::null_mut__;
    a4 = core::ptr::null_mut__;
    v54 = (v79 as i64 + v59 * 0x28) as *mut [u8; 16];
    v101 = 0xffffffffffffffff as *mut [u8; 16];
    v57 = v44;
    v100 = v60;
    v72 = core::ptr::null_mut__;
    v82 = a3 as *mut [u8; 16];
// label_1028cb3d4:
    v80 = v100;
    v93 = v57;
    v94 = v52;
    v99 = v141;
    loop {
      v19 = v151;
      v18 = v150;
      v17 = v149;
      v74 = v148;
      v52 = v147;
      v87 = v146;
      v11 = v145;
      v16 = v144;
      v15 = v143;
      v14 = v142;
      v13 = v140;
      v12 = v28;
      v70 = v101;
      v101 = v144;
      if v78 <= v28 {
        v76 = 0x2 as *mut *const ();
        if (0x2 as *mut [u8; 16]) <= v99 {
          v76 = &mut v99[-1][0xe] as *mut *const ();
        }
        if v76 != 0x2 as *mut *const () { // branch-flip
          if v76 != 0x1 as *mut *const () { // branch-flip
            if ((v76 == core::ptr::null_mut__ && (v145 != 0x2 as *mut u64)) && (v150 != core::ptr::null_mut__)) {
              v74 = v151;
              v78 = v150;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v78 as i64 * 0x15,1); // crossjump-dupe
            }
          }
          else if v147 != core::ptr::null_mut__ {
            v78 = v147;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v78 as i64 * 0x15,1);
          }
        }
        else if (0x2 as *mut [u8; 16]) <= v144 {
          (*(v145[4] as *mut *const ()))(v148,v146,v147);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v27);
        a3 = v82 as *mut *const ();
        if a4 as i32 == 0 {
          /* kuna: unstructured goto to label_1028cc0ec */ panic!("kuna: unstructured goto to label_1028cc0ec");
        }
        /* kuna: unstructured goto to label_1028cc07c */ panic!("kuna: unstructured goto to label_1028cc07c");
      }
      v71 = v72;
      if a4 as i32 == 0 {
        /* kuna: unstructured goto to label_1028cb4bc */ panic!("kuna: unstructured goto to label_1028cb4bc");
      }
      v57 = v102._0_8_ as *mut [u8; 16];
      if v103 != core::ptr::null_mut__ {
// label_1028cb514:
        v71 = v72;
        if v82 <= v12 {
          v30 = 0x1 as *mut [u8; 16];
          v172 = ((v80 != v82) | v72 as u8 ^ 0xff) & 1;
          v102._0_8_ = v57 as u64;
          v167 = 0xffffffffffffffff as *mut u64;
          v32 = _User_;
          v35 = 0x4 as *mut [u8; 16];
          v34 = core::ptr::null_mut__;
          v36 = v103;
          v165 = v57;
          v171 = v82;
          __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,&mut v30);
          v71 = 0x1 as *mut [u8; 16];
          v57 = v46;
          v80 = v82;
// label_1028cb4bc:
          v72 = v71;
          v100 = v80;
          if v75 != v1 {
            loop {
              v84._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(v75[2],v75[3]);
              v57 = SUB168(v84._0_16_,8);
              v103 = SUB168(v84._0_16_,0);
              if v57 != core::ptr::null_mut__ {
                v82 = *v75 as *mut [u8; 16];
                if v103 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1028cb4f4 */ panic!("kuna: unstructured goto to label_1028cb4f4");
                }
                v72 = v57;
              }
              v57 = v72;
              v75 = &mut v75[4];
              v72 = v57;
              if v75 == v1 {
                v103 = core::ptr::null_mut__;
                /* kuna: unstructured goto to label_1028cb5a4 */ panic!("kuna: unstructured goto to label_1028cb5a4");
              }
            }
          }
          v103 = core::ptr::null_mut__;
          v75 = v1;
          /* kuna: unstructured goto to label_1028cb5a4 */ panic!("kuna: unstructured goto to label_1028cb5a4");
        }
        /* kuna: unstructured goto to label_1028cb8b4 */ panic!("kuna: unstructured goto to label_1028cb8b4");
      }
// label_1028cb8b4:
      v100 = v80;
// label_1028cb5a4:
      v72 = v164;
      v102._0_8_ = v57 as u64;
      v76 = 0x2 as *mut *const ();
      if (0x2 as *mut [u8; 16]) <= v99 {
        v76 = &mut v99[-1][0xe] as *mut *const ();
      }
      v98 = v97;
      if v76 == 0x1 as *mut *const () {
        v73 = 0xf;
        if 0xf <= *(*v18 as *mut u64) {
          v73 = *(*v18 as *mut u64) - 0xf;
        }
        v101 = 0xffffffffffffffff as *mut [u8; 16];
        if v73 <= 0xd {
          if 1 << (v73 & 0x3f) & 0x2c01 != 0 { // branch-flip
            v101 = core::ptr::null_mut__;
          }
          else {
            if v73 != 1 {
              /* kuna: unstructured goto to label_1028cbc00 */ panic!("kuna: unstructured goto to label_1028cbc00");
            }
            v101 = 0x1 as *mut [u8; 16];
          }
          v88 = v12;
        }
// label_1028cbc00:
        if v70 != 0x2 as *mut [u8; 16] { // branch-flip
          v89 = v88;
        }
        else {
          (**(a5[2] as *mut *mut *const ()))(v90,v92,v91);
          v89 = v88;
        }
        /* kuna: unstructured goto to label_1028cbe98 */ panic!("kuna: unstructured goto to label_1028cbe98");
      }
      v10 = v71 as u8;
      if ((v76 == 0x6 as *mut *const () && (v64 & 1 != 0)) && ((*(*v15 as *mut i64) != -1 && (0 <= *(*v15 as *mut i64))))) {
        if v70 != 0x1 as *mut [u8; 16] {
          v89 = v12;
        }
        if v70 == 0x2 as *mut [u8; 16] {
          (**(a5[2] as *mut *mut *const ()))(v90,v92,v91);
        }
        v172 = v10 ^ 1 | (v100 != v89);
        v30 = 0x1 as *mut [u8; 16];
        v36 = 0x107e4c6a7 as *mut [u8; 16];
        v165 = 0x11 as *mut [u8; 16];
        v167 = 0xffffffffffffffff as *mut u64;
        v32 = 0x107e4c6b8 as *mut u8;
        v35 = 0x5 as *mut [u8; 16];
        v34 = core::ptr::null_mut__;
        v171 = v89;
        __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,&mut v30);
        v71 = 0x1 as *mut [u8; 16];
        v100 = v89;
// label_1028cbe94:
        v101 = 0x1 as *mut [u8; 16];
// label_1028cbe98:
        if (0x2 as *mut [u8; 16]) <= v99 {
          /* kuna: unstructured goto to label_1028cbec0 */ panic!("kuna: unstructured goto to label_1028cbec0");
        }
        if 2 <= v16 { // branch-flip
          (*(v11[4] as *mut *const ()))(v74,v87,v52);
        }
        else {
        }
        /* kuna: unstructured goto to label_1028cbf08 */ panic!("kuna: unstructured goto to label_1028cbf08");
      }
      v56 = v3;
      if v42 != core::ptr::null_mut__ {
        if v96 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1028cb6b4 */ panic!("kuna: unstructured goto to label_1028cb6b4");
        }
        v57 = *(v96[2] as *mut *mut [u8; 16]);
        v42 = v79;
        if v12 >= v57 {
          /* kuna: unstructured goto to label_1028cb678 */ panic!("kuna: unstructured goto to label_1028cb678");
        }
// label_1028cb608:
        if v3 != 0x2 {
          /* kuna: unstructured goto to label_1028cb6a8 */ panic!("kuna: unstructured goto to label_1028cb6a8");
        }
// label_1028cb614:
        v79 = v42;
        if ((v57 < v13 || v12 < *(&mut v96[1][8] as *mut *mut [u8; 16]) || ((0xb as *mut *const ()) < v76)) || (1 << (v76 as u64 & 0x3f) & 0x818 == 0)) {
          v56 = 0x2;
          /* kuna: unstructured goto to label_1028cb6bc */ panic!("kuna: unstructured goto to label_1028cb6bc");
        }
        if *(&mut v96[1][8] as *mut *mut [u8; 16]) != v12 { // branch-flip
          v42 = 0x1 as *mut [u8; 16];
          v101 = v70;
        }
        else {
          if v70 == 0x1 as *mut [u8; 16] {
            v31 = v96;
            v190 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v36,0x10939ab6f,&mut v31);
            v30 = 0x2 as *mut [u8; 16];
            v167 = 0xffffffffffffffff as *mut u64;
            v172 = ((v100 != v89) | v10 ^ 0xff) & 1;
            v32 = 0x107e4c6b8 as *mut u8;
            v35 = 0x5 as *mut [u8; 16];
            v34 = core::ptr::null_mut__;
            v171 = v89;
            __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,&mut v30);
            v100 = v89;
            v71 = 0x1 as *mut [u8; 16];
            /* kuna: unstructured goto to label_1028cbdb4 */ panic!("kuna: unstructured goto to label_1028cbdb4");
          }
          v42 = 0x1 as *mut [u8; 16];
          v101 = v70;
        }
        /* kuna: unstructured goto to label_1028cbe98 */ panic!("kuna: unstructured goto to label_1028cbe98");
      }
      if v79 != v54 { // branch-flip
        v42 = &mut v79[2][8] as *mut [u8; 16];
        v57 = *(v79[2] as *mut *mut [u8; 16]);
        v96 = v79;
        if v57 > v12 {
          /* kuna: unstructured goto to label_1028cb608 */ panic!("kuna: unstructured goto to label_1028cb608");
        }
// label_1028cb678:
        loop {
          v79 = v42;
          if v79 == v54 {
            /* kuna: unstructured goto to label_1028cb6b4 */ panic!("kuna: unstructured goto to label_1028cb6b4");
          }
          v42 = &mut v79[2][8] as *mut [u8; 16];
          v57 = *(v79[2] as *mut *mut [u8; 16]);
          if !(v57 <= v12) {
            break;
          }
        }
        v96 = v79;
        if v3 == 0x2 {
          /* kuna: unstructured goto to label_1028cb614 */ panic!("kuna: unstructured goto to label_1028cb614");
        }
// label_1028cb6a8:
        v79 = v42;
      }
      else {
// label_1028cb6b4:
        v96 = core::ptr::null_mut__;
      }
// label_1028cb6bc:
      if v76 != 0x2 as *mut *const () {
        v42 = 0x1 as *mut [u8; 16];
        if v76 != 0x4 as *mut *const () { // branch-flip
          v101 = v70;
        }
        else {
          if (v56 != b'\0' && (v70 == 0x1 as *mut [u8; 16])) {
            __RNvNtCs8IpwkmZUuEM_11thread_view7summary19tool_summary_header(&mut v31,a2,v14,a3,v78);
            if v31 != 0xffffffffffffffff as *mut [u8; 16] {
              v165 = v190 as *mut [u8; 16];
              v36 = v31;
              v166 = v191;
              v172 = ((v100 != v89) | v10 ^ 0xff) & 1;
              v30 = 0x2 as *mut [u8; 16];
              v167 = 0xffffffffffffffff as *mut u64;
              v32 = 0x107e4c6b8 as *mut u8;
              v35 = 0x5 as *mut [u8; 16];
              v34 = core::ptr::null_mut__;
              v171 = v89;
              __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,&mut v30);
              v100 = v89;
              v71 = 0x1 as *mut [u8; 16];
            }
            v42 = 0x1 as *mut [u8; 16];
            /* kuna: unstructured goto to label_1028cbe94 */ panic!("kuna: unstructured goto to label_1028cbe94");
          }
// label_1028cbdb4:
          v42 = 0x1 as *mut [u8; 16];
          v101 = v70;
        }
        /* kuna: unstructured goto to label_1028cbe98 */ panic!("kuna: unstructured goto to label_1028cbe98");
      }
      v30 = v99;
      v36 = v14;
      v165 = v15;
      v166 = v16;
      v167 = v11;
      v168 = v87;
      v169 = v52;
      v32 = v74;
      v35 = v17;
      v34 = v18;
      v170 = v19;
      v178 = v157;
      v179 = v158;
      v180 = v159;
      v182 = ((v160 as u64) >> 8) as [u8; 7];
      v181 = v160 as u8;
      v184 = ((v161 as u64) >> 8) as [u8; 7];
      v183 = v161 as u8;
      v187 = ((v162 as u64) >> 0x28) as [u8; 3];
      v186 = ((v162 as u64) >> 8) as i32;
      v185 = v162 as u8;
      v188 = v163;
      v189 = v164;
      v171 = v152;
      v173 = ((v153 as u64) >> 8) as [u8; 7];
      v172 = v153 as u8;
      v174 = v154;
      v175 = v155;
      v177 = SUB168(v156._0_16_,8);
      v176 = SUB168(v156._0_16_,0);
      v89 = v164;
      v42 = v71;
      if v16 != 0x2 as *mut [u8; 16] { // branch-flip
        if v70 != 0x2 as *mut [u8; 16] {
          /* kuna: unstructured goto to label_1028cb79c */ panic!("kuna: unstructured goto to label_1028cb79c");
        }
// label_1028cb7f0:
        (**(a5[2] as *mut *mut *const ()))(v90,v92,v91);
        v56 = v37 as u8;
        if v37 as u8 == 0xff {
          /* kuna: unstructured goto to label_1028cb7ac */ panic!("kuna: unstructured goto to label_1028cb7ac");
        }
// label_1028cb810:
        if v56 != v35 as u8 {
          /* kuna: unstructured goto to label_1028cb928 */ panic!("kuna: unstructured goto to label_1028cb928");
        }
        v41 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v33,&mut v34);
        v53 = 0; // branch-flip
        if v56 != 0x2 {
          v53 = v41;
        }
        else if v41 != 0 {
          if ((v126 as u8 == v188 as u8 && (v118 == v180)) && (v119 == v181)) {
            if v119 != b'\0' { // branch-flip
              if CONCAT17(v123,v122) == CONCAT17(v185,v184) && CONCAT17(v121,v120) == CONCAT17(v183,v182) {
// label_1028cb8fc:
                if v117 == v179 {
                  v53 = (v37._1_1_ == v35._1_1_) as u32;
                  /* kuna: unstructured goto to label_1028cb92c */ panic!("kuna: unstructured goto to label_1028cb92c");
                }
              }
            }
            else if (CONCAT17(v121,v120) == CONCAT17(v183,v182) && CONCAT17(v123,v122) == CONCAT17(v185,v184)) && v124 == v186 {
              /* kuna: unstructured goto to label_1028cb8fc */ panic!("kuna: unstructured goto to label_1028cb8fc");
            }
          }
// label_1028cb928:
          v53 = 0;
        }
// label_1028cb92c:
        v115 = v177;
        v116 = v178;
        v117 = v179;
        v118 = v180;
        v120 = v182;
        v119 = v181;
        v122 = v184;
        v121 = v183;
        v125 = v187;
        v124 = v186;
        v123 = v185;
        v126 = v188;
        v37 = v35;
        v33 = v34;
        v113 = v170;
        v114 = v171;
        v8._1_7_ = v173;
        v8[0] = v172;
        v8._8_8_ = v174;
        v9._8_8_ = v176;
        v9._0_8_ = v175;
        if v166 != core::ptr::null_mut__ {
          if v166 == 0x1 as *mut [u8; 16] {
            /* kuna: unstructured goto to label_1028cb95c */ panic!("kuna: unstructured goto to label_1028cb95c");
          }
          /* kuna: unstructured goto to label_1028cbc48 */ panic!("kuna: unstructured goto to label_1028cbc48");
        }
        if v53 & 1 != 0 { // branch-flip
// label_1028cb9b0:
          v59 = 0;
          v77 = _User_;
          v81 = 4;
        }
        else {
// label_1028cb974:
          v37 = v35;
          v33 = v34;
          v113 = v170;
          v114 = v171;
          v115 = v177;
          v116 = v178;
          v117 = v179;
          v118 = v180;
          v119 = v181;
          v120 = v182;
          v121 = v183;
          v122 = v184;
          v123 = v185;
          v124 = v186;
          v125 = v187;
          v126 = v188;
          v55 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(a2,&mut v35) as *mut i64;
          if ((v55 == core::ptr::null_mut__ || (*v55 != 0xf)) || (v55[3] == -1)) {
            /* kuna: unstructured goto to label_1028cb9b0 */ panic!("kuna: unstructured goto to label_1028cb9b0");
          }
          v59 = v55[4];
          v77 = _User_;
          v81 = 4;
          v42 = v55[5] as *mut [u8; 16];
        }
      }
      else {
        (*(*v11 as *mut *const ()))(&mut v31,&mut v32,v87,v52);
        v94 = v191;
        v95 = v190 as *mut [u8; 16];
        v93 = v192;
        v98 = v31;
        if v70 == 0x2 as *mut [u8; 16] {
          /* kuna: unstructured goto to label_1028cb7f0 */ panic!("kuna: unstructured goto to label_1028cb7f0");
        }
// label_1028cb79c:
        v56 = v37 as u8;
        if v37 as u8 != 0xff {
          /* kuna: unstructured goto to label_1028cb810 */ panic!("kuna: unstructured goto to label_1028cb810");
        }
// label_1028cb7ac:
        v115 = v177;
        v116 = v178;
        v117 = v179;
        v118 = v180;
        v120 = v182;
        v119 = v181;
        v122 = v184;
        v121 = v183;
        v125 = v187;
        v124 = v186;
        v123 = v185;
        v126 = v188;
        v37 = v35;
        v33 = v34;
        v113 = v170;
        v114 = v171;
        v8._1_7_ = v173;
        v8[0] = v172;
        v8._8_8_ = v174;
        v9._8_8_ = v176;
        v9._0_8_ = v175;
        if v166 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1028cb974 */ panic!("kuna: unstructured goto to label_1028cb974");
        }
        if v166 != 0x1 as *mut [u8; 16] {
          /* kuna: unstructured goto to label_1028cbc48 */ panic!("kuna: unstructured goto to label_1028cbc48");
        }
// label_1028cb95c:
        v59 = 0;
        v77 = 0x107e4c6b8 as *mut u8;
        v81 = 5;
        v37 = v35;
        v33 = v34;
        v113 = v170;
        v114 = v171;
        v115 = v177;
        v116 = v178;
        v117 = v179;
        v118 = v180;
        v119 = v181;
        v120 = v182;
        v121 = v183;
        v122 = v184;
        v123 = v185;
        v124 = v186;
        v125 = v187;
        v126 = v188;
      }
      v57 = a3 as *mut [u8; 16];
      if a3 <= v12 {
        v57 = v12;
      }
      v70 = v78;
      if v13 <= v78 {
        v70 = v13;
      }
      v84._0_16_ = __RNvNtCs8IpwkmZUuEM_11thread_view7summary18trim_summary_range(a2,v57,v70,v59 == 0);
      v80 = v189;
      if (v59 == 0 || v12 < a3 && (SUB168(v84._0_16_,8) <= SUB168(v84._0_16_,0))) {
        /* kuna: unstructured goto to label_1028cbc3c */ panic!("kuna: unstructured goto to label_1028cbc3c");
      }
      v199 = ((v100 != v189) | v10 ^ 0xff) & 1;
      v31 = core::ptr::null_mut__;
      v193 = 0xffffffffffffffff;
      v198 = v189;
      v190 = SUB168(v84._0_16_,0) as *mut *const ();
      v191 = SUB168(v84._0_16_,8);
      v192 = a2;
      v194 = v77;
      v195 = v81;
      v196 = v59;
      v197 = v42;
      __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,&mut v31);
      if (0x2 as *mut [u8; 16]) <= v166 {
        (*(v167[4] as *mut *const ()))(v32,v168,v169);
      }
      if (0x2 as *mut [u8; 16]) <= v99 {
        if v99 != 0x4 as *mut [u8; 16] { // branch-flip
          if v99 != 0x3 as *mut [u8; 16] { // branch-flip
            if ((v99 == 0x2 as *mut [u8; 16] && (v11 != 0x2 as *mut u64)) && (v18 != core::ptr::null_mut__)) {
              v74 = v19;
              v52 = v18;
// label_1028cb3fc:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v52 as i64 * 0x15,1);
            }
          }
          else if v52 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1028cb3fc */ panic!("kuna: unstructured goto to label_1028cb3fc");
          }
        }
        else if (0x2 as *mut [u8; 16]) <= v16 {
          (*(v11[4] as *mut *const ()))(v74,v87,v52);
        }
      }
      __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v28,v27);
      v42 = 0x1 as *mut [u8; 16];
      v72 = 0x1 as *mut [u8; 16];
      v91 = v94;
      v92 = v95;
      v90 = v93;
      v97 = v98;
      a4 = 0x1 as *mut *const ();
      v99 = v141;
      v57 = v45;
      a5 = v98;
      v71 = v42;
      v100 = v80;
      v70 = v95;
      if v141 == 0xffffffffffffffff as *mut [u8; 16] {
        /* kuna: unstructured goto to label_1028cc000 */ panic!("kuna: unstructured goto to label_1028cc000");
      }
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v27);
  v72 = core::ptr::null_mut__;
  v70 = 0xffffffffffffffff as *mut [u8; 16];
  a4 = v78 as *mut *const ();
  /* kuna: unstructured goto to label_1028cc0ec */ panic!("kuna: unstructured goto to label_1028cc0ec");
// label_1028cb2ac:
  v74 = &mut (*(v74 as *mut [u8; 16]))[1];
  v52 = v42;
  if v105 == v74 as *mut [u8; 16] {
    /* kuna: unstructured goto to label_1028cb2bc */ panic!("kuna: unstructured goto to label_1028cb2bc");
  }
  /* kuna: unstructured goto to label_1028cb29c */ panic!("kuna: unstructured goto to label_1028cb29c");
// label_1028cb2bc:
  v27._0_8_ = v21 as u64;
  v74 = v105 as *mut u8;
// label_1028cb2cc:
  v105 = v74 as *mut [u8; 16];
  if (0x2 as *mut [u8; 16]) <= v74 {
    if (0x15 as *mut [u8; 16]) <= v74 {
      /* kuna: unstructured goto to label_1028cdd88 */ panic!("kuna: unstructured goto to label_1028cdd88");
    }
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCsd3o7nXBhynO_6thread12TurnCommentsNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReversejENCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots0_0E0EB3f_(v79,v74,1,v27);
    v78 = a4 as *mut [u8; 16]; // crossjump-dupe
  }
  /* kuna: unstructured goto to label_1028cb2d0 */ panic!("kuna: unstructured goto to label_1028cb2d0");
// label_1028cb4f4:
  v75 = &mut v75[4];
  v72 = v71;
  if v103 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1028cb8b4 */ panic!("kuna: unstructured goto to label_1028cb8b4");
  }
  /* kuna: unstructured goto to label_1028cb514 */ panic!("kuna: unstructured goto to label_1028cb514");
// label_1028cbc3c:
  if (0x2 as *mut [u8; 16]) <= v166 {
// label_1028cbc48:
    (*(v167[4] as *mut *const ()))(v32,v168,v169);
  }
  v42 = 0x1 as *mut [u8; 16];
  v90 = v93;
  v91 = v94;
  a5 = v98;
  v92 = v95;
  v97 = v98;
  if v99 > (0x1 as *mut [u8; 16]) {
// label_1028cbec0:
    if v99 != 0x4 as *mut [u8; 16] { // branch-flip
      v98 = v97;
      if v99 != 0x3 as *mut [u8; 16] { // branch-flip
        if ((v99 != 0x2 as *mut [u8; 16] || (v11 == 0x2 as *mut u64)) || (v18 == core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_1028cbf08 */ panic!("kuna: unstructured goto to label_1028cbf08");
        }
        v74 = v19;
        v52 = v18;
      }
      else if v52 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1028cbf08 */ panic!("kuna: unstructured goto to label_1028cbf08");
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v52 as i64 * 0x15,1);
    }
    else if (0x2 as *mut [u8; 16]) <= v16 {
      (*(v11[4] as *mut *const ()))(v74,v87,v52);
    }
  }
// label_1028cbf08:
  v52 = v94;
  v57 = v93;
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v28,v27);
  a4 = 0x1 as *mut *const ();
  v97 = v98;
  v93 = v90;
  v94 = v91;
  v72 = v71;
  v70 = v92;
  if v141 == 0xffffffffffffffff as *mut [u8; 16] {
    /* kuna: unstructured goto to label_1028cc000 */ panic!("kuna: unstructured goto to label_1028cc000");
  }
  /* kuna: unstructured goto to label_1028cb3d4 */ panic!("kuna: unstructured goto to label_1028cb3d4");
// label_1028cc000:
  v95 = v70;
  a4 = 0x1 as *mut *const ();
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs8IpwkmZUuEM_11thread_view(v27);
  v91 = v94;
  v92 = v95;
  v90 = v93;
  v70 = v101;
  v72 = v71;
  v80 = v100;
  v97 = v98;
// label_1028cc07c:
  a1 = v72;
  a3 = v82 as *mut *const ();
  if v103 != core::ptr::null_mut__ {
    v64 = v72 as u8;
    v72 = 0x1 as *mut [u8; 16];
    v27._8_8_ = v103 as u64;
    v27._0_8_ = 1;
    v135 = ((v80 != v82) | v64 ^ 0xff) & 1;
    v129._0_8_ = v102._0_8_;
    v39._0_8_ = 0xffffffffffffffff;
    v131 = 0x107dc1944 as *mut [u8; 16];
    v132 = 4;
    v133 = 0;
    v134 = v82;
    __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,v27);
    v80 = v82;
// label_1028cc0ec:
    a1 = v72;
    if v75 != v1 {
      a1 = 0x1 as *mut [u8; 16];
      a4 = &mut v27;
      loop {
        v84._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(v75[2],v75[3]);
        if SUB168(v84._0_16_,8) != 0 && SUB168(v84._0_16_,0) != 0 {
          v79 = *v75 as *mut [u8; 16];
          v135 = ((v80 != v79) | v72 as u8 ^ 0xff) & 1;
          v27._8_8_ = SUB168(v84._0_16_,0);
          v27._0_8_ = 1;
          v129._0_8_ = SUB168(v84._0_16_,8);
          v39._0_8_ = 0xffffffffffffffff;
          v131 = 0x107dc1944 as *mut [u8; 16];
          v132 = 4;
          v133 = 0;
          v134 = v79;
          __RNCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots3_0B5_(&mut v29,v27);
          v72 = 0x1 as *mut [u8; 16];
          v80 = v79;
        }
        v75 = &mut v75[4];
        if !(v75 != v1) {
          break;
        }
      }
      a3 = v72 as *mut *const ();
    }
  }
  if v70 == 0x2 as *mut [u8; 16] {
    (**(a5[2] as *mut *mut *const ()))(v90,v92,v91);
  }
  v78 = v109;
  v59 = v108;
  if v109 == core::ptr::null_mut__ {
    *(*a0 as *mut u64) = 0;
    *(&mut (*a0)[8] as *mut u64) = 1;
    *(a0[1] as *mut u64) = 0;
    /* kuna: unstructured goto to label_1028cd9cc */ panic!("kuna: unstructured goto to label_1028cd9cc");
  }
  a6 = core::ptr::null_mut__;
  v52 = core::ptr::null_mut__;
  loop {
    v67 = v108 + v52 as i64 * 0x18;
    v65 = *((v67 + 0x10) as *mut i64);
    if v65 != 0 { // branch-flip
      v63 = 0;
      v55 = (*((v67 + 8) as *mut i64) + 0x30) as *mut i64;
      loop {
        if v55[2] != 5 { // branch-flip
          if v55[2] != 4 { // branch-flip
            v67 = 0;
          }
          else {
            v67 = 0;
            if *(v55[1] as *mut i32) == 0x72657355 {
              v67 = 0x17;
            }
          }
        }
        else {
          v67 = 0;
          if *(v55[1] as *mut i32) == 0x6e656741 && *(&mut (v55[1] as *mut i32)[1] as *mut u8) == b't' {
            v67 = 0x18;
          }
        }
        if v55[-2] != -1 {
          v67 = *v55;
        }
        if *(&mut v55[6] as *mut u8) == b'\0' {
          v67 = 0;
        }
        v69 = v55[-6];
        if v55[3] != 0 {
          if v69 != 2 { // branch-flip
            if v69 != 1 { // branch-flip
              v43 = 0;
              if (v55[-5] as u64) <= (v55[-4] as u64) {
                v43 = v55[-4] - v55[-5];
              }
            }
            else {
              v43 = v55[-4];
            }
          }
          else {
            v43 = v55[-3];
          }
          v62 = 2;
          if v43 != 0 {
            v62 = 3;
          }
          v67 = v55[4] + v67 + v62 + 1;
        }
        if v69 != 2 { // branch-flip
          if v69 != 1 { // branch-flip
            v69 = 0;
            if (v55[-5] as u64) <= (v55[-4] as u64) {
              v69 = v55[-4] - v55[-5];
            }
          }
          else {
            v69 = v55[-4];
          }
        }
        else {
          v69 = v55[-3];
        }
        v55 = &mut v55[0xd];
        v63 = v63 + v67 + v69 + 2;
        v65 -= 1;
        if !(v65 != 0) {
          break;
        }
      }
    }
    else {
      v63 = 0;
    }
    v52 = &mut (*v52)[1] as *mut [u8; 16];
    a6 = &mut (*a6)[v63] as *mut [u8; 16];
    if !(v52 != v109) {
      break;
    }
  }
  if a6 <= a7 { // branch-flip
    if 0 <= (a6 as i64) { // branch-flip
      if a6 == core::ptr::null_mut__ {
        v52 = 0x1 as *mut [u8; 16];
// label_1028ccb50:
        v87 = dat_106fe71f8;
        v79 = dat_106fe71f0;
        v84._0_16_ = dat_106fe7120;
        v65 = v59 + v78 as i64 * 0x18;
        v165 = core::ptr::null_mut__;
        v103 = dat_106fe71f0;
        v102._0_16_ = dat_106fe7120;
        v30 = a6;
        v36 = v52;
        loop {
          v75 = (v59 + 8) as *mut u64;
          v55 = (v59 + 0x10) as *mut i64;
          v59 += 0x18;
          v78 = &mut (*v75 as *mut [u8; 16])[3][8] as *mut [u8; 16];
          v67 = *v55 * 0x68;
          v52 = *v75 as *mut [u8; 16];
          while v67 != 0 {
            v63 = *(v52[4] as *mut i64);
            if v63 != 5 { // branch-flip
              if v63 == 4 {
                v40 = **(*v78 as *mut *mut i32) == 0x72657355;
                v42 = 0x17 as *mut [u8; 16];
                /* kuna: unstructured goto to label_1028ccccc */ panic!("kuna: unstructured goto to label_1028ccccc");
              }
              v57 = core::ptr::null_mut__;
            }
            else {
              v40 = **(*v78 as *mut *mut i32) == 0x6e656741 && *(&mut (*(*v78 as *mut *mut i32))[1] as *mut u8) == b't';
              v42 = 0x18 as *mut [u8; 16];
// label_1028ccccc:
              v57 = core::ptr::null_mut__;
              if v40 {
                v57 = v42;
              }
            }
            v3 = v52[6][0];
            v69 = *(v52[2] as *mut i64);
            a1 = *(v52[3] as *mut *mut [u8; 16]);
            if v69 != -1 {
              v57 = a1;
            }
            a4 = *(&mut v52[4][8] as *mut *mut *const ());
            a3 = *(v52[5] as *mut *mut *const ());
            if v3 == b'\0' {
              v57 = core::ptr::null_mut__;
            }
            v43 = *(*v52 as *mut i64);
            if a4 as *mut [u8; 16] != core::ptr::null_mut__ {
              if v43 != 2 { // branch-flip
                if v43 != 1 { // branch-flip
                  v62 = 0;
                  if *(v78[-3] as *mut u64) <= *(&mut v78[-3][8] as *mut u64) {
                    v62 = *(&mut v78[-3][8] as *mut u64) - *(v78[-3] as *mut u64);
                  }
                }
                else {
                  v62 = *(&mut v78[-3][8] as *mut i64);
                }
              }
              else {
                v62 = *(v78[-2] as *mut i64);
              }
              v2 = 2;
              if v62 != 0 {
                v2 = 3;
              }
              v57 = &mut (*v57)[&mut (*(a3 as *mut [u8; 16]))[v2 + 1] as i64] as *mut [u8; 16];
            }
            if v43 != 2 { // branch-flip
              if v43 != 1 { // branch-flip
                v62 = 0;
                if *(v78[-3] as *mut u64) <= *(&mut v78[-3][8] as *mut u64) {
                  v62 = *(&mut v78[-3][8] as *mut u64) - *(v78[-3] as *mut u64);
                }
              }
              else {
                v62 = *(&mut v78[-3][8] as *mut i64);
              }
            }
            else {
              v62 = *(v78[-2] as *mut i64);
            }
            v31 = &mut (*v57)[v62 + 2] as *mut [u8; 16];
            v37 = v165;
            a5 = *(&mut v52[2][8] as *mut *mut [u8; 16]);
            if v63 != 5 { // branch-flip
              if v63 != 4 {
                v42 = core::ptr::null_mut__;
                v57 = 0x1 as *mut [u8; 16];
                /* kuna: unstructured goto to label_1028cce0c */ panic!("kuna: unstructured goto to label_1028cce0c");
              }
              v40 = **(*v78 as *mut *mut i32) == 0x72657355;
              v42 = core::ptr::null_mut__;
              if v40 {
                v42 = 0x17 as *mut [u8; 16];
              }
              v57 = 0x107e4d4ed as *mut [u8; 16];
              if !v40 {
                v57 = 0x1 as *mut [u8; 16];
              }
              if v43 != 2 {
                /* kuna: unstructured goto to label_1028cce24 */ panic!("kuna: unstructured goto to label_1028cce24");
              }
// label_1028ccbac:
              v127 = *(&mut v78[-3][8] as *mut *mut [u8; 16]);
              v128 = *(v78[-2] as *mut *mut [u8; 16]);
// label_1028ccbb0:
              v26 = 0xffffffffffffffff as *mut [u8; 16];
            }
            else {
              v40 = **(*v78 as *mut *mut i32) != 0x6e656741;
              v5 = *(&mut (*(*v78 as *mut *mut i32))[1] as *mut u8) != b't';
              v42 = core::ptr::null_mut__;
              if !v40 && !v5 {
                v42 = 0x18 as *mut [u8; 16];
              }
              v57 = 0x107e4d4d5 as *mut [u8; 16];
              if v40 || v5 {
                v57 = 0x1 as *mut [u8; 16];
              }
// label_1028cce0c:
              if v43 == 2 {
                /* kuna: unstructured goto to label_1028ccbac */ panic!("kuna: unstructured goto to label_1028ccbac");
              }
// label_1028cce24:
              if v43 == 1 {
                v127 = *(v78[-3] as *mut *mut [u8; 16]);
                v128 = *(&mut v78[-3][8] as *mut *mut [u8; 16]);
                /* kuna: unstructured goto to label_1028ccbb0 */ panic!("kuna: unstructured goto to label_1028ccbb0");
              }
              __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(&mut v26,*(v78[-2] as *mut u64),*(v78[-3] as *mut u64),*(&mut v78[-3][8] as *mut u64),s_109649658);
            }
            v131 = v42;
            v130 = v57;
            if v69 != -1 {
              v131 = a1;
              v130 = a5;
            }
            if v3 == b'\0' {
              v130 = core::ptr::null_mut__;
            }
            a6 = &mut v52[6][8] as *mut [u8; 16];
            v132 = 0;
            v136 = 0;
            v137 = v52;
            v138 = a4 as *mut [u8; 16];
            v139 = a3 as *mut [u8; 16];
            memcpy(v38,&mut v26,0x1b8);
            v27._8_8_ = v87;
            v27._0_8_ = v79 as u64;
            v129._8_8_ = 0x107e4d4d3;
            v129._0_8_ = 1;
            v39._0_16_ = v84._0_16_;
            v28 = &mut v30 as *mut [u8; 16];
            v140 = &mut v31 as *mut [u8; 16];
            v141 = &mut v37 as *mut [u8; 16];
            v78 = &mut v78[6][8] as *mut [u8; 16];
            v67 -= 0x68;
            v52 = a6;
            if __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chainINtB5_5ChainIBP_IBP_INtNtBb_6option8IntoIterReEINtNtB7_7flatten7FlatMapB18_AB1w_j3_NCNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB2g_14SummarySection6header0EEINtCsknfV4jl7Zik_6either6EitherINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEINtNtNtB9_7sources4once4OnceB1w_EEEINtNtNtBb_5array4iter8IntoIterB1w_Kj1_EENtNtNtB9_6traits8iterator8Iterator8try_folduNCINvNvB6S_3all5checkB1w_NCNvB2d_16append_prefix_to0E0INtNtNtBb_3ops12control_flow11ControlFlowuEEB2i_(v27,&mut v28) != 0 {
              v52 = SUB168(__RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__self_append_prefix_to_output__self_len____,0x3b,s_1096496d0),8);
              v59 = v58;
              v65 = v61;
              v67 = v68;
              v80 = a6;
              /* kuna: unstructured goto to label_1028cce70 */ panic!("kuna: unstructured goto to label_1028cce70");
            }
          }
          if !(v59 != v65) {
            break;
          }
        }
// label_1028cd9b0:
        v7._8_8_ = v36 as u64;
        v7._0_8_ = v30 as u64;
        *a0 = v7._0_16_;
        *(a0[1] as *mut *mut [u8; 16]) = v165;
// label_1028cd9cc:
        if (v24._8_8_ != 0 && (v59 = v24._8_8_ * 0x11 + 0x19, v59 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24._0_8_ + v24._8_8_ * -0x10 + -0x10,v59,8);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecIBw_NtNtCs8IpwkmZUuEM_11thread_view7summary14SummarySectionEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBN_(&mut v23);
        if v23 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v108,v23 * 0x18,8);
        }
        if v107 != 0 {
          v75 = &mut v106[2];
          v73 = v107;
          loop {
            if v75[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v75,v75[-1],1);
            }
            v75 = &mut v75[4];
            v73 -= 1;
            if !(v73 != 0) {
              break;
            }
          }
        }
        if v22 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106,v22 << 5,8);
        }
        if v105 != core::ptr::null_mut__ {
          v76 = &mut (*v104)[8] as *mut *const ();
          v79 = v105;
          loop {
            if *(&mut v76[-8] as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v76 as *mut u64),*(&mut v76[-8] as *mut i64) << 4,1);
            }
            v76 = &mut v76[0x20];
            v79 = &mut v79[-1][0xf] as *mut [u8; 16];
            if !(v79 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v20 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v20 << 5,8);
          return;
        }
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a1 = 0x1 as *mut [u8; 16];
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut [u8; 16];
      if v52 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1028ccb50 */ panic!("kuna: unstructured goto to label_1028ccb50");
      }
    }
    else {
      a1 = core::ptr::null_mut__;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,a6);
  }
  else {
    v79 = &mut v109[-1][0xf] as *mut [u8; 16];
    if v79 != core::ptr::null_mut__ {
      v55 = (v108 + v109 as i64 * 0x18 + -8) as *mut i64;
      a5 = v79;
      loop {
        if v109 <= a5 {
          /* kuna: unstructured goto to label_1028cdd24 */ panic!("kuna: unstructured goto to label_1028cdd24");
        }
        if *v55 == 0 {
          /* kuna: unstructured goto to label_1028cdd10 */ panic!("kuna: unstructured goto to label_1028cdd10");
        }
        if *((v55[-1] + 0x40) as *mut i64) == 4 {
          v53 = **((v55[-1] + 0x38) as *mut *mut u32);
          v53 = (v53 & 0xff00ff00) >> 8 | (v53 & 0xff00ff) << 8;
          v41 = v53 >> 0x10 | v53 << 0x10;
          v53 = (0x55736572 < v41) as u32;
          if v41 <= 0x55736571 {
            v53 = 0xffffffff;
          }
          if v53 == 0 {
            /* kuna: unstructured goto to label_1028cc3fc */ panic!("kuna: unstructured goto to label_1028cc3fc");
          }
        }
        v55 = &mut v55[-3];
        a5 = &mut a5[-1][0xf] as *mut [u8; 16];
        if !(a5 != core::ptr::null_mut__) {
          break;
        }
      }
    }
  }
  if *((v59 + 0x10) as *mut i64) != 0 { // branch-flip
    a5 = v79;
    if *((*((v59 + 8) as *mut i64) + 0x40) as *mut i64) == 4 {
      v53 = **((*((v59 + 8) as *mut i64) + 0x38) as *mut *mut u32);
      v53 = (v53 & 0xff00ff00) >> 8 | (v53 & 0xff00ff) << 8;
      v41 = v53 >> 0x10 | v53 << 0x10;
      v53 = (0x55736572 < v41) as u32;
      if v41 <= 0x55736571 {
        v53 = 0xffffffff;
      }
      a5 = core::ptr::null_mut__;
      if v53 != 0 {
        a5 = v79;
      }
    }
// label_1028cc3fc:
    v113 = (v113 as u64 & 0xffffffffffffff00) as *mut u8;
    v37 = a5;
    v33 = v79;
    a6 = __RINvXsd_NtNtCs8Mbv00yxnRz_4core4iter5rangeINtNtNtBa_3ops5range14RangeInclusivejENtNtNtB8_6traits8iterator8Iterator4foldjNCINvNtNtB8_8adapters3map8map_foldjjjNCINvNtCs8IpwkmZUuEM_11thread_view7summary21summarize_soft_groupsNCNvB2A_23summarize_soft_snapshots4_0E0NCINvXsK_NtB1k_5accumjNtB4k_3Sum3sumINtB1Z_3MapBE_B2v_EE0E0EB2C_(&mut v37,v59,v78) as *mut [u8; 16];
    if a5 != core::ptr::null_mut__ {
      v87 = 0;
      if v109 != core::ptr::null_mut__ {
        v84._0_16_ = v24._0_16_;
        v6._0_16_ = v110._0_16_;
        v42 = v30;
        if *((v108 + 0x10) as *mut i64) != 0 {
          if v110._8_8_ != 0 {
            v65 = 0;
            v67 = *((*((v108 + 8) as *mut i64) + 0x58) as *mut i64);
            v66 = v67 * 0x517cc1b727220a95;
            v64 = (v66 >> 0x39) as u8;
            v66 &= v24._8_8_;
            v87 = *((v24._0_8_ + v66) as *mut u64);
            v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
            loop {
              if v73 != 0 {
                v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                if v67 != *((v63 + -0x10) as *mut i64) {
                  v73 = v73 - 1 & v73;
                  continue;
                }
                v52 = *((v63 + -8) as *mut *mut [u8; 16]);
                /* kuna: unstructured goto to label_1028cc514 */ panic!("kuna: unstructured goto to label_1028cc514");
              }
              if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v65 += 8;
              v66 = v66 + v65 & v24._8_8_;
              v87 = *((v24._0_8_ + v66) as *mut u64);
              v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
            }
          }
          v52 = (v25 + 1) as *mut [u8; 16];
// label_1028cc514:
          a1 = &mut a5[-1][0xf] as *mut [u8; 16];
          if v109 <= a1 {
            /* kuna: unstructured goto to label_1028cdd78 */ panic!("kuna: unstructured goto to label_1028cdd78");
          }
          a1 = &mut a5[-1][0xf] as *mut [u8; 16];
          v65 = v108 + a1 as i64 * 0x18;
          if *((v65 + 0x10) as *mut i64) != 0 {
            if v110._8_8_ != 0 {
              v67 = 0;
              v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
              v66 = v65 * 0x517cc1b727220a95;
              v64 = (v66 >> 0x39) as u8;
              v66 &= v24._8_8_;
              v87 = *((v24._0_8_ + v66) as *mut u64);
              v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
              loop {
                if v73 != 0 {
                  v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                  v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                  v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                  if v65 != *((v63 + -0x10) as *mut i64) {
                    v73 = v73 - 1 & v73;
                    continue;
                  }
                  v28 = *((v63 + -8) as *mut *mut [u8; 16]);
                  /* kuna: unstructured goto to label_1028cc610 */ panic!("kuna: unstructured goto to label_1028cc610");
                }
                if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v67 += 8;
                v66 = v66 + v67 & v24._8_8_;
                v87 = *((v24._0_8_ + v66) as *mut u64);
                v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
              }
            }
            v28 = &mut (*a5)[v25] as *mut [u8; 16];
// label_1028cc610:
            if v52 != v28 { // branch-flip
              v129._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
              v129._0_8_ = &mut v28 as u64;
              v87 = 0x10939ac14;
            }
            else {
              v87 = 0x10939ac35;
            }
            v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
            v27._0_8_ = &mut v30 as u64;
            a4 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            v30 = v52;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,v87,v27);
            v52 = (a7 as i64 - v128 as i64) as *mut [u8; 16];
            if v128 <= a7 { // branch-flip
              if v26 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
              }
            }
            else {
              if v26 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
              }
              v52 = a7;
            }
            if v52 < a6 {
              /* kuna: unstructured goto to label_1028cc6c8 */ panic!("kuna: unstructured goto to label_1028cc6c8");
            }
            a3 = (a7 as i64 - a6 as i64) as *mut [u8; 16];
            a6 = *((v59 + 8) as *mut *mut [u8; 16]);
            v80 = *((v59 + 0x10) as *mut *mut [u8; 16]);
            if v80 != core::ptr::null_mut__ { // branch-flip
              v52 = core::ptr::null_mut__;
              v79 = a6;
              v72 = v80;
              loop {
                v52 = &mut (*v52)[__RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(v79)] as *mut [u8; 16];
                v79 = &mut v79[6][8] as *mut [u8; 16];
                v72 = &mut v72[-1][0xf] as *mut [u8; 16];
                v57 = v109;
                v84._0_16_ = v24._0_16_;
                v6._0_16_ = v110._0_16_;
                v42 = v30;
                if !(v72 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            else {
              v52 = core::ptr::null_mut__;
              v57 = v109;
              v84._0_16_ = v24._0_16_;
              v6._0_16_ = v110._0_16_;
              v42 = v30;
            }
            v109 = v57;
            v24._0_16_ = v84._0_16_;
            v110._0_16_ = v6._0_16_;
            v30 = v42;
            if a5 == 0x1 as *mut [u8; 16] {
// label_1028cd2b0:
              if a3 < v52 {
                /* kuna: unstructured goto to label_1028cc86c */ panic!("kuna: unstructured goto to label_1028cc86c");
              }
              v65 = 0;
              while v80 != core::ptr::null_mut__ {
                v65 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(a6) + v65;
                a6 = &mut a6[6][8] as *mut [u8; 16];
                v80 = &mut v80[-1][0xf] as *mut [u8; 16];
              }
              a3 = (a3 as i64 - v65) as *mut [u8; 16];
              a6 = 0x1 as *mut [u8; 16];
              v80 = core::ptr::null_mut__;
              if (0x2 as *mut [u8; 16]) <= a5 {
                /* kuna: unstructured goto to label_1028cd2e8 */ panic!("kuna: unstructured goto to label_1028cd2e8");
              }
              /* kuna: unstructured goto to label_1028cd680 */ panic!("kuna: unstructured goto to label_1028cd680");
            }
            if v57 <= (0x1 as *mut [u8; 16]) {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(1,v57,s_1096494d8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            if *((v108 + 0x28) as *mut i64) != 0 {
              v110._8_8_ = SUB168(v6._0_16_ >> 0x40,0);
              v24._0_8_ = SUB168(v84._0_16_,0);
              v24._8_8_ = SUB168(v84._0_16_ >> 0x40,0);
              if v110._8_8_ != 0 {
                v65 = 0;
                v67 = *((*((v108 + 0x20) as *mut i64) + 0x58) as *mut i64);
                v66 = v67 * 0x517cc1b727220a95;
                v64 = (v66 >> 0x39) as u8;
                v66 &= v24._8_8_;
                v87 = *((v24._0_8_ + v66) as *mut u64);
                v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
                loop {
                  if v73 != 0 {
                    v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                    v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                    v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                    if v67 != *((v63 + -0x10) as *mut i64) {
                      v73 = v73 - 1 & v73;
                      continue;
                    }
                    v30 = *((v63 + -8) as *mut *mut [u8; 16]);
                    /* kuna: unstructured goto to label_1028cd150 */ panic!("kuna: unstructured goto to label_1028cd150");
                  }
                  if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                    break;
                  }
                  v65 += 8;
                  v66 = v66 + v65 & v24._8_8_;
                  v87 = *((v24._0_8_ + v66) as *mut u64);
                  v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
                }
              }
              v30 = (v25 + 2) as *mut [u8; 16];
// label_1028cd150:
              if v57 <= a1 {
                /* kuna: unstructured goto to label_1028cdd78 */ panic!("kuna: unstructured goto to label_1028cdd78");
              }
              v65 = v108 + a1 as i64 * 0x18;
              if *((v65 + 0x10) as *mut i64) != 0 {
                if v110._8_8_ != 0 {
                  v67 = 0;
                  v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
                  v66 = v65 * 0x517cc1b727220a95;
                  v64 = (v66 >> 0x39) as u8;
                  v66 &= v24._8_8_;
                  v87 = *((v24._0_8_ + v66) as *mut u64);
                  v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
                  loop {
                    if v73 != 0 {
                      v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                      v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                      if v65 != *((v63 + -0x10) as *mut i64) {
                        v73 = v73 - 1 & v73;
                        continue;
                      }
                      v28 = *((v63 + -8) as *mut *mut [u8; 16]);
                      /* kuna: unstructured goto to label_1028cd224 */ panic!("kuna: unstructured goto to label_1028cd224");
                    }
                    if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                      break;
                    }
                    v67 += 8;
                    v66 = v66 + v67 & v24._8_8_;
                    v87 = *((v24._0_8_ + v66) as *mut u64);
                    v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
                  }
                }
                v28 = &mut (*a5)[v25] as *mut [u8; 16];
// label_1028cd224:
                if v30 != v28 { // branch-flip
                  v129._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
                  v129._0_8_ = &mut v28 as u64;
                  v87 = 0x10939ac14;
                }
                else {
                  v87 = 0x10939ac35;
                }
                v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
                v27._0_8_ = &mut v30 as u64;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,v87,v27);
                if v128 <= a7 { // branch-flip
                  v52 = &mut (*v128)[v52 as i64] as *mut [u8; 16];
                  if v26 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
                  }
                }
                else if v26 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
                }
                /* kuna: unstructured goto to label_1028cd2b0 */ panic!("kuna: unstructured goto to label_1028cd2b0");
              }
            }
          }
        }
        /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
      }
      /* kuna: unstructured goto to label_1028cdd48 */ panic!("kuna: unstructured goto to label_1028cdd48");
    }
    a3 = (a7 as i64 - a6 as i64) as *mut [u8; 16];
    v52 = a7;
    if a7 < a6 {
// label_1028cc6c8:
      v30 = core::ptr::null_mut__;
      v36 = 0x1 as *mut [u8; 16];
      v165 = core::ptr::null_mut__;
      a6 = &mut (*a5)[1] as *mut [u8; 16];
      v141 = (v141 as u64 & 0xffffffffffffff00) as *mut [u8; 16];
      v28 = a6;
      v140 = v79;
      v57 = __RINvXsd_NtNtCs8Mbv00yxnRz_4core4iter5rangeINtNtNtBa_3ops5range14RangeInclusivejENtNtNtB8_6traits8iterator8Iterator4foldjNCINvNtNtB8_8adapters3map8map_foldjjjNCINvNtCs8IpwkmZUuEM_11thread_view7summary21summarize_soft_groupsNCNvB2A_23summarize_soft_snapshots4_0E0NCINvXsK_NtB1k_5accumjNtB4k_3Sum3sumINtB1Z_3MapBE_B2v_EE0E0EB2C_(&mut v28,v59,v78) as *mut [u8; 16];
      v42 = ((v52 as u64) >> 1) as *mut [u8; 16];
      if v57 <= (((v52 as u64) >> 1) as *mut [u8; 16]) {
        v42 = v57;
      }
      v57 = core::ptr::null_mut__;
      if v42 <= v52 {
        v57 = (v52 as i64 - v42 as i64) as *mut [u8; 16];
      }
      if v79 <= a5 {
        v57 = v52;
      }
      if v78 <= a5 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a5,v78,s_1096479d8);
        v57 = v51;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(1,v57,s_1096494d8);
      }
      a1 = 0x18 as *mut [u8; 16];
      v65 = v59 + a5 as i64 * 0x18;
      __RNvNtCs8IpwkmZUuEM_11thread_view7summary17append_soft_group(*((v65 + 8) as *mut u64),*((v65 + 0x10) as *mut u64),v57,0x107e4c689,0x1e,&mut v30);
      if a6 != v78 {
        v80 = (v59 + v78 as i64 * 0x18) as *mut [u8; 16];
        a4 = 0x18 as *mut *const ();
        v65 = a6 as i64 * 0x18;
        a6 = &mut a5[-1][0xf] as *mut [u8; 16];
        a1 = 0x107e4c689 as *mut [u8; 16];
        a3 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v78 = (v59 + v65) as *mut [u8; 16];
        loop {
          v79 = core::ptr::null_mut__;
          if v165 <= a7 {
            v79 = (a7 as i64 - v165 as i64) as *mut [u8; 16];
          }
          if a5 != core::ptr::null_mut__ {
            v87 = 0;
            if v109 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1028cdd48 */ panic!("kuna: unstructured goto to label_1028cdd48");
            }
            v84._0_16_ = v24._0_16_;
            v6._0_16_ = v110._0_16_;
            v42 = v30;
            if *((v108 + 0x10) as *mut i64) == 0 {
              /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
            }
            if v110._8_8_ != 0 {
              v59 = 0;
              v65 = *((*((v108 + 8) as *mut i64) + 0x58) as *mut i64);
              v66 = v65 * 0x517cc1b727220a95;
              v64 = (v66 >> 0x39) as u8;
              v66 &= v24._8_8_;
              v83._0_8_ = *((v24._0_8_ + v66) as *mut u64);
              v83._8_8_ = 0;
              v73 = CONCAT17(-((v83._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v83._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v83._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v83._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v83._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v83._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v83._0_8_ >> 8) as u8 == v64),-(v83._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
              loop {
                if v73 != 0 {
                  v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                  v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                  v67 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                  if v65 != *((v67 + -0x10) as *mut i64) {
                    v73 = v73 - 1 & v73;
                    continue;
                  }
                  v52 = *((v67 + -8) as *mut *mut [u8; 16]);
                  /* kuna: unstructured goto to label_1028cc9d4 */ panic!("kuna: unstructured goto to label_1028cc9d4");
                }
                if NEON_umaxv(CONCAT17(-(SUB161(v83._0_16_,7) == 0xff),CONCAT16(-(SUB161(v83._0_16_,6) == 0xff),CONCAT15(-(SUB161(v83._0_16_,5) == 0xff),CONCAT14(-(SUB161(v83._0_16_,4) == 0xff),CONCAT13(-(SUB161(v83._0_16_,3) == 0xff),CONCAT12(-(SUB161(v83._0_16_,2) == 0xff),CONCAT11(-(SUB161(v83._0_16_,1) == 0xff),-(SUB161(v83._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v59 += 8;
                v66 = v66 + v59 & v24._8_8_;
                v83._0_8_ = *((v24._0_8_ + v66) as *mut u64);
                v83._8_8_ = 0;
                v73 = CONCAT17(-((v83._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v83._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v83._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v83._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v83._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v83._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v83._0_8_ >> 8) as u8 == v64),-(v83._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
              }
            }
            v52 = (v25 + 1) as *mut [u8; 16];
// label_1028cc9d4:
            v57 = v109;
            if v109 <= a6 {
              /* kuna: unstructured goto to label_1028cdd38 */ panic!("kuna: unstructured goto to label_1028cdd38");
            }
            v59 = v108 + a6 as i64 * 0x18;
            if *((v59 + 0x10) as *mut i64) == 0 {
              /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
            }
            if v110._8_8_ != 0 {
              v65 = 0;
              v59 = *((*((v59 + 8) as *mut i64) + 0x58) as *mut i64);
              v66 = v59 * 0x517cc1b727220a95;
              v64 = (v66 >> 0x39) as u8;
              v66 &= v24._8_8_;
              v84._0_8_ = *((v24._0_8_ + v66) as *mut u64);
              v84._8_8_ = 0;
              v73 = CONCAT17(-((v84._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v84._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v84._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v84._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v84._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v84._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v84._0_8_ >> 8) as u8 == v64),-(v84._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
              loop {
                if v73 != 0 {
                  v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                  v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                  v67 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                  if v59 != *((v67 + -0x10) as *mut i64) {
                    v73 = v73 - 1 & v73;
                    continue;
                  }
                  v31 = *((v67 + -8) as *mut *mut [u8; 16]);
                  /* kuna: unstructured goto to label_1028ccaf8 */ panic!("kuna: unstructured goto to label_1028ccaf8");
                }
                if NEON_umaxv(CONCAT17(-(SUB161(v84._0_16_,7) == 0xff),CONCAT16(-(SUB161(v84._0_16_,6) == 0xff),CONCAT15(-(SUB161(v84._0_16_,5) == 0xff),CONCAT14(-(SUB161(v84._0_16_,4) == 0xff),CONCAT13(-(SUB161(v84._0_16_,3) == 0xff),CONCAT12(-(SUB161(v84._0_16_,2) == 0xff),CONCAT11(-(SUB161(v84._0_16_,1) == 0xff),-(SUB161(v84._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v65 += 8;
                v66 = v66 + v65 & v24._8_8_;
                v84._0_8_ = *((v24._0_8_ + v66) as *mut u64);
                v84._8_8_ = 0;
                v73 = CONCAT17(-((v84._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v84._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v84._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v84._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v84._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v84._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v84._0_8_ >> 8) as u8 == v64),-(v84._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
              }
            }
            v31 = &mut (*a5)[v25] as *mut [u8; 16];
// label_1028ccaf8:
            v29 = v52;
            if v52 != v31 { // branch-flip
              v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
              v27._0_8_ = &mut v29 as u64;
              v129._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
              v129._0_8_ = &mut v31 as u64;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10939ac14,v27);
            }
            else {
              v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
              v27._0_8_ = &mut v29 as u64;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10939ac35,v27);
            }
            if v128 <= a7 {
              v40 = v128 <= v79;
              v52 = (v79 as i64 - v128 as i64) as *mut [u8; 16];
              v79 = core::ptr::null_mut__;
              if v40 {
                v79 = v52;
              }
            }
            if v26 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
            }
          }
          v52 = &mut v78[1];
          __RNvNtCs8IpwkmZUuEM_11thread_view7summary17append_soft_group(*(&mut (*v78)[8] as *mut u64),*(v78[1] as *mut u64),v79,0x107e4c689,0x1e,&mut v30);
          v78 = &mut (*v52)[8] as *mut [u8; 16];
          if !(&mut (*v52)[8] as *mut [u8; 16] != v80) {
            break;
          }
        }
      }
      v78 = a0;
      if a5 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1028cd04c */ panic!("kuna: unstructured goto to label_1028cd04c");
      }
      v87 = 0;
      if v109 != core::ptr::null_mut__ {
        v84._0_16_ = v24._0_16_;
        v6._0_16_ = v110._0_16_;
        v42 = v30;
        if *((v108 + 0x10) as *mut i64) != 0 {
          v52 = v109;
          v59 = v110._8_8_;
          v65 = v108;
          v57 = a7;
          if v110._8_8_ != 0 {
            v63 = 0;
            v69 = *((*((v108 + 8) as *mut i64) + 0x58) as *mut i64);
            v66 = v69 * 0x517cc1b727220a95;
            v64 = (v66 >> 0x39) as u8;
            v66 &= v24._8_8_;
            v87 = *((v24._0_8_ + v66) as *mut u64);
            v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
            loop {
              if v73 != 0 {
                v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                v67 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                if v69 != *((v67 + -0x10) as *mut i64) {
                  v73 = v73 - 1 & v73;
                  continue;
                }
// label_1028cce70:
                v79 = *((v67 + -8) as *mut *mut [u8; 16]);
                /* kuna: unstructured goto to label_1028cce74 */ panic!("kuna: unstructured goto to label_1028cce74");
              }
              if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v63 += 8;
              v66 = v66 + v63 & v24._8_8_;
              v87 = *((v24._0_8_ + v66) as *mut u64);
              v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
            }
          }
          v79 = (v25 + 1) as *mut [u8; 16];
// label_1028cce74:
          v72 = &mut a5[-1][0xf] as *mut [u8; 16];
          if v52 <= v72 {
            /* kuna: unstructured goto to label_1028cdd6c */ panic!("kuna: unstructured goto to label_1028cdd6c");
          }
          v65 += v72 as i64 * 0x18;
          v84._0_16_ = v24._0_16_;
          v6._0_16_ = v110._0_16_;
          v42 = v30;
          if *((v65 + 0x10) as *mut i64) != 0 {
            if v59 == 0 {
              /* kuna: unstructured goto to label_1028ccf3c */ panic!("kuna: unstructured goto to label_1028ccf3c");
            }
            v59 = 0;
            v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
            v66 = v65 * 0x517cc1b727220a95;
            v64 = (v66 >> 0x39) as u8;
            v66 &= v24._8_8_;
            v87 = *((v24._0_8_ + v66) as *mut u64);
            v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1028cced8 */ panic!("kuna: unstructured goto to label_1028cced8");
          }
        }
        /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
      }
      /* kuna: unstructured goto to label_1028cdd48 */ panic!("kuna: unstructured goto to label_1028cdd48");
    }
// label_1028cc86c:
    a6 = core::ptr::null_mut__;
    if a5 != core::ptr::null_mut__ {
// label_1028cd2e8:
      v103 = 0x1 as *mut [u8; 16];
      if a6 as i32 != 0 {
        v103 = 0x2 as *mut [u8; 16];
      }
      loop {
        a1 = 0x18 as *mut [u8; 16];
        v80 = &mut a5[-1][0xf] as *mut [u8; 16];
        if v78 <= v80 {
          /* kuna: unstructured goto to label_1028cdd58 */ panic!("kuna: unstructured goto to label_1028cdd58");
        }
        v65 = v59 + v80 as i64 * 0x18;
        a4 = *((v65 + 8) as *mut *mut *const ());
        v79 = *((v65 + 0x10) as *mut *mut [u8; 16]);
        if v79 != core::ptr::null_mut__ { // branch-flip
          v82 = core::ptr::null_mut__;
          v42 = v79;
          v52 = a4 as *mut [u8; 16];
          loop {
            v82 = &mut (*v82)[__RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(v52)] as *mut [u8; 16];
            v52 = &mut v52[6][8] as *mut [u8; 16];
            v42 = &mut v42[-1][0xf] as *mut [u8; 16];
            if !(v42 != core::ptr::null_mut__) {
              break;
            }
          }
          if a6 >= v80 {
            /* kuna: unstructured goto to label_1028cd434 */ panic!("kuna: unstructured goto to label_1028cd434");
          }
// label_1028cd354:
          a1 = 0x18 as *mut [u8; 16];
          v57 = v109;
          if v109 <= a6 {
            /* kuna: unstructured goto to label_1028cdd38 */ panic!("kuna: unstructured goto to label_1028cdd38");
          }
          v65 = v108 + a6 as i64 * 0x18;
          v84._0_16_ = v24._0_16_;
          v6._0_16_ = v110._0_16_;
          v42 = v30;
          if *((v65 + 0x10) as *mut i64) == 0 {
            /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
          }
          if v110._8_8_ != 0 {
            v67 = 0;
            v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
            v66 = v65 * 0x517cc1b727220a95;
            v64 = (v66 >> 0x39) as u8;
            v66 &= v24._8_8_;
            v85._0_8_ = *((v24._0_8_ + v66) as *mut u64);
            v85._8_8_ = 0;
            v73 = CONCAT17(-((v85._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v85._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v85._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v85._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v85._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v85._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v85._0_8_ >> 8) as u8 == v64),-(v85._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
            loop {
              if v73 != 0 {
                v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                if v65 != *((v63 + -0x10) as *mut i64) {
                  v73 = v73 - 1 & v73;
                  continue;
                }
                v57 = *((v63 + -8) as *mut *mut [u8; 16]);
                /* kuna: unstructured goto to label_1028cd45c */ panic!("kuna: unstructured goto to label_1028cd45c");
              }
              if NEON_umaxv(CONCAT17(-(SUB161(v85._0_16_,7) == 0xff),CONCAT16(-(SUB161(v85._0_16_,6) == 0xff),CONCAT15(-(SUB161(v85._0_16_,5) == 0xff),CONCAT14(-(SUB161(v85._0_16_,4) == 0xff),CONCAT13(-(SUB161(v85._0_16_,3) == 0xff),CONCAT12(-(SUB161(v85._0_16_,2) == 0xff),CONCAT11(-(SUB161(v85._0_16_,1) == 0xff),-(SUB161(v85._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v67 += 8;
              v66 = v66 + v67 & v24._8_8_;
              v85._0_8_ = *((v24._0_8_ + v66) as *mut u64);
              v85._8_8_ = 0;
              v73 = CONCAT17(-((v85._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v85._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v85._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v85._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v85._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v85._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v85._0_8_ >> 8) as u8 == v64),-(v85._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
            }
          }
          v57 = &mut (*v103)[v25] as *mut [u8; 16];
// label_1028cd45c:
          v72 = &mut a5[-1][0xe] as *mut [u8; 16];
          v52 = v109;
          if v109 <= v72 {
            /* kuna: unstructured goto to label_1028cdd6c */ panic!("kuna: unstructured goto to label_1028cdd6c");
          }
          v65 = v108 + &mut a5[-1][0xe] as i64 * 0x18;
          if *((v65 + 0x10) as *mut i64) == 0 {
            /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
          }
          if v110._8_8_ != 0 {
            v67 = 0;
            v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
            v66 = v65 * 0x517cc1b727220a95;
            v64 = (v66 >> 0x39) as u8;
            v66 &= v24._8_8_;
            v86._0_8_ = *((v24._0_8_ + v66) as *mut u64);
            v86._8_8_ = 0;
            v73 = CONCAT17(-((v86._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v86._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v86._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v86._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v86._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v86._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v86._0_8_ >> 8) as u8 == v64),-(v86._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
            loop {
              if v73 != 0 {
                v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
                if v65 != *((v63 + -0x10) as *mut i64) {
                  v73 = v73 - 1 & v73;
                  continue;
                }
                v28 = *((v63 + -8) as *mut *mut [u8; 16]);
                /* kuna: unstructured goto to label_1028cd5a0 */ panic!("kuna: unstructured goto to label_1028cd5a0");
              }
              if NEON_umaxv(CONCAT17(-(SUB161(v86._0_16_,7) == 0xff),CONCAT16(-(SUB161(v86._0_16_,6) == 0xff),CONCAT15(-(SUB161(v86._0_16_,5) == 0xff),CONCAT14(-(SUB161(v86._0_16_,4) == 0xff),CONCAT13(-(SUB161(v86._0_16_,3) == 0xff),CONCAT12(-(SUB161(v86._0_16_,2) == 0xff),CONCAT11(-(SUB161(v86._0_16_,1) == 0xff),-(SUB161(v86._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v67 += 8;
              v66 = v66 + v67 & v24._8_8_;
              v86._0_8_ = *((v24._0_8_ + v66) as *mut u64);
              v86._8_8_ = 0;
              v73 = CONCAT17(-((v86._0_8_ >> 0x38) as u8 == v64),CONCAT16(-((v86._0_8_ >> 0x30) as u8 == v64),CONCAT15(-((v86._0_8_ >> 0x28) as u8 == v64),CONCAT14(-((v86._0_8_ >> 0x20) as u8 == v64),CONCAT13(-((v86._0_8_ >> 0x18) as u8 == v64),CONCAT12(-((v86._0_8_ >> 0x10) as u8 == v64),CONCAT11(-((v86._0_8_ >> 8) as u8 == v64),-(v86._0_8_ as u8 == v64)))))))) & 0x8080808080808080;
            }
          }
          v28 = &mut (*v80)[v25] as *mut [u8; 16];
// label_1028cd5a0:
          v30 = v57;
          if v57 != v28 { // branch-flip
            v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
            v27._0_8_ = &mut v30 as u64;
            v129._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
            v129._0_8_ = &mut v28 as u64;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10939ac14,v27);
            if a7 >= v128 {
              /* kuna: unstructured goto to label_1028cd584 */ panic!("kuna: unstructured goto to label_1028cd584");
            }
// label_1028cd5f4:
            v42 = v26;
            if v26 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
              v42 = core::ptr::null_mut__;
            }
            v57 = core::ptr::null_mut__;
            v52 = 0x1 as *mut [u8; 16];
          }
          else {
            v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
            v27._0_8_ = &mut v30 as u64;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10939ac35,v27);
            if v128 > a7 {
              /* kuna: unstructured goto to label_1028cd5f4 */ panic!("kuna: unstructured goto to label_1028cd5f4");
            }
// label_1028cd584:
            v52 = v127;
            v42 = v26;
            v57 = v128;
          }
          if a3 < (&mut (*v82)[*v57 as i64] as *mut [u8; 16]) {
            if v42 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v42,1);
            }
            break;
          }
          if v42 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v42,1);
          }
        }
        else {
          v82 = core::ptr::null_mut__;
          if v80 > a6 {
            /* kuna: unstructured goto to label_1028cd354 */ panic!("kuna: unstructured goto to label_1028cd354");
          }
// label_1028cd434:
          if a3 < v82 {
            break;
          }
        }
        v65 = 0;
        if v79 != core::ptr::null_mut__ {
          loop {
            v65 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(a4) + v65;
            a4 = &mut (*((a4 as i64 + 0x60) as *mut [u8; 16]))[8] as *mut [u8; 16];
            v79 = &mut v79[-1][0xf] as *mut [u8; 16];
            if !(v79 != core::ptr::null_mut__) {
              break;
            }
          }
          v79 = core::ptr::null_mut__;
        }
        a3 = (a3 as i64 - v65) as *mut [u8; 16];
        a5 = v80;
        if !(a6 < v80) {
          break;
        }
      }
    }
// label_1028cd680:
    a1 = core::ptr::null_mut__;
    v30 = core::ptr::null_mut__;
    v36 = 0x1 as *mut [u8; 16];
    v165 = core::ptr::null_mut__;
    v40 = a6 != core::ptr::null_mut__;
    a6 = core::ptr::null_mut__;
    if v40 {
      a6 = *((v59 + 8) as *mut *mut [u8; 16]);
      v79 = *((v59 + 0x10) as *mut *mut [u8; 16]);
      if v79 != core::ptr::null_mut__ { // branch-flip
        v80 = core::ptr::null_mut__;
        v52 = a6;
        v42 = v79;
        loop {
          v80 = &mut (*v80)[__RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(v52)] as *mut [u8; 16];
          v52 = &mut v52[6][8] as *mut [u8; 16];
          v42 = &mut v42[-1][0xf] as *mut [u8; 16];
          if !(v42 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      else {
        v80 = core::ptr::null_mut__;
      }
      a1 = 0x1 as *mut [u8; 16];
      __RNvNtCs8IpwkmZUuEM_11thread_view7summary17append_soft_group(a6,v79,v80,1,0,&mut v30);
    }
    v57 = a1;
    if a5 <= a1 {
      /* kuna: unstructured goto to label_1028cd9a0 */ panic!("kuna: unstructured goto to label_1028cd9a0");
    }
    v84._0_16_ = v24._0_16_;
    v6._0_16_ = v110._0_16_;
    v42 = v30;
    if v109 <= a1 {
      /* kuna: unstructured goto to label_1028cdd78 */ panic!("kuna: unstructured goto to label_1028cdd78");
    }
    v65 = v108 + a1 as i64 * 0x18;
    a6 = a7;
    if *((v65 + 0x10) as *mut i64) == 0 {
// label_1028cdcfc:
      v30 = v42;
      v110._0_16_ = v6._0_16_;
      v24._0_16_ = v84._0_16_;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,s_1096494f0);
      /* kuna: unstructured goto to label_1028cdd10 */ panic!("kuna: unstructured goto to label_1028cdd10");
    }
    if v110._8_8_ != 0 {
      v67 = 0;
      v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
      v66 = v65 * 0x517cc1b727220a95;
      v64 = (v66 >> 0x39) as u8;
      v66 &= v24._8_8_;
      v87 = *((v24._0_8_ + v66) as *mut u64);
      v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
      loop {
        if v73 != 0 {
          v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
          if v65 != *((v63 + -0x10) as *mut i64) {
            v73 = v73 - 1 & v73;
            continue;
          }
          v79 = *((v63 + -8) as *mut *mut [u8; 16]);
          /* kuna: unstructured goto to label_1028cd7e0 */ panic!("kuna: unstructured goto to label_1028cd7e0");
        }
        if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v67 += 8;
        v66 = v66 + v67 & v24._8_8_;
        v87 = *((v24._0_8_ + v66) as *mut u64);
        v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
      }
    }
    v79 = &mut (*a1)[v25 + 1] as *mut [u8; 16];
// label_1028cd7e0:
    v72 = &mut a5[-1][0xf] as *mut [u8; 16];
    v52 = v109;
    if v72 < v109 {
      v65 = v108 + v72 as i64 * 0x18;
      if *((v65 + 0x10) as *mut i64) != 0 {
        if v110._8_8_ == 0 {
          /* kuna: unstructured goto to label_1028cd8a8 */ panic!("kuna: unstructured goto to label_1028cd8a8");
        }
        v67 = 0;
        v65 = *((*((v65 + 8) as *mut i64) + 0x58) as *mut i64);
        v66 = v65 * 0x517cc1b727220a95;
        v64 = (v66 >> 0x39) as u8;
        v66 &= v24._8_8_;
        v87 = *((v24._0_8_ + v66) as *mut u64);
        v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1028cd844 */ panic!("kuna: unstructured goto to label_1028cd844");
      }
      /* kuna: unstructured goto to label_1028cdcfc */ panic!("kuna: unstructured goto to label_1028cdcfc");
    }
  }
  else {
// label_1028cdd10:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,s_109648430);
// label_1028cdd24:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a5,v78,s_109648418);
    v57 = v48;
// label_1028cdd38:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a6,v57,s_1096494d8);
    v87 = v49;
// label_1028cdd48:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,v87,s_1096494d8);
// label_1028cdd58:
    v84._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v80,v78,s_109648400);
    v72 = SUB168(v84._0_16_,0);
    v52 = SUB168(v84._0_16_,8);
  }
// label_1028cdd6c:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v72,v52,s_1096494d8);
  v84._0_16_ = v24._0_16_;
  v6._0_16_ = v110._0_16_;
  v42 = v30;
// label_1028cdd78:
  v30 = v42;
  v110._0_16_ = v6._0_16_;
  v24._0_16_ = v84._0_16_;
  v74 = s_1096494d8;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a1);
  v79 = v50;
// label_1028cdd88:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCsd3o7nXBhynO_6thread12TurnCommentsNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReversejENCNvNtCs8IpwkmZUuEM_11thread_view7summary23summarize_soft_snapshots0_0E0INtNtB1I_3vec3VecBZ_EEB2R_(v79,v74,v27);
  v78 = a4 as *mut [u8; 16];
  /* kuna: unstructured goto to label_1028cb2d0 */ panic!("kuna: unstructured goto to label_1028cb2d0");
// label_1028cced8:
  if v73 == 0 {
    if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 == 0 {
      v59 += 8;
      v66 = v66 + v59 & v24._8_8_;
      v87 = *((v24._0_8_ + v66) as *mut u64);
      v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1028cced8 */ panic!("kuna: unstructured goto to label_1028cced8");
    }
// label_1028ccf3c:
    v31 = &mut (*a5)[v25] as *mut [u8; 16];
// label_1028ccf50:
    if v79 != v31 { // branch-flip
      v129._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
      v129._0_8_ = &mut v31 as u64;
      v87 = 0x10939ac14;
    }
    else {
      v87 = 0x10939ac35;
    }
    v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
    v27._0_8_ = &mut v29 as u64;
    v29 = v79;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,v87,v27);
    v52 = v128;
    v79 = v26;
    if v128 <= v57 { // branch-flip
      v57 = v165;
      v42 = v127;
      if ((v30 as i64 - v165 as i64) as *mut [u8; 16]) < v128 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v30,v165,v128,1,1);
      }
    }
    else {
      if v26 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v26,1);
      }
      v52 = core::ptr::null_mut__;
      v79 = core::ptr::null_mut__;
      v42 = 0x1 as *mut [u8; 16];
      v57 = v165;
    }
    memmove(&mut (*v52)[*v36 as i64],v36,v57 as u64);
    memcpy(v36,v42,v52 as u64);
    v165 = &mut (*v57)[*v52 as i64] as *mut [u8; 16];
    if v79 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v79,1);
    }
// label_1028cd04c:
    v6._8_8_ = v36 as u64;
    v6._0_8_ = v30 as u64;
    *v78 = v6._0_16_;
    *(v78[1] as *mut *mut [u8; 16]) = v165;
    /* kuna: unstructured goto to label_1028cd9cc */ panic!("kuna: unstructured goto to label_1028cd9cc");
  }
  v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
  v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
  v67 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
  if v65 == *((v67 + -0x10) as *mut i64) {
    v31 = *((v67 + -8) as *mut *mut [u8; 16]);
    /* kuna: unstructured goto to label_1028ccf50 */ panic!("kuna: unstructured goto to label_1028ccf50");
  }
  v73 = v73 - 1 & v73;
  /* kuna: unstructured goto to label_1028cced8 */ panic!("kuna: unstructured goto to label_1028cced8");
// label_1028cd844:
  if v73 == 0 {
    if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 == 0 {
      v67 += 8;
      v66 = v66 + v67 & v24._8_8_;
      v87 = *((v24._0_8_ + v66) as *mut u64);
      v73 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v87 as u64) >> 8) as u8 == v64),-(v87 as u8 == v64)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1028cd844 */ panic!("kuna: unstructured goto to label_1028cd844");
    }
// label_1028cd8a8:
    v28 = &mut (*a5)[v25] as *mut [u8; 16];
// label_1028cd8bc:
    if v79 != v28 { // branch-flip
      v129._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
      v129._0_8_ = &mut v28 as u64;
      v87 = 0x10939ac14;
    }
    else {
      v87 = 0x10939ac35;
    }
    v27._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
    v27._0_8_ = &mut v31 as u64;
    v31 = v79;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,v87,v27);
    v79 = v128;
    if v128 <= a7 {
      v52 = v165;
      a6 = v26;
      v57 = v127;
      if ((v30 as i64 - v165 as i64) as *mut [u8; 16]) < v128 {
        /* kuna: unstructured goto to label_1028cdcbc */ panic!("kuna: unstructured goto to label_1028cdcbc");
      }
      if v128 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1028cd984 */ panic!("kuna: unstructured goto to label_1028cd984");
      }
      /* kuna: unstructured goto to label_1028cd96c */ panic!("kuna: unstructured goto to label_1028cd96c");
    }
    if v26 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1028cd9a0 */ panic!("kuna: unstructured goto to label_1028cd9a0");
    }
    v57 = v127;
    a6 = v26;
    loop {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,a6,1);
      a6 = a7;
      v57 = a1;
// label_1028cd9a0:
      loop {
        if a5 <= v78 {
          if a5 != v78 {
            v65 = v59 + a5 as i64 * 0x18;
            loop {
              v67 = *((v65 + 8) as *mut i64);
              v63 = *((v65 + 0x10) as *mut i64);
              if v63 != 0 { // branch-flip
                v69 = 0;
                v43 = v67;
                v62 = v63;
                loop {
                  v69 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view7summaryNtB4_14SummarySection3len(v43) + v69;
                  v43 += 0x68;
                  v62 -= 1;
                  if !(v62 != 0) {
                    break;
                  }
                }
              }
              else {
                v69 = 0;
              }
              v65 += 0x18;
              __RNvNtCs8IpwkmZUuEM_11thread_view7summary17append_soft_group(v67,v63,v69,1,0,&mut v30);
              if !(v65 != v59 + v78 as i64 * 0x18) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_1028cd9b0 */ panic!("kuna: unstructured goto to label_1028cd9b0");
        }
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(a5,v78,v78,s_1096479c0);
        v52 = v47;
// label_1028cdcbc:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v30,v52,v79,1,1);
// label_1028cd96c:
        memcpy(&mut (*v165)[*v36 as i64],v57,v79 as u64);
// label_1028cd984:
        v165 = &mut (*v79)[*v165 as i64] as *mut [u8; 16];
        if !(a6 == core::ptr::null_mut__) {
          break;
        }
      }
      a7 = a6;
      a1 = v57;
    }
  }
  v4 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
  v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
  v63 = v24._0_8_ + (v66 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v24._8_8_) * -0x10;
  if v65 == *((v63 + -0x10) as *mut i64) {
    v28 = *((v63 + -8) as *mut *mut [u8; 16]);
    /* kuna: unstructured goto to label_1028cd8bc */ panic!("kuna: unstructured goto to label_1028cd8bc");
  }
  v73 = v73 - 1 & v73;
  /* kuna: unstructured goto to label_1028cd844 */ panic!("kuna: unstructured goto to label_1028cd844");
}
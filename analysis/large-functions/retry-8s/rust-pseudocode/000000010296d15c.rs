// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10296d15c; symbol: __RNvNtCs8IpwkmZUuEM_11thread_view6action21register_key_bindings

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view6action21register_key_bindings(mut a0: *mut ()) // return-dupe
{
  let mut v1: u64; // x8 | x9
  let mut v2: u64; // x9
  let mut v3: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v4: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1d0 | stack - 0xa0c | stack - 0xa10 | w8
  let mut v5: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v6: [u8; 16]; // q0 | stack - 0xa0c | stack - 0xa10 | stack - 0xab0 | x0 | x1
  let mut v7: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v8: [u8; 16]; // d0 | q0 | q1 | stack - 0x330 | stack - 0xa0c | stack - 0xa10 | w8 | x20 | x25
  let mut v9: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v10: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v11: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v12: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x280 | stack - 0xa0c | stack - 0xa10 | w8
  let mut v13: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v14: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v15: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v16: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v17: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v18: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v19: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v20: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v21: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v22: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v23: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v24: [u8; 16]; // q0 | stack - 0x490 | stack - 0xa0c | stack - 0xa10 | w8
  let mut v25: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v26: [u8; 16]; // d0 | q0 | stack - 0x3e0 | stack - 0xa0c | stack - 0xa10 | w8
  let mut v27: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v28: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v29: [u8; 16]; // q1 | stack - 0xa0c | stack - 0xa10
  let mut v30: [u8; 16]; // q1 | stack - 0x198 | stack - 0x1a0 | stack - 0x720
  let mut v31: u64; // stack - 0x328 | x25
  let mut v32: *mut *const (); // stack - 0x118 | x20
  let mut v33: *mut *mut u8; // d0 | stack - 0x120 | stack - 0xa00 | stack - 0xa10 | w8 | x1 | x25 | x8 | x9
  let mut v34: [i32; 2]; // stack - 0xa0c | stack - 0xa10 | w8
  let mut v35: *mut *mut u8; // d0 | stack - 0x120 | stack - 0x960
  let mut v36: *mut *mut u8; // d0 | stack - 0x120 | stack - 0x8b0
  let mut v37: *mut *mut u8; // d0 | stack - 0x120 | stack - 0x800
  let mut v38: u64; // d0 | stack - 0x1d0 | stack - 0x750
  let mut v39: *mut *mut u8; // d0 | stack - 0x120 | stack - 0x6a0
  let mut v40: [u8; 176]; // stack - 0x5f0
  let mut v41: *mut u8; // stack - 0xae8
  let mut v42: i64; // stack - 0xac8 | x1
  let mut v43: *mut u8; // stack - 0xad8
  let mut v44: i64; // stack - 0xa98 | x1
  let mut v45: i64; // stack - 0xa80 | x1
  let mut v46: *mut u8; // stack - 0xa68
  let mut v47: i64; // stack - 0xa58 | x1
  let mut v48: i64; // stack - 0xa40 | x1
  let mut v49: i64; // stack - 0xa28 | x1
  let mut v50: [u8; 176]; // stack - 0x540
  let mut v51: *mut u64; // x0
  let mut v52: u32; // stack - 0xaf4 | w1 | w22
  let mut v53: *mut u8; // x1
  let mut v54: *mut u8; // stack - 0xb10 | x1 | x20 | x22
  let mut v55: u64; // x8 | x9
  let mut v56: u64; // stack - 0x330 | stack - 0xb08 | x2 | x20 | x8
  let mut v57: u64; // x8 | x9
  let mut v58: i64; // x20 | x22
  let mut v59: *mut u64; // stack - 0xaf0 | x21
  let mut v60: u64; // stack - 0xb18 | x21
  let mut v61: *mut [u8; 16]; // x23
  let mut v62: *mut [u8; 16]; // x27
  let mut v63: *mut u8; // stack - 0xb00 | x1
  let mut v64: u64; // stack - 0xae0
  let mut v65: u64; // stack - 0xad0
  let mut v66: u64; // stack - 0xac0 | x24
  let mut v67: u64; // stack - 0xab8 | x28
  let mut v68: u64; // stack - 0xaa0 | x1 | x2
  let mut v69: u64; // stack - 0xa90 | stack - 0xb20 | x26
  let mut v70: u64; // stack - 0xa88 | x28
  let mut v71: u64; // stack - 0xa78 | stack - 0xb00 | x24
  let mut v72: u64; // stack - 0xa70 | x25
  let mut v73: u64; // stack - 0xa60
  let mut v74: u64; // stack - 0xa50 | stack - 0xb08 | x25
  let mut v75: u64; // stack - 0xa48 | x4
  let mut v76: u64; // stack - 0xa38 | x25
  let mut v77: u64; // stack - 0xa30 | x1
  let mut v78: u64; // stack - 0xa20 | x28
  let mut v79: u64; // stack - 0xa18 | x20
  let mut v80: *mut *const (); // q0 | stack - 0x118 | stack - 0xa08
  let mut v81: [u8; 16]; // d1 | q1 | q2 | q3 | q4 | stack - 0x108 | stack - 0x110 | stack - 0x120 | stack - 0x1c0 | stack - 0x270 | stack - 0x320 | stack - 0x480 | stack - 0x9f8 | stack - 0xa00 | x25 | x8
  let mut v82: [u8; 16]; // q0 | q1 | q2 | stack - 0x100 | stack - 0x1b0 | stack - 0x260 | stack - 0x310 | stack - 0x470 | stack - 0x9f0
  let mut v83: [u8; 16]; // d0 | d2 | d3 | q0 | q2 | q3 | stack - 0x198 | stack - 0x1a0 | stack - 0x248 | stack - 0x250 | stack - 0x2f8 | stack - 0x300 | stack - 0x458 | stack - 0x460 | stack - 0x9d8 | stack - 0x9e0 | stack - 0xf0 | x8
  let mut v84: u64; // d0 | d2 | d3 | d4 | stack - 0x190 | stack - 0x240 | stack - 0x2f0 | stack - 0x450 | stack - 0x9d0
  let mut v85: u64; // q0 | q2 | q3 | q4 | stack - 0x188 | stack - 0x238 | stack - 0x2e8 | stack - 0x448 | stack - 0x9c8
  let mut v86: [u8; 16]; // d1 | q1 | q3 | q4 | q5 | stack - 0x180 | stack - 0x230 | stack - 0x2e0 | stack - 0x440 | stack - 0x9c0
  let mut v87: u64; // d1 | d2 | d3 | d4 | stack - 0x170 | stack - 0x220 | stack - 0x2d0 | stack - 0x430 | stack - 0x9b0
  let mut v88: u64; // q1 | q2 | q3 | q4 | stack - 0x168 | stack - 0x218 | stack - 0x2c8 | stack - 0x428 | stack - 0x9a8
  let mut v89: u64; // d0 | d1 | stack - 0x160 | stack - 0x210 | stack - 0x2c0 | stack - 0x420 | stack - 0x9a0
  let mut v90: u64; // q0 | q1 | stack - 0x158 | stack - 0x208 | stack - 0x2b8 | stack - 0x418 | stack - 0x998
  let mut v91: u64; // d0 | d1 | d2 | stack - 0x150 | stack - 0x200 | stack - 0x2b0 | stack - 0x410 | stack - 0x990
  let mut v92: u64; // q0 | q1 | q2 | stack - 0x148 | stack - 0x1f8 | stack - 0x2a8 | stack - 0x408 | stack - 0x988
  let mut v93: u64; // d1 | d2 | d3 | stack - 0x140 | stack - 0x1f0 | stack - 0x2a0 | stack - 0x400 | stack - 0x980
  let mut v94: u64; // q1 | q2 | q3 | stack - 0x138 | stack - 0x1e8 | stack - 0x298 | stack - 0x3f8 | stack - 0x978
  let mut v95: u64; // d0 | d1 | d2 | stack - 0x130 | stack - 0x1e0 | stack - 0x290 | stack - 0x3f0 | stack - 0x970
  let mut v96: u64; // q0 | q1 | q2 | stack - 0x128 | stack - 0x1d8 | stack - 0x288 | stack - 0x3e8 | stack - 0x968
  let mut v97: *mut *const (); // q0 | stack - 0x118 | stack - 0x958
  let mut v98: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x270 | stack - 0x3d0 | stack - 0x950
  let mut v99: [u8; 16]; // q1 | q4 | stack - 0x100 | stack - 0x1b0 | stack - 0x260 | stack - 0x3c0 | stack - 0x940
  let mut v100: u64; // d0 | d1 | d2 | stack - 0x1a0 | stack - 0x250 | stack - 0x3b0 | stack - 0x930 | stack - 0xf0
  let mut v101: u64; // q0 | q1 | q2 | stack - 0x198 | stack - 0x248 | stack - 0x3a8 | stack - 0x928 | stack - 0xe8
  let mut v102: u64; // d0 | d2 | d3 | stack - 0x190 | stack - 0x240 | stack - 0x3a0 | stack - 0x920 | stack - 0xe0
  let mut v103: u64; // q0 | q2 | q3 | stack - 0x188 | stack - 0x238 | stack - 0x398 | stack - 0x918 | stack - 0xd8
  let mut v104: u64; // d0 | d1 | stack - 0x180 | stack - 0x230 | stack - 0x390 | stack - 0x910 | stack - 0xd0
  let mut v105: u64; // q0 | q1 | stack - 0x178 | stack - 0x228 | stack - 0x388 | stack - 0x908 | stack - 0xc8
  let mut v106: [u8; 16]; // d2 | d3 | q2 | q3 | stack - 0x168 | stack - 0x170 | stack - 0x218 | stack - 0x220 | stack - 0x378 | stack - 0x380 | stack - 0x8f8 | stack - 0x900 | stack - 0xb8 | stack - 0xc0
  let mut v107: u64; // d0 | d1 | d2 | stack - 0x160 | stack - 0x210 | stack - 0x370 | stack - 0x8f0 | stack - 0xb0
  let mut v108: u64; // q0 | q1 | q2 | stack - 0x158 | stack - 0x208 | stack - 0x368 | stack - 0x8e8 | stack - 0xa8
  let mut v109: u64; // d0 | d2 | d3 | stack - 0x150 | stack - 0x200 | stack - 0x360 | stack - 0x8e0 | stack - 0xa0
  let mut v110: u64; // q0 | q2 | q3 | stack - 0x148 | stack - 0x1f8 | stack - 0x358 | stack - 0x8d8 | stack - 0x98
  let mut v111: u64; // d0 | d1 | stack - 0x140 | stack - 0x1f0 | stack - 0x350 | stack - 0x8d0 | stack - 0x90
  let mut v112: u64; // q0 | q1 | stack - 0x138 | stack - 0x1e8 | stack - 0x348 | stack - 0x88 | stack - 0x8c8
  let mut v113: u64; // d0 | d2 | d3 | stack - 0x130 | stack - 0x1e0 | stack - 0x340 | stack - 0x80 | stack - 0x8c0
  let mut v114: u64; // q0 | q2 | q3 | stack - 0x128 | stack - 0x1d8 | stack - 0x338 | stack - 0x78 | stack - 0x8b8
  let mut v115: *mut *const (); // q0 | stack - 0x118 | stack - 0x8a8
  let mut v116: [u8; 16]; // q2 | stack - 0x1c0 | stack - 0x320 | stack - 0x8a0
  let mut v117: [u8; 16]; // q1 | stack - 0x100 | stack - 0x1b0 | stack - 0x310 | stack - 0x890
  let mut v118: [u8; 16]; // d2 | q0 | q2 | stack - 0x198 | stack - 0x1a0 | stack - 0x2f8 | stack - 0x300 | stack - 0x878 | stack - 0x880 | stack - 0xf0
  let mut v119: u64; // d0 | d2 | d3 | stack - 0x190 | stack - 0x2f0 | stack - 0x870 | stack - 0xe0
  let mut v120: u64; // q0 | q2 | q3 | stack - 0x188 | stack - 0x2e8 | stack - 0x868 | stack - 0xd8
  let mut v121: [u8; 16]; // d1 | q1 | q3 | q4 | stack - 0x180 | stack - 0x2e0 | stack - 0x858 | stack - 0x860 | stack - 0xc8 | stack - 0xd0
  let mut v122: u64; // d1 | d2 | d3 | stack - 0x170 | stack - 0x2d0 | stack - 0x850 | stack - 0xc0
  let mut v123: u64; // q1 | q2 | q3 | stack - 0x168 | stack - 0x2c8 | stack - 0x848 | stack - 0xb8
  let mut v124: u64; // d0 | d1 | stack - 0x160 | stack - 0x2c0 | stack - 0x840 | stack - 0xb0
  let mut v125: u64; // q0 | q1 | stack - 0x158 | stack - 0x2b8 | stack - 0x838 | stack - 0xa8
  let mut v126: u64; // d0 | d1 | d2 | stack - 0x150 | stack - 0x2b0 | stack - 0x830 | stack - 0xa0
  let mut v127: u64; // q0 | q1 | q2 | stack - 0x148 | stack - 0x2a8 | stack - 0x828 | stack - 0x98
  let mut v128: u64; // d1 | d2 | d3 | stack - 0x140 | stack - 0x2a0 | stack - 0x820 | stack - 0x90
  let mut v129: u64; // q1 | q2 | q3 | stack - 0x138 | stack - 0x298 | stack - 0x818 | stack - 0x88
  let mut v130: u64; // d0 | d1 | d2 | stack - 0x130 | stack - 0x290 | stack - 0x80 | stack - 0x810
  let mut v131: u64; // q0 | q1 | q2 | stack - 0x128 | stack - 0x288 | stack - 0x78 | stack - 0x808
  let mut v132: *mut *const (); // q0 | stack - 0x118 | stack - 0x7f8
  let mut v133: *mut *mut u8; // d1 | stack - 0x110 | stack - 0x7f0
  let mut v134: *mut *const (); // q1 | stack - 0x108 | stack - 0x7e8
  let mut v135: u64; // d1 | d4 | stack - 0x100 | stack - 0x260 | stack - 0x7e0
  let mut v136: u64; // q1 | q4 | stack - 0x258 | stack - 0x7d8 | stack - 0xf8
  let mut v137: u64; // d0 | d2 | stack - 0x250 | stack - 0x7d0 | stack - 0xf0
  let mut v138: u64; // q0 | q2 | stack - 0x248 | stack - 0x7c8 | stack - 0xe8
  let mut v139: u64; // d0 | d2 | stack - 0x240 | stack - 0x7c0 | stack - 0xe0
  let mut v140: u64; // q0 | q2 | stack - 0x238 | stack - 0x7b8 | stack - 0xd8
  let mut v141: u64; // d0 | d1 | stack - 0x230 | stack - 0x7b0 | stack - 0xd0
  let mut v142: u64; // q0 | q1 | stack - 0x228 | stack - 0x7a8 | stack - 0xc8
  let mut v143: u64; // d2 | d3 | stack - 0x220 | stack - 0x7a0 | stack - 0xc0
  let mut v144: u64; // q2 | q3 | stack - 0x218 | stack - 0x798 | stack - 0xb8
  let mut v145: u64; // d0 | d2 | stack - 0x210 | stack - 0x790 | stack - 0xb0
  let mut v146: u64; // q0 | q2 | stack - 0x208 | stack - 0x788 | stack - 0xa8
  let mut v147: u64; // d0 | d2 | stack - 0x200 | stack - 0x780 | stack - 0xa0
  let mut v148: u64; // q0 | q2 | stack - 0x1f8 | stack - 0x778 | stack - 0x98
  let mut v149: u64; // d0 | d1 | stack - 0x1f0 | stack - 0x770 | stack - 0x90
  let mut v150: u64; // q0 | q1 | stack - 0x1e8 | stack - 0x768 | stack - 0x88
  let mut v151: u64; // d0 | d2 | stack - 0x1e0 | stack - 0x760 | stack - 0x80
  let mut v152: u64; // q0 | q2 | stack - 0x1d8 | stack - 0x758 | stack - 0x78
  let mut v153: u64; // q0 | stack - 0x1c8 | stack - 0x748
  let mut v154: [u8; 16]; // q2 | stack - 0x1c0 | stack - 0x740
  let mut v155: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x730
  let mut v156: u64; // d2 | stack - 0x190 | stack - 0x710
  let mut v157: u64; // q2 | stack - 0x188 | stack - 0x708
  let mut v158: [u8; 16]; // q3 | stack - 0x180 | stack - 0x700
  let mut v159: u64; // d2 | stack - 0x170 | stack - 0x6f0
  let mut v160: u64; // q2 | stack - 0x168 | stack - 0x6e8
  let mut v161: u64; // d0 | stack - 0x160 | stack - 0x6e0
  let mut v162: u64; // q0 | stack - 0x158 | stack - 0x6d8
  let mut v163: u64; // d1 | stack - 0x150 | stack - 0x6d0
  let mut v164: u64; // q1 | stack - 0x148 | stack - 0x6c8
  let mut v165: u64; // d2 | stack - 0x140 | stack - 0x6c0
  let mut v166: u64; // q2 | stack - 0x138 | stack - 0x6b8
  let mut v167: u64; // d1 | stack - 0x130 | stack - 0x6b0
  let mut v168: u64; // q1 | stack - 0x128 | stack - 0x6a8
  let mut v169: *mut *const (); // q0 | stack - 0x118 | stack - 0x698
  let mut v170: *mut *mut u8; // d1 | stack - 0x110 | stack - 0x690
  let mut v171: *mut *const (); // q1 | stack - 0x108 | stack - 0x688
  let mut v172: [u8; 16]; // q1 | stack - 0x100 | stack - 0x680
  let mut v173: [u8; 16]; // q0 | stack - 0x670 | stack - 0xf0
  let mut v174: u64; // d0 | stack - 0x660 | stack - 0xe0
  let mut v175: u64; // q0 | stack - 0x658 | stack - 0xd8
  let mut v176: u64; // d1 | stack - 0x650 | stack - 0xd0
  let mut v177: u64; // q1 | stack - 0x648 | stack - 0xc8
  let mut v178: u64; // d1 | stack - 0x640 | stack - 0xc0
  let mut v179: u64; // q1 | stack - 0x638 | stack - 0xb8
  let mut v180: u64; // d0 | stack - 0x630 | stack - 0xb0
  let mut v181: u64; // q0 | stack - 0x628 | stack - 0xa8
  let mut v182: u64; // d0 | stack - 0x620 | stack - 0xa0
  let mut v183: u64; // q0 | stack - 0x618 | stack - 0x98
  let mut v184: u64; // d1 | stack - 0x610 | stack - 0x90
  let mut v185: u64; // q1 | stack - 0x608 | stack - 0x88
  let mut v186: u64; // d0 | stack - 0x600 | stack - 0x80
  let mut v187: u64; // q0 | stack - 0x5f8 | stack - 0x78
  let mut v188: [u8; 16]; // q1 | stack - 0x480 | stack - 0xa00
  let mut v189: [u8; 16]; // q2 | stack - 0x470 | stack - 0x9f0
  let mut v190: u64; // d0 | d2 | stack - 0x460 | stack - 0x9e0
  let mut v191: u64; // q0 | q2 | stack - 0x458 | stack - 0x9d8
  let mut v192: u64; // d0 | d3 | stack - 0x450 | stack - 0x9d0
  let mut v193: u64; // q0 | q3 | stack - 0x448 | stack - 0x9c8
  let mut v194: [u8; 16]; // q3 | stack - 0x440 | stack - 0x9c0
  let mut v195: u64; // d1 | d3 | stack - 0x430 | stack - 0x9b0
  let mut v196: u64; // q1 | q3 | stack - 0x428 | stack - 0x9a8
  let mut v197: u64; // d0 | stack - 0x420 | stack - 0x9a0
  let mut v198: u64; // q0 | stack - 0x418 | stack - 0x998
  let mut v199: u64; // d0 | d1 | stack - 0x410 | stack - 0x990
  let mut v200: u64; // q0 | q1 | stack - 0x408 | stack - 0x988
  let mut v201: u64; // d2 | stack - 0x400 | stack - 0x980
  let mut v202: u64; // q2 | stack - 0x3f8 | stack - 0x978
  let mut v203: u64; // d0 | d1 | stack - 0x3f0 | stack - 0x970
  let mut v204: u64; // q0 | q1 | stack - 0x3e8 | stack - 0x968
  let mut v205: [u8; 16]; // q1 | stack - 0x3d0 | stack - 0xa00
  let mut v206: [u8; 16]; // q2 | stack - 0x3c0 | stack - 0x9f0
  let mut v207: u64; // d0 | stack - 0x3b0 | stack - 0x9e0
  let mut v208: u64; // q0 | stack - 0x3a8 | stack - 0x9d8
  let mut v209: u64; // d0 | d2 | stack - 0x3a0 | stack - 0x9d0
  let mut v210: u64; // q0 | q2 | stack - 0x398 | stack - 0x9c8
  let mut v211: [u8; 16]; // d0 | q0 | q3 | stack - 0x390 | stack - 0x9c0
  let mut v212: u64; // d1 | d2 | stack - 0x380 | stack - 0x900 | stack - 0x9b0
  let mut v213: u64; // q1 | q2 | stack - 0x378 | stack - 0x8f8 | stack - 0x9a8
  let mut v214: u64; // d0 | stack - 0x370 | stack - 0x9a0
  let mut v215: u64; // q0 | stack - 0x368 | stack - 0x998
  let mut v216: u64; // d0 | d2 | stack - 0x360 | stack - 0x990
  let mut v217: u64; // q0 | q2 | stack - 0x358 | stack - 0x988
  let mut v218: u64; // d0 | d2 | stack - 0x350 | stack - 0x980
  let mut v219: u64; // q0 | q2 | stack - 0x348 | stack - 0x978
  let mut v220: u64; // d0 | d2 | stack - 0x340 | stack - 0x970
  let mut v221: u64; // q0 | q2 | stack - 0x338 | stack - 0x968
  let mut v222: [u8; 16]; // q1 | q4 | stack - 0x320 | stack - 0xa00
  let mut v223: [u8; 16]; // q2 | stack - 0x310 | stack - 0x9f0
  let mut v224: u64; // d0 | d2 | d3 | stack - 0x300 | stack - 0x880 | stack - 0x9e0
  let mut v225: u64; // q0 | q2 | q3 | stack - 0x2f8 | stack - 0x878 | stack - 0x9d8
  let mut v226: u64; // d0 | d3 | d4 | stack - 0x2f0 | stack - 0x9d0
  let mut v227: u64; // q0 | q3 | q4 | stack - 0x2e8 | stack - 0x9c8
  let mut v228: [u8; 16]; // q3 | q4 | q5 | stack - 0x2e0 | stack - 0x9c0
  let mut v229: u64; // d1 | d3 | d4 | stack - 0x2d0 | stack - 0x9b0
  let mut v230: u64; // q1 | q3 | q4 | stack - 0x2c8 | stack - 0x9a8
  let mut v231: u64; // d0 | d1 | stack - 0x2c0 | stack - 0x9a0
  let mut v232: u64; // q0 | q1 | stack - 0x2b8 | stack - 0x998
  let mut v233: u64; // d0 | d1 | d2 | stack - 0x2b0 | stack - 0x990
  let mut v234: u64; // q0 | q1 | q2 | stack - 0x2a8 | stack - 0x988
  let mut v235: u64; // d2 | d3 | stack - 0x2a0 | stack - 0x980
  let mut v236: u64; // q2 | q3 | stack - 0x298 | stack - 0x978
  let mut v237: u64; // d0 | d1 | d2 | stack - 0x290 | stack - 0x970
  let mut v238: u64; // q0 | q1 | q2 | stack - 0x288 | stack - 0x968
  let mut v239: [u8; 16]; // d0 | q0 | q1 | q3 | stack - 0x270 | stack - 0xa00
  let mut v240: [u8; 16]; // d1 | q1 | q2 | stack - 0x260 | stack - 0x9f0
  let mut v241: u64; // d0 | d1 | d2 | stack - 0x250 | stack - 0x9e0
  let mut v242: u64; // q0 | q1 | q2 | stack - 0x248 | stack - 0x9d8
  let mut v243: u64; // d0 | d2 | d3 | stack - 0x240 | stack - 0x9d0
  let mut v244: u64; // q0 | q2 | q3 | stack - 0x238 | stack - 0x9c8
  let mut v245: [u8; 16]; // d0 | d1 | q0 | q1 | q3 | q4 | stack - 0x230 | stack - 0x9c0
  let mut v246: u64; // d1 | d2 | d3 | stack - 0x220 | stack - 0x900 | stack - 0x9b0
  let mut v247: u64; // q1 | q2 | q3 | stack - 0x218 | stack - 0x8f8 | stack - 0x9a8
  let mut v248: u64; // d0 | d1 | stack - 0x210 | stack - 0x9a0
  let mut v249: u64; // q0 | q1 | stack - 0x208 | stack - 0x998
  let mut v250: u64; // d0 | d1 | d2 | d3 | stack - 0x200 | stack - 0x990
  let mut v251: u64; // q0 | q1 | q2 | q3 | stack - 0x1f8 | stack - 0x988
  let mut v252: u64; // d0 | d1 | d2 | stack - 0x1f0 | stack - 0x980
  let mut v253: u64; // q0 | q1 | q2 | stack - 0x1e8 | stack - 0x978
  let mut v254: u64; // d0 | d1 | d2 | d3 | stack - 0x1e0 | stack - 0x970
  let mut v255: u64; // q0 | q1 | q2 | q3 | stack - 0x1d8 | stack - 0x968
  let mut v256: [u8; 16]; // q0 | q1 | q2 | stack - 0x1c0 | stack - 0xa00
  let mut v257: [u8; 16]; // q0 | q1 | q2 | stack - 0x1b0 | stack - 0x9f0
  let mut v258: u64; // d0 | stack - 0x1a0 | stack - 0x9e0
  let mut v259: u64; // q0 | stack - 0x198 | stack - 0x9d8
  let mut v260: u64; // d0 | d2 | stack - 0x190 | stack - 0x9d0
  let mut v261: u64; // q0 | q2 | stack - 0x188 | stack - 0x9c8
  let mut v262: [u8; 16]; // d0 | q0 | q3 | stack - 0x180 | stack - 0x9c0
  let mut v263: u64; // d1 | d2 | stack - 0x170 | stack - 0x9b0
  let mut v264: u64; // q1 | q2 | stack - 0x168 | stack - 0x9a8
  let mut v265: u64; // d0 | d1 | stack - 0x160 | stack - 0x9a0
  let mut v266: u64; // q0 | q1 | stack - 0x158 | stack - 0x998
  let mut v267: u64; // d0 | d1 | d2 | stack - 0x150 | stack - 0x990
  let mut v268: u64; // q0 | q1 | q2 | stack - 0x148 | stack - 0x988
  let mut v269: u64; // d0 | d2 | d3 | stack - 0x140 | stack - 0x980
  let mut v270: u64; // q0 | q2 | q3 | stack - 0x138 | stack - 0x978
  let mut v271: u64; // d0 | d1 | d2 | stack - 0x130 | stack - 0x970
  let mut v272: u64; // q0 | q1 | q2 | stack - 0x128 | stack - 0x968
  let mut v273: *mut *const (); // q0 | stack - 0x118 | stack - 0xa08 | stack - 0xa10 | x20 | x8
  let mut v274: *mut *mut u8; // d1 | stack - 0x110 | stack - 0x8a0 | stack - 0x950 | stack - 0xa00 | x8
  let mut v275: *mut *const (); // q1 | stack - 0x108 | stack - 0x898 | stack - 0x948 | stack - 0x9f8 | stack - 0xa00 | x8
  let mut v276: [u8; 16]; // d4 | q0 | q1 | q4 | stack - 0x100 | stack - 0x9f0
  let mut v277: [u8; 16]; // d2 | q0 | q2 | stack - 0x9e0 | stack - 0xf0 | x8
  let mut v278: u64; // d0 | stack - 0x9d0 | stack - 0xe0
  let mut v279: u64; // q0 | stack - 0x9c8 | stack - 0xd8
  let mut v280: u64; // d1 | stack - 0x860 | stack - 0x9c0 | stack - 0xd0
  let mut v281: u64; // q1 | stack - 0x858 | stack - 0x9b8 | stack - 0xc8
  let mut v282: u64; // d1 | d3 | stack - 0x900 | stack - 0x9b0 | stack - 0xc0
  let mut v283: u64; // q1 | q3 | stack - 0x8f8 | stack - 0x9a8 | stack - 0xb8
  let mut v284: u64; // d0 | d2 | stack - 0x9a0 | stack - 0xb0
  let mut v285: u64; // q0 | q2 | stack - 0x998 | stack - 0xa8
  let mut v286: u64; // d0 | stack - 0x990 | stack - 0xa0
  let mut v287: u64; // q0 | stack - 0x98 | stack - 0x988
  let mut v288: u64; // d1 | stack - 0x90 | stack - 0x980
  let mut v289: u64; // q1 | stack - 0x88 | stack - 0x978
  let mut v290: u64; // d0 | stack - 0x80 | stack - 0x970
  let mut v291: u64; // q0 | stack - 0x78 | stack - 0x968
  
  __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current();
  __RNvNtCs8IpwkmZUuEM_11thread_view16subthread_picker38register_subthread_picker_key_bindings(a0);
  __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,0x107e50425 as *mut u8,0xc);
  if v33 != 0xffffffffffffffff as *mut *mut u8 { // branch-flip
    v61 = v34 as *mut [u8; 16];
    v81._8_8_ = v275;
    v81._0_8_ = v274;
    v34[1] = ((v33 as u64) >> 0x20) as i32;
    v34[0] = v33 as i32;
    v80 = v273;
    v82._0_16_ = v276._0_16_;
    v83._0_8_ = v277._0_8_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
    if v51 == core::ptr::null_mut__ {
// label_10296f924:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
      /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
    }
    v3._4_4_ = v34[1];
    v3._0_4_ = v34[0];
    v3._8_8_ = v80 as u64;
    *v51 = 1;
    v51[1] = 1;
    *(&mut v51[2] as *mut [u8; 16]) = v3._0_16_;
    *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
    *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
    v51[8] = v83._0_8_;
    v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
    __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50431 as *mut u8,3,1,0x10964d2f0,v51,0,&mut v33,1,0x10964d328);
    if v34[0] == 2 {
      /* kuna: unstructured goto to label_10296f9d0 */ panic!("kuna: unstructured goto to label_10296f9d0");
    }
    v265 = v89;
    v266 = v90;
    v267 = v91;
    v268 = v92;
    v269 = v93;
    v270 = v94;
    v271 = v95;
    v272 = v96;
    v258 = v83._0_8_;
    v259 = v83._8_8_;
    v260 = v84;
    v261 = v85;
    v262._0_16_ = v86._0_16_;
    v263 = v87;
    v264 = v88;
    v4._4_4_ = v34[1];
    v4._0_4_ = v34[0];
    v4._8_8_ = v80 as u64;
    v256._0_16_ = v81._0_16_;
    v257._0_16_ = v82._0_16_;
    __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,0x107e50425 as *mut u8,0xc);
    if v33 == 0xffffffffffffffff as *mut *mut u8 {
      /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
    }
    v81._8_8_ = v275;
    v81._0_8_ = v274;
    v34[1] = ((v33 as u64) >> 0x20) as i32;
    v34[0] = v33 as i32;
    v80 = v273;
    v82._0_16_ = v276._0_16_;
    v83._0_8_ = v277._0_8_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
    if v51 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
    }
    v62 = &mut v33 as *mut [u8; 16];
    v5._4_4_ = v34[1];
    v5._0_4_ = v34[0];
    v5._8_8_ = v80 as u64;
    *v51 = 1;
    v51[1] = 1;
    *(&mut v51[2] as *mut [u8; 16]) = v5._0_16_;
    *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
    *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
    v51[8] = v83._0_8_;
    v34[0] = CONCAT31(v34[0]._1_3_,0xff);
    __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(&mut v33,0x107e50434 as *mut u8,9,1,0x10964d368,v51,0,v34,1,0x10964d328);
    if v33 as i32 == 2 {
      /* kuna: unstructured goto to label_10296f99c */ panic!("kuna: unstructured goto to label_10296f99c");
    }
    v107 = v284;
    v108 = v285;
    v109 = v286;
    v110 = v287;
    v111 = v288;
    v112 = v289;
    v113 = v290;
    v114 = v291;
    v100 = v277._0_8_;
    v101 = v277._8_8_;
    v102 = v278;
    v103 = v279;
    v104 = v280;
    v105 = v281;
    v106._8_8_ = v283;
    v106._0_8_ = v282;
    v98._8_8_ = v275 as u64;
    v98._0_8_ = v274 as u64;
    v99._0_16_ = v276._0_16_;
    v91 = v267;
    v92 = v268;
    v93 = v269;
    v94 = v270;
    v95 = v271;
    v96 = v272;
    v35 = v33;
    v97 = v273;
    v83._8_8_ = v259;
    v83._0_8_ = v258;
    v84 = v260;
    v85 = v261;
    v86._0_16_ = v262._0_16_;
    v87 = v263;
    v88 = v264;
    v89 = v265;
    v90 = v266;
    v34[1] = SUB164(v4._0_16_,4);
    v34[0] = SUB164(v4._0_16_,0);
    v80 = v4._8_8_ as *mut *const ();
    v81._0_16_ = v256._0_16_;
    v82._0_16_ = v257._0_16_;
    v58 = *((a0 as i64 + 0x310) as *mut i64);
    if *((v58 + 0x10) as *mut i64) == 0 {
      *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
      __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj2_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
      *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
      v59 = (a0 as i64 + 0x98) as *mut u64;
      v55 = *v59;
      v57 = *((a0 as i64 + 0xb0) as *mut u64);
      if v57 == v55 {
        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
        v57 = *((a0 as i64 + 0xb0) as *mut u64);
        v55 = *((a0 as i64 + 0x98) as *mut u64);
      }
      *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
      v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
      v1 = 0;
      if v55 <= v57 {
        v1 = v55;
      }
      *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
      if v52 & 0xff != 2 { // branch-flip
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action19ToggleModelSelectorEB16_(v34,0x107e50484 as *mut u8,10);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action20ToggleRunnerSelectorEB16_(&mut v35,0x107e5048e as *mut u8,10);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector14ToggleThinkingECs8IpwkmZUuEM_11thread_view(&mut v36,0x107e50498 as *mut u8,10);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector22ToggleThinkingSelectorECs8IpwkmZUuEM_11thread_view(&mut v37,0x107e504a2 as *mut u8,10);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action14ToggleFastModeEB16_(&mut v38,0x107e504ac as *mut u8,10);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8Xwf1g8Uyxg_8tools_ui16terminal_actions21ToggleBackgroundShellECs8IpwkmZUuEM_11thread_view(&mut v39,0x107e504b6 as *mut u8,10);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action19CycleFavoriteModelsEB16_(v40);
        v58 = *((a0 as i64 + 0x310) as *mut i64);
        if *((v58 + 0x10) as *mut i64) == 0 {
          *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
          __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj7_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
          *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
          v57 = *((a0 as i64 + 0xb0) as *mut u64);
          v55 = *((a0 as i64 + 0x98) as *mut u64);
          if v57 == v55 {
            __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
            v57 = *((a0 as i64 + 0xb0) as *mut u64);
            v55 = *((a0 as i64 + 0x98) as *mut u64);
          }
          v1 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
          v2 = 0;
          if v55 <= v1 {
            v2 = v55;
          }
          *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
          *((*((a0 as i64 + 0xa0) as *mut i64) + (v1 - v2) * 0x40) as *mut u32) = 2;
          v54 = 0x107e5060e as *mut u8;
          v63 = 0x106fed6e0 as *mut u8;
          v60 = 10;
          v56 = 0x10;
          /* kuna: unstructured goto to label_10296d680 */ panic!("kuna: unstructured goto to label_10296d680");
        }
      }
      else {
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action19ToggleModelSelectorEB16_(v34,0x107e50447 as *mut u8,9);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action20ToggleRunnerSelectorEB16_(&mut v35,0x107e50450 as *mut u8,9);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector14ToggleThinkingECs8IpwkmZUuEM_11thread_view(&mut v36,0x107e50459 as *mut u8,9);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector22ToggleThinkingSelectorECs8IpwkmZUuEM_11thread_view(&mut v37,0x107e50462 as *mut u8,9);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action14ToggleFastModeEB16_(&mut v38,0x107e5046b as *mut u8,9);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8Xwf1g8Uyxg_8tools_ui16terminal_actions21ToggleBackgroundShellECs8IpwkmZUuEM_11thread_view(&mut v39,0x107e50474 as *mut u8,9);
        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action19CycleFavoriteModelsEB16_(v40);
        v58 = *((a0 as i64 + 0x310) as *mut i64);
        if *((v58 + 0x10) as *mut i64) == 0 {
          *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
          __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj7_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
          *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
          v57 = *((a0 as i64 + 0xb0) as *mut u64);
          v55 = *((a0 as i64 + 0x98) as *mut u64);
          if v57 == v55 {
            __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
            v57 = *((a0 as i64 + 0xb0) as *mut u64);
            v55 = *((a0 as i64 + 0x98) as *mut u64);
          }
          v1 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
          v2 = 0;
          if v55 <= v1 {
            v2 = v55;
          }
          *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
          *((*((a0 as i64 + 0xa0) as *mut i64) + (v1 - v2) * 0x40) as *mut u32) = 2;
          v54 = 0x107e50605 as *mut u8;
          v63 = 0x107e50618 as *mut u8;
          v60 = 9;
          v56 = 0xf;
// label_10296d680:
          __RNvCsjU9zNRQX3kr_7editor621register_key_bindings(a0);
          v41 = 0x107e504c0 as *mut u8;
          v64 = 7;
          v43 = 0x107e504c7 as *mut u8;
          v65 = 0x21;
          v34[1] = ((&mut v41 as u64) >> 0x20) as i32;
          v34[0] = &mut v41 as i32;
          v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v42,0x10939bca8,v34);
          v273 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v33 = &mut v43;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v34,0x10939bca8,&mut v33);
          v6._4_4_ = v34[1];
          v6._0_4_ = v34[0];
          v6._8_8_ = v80 as u64;
          v68 = v81._0_8_ as u64;
          v34[1] = 1;
          v34[0] = 0x964f0e8;
          v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v81._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v81._0_8_ = &mut v43;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v44,0x109377bc0,v34);
          v34[1] = 1;
          v34[0] = 0x964f0f8;
          v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v81._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v81._0_8_ = &mut v43;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v45,0x109377bc0,v34);
          v46 = 0x107e50513 as *mut u8;
          v73 = 10;
          v34[1] = 1;
          v34[0] = 0x964f0f8;
          v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v81._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
          v81._0_8_ = &mut v43;
          v82._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view as u64;
          v82._0_8_ = &mut v46 as u64;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v47,0x10939bcb8,v34);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action11SendMessageEB16_(v34,0x107e5051d as *mut u8,5,v69,v70);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action11SendMessageEB16_(&mut v35,v54,v60,v71,v72);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action22SendMessageToSubthreadEB16_(&mut v36,v54,v60,v69,v70);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action22SendMessageToSubthreadEB16_(&mut v37,v63,v56,v71,v72);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action16CancelGenerationEB16_(&mut v38,0x107e5043d as *mut u8,10);
          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action16CancelGenerationEB16_(&mut v39,v6._8_8_,v68);
          v58 = *((a0 as i64 + 0x310) as *mut i64);
          if *((v58 + 0x10) as *mut i64) == 0 {
            *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
            __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj6_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
            *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
            v57 = *((a0 as i64 + 0xb0) as *mut u64);
            v55 = *((a0 as i64 + 0x98) as *mut u64);
            if v57 == v55 {
              __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
              v57 = *((a0 as i64 + 0xb0) as *mut u64);
              v55 = *((a0 as i64 + 0x98) as *mut u64);
            }
            *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
            v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
            v1 = 0;
            if v55 <= v57 {
              v1 = v55;
            }
            *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
            __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v71,v72);
            if v33 == 0xffffffffffffffff as *mut *mut u8 {
              /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
            }
            v81._8_8_ = v275;
            v81._0_8_ = v274;
            v34[1] = ((v33 as u64) >> 0x20) as i32;
            v34[0] = v33 as i32;
            v80 = v273;
            v82._0_16_ = v276._0_16_;
            v83._0_8_ = v277._0_8_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
            if v51 != core::ptr::null_mut__ {
              v7._4_4_ = v34[1];
              v7._0_4_ = v34[0];
              v7._8_8_ = v80 as u64;
              *v51 = 1;
              v51[1] = 1;
              *(&mut v51[2] as *mut [u8; 16]) = v7._0_16_;
              *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
              *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
              v51[8] = v83._0_8_;
              v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
              __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e5051d as *mut u8,5,1,0x10964d4b8,v51,0,&mut v33,1,0x10964d328);
              if v34[0] == 2 {
                /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
              }
              v231 = v89;
              v232 = v90;
              v233 = v91;
              v234 = v92;
              v235 = v93;
              v236 = v94;
              v237 = v95;
              v238 = v96;
              v224 = v83._0_8_;
              v225 = v83._8_8_;
              v226 = v84;
              v227 = v85;
              v228._0_16_ = v86._0_16_;
              v229 = v87;
              v230 = v88;
              v8._4_4_ = v34[1];
              v8._0_4_ = v34[0];
              v8._8_8_ = v80 as u64;
              v222._0_16_ = v81._0_16_;
              v223._0_16_ = v82._0_16_;
              __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCsjU9zNRQX3kr_7editor616OpenLinkAtCursorECs8IpwkmZUuEM_11thread_view(v12,0x107e5051d as *mut u8,5,v74,v75);
              __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v66,v67);
              if v33 == 0xffffffffffffffff as *mut *mut u8 {
                /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
              }
              v81._8_8_ = v275;
              v81._0_8_ = v274;
              v34[1] = ((v33 as u64) >> 0x20) as i32;
              v34[0] = v33 as i32;
              v80 = v273;
              v82._0_16_ = v276._0_16_;
              v83._0_8_ = v277._0_8_;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
              if v51 != core::ptr::null_mut__ {
                v9._4_4_ = v34[1];
                v9._0_4_ = v34[0];
                v9._8_8_ = v80 as u64;
                *v51 = 1;
                v51[1] = 1;
                *(&mut v51[2] as *mut [u8; 16]) = v9._0_16_;
                *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                v51[8] = v83._0_8_;
                v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50528 as *mut u8,0xf,1,0x10964d528,v51,0,&mut v33,1,0x10964d328);
                if v34[0] == 2 {
                  /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                }
                v265 = v89;
                v266 = v90;
                v267 = v91;
                v268 = v92;
                v269 = v93;
                v270 = v94;
                v271 = v95;
                v272 = v96;
                v258 = v83._0_8_;
                v259 = v83._8_8_;
                v260 = v84;
                v261 = v85;
                v262._0_16_ = v86._0_16_;
                v263 = v87;
                v264 = v88;
                v4._4_4_ = v34[1];
                v4._0_4_ = v34[0];
                v4._8_8_ = v80 as u64;
                v256._0_16_ = v81._0_16_;
                v257._0_16_ = v82._0_16_;
                __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v66,v67);
                if v33 == 0xffffffffffffffff as *mut *mut u8 {
                  /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                }
                v81._8_8_ = v275;
                v81._0_8_ = v274;
                v34[1] = ((v33 as u64) >> 0x20) as i32;
                v34[0] = v33 as i32;
                v80 = v273;
                v82._0_16_ = v276._0_16_;
                v83._0_8_ = v277._0_8_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                if v51 != core::ptr::null_mut__ {
                  v10._4_4_ = v34[1];
                  v10._0_4_ = v34[0];
                  v10._8_8_ = v80 as u64;
                  *v51 = 1;
                  v51[1] = 1;
                  *(&mut v51[2] as *mut [u8; 16]) = v10._0_16_;
                  *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                  *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                  v51[8] = v83._0_8_;
                  v34[0] = CONCAT31(v34[0]._1_3_,0xff);
                  __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(&mut v33,0x107e50537 as *mut u8,9,1,0x10964d560,v51,0,v34,1,0x10964d328);
                  if v33 as i32 == 2 {
                    /* kuna: unstructured goto to label_10296f99c */ panic!("kuna: unstructured goto to label_10296f99c");
                  }
                  v145 = v284;
                  v146 = v285;
                  v147 = v286;
                  v148 = v287;
                  v149 = v288;
                  v150 = v289;
                  v151 = v290;
                  v152 = v291;
                  v137 = v277._0_8_;
                  v138 = v277._8_8_;
                  v139 = v278;
                  v140 = v279;
                  v141 = v280;
                  v142 = v281;
                  v143 = v282;
                  v144 = v283;
                  v133 = v274;
                  v134 = v275;
                  v135 = v276._0_8_;
                  v136 = v276._8_8_;
                  v91 = v233;
                  v92 = v234;
                  v93 = v235;
                  v94 = v236;
                  v84 = v226;
                  v85 = v227;
                  v86._0_16_ = v228._0_16_;
                  v87 = v229;
                  v88 = v230;
                  v89 = v231;
                  v90 = v232;
                  v34[1] = SUB164(v8._0_16_,4);
                  v34[0] = SUB164(v8._0_16_,0);
                  v80 = v8._8_8_ as *mut *const ();
                  v81._0_16_ = v222._0_16_;
                  v82._0_16_ = v223._0_16_;
                  v83._8_8_ = v225;
                  v83._0_8_ = v224;
                  v107 = v248;
                  v108 = v249;
                  v109 = v250;
                  v110 = v251;
                  v111 = v252;
                  v112 = v253;
                  v113 = v254;
                  v114 = v255;
                  v100 = v241;
                  v101 = v242;
                  v102 = v243;
                  v103 = v244;
                  v104 = v245._0_8_;
                  v105 = v245._8_8_;
                  v106._8_8_ = v247;
                  v106._0_8_ = v246;
                  v95 = v237;
                  v96 = v238;
                  v35 = v12._0_8_ as *mut *mut u8;
                  v97 = v12._8_8_ as *mut *const ();
                  v98._0_16_ = v239._0_16_;
                  v99._0_16_ = v240._0_16_;
                  v126 = v267;
                  v127 = v268;
                  v128 = v269;
                  v129 = v270;
                  v130 = v271;
                  v131 = v272;
                  v37 = v33;
                  v132 = v273;
                  v118._8_8_ = v259;
                  v118._0_8_ = v258;
                  v119 = v260;
                  v120 = v261;
                  v121._0_16_ = v262._0_16_;
                  v122 = v263;
                  v123 = v264;
                  v124 = v265;
                  v125 = v266;
                  v36 = v4._0_8_ as *mut *mut u8;
                  v115 = v4._8_8_ as *mut *const ();
                  v116._0_16_ = v256._0_16_;
                  v117._0_16_ = v257._0_16_;
                  v58 = *((a0 as i64 + 0x310) as *mut i64);
                  if *((v58 + 0x10) as *mut i64) != 0 {
                    /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                  }
                  *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                  __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj4_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                  *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                  v57 = *((a0 as i64 + 0xb0) as *mut u64);
                  v55 = *((a0 as i64 + 0x98) as *mut u64);
                  if v57 == v55 {
                    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                    v57 = *((a0 as i64 + 0xb0) as *mut u64);
                    v55 = *((a0 as i64 + 0x98) as *mut u64);
                  }
                  *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                  v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                  v1 = 0;
                  if v55 <= v57 {
                    v1 = v55;
                  }
                  *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                  __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v66,v67);
                  if v33 == 0xffffffffffffffff as *mut *mut u8 {
                    /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                  }
                  v81._8_8_ = v275;
                  v81._0_8_ = v274;
                  v34[1] = ((v33 as u64) >> 0x20) as i32;
                  v34[0] = v33 as i32;
                  v80 = v273;
                  v82._0_16_ = v276._0_16_;
                  v83._0_8_ = v277._0_8_;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                  if v51 != core::ptr::null_mut__ {
                    v11._4_4_ = v34[1];
                    v11._0_4_ = v34[0];
                    v11._8_8_ = v80 as u64;
                    *v51 = 1;
                    v51[1] = 1;
                    *(&mut v51[2] as *mut [u8; 16]) = v11._0_16_;
                    *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                    *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                    v51[8] = v83._0_8_;
                    v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                    __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50528 as *mut u8,0xf,1,0x10964dcd0,v51,0,&mut v33,1,0x10964d328);
                    if v34[0] == 2 {
                      /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                    }
                    v248 = v89;
                    v249 = v90;
                    v250 = v91;
                    v251 = v92;
                    v252 = v93;
                    v253 = v94;
                    v254 = v95;
                    v255 = v96;
                    v241 = v83._0_8_;
                    v242 = v83._8_8_;
                    v243 = v84;
                    v244 = v85;
                    v245._0_16_ = v86._0_16_;
                    v246 = v87;
                    v247 = v88;
                    v12._4_4_ = v34[1];
                    v12._0_4_ = v34[0];
                    v12._8_8_ = v80 as u64;
                    v239._0_16_ = v81._0_16_;
                    v240._0_16_ = v82._0_16_;
                    __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v66,v67);
                    if v33 == 0xffffffffffffffff as *mut *mut u8 {
                      /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                    }
                    v81._8_8_ = v275;
                    v81._0_8_ = v274;
                    v34[1] = ((v33 as u64) >> 0x20) as i32;
                    v34[0] = v33 as i32;
                    v80 = v273;
                    v82._0_16_ = v276._0_16_;
                    v83._0_8_ = v277._0_8_;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                    if v51 != core::ptr::null_mut__ {
                      v13._4_4_ = v34[1];
                      v13._0_4_ = v34[0];
                      v13._8_8_ = v80 as u64;
                      *v51 = 1;
                      v51[1] = 1;
                      *(&mut v51[2] as *mut [u8; 16]) = v13._0_16_;
                      *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                      *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                      v51[8] = v83._0_8_;
                      v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                      __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50537 as *mut u8,9,1,0x10964dd08,v51,0,&mut v33,1,0x10964d328);
                      if v34[0] == 2 {
                        /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                      }
                      v265 = v89;
                      v266 = v90;
                      v267 = v91;
                      v268 = v92;
                      v269 = v93;
                      v270 = v94;
                      v271 = v95;
                      v272 = v96;
                      v258 = v83._0_8_;
                      v259 = v83._8_8_;
                      v260 = v84;
                      v261 = v85;
                      v262._0_16_ = v86._0_16_;
                      v263 = v87;
                      v264 = v88;
                      v4._4_4_ = v34[1];
                      v4._0_4_ = v34[0];
                      v4._8_8_ = v80 as u64;
                      v256._0_16_ = v81._0_16_;
                      v257._0_16_ = v82._0_16_;
                      __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v66,v67);
                      if v33 == 0xffffffffffffffff as *mut *mut u8 {
                        /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                      }
                      v81._8_8_ = v275;
                      v81._0_8_ = v274;
                      v34[1] = ((v33 as u64) >> 0x20) as i32;
                      v34[0] = v33 as i32;
                      v80 = v273;
                      v82._0_16_ = v276._0_16_;
                      v83._0_8_ = v277._0_8_;
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                      if v51 != core::ptr::null_mut__ {
                        v14._4_4_ = v34[1];
                        v14._0_4_ = v34[0];
                        v14._8_8_ = v80 as u64;
                        *v51 = 1;
                        v51[1] = 1;
                        *(&mut v51[2] as *mut [u8; 16]) = v14._0_16_;
                        *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                        *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                        v51[8] = v83._0_8_;
                        v34[0] = CONCAT31(v34[0]._1_3_,0xff);
                        __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(&mut v33,0x107e50537 as *mut u8,9,1,0x10964d3a0,v51,0,v34,1,0x10964d328);
                        if v33 as i32 == 2 {
                          /* kuna: unstructured goto to label_10296f99c */ panic!("kuna: unstructured goto to label_10296f99c");
                        }
                        v126 = v286;
                        v127 = v287;
                        v128 = v288;
                        v129 = v289;
                        v130 = v290;
                        v131 = v291;
                        v119 = v278;
                        v120 = v279;
                        v121._8_8_ = v281;
                        v121._0_8_ = v280;
                        v122 = v282;
                        v123 = v283;
                        v124 = v284;
                        v125 = v285;
                        v36 = v33;
                        v115 = v273;
                        v116._8_8_ = v275 as u64;
                        v116._0_8_ = v274 as u64;
                        v117._0_16_ = v276._0_16_;
                        v118._0_16_ = v277._0_16_;
                        v33 = v6 as *mut *mut u8;
                        v273 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                        v274 = &mut v46;
                        v275 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x109377d12,&mut v33);
                        v56 = v8._0_8_;
                        v31 = v8._8_8_;
                        __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCsjU9zNRQX3kr_7editor616OpenLinkAtCursorECs8IpwkmZUuEM_11thread_view(&mut v37,0x107e50537 as *mut u8,9,v8._8_8_,v222._0_8_);
                        v91 = v250;
                        v92 = v251;
                        v93 = v252;
                        v94 = v253;
                        v84 = v243;
                        v85 = v244;
                        v86._0_16_ = v245._0_16_;
                        v87 = v246;
                        v88 = v247;
                        v89 = v248;
                        v90 = v249;
                        v34[1] = SUB164(v12._0_16_,4);
                        v34[0] = SUB164(v12._0_16_,0);
                        v80 = v12._8_8_ as *mut *const ();
                        v81._0_16_ = v239._0_16_;
                        v82._0_16_ = v240._0_16_;
                        v83._8_8_ = v242;
                        v83._0_8_ = v241;
                        v107 = v265;
                        v108 = v266;
                        v109 = v267;
                        v110 = v268;
                        v111 = v269;
                        v112 = v270;
                        v113 = v271;
                        v114 = v272;
                        v100 = v258;
                        v101 = v259;
                        v102 = v260;
                        v103 = v261;
                        v106._8_8_ = v264;
                        v106._0_8_ = v263;
                        v104 = v262._0_8_;
                        v105 = v262._8_8_;
                        v95 = v254;
                        v96 = v255;
                        v35 = v4._0_8_ as *mut *mut u8;
                        v97 = v4._8_8_ as *mut *const ();
                        v98._0_16_ = v256._0_16_;
                        v99._0_16_ = v257._0_16_;
                        v58 = *((a0 as i64 + 0x310) as *mut i64);
                        if *((v58 + 0x10) as *mut i64) != 0 {
                          /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                        }
                        *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                        __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj4_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                        *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                        v57 = *((a0 as i64 + 0xb0) as *mut u64);
                        v55 = *((a0 as i64 + 0x98) as *mut u64);
                        if v57 == v55 {
                          __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                          v57 = *((a0 as i64 + 0xb0) as *mut u64);
                          v55 = *((a0 as i64 + 0x98) as *mut u64);
                        }
                        *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                        v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                        v1 = 0;
                        if v55 <= v57 {
                          v1 = v55;
                        }
                        *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                        if v56 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v56,1);
                        }
                        __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,0x107e5043d as *mut u8,10);
                        if v33 == 0xffffffffffffffff as *mut *mut u8 {
                          /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                        }
                        v81._8_8_ = v275;
                        v81._0_8_ = v274;
                        v34[1] = ((v33 as u64) >> 0x20) as i32;
                        v34[0] = v33 as i32;
                        v80 = v273;
                        v82._0_16_ = v276._0_16_;
                        v83._0_8_ = v277._0_8_;
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                        if v51 != core::ptr::null_mut__ {
                          v15._4_4_ = v34[1];
                          v15._0_4_ = v34[0];
                          v15._8_8_ = v80 as u64;
                          *v51 = 1;
                          v51[1] = 1;
                          *(&mut v51[2] as *mut [u8; 16]) = v15._0_16_;
                          *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                          *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                          v51[8] = v83._0_8_;
                          v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                          __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50540 as *mut u8,6,1,0x10964d9f8,v51,0,&mut v33,1,0x10964d328);
                          if v34[0] == 2 {
                            /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                          }
                          v286 = v91;
                          v287 = v92;
                          v288 = v93;
                          v289 = v94;
                          v290 = v95;
                          v291 = v96;
                          v278 = v84;
                          v279 = v85;
                          v280 = v86._0_8_;
                          v281 = v86._8_8_;
                          v282 = v87;
                          v283 = v88;
                          v284 = v89;
                          v285 = v90;
                          v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                          v273 = v80;
                          v274 = v81._0_8_;
                          v275 = v81._8_8_;
                          v276._0_16_ = v82._0_16_;
                          v277._0_16_ = v83._0_16_;
                          v58 = *((a0 as i64 + 0x310) as *mut i64);
                          if *((v58 + 0x10) as *mut i64) != 0 {
                            /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                          }
                          *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                          __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                          *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                          v57 = *((a0 as i64 + 0xb0) as *mut u64);
                          v55 = *((a0 as i64 + 0x98) as *mut u64);
                          if v57 == v55 {
                            __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                            v57 = *((a0 as i64 + 0xb0) as *mut u64);
                            v55 = *((a0 as i64 + 0x98) as *mut u64);
                          }
                          *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                          v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                          v1 = 0;
                          if v55 <= v57 {
                            v1 = v55;
                          }
                          *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                          __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,0x107e5043d as *mut u8,10);
                          if v33 == 0xffffffffffffffff as *mut *mut u8 {
                            /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                          }
                          v81._8_8_ = v275;
                          v81._0_8_ = v274;
                          v34[1] = ((v33 as u64) >> 0x20) as i32;
                          v34[0] = v33 as i32;
                          v80 = v273;
                          v82._0_16_ = v276._0_16_;
                          v83._0_8_ = v277._0_8_;
                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                          v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                          if v51 == core::ptr::null_mut__ {
                            /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
                          }
                          v16._4_4_ = v34[1];
                          v16._0_4_ = v34[0];
                          v16._8_8_ = v80 as u64;
                          *v51 = 1;
                          v51[1] = 1;
                          *(&mut v51[2] as *mut [u8; 16]) = v16._0_16_;
                          *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                          *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                          v51[8] = v83._0_8_;
                          v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                          __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50546 as *mut u8,1,1,0x10964db48,v51,0,&mut v33,1,0x10964d328);
                          if v34[0] == 2 {
                            /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                          }
                          v286 = v91;
                          v287 = v92;
                          v288 = v93;
                          v289 = v94;
                          v290 = v95;
                          v291 = v96;
                          v278 = v84;
                          v279 = v85;
                          v280 = v86._0_8_;
                          v281 = v86._8_8_;
                          v282 = v87;
                          v283 = v88;
                          v284 = v89;
                          v285 = v90;
                          v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                          v273 = v80;
                          v274 = v81._0_8_;
                          v275 = v81._8_8_;
                          v276._0_16_ = v82._0_16_;
                          v277._0_16_ = v83._0_16_;
                          v58 = *((a0 as i64 + 0x310) as *mut i64);
                          if *((v58 + 0x10) as *mut i64) != 0 {
                            /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                          }
                          *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                          __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                          *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                          v57 = *((a0 as i64 + 0xb0) as *mut u64);
                          v55 = *((a0 as i64 + 0x98) as *mut u64);
                          if v57 == v55 {
                            __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                            v57 = *((a0 as i64 + 0xb0) as *mut u64);
                            v55 = *((a0 as i64 + 0x98) as *mut u64);
                          }
                          *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                          v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                          v1 = 0;
                          if v55 <= v57 {
                            v1 = v55;
                          }
                          *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                          __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,0x107e5043d as *mut u8,10);
                          if v33 == 0xffffffffffffffff as *mut *mut u8 {
                            /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                          }
                          v81._8_8_ = v275;
                          v81._0_8_ = v274;
                          v34[1] = ((v33 as u64) >> 0x20) as i32;
                          v34[0] = v33 as i32;
                          v80 = v273;
                          v82._0_16_ = v276._0_16_;
                          v83._0_8_ = v277._0_8_;
                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                          v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                          if v51 == core::ptr::null_mut__ {
                            /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
                          }
                          v17._4_4_ = v34[1];
                          v17._0_4_ = v34[0];
                          v17._8_8_ = v80 as u64;
                          *v51 = 1;
                          v51[1] = 1;
                          *(&mut v51[2] as *mut [u8; 16]) = v17._0_16_;
                          *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                          *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                          v51[8] = v83._0_8_;
                          v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                          __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50547 as *mut u8,1,1,0x10964d8a8,v51,0,&mut v33,1,0x10964d328);
                          if v34[0] == 2 {
                            /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                          }
                          v286 = v91;
                          v287 = v92;
                          v288 = v93;
                          v289 = v94;
                          v290 = v95;
                          v291 = v96;
                          v278 = v84;
                          v279 = v85;
                          v280 = v86._0_8_;
                          v281 = v86._8_8_;
                          v282 = v87;
                          v283 = v88;
                          v284 = v89;
                          v285 = v90;
                          v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                          v273 = v80;
                          v274 = v81._0_8_;
                          v275 = v81._8_8_;
                          v276._0_16_ = v82._0_16_;
                          v277._0_16_ = v83._0_16_;
                          v58 = *((a0 as i64 + 0x310) as *mut i64);
                          if *((v58 + 0x10) as *mut i64) == 0 {
                            *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                            __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                            *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                            v57 = *((a0 as i64 + 0xb0) as *mut u64);
                            v55 = *((a0 as i64 + 0x98) as *mut u64);
                            if v57 == v55 {
                              __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                              v57 = *((a0 as i64 + 0xb0) as *mut u64);
                              v55 = *((a0 as i64 + 0x98) as *mut u64);
                            }
                            *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                            v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                            v1 = 0;
                            if v55 <= v57 {
                              v1 = v55;
                            }
                            *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                            if v52 & 0xff != 2 { // branch-flip
                              __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action26RevertConversationToCursorEB16_(v34,0x107e50548 as *mut u8,10);
                              v286 = v91;
                              v287 = v92;
                              v288 = v93;
                              v289 = v94;
                              v290 = v95;
                              v291 = v96;
                              v278 = v84;
                              v279 = v85;
                              v280 = v86._0_8_;
                              v281 = v86._8_8_;
                              v282 = v87;
                              v283 = v88;
                              v284 = v89;
                              v285 = v90;
                              v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                              v273 = v80;
                              v274 = v81._0_8_;
                              v275 = v81._8_8_;
                              v276._0_16_ = v82._0_16_;
                              v277._0_16_ = v83._0_16_;
                              v58 = *((a0 as i64 + 0x310) as *mut i64);
                              if *((v58 + 0x10) as *mut i64) == 0 {
                                *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                                *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                v55 = *((a0 as i64 + 0x98) as *mut u64);
                                if v57 == v55 {
                                  __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                  v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                  v55 = *((a0 as i64 + 0x98) as *mut u64);
                                }
                                *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                v1 = 0;
                                if v55 <= v57 {
                                  v1 = v55;
                                }
                                *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action11StartReviewEB16_(v34,0x107e5055b as *mut u8,0xc);
                                v286 = v91;
                                v287 = v92;
                                v288 = v93;
                                v289 = v94;
                                v290 = v95;
                                v291 = v96;
                                v278 = v84;
                                v279 = v85;
                                v280 = v86._0_8_;
                                v281 = v86._8_8_;
                                v282 = v87;
                                v283 = v88;
                                v284 = v89;
                                v285 = v90;
                                v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                                v273 = v80;
                                v274 = v81._0_8_;
                                v275 = v81._8_8_;
                                v276._0_16_ = v82._0_16_;
                                v277._0_16_ = v83._0_16_;
                                v58 = *((a0 as i64 + 0x310) as *mut i64);
                                if *((v58 + 0x10) as *mut i64) == 0 {
                                  *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                  __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                                  *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                  v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                  v55 = *((a0 as i64 + 0x98) as *mut u64);
                                  if v57 == v55 {
                                    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                    v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                    v55 = *((a0 as i64 + 0x98) as *mut u64);
                                  }
                                  *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                  v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                  v1 = 0;
                                  if v55 <= v57 {
                                    v1 = v55;
                                  }
                                  *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action17CopyThreadContentEB16_(v34,0x107e50572 as *mut u8,10);
                                  v53 = 0x107e5057c as *mut u8;
                                  v56 = 10;
                                  /* kuna: unstructured goto to label_10296e84c */ panic!("kuna: unstructured goto to label_10296e84c");
                                }
                              }
                            }
                            else {
                              __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action26RevertConversationToCursorEB16_(v34,0x107e50552 as *mut u8,9);
                              v286 = v91;
                              v287 = v92;
                              v288 = v93;
                              v289 = v94;
                              v290 = v95;
                              v291 = v96;
                              v278 = v84;
                              v279 = v85;
                              v280 = v86._0_8_;
                              v281 = v86._8_8_;
                              v282 = v87;
                              v283 = v88;
                              v284 = v89;
                              v285 = v90;
                              v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                              v273 = v80;
                              v274 = v81._0_8_;
                              v275 = v81._8_8_;
                              v276._0_16_ = v82._0_16_;
                              v277._0_16_ = v83._0_16_;
                              v58 = *((a0 as i64 + 0x310) as *mut i64);
                              if *((v58 + 0x10) as *mut i64) == 0 {
                                *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                                *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                v55 = *((a0 as i64 + 0x98) as *mut u64);
                                if v57 == v55 {
                                  __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                  v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                  v55 = *((a0 as i64 + 0x98) as *mut u64);
                                }
                                *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                v1 = 0;
                                if v55 <= v57 {
                                  v1 = v55;
                                }
                                *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action11StartReviewEB16_(v34,0x107e50567 as *mut u8,0xb);
                                v286 = v91;
                                v287 = v92;
                                v288 = v93;
                                v289 = v94;
                                v290 = v95;
                                v291 = v96;
                                v278 = v84;
                                v279 = v85;
                                v280 = v86._0_8_;
                                v281 = v86._8_8_;
                                v282 = v87;
                                v283 = v88;
                                v284 = v89;
                                v285 = v90;
                                v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                                v273 = v80;
                                v274 = v81._0_8_;
                                v275 = v81._8_8_;
                                v276._0_16_ = v82._0_16_;
                                v277._0_16_ = v83._0_16_;
                                v58 = *((a0 as i64 + 0x310) as *mut i64);
                                if *((v58 + 0x10) as *mut i64) == 0 {
                                  *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                  __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                                  *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                  v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                  v55 = *((a0 as i64 + 0x98) as *mut u64);
                                  if v57 == v55 {
                                    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                    v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                    v55 = *((a0 as i64 + 0x98) as *mut u64);
                                  }
                                  *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                  v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                  v1 = 0;
                                  if v55 <= v57 {
                                    v1 = v55;
                                  }
                                  *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action17CopyThreadContentEB16_(v34,0x107e50586 as *mut u8,9);
                                  v53 = 0x107e5058f as *mut u8;
                                  v56 = 9;
// label_10296e84c:
                                  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action13CopyShareLinkEB16_(&mut v35,v53,v56);
                                  v58 = *((a0 as i64 + 0x310) as *mut i64);
                                  if *((v58 + 0x10) as *mut i64) == 0 {
                                    *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                    __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj2_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                                    *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                    v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                    v55 = *((a0 as i64 + 0x98) as *mut u64);
                                    if v57 == v55 {
                                      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                      v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                      v55 = *((a0 as i64 + 0x98) as *mut u64);
                                    }
                                    *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                    v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                    v1 = 0;
                                    if v55 <= v57 {
                                      v1 = v55;
                                    }
                                    *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                    v34[1] = ((&mut v41 as u64) >> 0x20) as i32;
                                    v34[0] = &mut v41 as i32;
                                    v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                                    v81._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                                    v81._0_8_ = 0x10964f128 as *mut *mut u8;
                                    v82._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view as u64;
                                    v82._0_8_ = 0x10964f108;
                                    v83._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view as u64;
                                    v83._0_8_ = 0x10964f118;
                                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v48,0x10939bcc5,v34);
                                    __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v76,v77);
                                    if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                      /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                    }
                                    v81._8_8_ = v275;
                                    v81._0_8_ = v274;
                                    v34[1] = ((v33 as u64) >> 0x20) as i32;
                                    v34[0] = v33 as i32;
                                    v80 = v273;
                                    v82._0_16_ = v276._0_16_;
                                    v83._0_8_ = v277._0_8_;
                                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                    v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                    if v51 == core::ptr::null_mut__ {
                                      /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
                                    }
                                    v18._4_4_ = v34[1];
                                    v18._0_4_ = v34[0];
                                    v18._8_8_ = v80 as u64;
                                    *v51 = 1;
                                    v51[1] = 1;
                                    *(&mut v51[2] as *mut [u8; 16]) = v18._0_16_;
                                    *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                    *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                    v51[8] = v83._0_8_;
                                    v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                    __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50431 as *mut u8,3,1,0x10964d3d8,v51,0,&mut v33,1,0x10964d328);
                                    if v34[0] == 2 {
                                      /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                    }
                                    v286 = v91;
                                    v287 = v92;
                                    v288 = v93;
                                    v289 = v94;
                                    v290 = v95;
                                    v291 = v96;
                                    v278 = v84;
                                    v279 = v85;
                                    v280 = v86._0_8_;
                                    v281 = v86._8_8_;
                                    v282 = v87;
                                    v283 = v88;
                                    v284 = v89;
                                    v285 = v90;
                                    v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                                    v273 = v80;
                                    v274 = v81._0_8_;
                                    v275 = v81._8_8_;
                                    v276._0_16_ = v82._0_16_;
                                    v277._0_16_ = v83._0_16_;
                                    v58 = *((a0 as i64 + 0x310) as *mut i64);
                                    if *((v58 + 0x10) as *mut i64) != 0 {
                                      /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                                    }
                                    *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                    __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                                    *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                    v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                    v55 = *((a0 as i64 + 0x98) as *mut u64);
                                    if v57 == v55 {
                                      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                      v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                      v55 = *((a0 as i64 + 0x98) as *mut u64);
                                    }
                                    *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                    v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                    v1 = 0;
                                    if v55 <= v57 {
                                      v1 = v55;
                                    }
                                    *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                    __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v6._8_8_,v68);
                                    if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                      /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                    }
                                    v81._8_8_ = v275;
                                    v81._0_8_ = v274;
                                    v34[1] = ((v33 as u64) >> 0x20) as i32;
                                    v34[0] = v33 as i32;
                                    v80 = v273;
                                    v82._0_16_ = v276._0_16_;
                                    v83._0_8_ = v277._0_8_;
                                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                    v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                    if v51 != core::ptr::null_mut__ {
                                      v19._4_4_ = v34[1];
                                      v19._0_4_ = v34[0];
                                      v19._8_8_ = v80 as u64;
                                      *v51 = 1;
                                      v51[1] = 1;
                                      *(&mut v51[2] as *mut [u8; 16]) = v19._0_16_;
                                      *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                      *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                      v51[8] = v83._0_8_;
                                      v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                      __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50431 as *mut u8,3,1,0x10964d6b0,v51,0,&mut v33,1,0x10964d328);
                                      if v34[0] == 2 {
                                        /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                      }
                                      v265 = v89;
                                      v266 = v90;
                                      v267 = v91;
                                      v268 = v92;
                                      v269 = v93;
                                      v270 = v94;
                                      v271 = v95;
                                      v272 = v96;
                                      v258 = v83._0_8_;
                                      v259 = v83._8_8_;
                                      v260 = v84;
                                      v261 = v85;
                                      v262._0_16_ = v86._0_16_;
                                      v263 = v87;
                                      v264 = v88;
                                      v4._4_4_ = v34[1];
                                      v4._0_4_ = v34[0];
                                      v4._8_8_ = v80 as u64;
                                      v256._0_16_ = v81._0_16_;
                                      v257._0_16_ = v82._0_16_;
                                      __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v6._8_8_,v68);
                                      if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                        /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                      }
                                      v81._8_8_ = v275;
                                      v81._0_8_ = v274;
                                      v34[1] = ((v33 as u64) >> 0x20) as i32;
                                      v34[0] = v33 as i32;
                                      v80 = v273;
                                      v82._0_16_ = v276._0_16_;
                                      v83._0_8_ = v277._0_8_;
                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                      if v51 != core::ptr::null_mut__ {
                                        v20._4_4_ = v34[1];
                                        v20._0_4_ = v34[0];
                                        v20._8_8_ = v80 as u64;
                                        *v51 = 1;
                                        v51[1] = 1;
                                        *(&mut v51[2] as *mut [u8; 16]) = v20._0_16_;
                                        *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                        *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                        v51[8] = v83._0_8_;
                                        v34[0] = CONCAT31(v34[0]._1_3_,0xff);
                                        __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(&mut v33,0x107e50434 as *mut u8,9,1,0x10964d6e8,v51,0,v34,1,0x10964d328);
                                        if v33 as i32 == 2 {
                                          /* kuna: unstructured goto to label_10296f99c */ panic!("kuna: unstructured goto to label_10296f99c");
                                        }
                                        v107 = v284;
                                        v108 = v285;
                                        v109 = v286;
                                        v110 = v287;
                                        v111 = v288;
                                        v112 = v289;
                                        v113 = v290;
                                        v114 = v291;
                                        v100 = v277._0_8_;
                                        v101 = v277._8_8_;
                                        v102 = v278;
                                        v103 = v279;
                                        v104 = v280;
                                        v105 = v281;
                                        v106._8_8_ = v283;
                                        v106._0_8_ = v282;
                                        v98._8_8_ = v275 as u64;
                                        v98._0_8_ = v274 as u64;
                                        v99._0_16_ = v276._0_16_;
                                        v91 = v267;
                                        v92 = v268;
                                        v93 = v269;
                                        v94 = v270;
                                        v95 = v271;
                                        v96 = v272;
                                        v35 = v33;
                                        v97 = v273;
                                        v83._8_8_ = v259;
                                        v83._0_8_ = v258;
                                        v84 = v260;
                                        v85 = v261;
                                        v86._0_16_ = v262._0_16_;
                                        v87 = v263;
                                        v88 = v264;
                                        v89 = v265;
                                        v90 = v266;
                                        v34[1] = SUB164(v4._0_16_,4);
                                        v34[0] = SUB164(v4._0_16_,0);
                                        v80 = v4._8_8_ as *mut *const ();
                                        v81._0_16_ = v256._0_16_;
                                        v82._0_16_ = v257._0_16_;
                                        v58 = *((a0 as i64 + 0x310) as *mut i64);
                                        if *((v58 + 0x10) as *mut i64) != 0 {
                                          /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                                        }
                                        *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                        __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj2_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                                        *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                        v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                        v55 = *((a0 as i64 + 0x98) as *mut u64);
                                        if v57 == v55 {
                                          __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                          v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                          v55 = *((a0 as i64 + 0x98) as *mut u64);
                                        }
                                        *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                        v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                        v1 = 0;
                                        if v55 <= v57 {
                                          v1 = v55;
                                        }
                                        *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                        __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v6._8_8_,v68);
                                        if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                          /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                        }
                                        v81._8_8_ = v275;
                                        v81._0_8_ = v274;
                                        v34[1] = ((v33 as u64) >> 0x20) as i32;
                                        v34[0] = v33 as i32;
                                        v80 = v273;
                                        v82._0_16_ = v276._0_16_;
                                        v83._0_8_ = v277._0_8_;
                                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                        v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                        if v51 != core::ptr::null_mut__ {
                                          v21._4_4_ = v34[1];
                                          v21._0_4_ = v34[0];
                                          v21._8_8_ = v80 as u64;
                                          *v51 = 1;
                                          v51[1] = 1;
                                          *(&mut v51[2] as *mut [u8; 16]) = v21._0_16_;
                                          *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                          *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                          v51[8] = v83._0_8_;
                                          v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                          __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e50431 as *mut u8,3,1,0x10964d410,v51,0,&mut v33,1,0x10964d328);
                                          if v34[0] == 2 {
                                            /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                          }
                                          v265 = v89;
                                          v266 = v90;
                                          v267 = v91;
                                          v268 = v92;
                                          v269 = v93;
                                          v270 = v94;
                                          v271 = v95;
                                          v272 = v96;
                                          v258 = v83._0_8_;
                                          v259 = v83._8_8_;
                                          v260 = v84;
                                          v261 = v85;
                                          v262._0_16_ = v86._0_16_;
                                          v263 = v87;
                                          v264 = v88;
                                          v4._4_4_ = v34[1];
                                          v4._0_4_ = v34[0];
                                          v4._8_8_ = v80 as u64;
                                          v256._0_16_ = v81._0_16_;
                                          v257._0_16_ = v82._0_16_;
                                          __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v6._8_8_,v68);
                                          if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                            /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                          }
                                          v81._8_8_ = v275;
                                          v81._0_8_ = v274;
                                          v34[1] = ((v33 as u64) >> 0x20) as i32;
                                          v34[0] = v33 as i32;
                                          v80 = v273;
                                          v82._0_16_ = v276._0_16_;
                                          v83._0_8_ = v277._0_8_;
                                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                          v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                          if v51 != core::ptr::null_mut__ {
                                            v22._4_4_ = v34[1];
                                            v22._0_4_ = v34[0];
                                            v22._8_8_ = v80 as u64;
                                            *v51 = 1;
                                            v51[1] = 1;
                                            *(&mut v51[2] as *mut [u8; 16]) = v22._0_16_;
                                            *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                            *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                            v51[8] = v83._0_8_;
                                            v34[0] = CONCAT31(v34[0]._1_3_,0xff);
                                            __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(&mut v33,0x107e50434 as *mut u8,9,1,0x10964d448,v51,0,v34,1,0x10964d328);
                                            if v33 as i32 == 2 {
                                              /* kuna: unstructured goto to label_10296f99c */ panic!("kuna: unstructured goto to label_10296f99c");
                                            }
                                            v107 = v284;
                                            v108 = v285;
                                            v109 = v286;
                                            v110 = v287;
                                            v111 = v288;
                                            v112 = v289;
                                            v113 = v290;
                                            v114 = v291;
                                            v100 = v277._0_8_;
                                            v101 = v277._8_8_;
                                            v102 = v278;
                                            v103 = v279;
                                            v104 = v280;
                                            v105 = v281;
                                            v106._8_8_ = v283;
                                            v106._0_8_ = v282;
                                            v98._8_8_ = v275 as u64;
                                            v98._0_8_ = v274 as u64;
                                            v99._0_16_ = v276._0_16_;
                                            v91 = v267;
                                            v92 = v268;
                                            v93 = v269;
                                            v94 = v270;
                                            v95 = v271;
                                            v96 = v272;
                                            v35 = v33;
                                            v97 = v273;
                                            v83._8_8_ = v259;
                                            v83._0_8_ = v258;
                                            v84 = v260;
                                            v85 = v261;
                                            v86._0_16_ = v262._0_16_;
                                            v87 = v263;
                                            v88 = v264;
                                            v89 = v265;
                                            v90 = v266;
                                            v34[1] = SUB164(v4._0_16_,4);
                                            v34[0] = SUB164(v4._0_16_,0);
                                            v80 = v4._8_8_ as *mut *const ();
                                            v81._0_16_ = v256._0_16_;
                                            v82._0_16_ = v257._0_16_;
                                            v58 = *((a0 as i64 + 0x310) as *mut i64);
                                            if *((v58 + 0x10) as *mut i64) != 0 {
                                              /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                                            }
                                            *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                            __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj2_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                                            *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                            v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                            v55 = *((a0 as i64 + 0x98) as *mut u64);
                                            if v57 == v55 {
                                              __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                              v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                              v55 = *((a0 as i64 + 0x98) as *mut u64);
                                            }
                                            *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                            v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                            v1 = 0;
                                            if v55 <= v57 {
                                              v1 = v55;
                                            }
                                            *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                            __RINvNtCs8Xwf1g8Uyxg_8tools_ui16terminal_actions25register_terminal_actionsNtCskCbmHeb9tSX_14editor_actions4CopyECs8IpwkmZUuEM_11thread_view(v66,v67,a0);
                                            v34[1] = ((&mut v41 as u64) >> 0x20) as i32;
                                            v34[0] = &mut v41 as i32;
                                            v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                                            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v49,0x10939bcdc,v34);
                                            __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v78,v79);
                                            if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                              /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                            }
                                            v81._8_8_ = v275;
                                            v81._0_8_ = v274;
                                            v34[1] = ((v33 as u64) >> 0x20) as i32;
                                            v34[0] = v33 as i32;
                                            v80 = v273;
                                            v82._0_16_ = v276._0_16_;
                                            v83._0_8_ = v277._0_8_;
                                            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                            v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                            if v51 != core::ptr::null_mut__ {
                                              v23._4_4_ = v34[1];
                                              v23._0_4_ = v34[0];
                                              v23._8_8_ = v80 as u64;
                                              *v51 = 1;
                                              v51[1] = 1;
                                              *(&mut v51[2] as *mut [u8; 16]) = v23._0_16_;
                                              *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                              *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                              v51[8] = v83._0_8_;
                                              v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                              __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e505c8 as *mut u8,2,1,0x10964d800,v51,0,&mut v33,1,0x10964d328);
                                              if v34[0] == 2 {
                                                /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                              }
                                              v197 = v89;
                                              v198 = v90;
                                              v199 = v91;
                                              v200 = v92;
                                              v201 = v93;
                                              v202 = v94;
                                              v203 = v95;
                                              v204 = v96;
                                              v190 = v83._0_8_;
                                              v191 = v83._8_8_;
                                              v192 = v84;
                                              v193 = v85;
                                              v194._0_16_ = v86._0_16_;
                                              v195 = v87;
                                              v196 = v88;
                                              v24._4_4_ = v34[1];
                                              v24._0_4_ = v34[0];
                                              v24._8_8_ = v80 as u64;
                                              v188._0_16_ = v81._0_16_;
                                              v189._0_16_ = v82._0_16_;
                                              __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v78,v79);
                                              if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                                /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                              }
                                              v81._8_8_ = v275;
                                              v81._0_8_ = v274;
                                              v34[1] = ((v33 as u64) >> 0x20) as i32;
                                              v34[0] = v33 as i32;
                                              v80 = v273;
                                              v82._0_16_ = v276._0_16_;
                                              v83._0_8_ = v277._0_8_;
                                              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                              v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                              if v51 != core::ptr::null_mut__ {
                                                v25._4_4_ = v34[1];
                                                v25._0_4_ = v34[0];
                                                v25._8_8_ = v80 as u64;
                                                *v51 = 1;
                                                v51[1] = 1;
                                                *(&mut v51[2] as *mut [u8; 16]) = v25._0_16_;
                                                *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                                *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                                v51[8] = v83._0_8_;
                                                v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                                __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,_downhomecapacity_overflowcalled__Result::unwrap____on_an__Err__valueassertion_failed__new_cap____lenassertion_failed__index___lenlayoutassertion_failed__match_track_edge_idx___n____LeftOrRight::Left_idx_____idx____old_left_len__n____LeftOrRight::Right_idx_____idx____right_len__n_assertion_failed__new_left_len____CAPACITYassertion_failed__edge_height____self_node_height___1assertion_failed__self_height___0assertion_failed__src_len______dst_len__assertion_failed__old_right_len___count____CAPACITYassertion_failed__old_left_len____countinternal_error__entered_unreachable_codeassertion_failed__old_left_len___count____CAPACITYassertion_failed__old_right_len____countinternal_error__entered_unreachable_code__empty_internal_nodeassertion_failed__edge_height____self_height___1_,4,1,0x10964d7c8,v51,0,&mut v33,1,0x10964d328);
                                                if v34[0] == 2 {
                                                  /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                                }
                                                v214 = v89;
                                                v215 = v90;
                                                v216 = v91;
                                                v217 = v92;
                                                v218 = v93;
                                                v219 = v94;
                                                v220 = v95;
                                                v221 = v96;
                                                v207 = v83._0_8_;
                                                v208 = v83._8_8_;
                                                v209 = v84;
                                                v210 = v85;
                                                v211._0_16_ = v86._0_16_;
                                                v212 = v87;
                                                v213 = v88;
                                                v26._4_4_ = v34[1];
                                                v26._0_4_ = v34[0];
                                                v26._8_8_ = v80 as u64;
                                                v205._0_16_ = v81._0_16_;
                                                v206._0_16_ = v82._0_16_;
                                                __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action20MentionPickerConfirmEB16_(v8,0x107e5051d as *mut u8,5,v78,v79);
                                                __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v78,v79);
                                                if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                                  /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                                }
                                                v81._8_8_ = v275;
                                                v81._0_8_ = v274;
                                                v34[1] = ((v33 as u64) >> 0x20) as i32;
                                                v34[0] = v33 as i32;
                                                v80 = v273;
                                                v82._0_16_ = v276._0_16_;
                                                v83._0_8_ = v277._0_8_;
                                                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                                if v51 != core::ptr::null_mut__ {
                                                  v27._4_4_ = v34[1];
                                                  v27._0_4_ = v34[0];
                                                  v27._8_8_ = v80 as u64;
                                                  *v51 = 1;
                                                  v51[1] = 1;
                                                  *(&mut v51[2] as *mut [u8; 16]) = v27._0_16_;
                                                  *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                                  *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                                  v51[8] = v83._0_8_;
                                                  v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                                  __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,v54,v60,1,0x10964db10,v51,0,&mut v33,1,0x10964d328);
                                                  if v34[0] == 2 {
                                                    /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                                  }
                                                  v248 = v89;
                                                  v249 = v90;
                                                  v250 = v91;
                                                  v251 = v92;
                                                  v252 = v93;
                                                  v253 = v94;
                                                  v254 = v95;
                                                  v255 = v96;
                                                  v241 = v83._0_8_;
                                                  v242 = v83._8_8_;
                                                  v243 = v84;
                                                  v244 = v85;
                                                  v245._0_16_ = v86._0_16_;
                                                  v246 = v87;
                                                  v247 = v88;
                                                  v12._4_4_ = v34[1];
                                                  v12._0_4_ = v34[0];
                                                  v12._8_8_ = v80 as u64;
                                                  v239._0_16_ = v81._0_16_;
                                                  v240._0_16_ = v82._0_16_;
                                                  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action20MentionPickerConfirmEB16_(v4,0x107e50431 as *mut u8,3,v78,v79);
                                                  __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v78,v79);
                                                  if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                                    /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                                  }
                                                  v81._8_8_ = v275;
                                                  v81._0_8_ = v274;
                                                  v34[1] = ((v33 as u64) >> 0x20) as i32;
                                                  v34[0] = v33 as i32;
                                                  v80 = v273;
                                                  v82._0_16_ = v276._0_16_;
                                                  v83._0_8_ = v277._0_8_;
                                                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                  v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                                  if v51 != core::ptr::null_mut__ {
                                                    v28._4_4_ = v34[1];
                                                    v28._0_4_ = v34[0];
                                                    v28._8_8_ = v80 as u64;
                                                    *v51 = 1;
                                                    v51[1] = 1;
                                                    *(&mut v51[2] as *mut [u8; 16]) = v28._0_16_;
                                                    *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                                    *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                                    v51[8] = v83._0_8_;
                                                    v34[0] = CONCAT31(v34[0]._1_3_,0xff);
                                                    __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(&mut v33,0x107e50522 as *mut u8,6,1,0x10964d918,v51,0,v34,1,0x10964d328);
                                                    if v33 as i32 == 2 {
                                                      /* kuna: unstructured goto to label_10296f99c */ panic!("kuna: unstructured goto to label_10296f99c");
                                                    }
                                                    v182 = v286;
                                                    v183 = v287;
                                                    v184 = v288;
                                                    v185 = v289;
                                                    v186 = v290;
                                                    v187 = v291;
                                                    v174 = v278;
                                                    v175 = v279;
                                                    v176 = v280;
                                                    v177 = v281;
                                                    v178 = v282;
                                                    v179 = v283;
                                                    v180 = v284;
                                                    v181 = v285;
                                                    v39 = v33;
                                                    v169 = v273;
                                                    v170 = v274;
                                                    v171 = v275;
                                                    v172._0_16_ = v276._0_16_;
                                                    v173._0_16_ = v277._0_16_;
                                                    __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action25MentionPickerDismissOnNavEB16_(v40,_leftopen__,4,v78,v79);
                                                    __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action25MentionPickerDismissOnNavEB16_(v50,0x107e505ca as *mut u8,5,v78,v79);
                                                    v91 = v199;
                                                    v92 = v200;
                                                    v93 = v201;
                                                    v94 = v202;
                                                    v84 = v192;
                                                    v85 = v193;
                                                    v86._0_16_ = v194._0_16_;
                                                    v87 = v195;
                                                    v88 = v196;
                                                    v89 = v197;
                                                    v90 = v198;
                                                    v34[1] = SUB164(v24._0_16_,4);
                                                    v34[0] = SUB164(v24._0_16_,0);
                                                    v80 = v24._8_8_ as *mut *const ();
                                                    v81._0_16_ = v188._0_16_;
                                                    v82._0_16_ = v189._0_16_;
                                                    v83._8_8_ = v191;
                                                    v83._0_8_ = v190;
                                                    v107 = v214;
                                                    v108 = v215;
                                                    v109 = v216;
                                                    v110 = v217;
                                                    v111 = v218;
                                                    v112 = v219;
                                                    v113 = v220;
                                                    v114 = v221;
                                                    v100 = v207;
                                                    v101 = v208;
                                                    v102 = v209;
                                                    v103 = v210;
                                                    v104 = v211._0_8_;
                                                    v105 = v211._8_8_;
                                                    v106._8_8_ = v213;
                                                    v106._0_8_ = v212;
                                                    v95 = v203;
                                                    v96 = v204;
                                                    v35 = v26._0_8_ as *mut *mut u8;
                                                    v97 = v26._8_8_ as *mut *const ();
                                                    v98._0_16_ = v205._0_16_;
                                                    v99._0_16_ = v206._0_16_;
                                                    v126 = v233;
                                                    v127 = v234;
                                                    v128 = v235;
                                                    v129 = v236;
                                                    v119 = v226;
                                                    v120 = v227;
                                                    v121._0_16_ = v228._0_16_;
                                                    v122 = v229;
                                                    v123 = v230;
                                                    v124 = v231;
                                                    v125 = v232;
                                                    v36 = v8._0_8_ as *mut *mut u8;
                                                    v115 = v8._8_8_ as *mut *const ();
                                                    v116._0_16_ = v222._0_16_;
                                                    v117._0_16_ = v223._0_16_;
                                                    v118._8_8_ = v225;
                                                    v118._0_8_ = v224;
                                                    v145 = v248;
                                                    v146 = v249;
                                                    v147 = v250;
                                                    v148 = v251;
                                                    v149 = v252;
                                                    v150 = v253;
                                                    v151 = v254;
                                                    v152 = v255;
                                                    v137 = v241;
                                                    v138 = v242;
                                                    v139 = v243;
                                                    v140 = v244;
                                                    v141 = v245._0_8_;
                                                    v142 = v245._8_8_;
                                                    v143 = v246;
                                                    v144 = v247;
                                                    v130 = v237;
                                                    v131 = v238;
                                                    v37 = v12._0_8_ as *mut *mut u8;
                                                    v132 = v12._8_8_ as *mut *const ();
                                                    v133 = v239._0_8_ as *mut *mut u8;
                                                    v134 = v239._8_8_ as *mut *const ();
                                                    v135 = v240._0_8_;
                                                    v136 = v240._8_8_;
                                                    v163 = v267;
                                                    v164 = v268;
                                                    v165 = v269;
                                                    v166 = v270;
                                                    v167 = v271;
                                                    v168 = v272;
                                                    v30._8_8_ = v259;
                                                    v30._0_8_ = v258;
                                                    v156 = v260;
                                                    v157 = v261;
                                                    v158._0_16_ = v262._0_16_;
                                                    v159 = v263;
                                                    v160 = v264;
                                                    v161 = v265;
                                                    v162 = v266;
                                                    v38 = v4._0_8_;
                                                    v153 = v4._8_8_;
                                                    v154._0_16_ = v256._0_16_;
                                                    v155._0_16_ = v257._0_16_;
                                                    v58 = *((a0 as i64 + 0x310) as *mut i64);
                                                    if *((v58 + 0x10) as *mut i64) == 0 {
                                                      *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                                      __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj8_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                                                      *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                                      v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                      v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                      if v57 == v55 {
                                                        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                                        v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                        v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                      }
                                                      *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                                      v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                                      v1 = 0;
                                                      if v55 <= v57 {
                                                        v1 = v55;
                                                      }
                                                      *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                                      v34[1] = 1;
                                                      v34[0] = 0x964f138;
                                                      v80 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                                                      v81._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                                                      v81._0_8_ = &mut v41;
                                                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,0x109377bc0,v34);
                                                      v32 = v273;
                                                      __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action20MentionPickerConfirmEB16_(v34,0x107e50431 as *mut u8,3,v273,v274);
                                                      v58 = *((a0 as i64 + 0x310) as *mut i64);
                                                      if *((v58 + 0x10) as *mut i64) == 0 {
                                                        *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                                        __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                                                        *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                                        v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                        v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                        if v57 == v55 {
                                                          __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                                          v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                          v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                        }
                                                        *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                                        v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                                        v1 = 0;
                                                        if v55 <= v57 {
                                                          v1 = v55;
                                                        }
                                                        *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                                        if v33 != core::ptr::null_mut__ {
                                                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,v33,1);
                                                        }
                                                        __RNvMs2_NtNtCsknDSj2gI8Pz_4gpui6keymap7contextNtB5_26KeyBindingContextPredicate5parse(&mut v33,v6._8_8_,v68);
                                                        if v33 == 0xffffffffffffffff as *mut *mut u8 {
                                                          /* kuna: unstructured goto to label_10296f930 */ panic!("kuna: unstructured goto to label_10296f930");
                                                        }
                                                        v81._8_8_ = v275;
                                                        v81._0_8_ = v274;
                                                        v34[1] = ((v33 as u64) >> 0x20) as i32;
                                                        v34[0] = v33 as i32;
                                                        v80 = v273;
                                                        v82._0_16_ = v276._0_16_;
                                                        v83._0_8_ = v277._0_8_;
                                                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                        v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
                                                        if v51 == core::ptr::null_mut__ {
                                                          /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
                                                        }
                                                        v29._4_4_ = v34[1];
                                                        v29._0_4_ = v34[0];
                                                        v29._8_8_ = v80 as u64;
                                                        *v51 = 1;
                                                        v51[1] = 1;
                                                        *(&mut v51[2] as *mut [u8; 16]) = v29._0_16_;
                                                        *(&mut v51[4] as *mut [u8; 16]) = v81._0_16_;
                                                        *(&mut v51[6] as *mut [u8; 16]) = v82._0_16_;
                                                        v51[8] = v83._0_8_;
                                                        v33 = CONCAT71(v33._1_7_,0xff) as *mut *mut u8;
                                                        __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding4load(v34,0x107e505e7 as *mut u8,10,1,0x10964d950,v51,0,&mut v33,1,0x10964d328);
                                                        if v34[0] == 2 {
                                                          /* kuna: unstructured goto to label_10296f968 */ panic!("kuna: unstructured goto to label_10296f968");
                                                        }
                                                        v286 = v91;
                                                        v287 = v92;
                                                        v288 = v93;
                                                        v289 = v94;
                                                        v290 = v95;
                                                        v291 = v96;
                                                        v278 = v84;
                                                        v279 = v85;
                                                        v280 = v86._0_8_;
                                                        v281 = v86._8_8_;
                                                        v282 = v87;
                                                        v283 = v88;
                                                        v284 = v89;
                                                        v285 = v90;
                                                        v33 = CONCAT44(v34[1],v34[0]) as *mut *mut u8;
                                                        v273 = v80;
                                                        v274 = v81._0_8_;
                                                        v275 = v81._8_8_;
                                                        v276._0_16_ = v82._0_16_;
                                                        v277._0_16_ = v83._0_16_;
                                                        v58 = *((a0 as i64 + 0x310) as *mut i64);
                                                        if *((v58 + 0x10) as *mut i64) == 0 {
                                                          *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                                          __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj1_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,&mut v33);
                                                          *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                                          v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                          v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                          if v57 == v55 {
                                                            __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                                            v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                            v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                          }
                                                          *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                                          v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                                          v1 = 0;
                                                          if v55 <= v57 {
                                                            v1 = v55;
                                                          }
                                                          *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                                          if v52 & 0xff != 2 { // branch-flip
                                                            __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action17MoveToNextMessageEB16_(v34,0x107e505f1 as *mut u8);
                                                            v54 = 0x107e505f6 as *mut u8;
                                                          }
                                                          else {
                                                            __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action17MoveToNextMessageEB16_(v34,0x107e505fb as *mut u8);
                                                            v54 = 0x107e50600 as *mut u8;
                                                          }
                                                          __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtNtCs8IpwkmZUuEM_11thread_view6action17MoveToPrevMessageEB16_(&mut v35,v54);
                                                          v58 = *((a0 as i64 + 0x310) as *mut i64);
                                                          if *((v58 + 0x10) as *mut i64) == 0 {
                                                            *((v58 + 0x10) as *mut u64) = 0xffffffffffffffff;
                                                            __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj2_ECs8IpwkmZUuEM_11thread_view(v58 + 0x18,v34);
                                                            *((v58 + 0x10) as *mut i64) = *((v58 + 0x10) as *mut i64) + 1;
                                                            v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                            v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                            if v57 == v55 {
                                                              __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_(v59);
                                                              v57 = *((a0 as i64 + 0xb0) as *mut u64);
                                                              v55 = *((a0 as i64 + 0x98) as *mut u64);
                                                            }
                                                            *((a0 as i64 + 0xb0) as *mut u64) = v57 + 1;
                                                            v57 = *((a0 as i64 + 0xa8) as *mut i64) + v57;
                                                            v1 = 0;
                                                            if v55 <= v57 {
                                                              v1 = v55;
                                                            }
                                                            *((*((a0 as i64 + 0xa0) as *mut i64) + (v57 - v1) * 0x40) as *mut u32) = 2;
                                                            if v49 != 0 {
                                                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v49,1);
                                                            }
                                                            if v48 != 0 {
                                                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v48,1);
                                                            }
                                                            if v47 != 0 {
                                                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v47,1);
                                                            }
                                                            if v45 != 0 {
                                                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v45,1);
                                                            }
                                                            if v44 != 0 {
                                                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v44,1);
                                                            }
                                                            if v6._0_8_ as *mut u8 != core::ptr::null_mut__ {
                                                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6._8_8_,v6._0_8_,1);
                                                            }
                                                            if v42 == 0 {
                                                              return;
                                                            }
                                                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v42,1);
                                                            return;
                                                          }
                                                        }
                                                      }
                                                    }
                                                    /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        }
                                      }
                                    }
                                    /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
                                  }
                                }
                              }
                            }
                          }
                          /* kuna: unstructured goto to label_10296f95c */ panic!("kuna: unstructured goto to label_10296f95c");
                        }
                      }
                    }
                  }
                }
              }
            }
            /* kuna: unstructured goto to label_10296f924 */ panic!("kuna: unstructured goto to label_10296f924");
          }
        }
      }
    }
  }
  else {
// label_10296f930:
    v34[1] = ((v273 as u64) >> 0x20) as i32;
    v34[0] = v273 as i32;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e50389 as *mut u8,0x2b,v34,0x10964eec8,0x10964ea40);
  }
// label_10296f95c:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109654620);
// label_10296f968:
  *v62 = *((*v61 as i64 + 8) as *mut [u8; 16]);
  loop {
    v274 = v81._8_8_ as *mut *mut u8;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e50389 as *mut u8,0x2b,&mut v33,0x10964eee8,0x10964d350);
// label_10296f99c:
    *v61 = *((*v62 as i64 + 8) as *mut [u8; 16]);
    v81._0_8_ = v275 as *mut *mut u8;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e50389 as *mut u8,0x2b,v34,0x10964eee8,0x10964d350);
// label_10296f9d0:
    v61[0x8f] = *((*v61 as i64 + 8) as *mut [u8; 16]);
  }
}
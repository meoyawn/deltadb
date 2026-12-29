// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1007c94b0; symbol: __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands27execute_thread_tool_request

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands27execute_thread_tool_request(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut [u8; 16], mut a6: *mut [u8; 16], mut a7: *mut [u8; 16], mut a8: u64)
{
  let mut v1: i64; // stack - 0xb40 | x16 | x8
  let mut v2: i32; // w9
  let mut v3: u16; // stack - 0xb20 | stack - 0xb54 | w12 | w13 | w8 | w9
  let mut v4: bool; // tmp
  let mut v5: [u8; 16]; // d0 | d1 | q0 | q3 | stack - 0x350 | stack - 0x358 | stack - 0x660 | stack - 0x668 | stack - 0xa08 | stack - 0xa68 | stack - 0xa69 | stack - 0xa6d | stack - 0xa6e | stack - 0xa6f | stack - 0xa70 | stack - 0xa7e | stack - 0xa7f | stack - 0xa80 | stack - 0xa88 | stack - 0xb80 | x9
  let mut v6: u16; // stack - 0x368 | stack - 0xa7f | stack - 0xa80
  let mut v7: [u8; 16]; // q1 | q3 | stack - 0x348 | stack - 0xa0c | stack - 0xa10 | stack - 0xa69 | stack - 0xa6d | stack - 0xa6e | stack - 0xa6f | stack - 0xa70 | stack - 0xb80 | w10
  let mut v8: [u8; 16]; // q0 | q2 | stack - 0x70e | stack - 0x70f | stack - 0x710 | stack - 0xa30 | stack - 0xa50 | stack - 0xb70
  let mut v9: [u8; 16]; // q0 | q1 | stack - 0x706 | stack - 0x708 | stack - 0xb00
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x3a0 | stack - 0x6a7 | stack - 0x6a8 | w26 | w27 | w28 | x8 | x9
  let mut v11: [u8; 16]; // q0 | stack - 0x6e0 | stack - 0x700
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x3a0 | stack - 0xb00 | stack - 0xb28 | stack - 0xb50 | x1:x0
  let mut v13: u32; // stack - 0xb94 | w0 | w12 | w9
  let mut v14: [u8; 7]; // stack - 0x6a7 | x25
  let mut v15: *mut [u8; 16]; // stack - 0x8c0 | stack - 0xb40 | x0 | x20 | x23 | x24 | x28 | x4
  let mut v16: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x3a0 | stack - 0x6b0 | x0 | x21 | x26 | x27 | x28 | x8
  let mut v17: *mut [u8; 16]; // stack - 0x218 | x8
  let mut v18: *mut i64; // d0 | q0 | stack - 0x838 | stack - 0x840 | x0 | x25 | x8
  let mut v19: u64; // stack - 0x8d8
  let mut v20: [[u8; 16]; 2]; // q0 | stack - 0x900
  let mut v21: *mut i64; // d0 | stack - 0x840 | stack - 0x8b0 | x8
  let mut v22: [u8; 16]; // stack - 0x6ee | stack - 0x6f0 | stack - 0x6f6 | stack - 0x768 | stack - 0x76a | stack - 0x770
  let mut v23: *mut i64; // d0 | stack - 0x300 | stack - 0x7d0 | stack - 0x828 | x8 | x9
  let mut v24: *mut i64; // d0 | stack - 0x7f0 | stack - 0x840 | x1 | x8
  let mut v25: [u8; 24]; // stack - 0x760
  let mut v26: *mut i64; // d0 | stack - 0xad0 | stack - 0xb30 | x2 | x8
  let mut v27: *mut i64; // stack - 0xad8 | stack - 0xb38 | x1 | x10 | x8 | x9
  let mut v28: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x358 | stack - 0x718 | stack - 0xb30 | stack - 0xb80 | x0 | x1 | x14 | x26 | x27 | x8 | x9
  let mut v29: u64; // stack - 0x6c2 | stack - 0x6c8 | stack - 0x708 | stack - 0x70e
  let mut v30: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x370 | stack - 0x98 | stack - 0xb30 | x1 | x10 | x8 | x9
  let mut v31: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x748 | x28 | x8
  let mut v32: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x340 | stack - 0x650 | stack - 0xa58
  let mut v33: i64; // stack - 0x730 | x1
  let mut v34: [u8; 17]; // stack - 0x71
  let mut v35: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x388 | stack - 0x748 | stack - 0xab8 | x28 | x8
  let mut v36: i64; // d0 | stack - 0x9f8
  let mut v37: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x700 | stack - 0xb30 | stack - 0xb80 | x8 | x9
  let mut v38: i64; // stack - 0xb38 | stack - 0xb88 | tmp_ldxn | x10 | x13 | x15 | x8 | x9
  let mut v39: *mut *mut *mut *mut *mut i64; // tmp_ldxn | x8
  let mut v40: i64; // tmp_ldxn | x8
  let mut v41: u32; // stack - 0xb18 | stack - 0xb50 | stack - 0xb54 | stack - 0xb70 | stack - 0xb94 | w0 | w25 | w8
  let mut v42: u32; // w0 | w12 | w27
  let mut v43: u32; // w0
  let mut v44: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x380 | stack - 0x710 | stack - 0x98 | stack - 0xab0 | stack - 0xb20 | stack - 0xb38 | stack - 0xb90 | x0 | x1 | x10 | x27
  let mut v45: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3a0 | stack - 0x6b0 | stack - 0x710 | stack - 0x718 | stack - 0x740 | stack - 0xb20 | stack - 0xb38 | x0 | x10 | x21 | x25 | x26 | x27 | x28
  let mut v46: *mut i64; // q0 | stack - 0x318 | stack - 0x3a0 | stack - 0x838 | stack - 0x840 | stack - 0xb08 | stack - 0xb18 | x0 | x10 | x12 | x25 | x9
  let mut v47: *mut [u8; 16]; // stack - 0x8c0 | stack - 0xb40 | x0 | x20 | x23 | x24 | x28 | x4
  let mut v48: u64; // x1 | x8
  let mut v49: i64; // x1 | x22
  let mut v50: *mut u8; // x1
  let mut v51: u64; // x0 | x1 | x2 | x27
  let mut v52: u64; // x2
  let mut v53: *mut u64; // x0 | x21 | x23 | x8
  let mut v54: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v55: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v56: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v57: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v58: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v59: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v60: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v61: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v62: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v63: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v64: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v65: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v66: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v67: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v68: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v69: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v70: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v71: *mut i64; // stack - 0x300 | stack - 0x7d0 | stack - 0xad8 | stack - 0xb38 | x10 | x28 | x8 | x9
  let mut v72: *mut i64; // q0 | stack - 0xac8 | stack - 0xb28 | x8
  let mut v73: *mut i64; // x27 | x8
  let mut v74: *mut i64; // x8
  let mut v75: *mut i64; // stack - 0xb40 | x11 | x9
  let mut v76: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x308 | stack - 0x390 | stack - 0x6b8 | stack - 0x708 | stack - 0xb18 | x0 | x10 | x11 | x13 | x21 | x27 | x9
  let mut v77: *mut *mut *mut *mut *mut *mut i64; // stack - 0xb30 | x11 | x14 | x8 | x9
  let mut v78: i64; // stack - 0xb50 | x17 | x8
  let mut v79: *mut [u8; 16]; // stack - 0xb00 | stack - 0xb40 | x0 | x19 | x24 | x25 | x27 | x5
  let mut v80: *mut [u8; 16]; // stack - 0x208 | x21
  let mut v81: *mut [u8; 16]; // stack - 0xb40 | x20 | x23 | x28 | x4
  let mut v82: bool; // w24
  let mut v83: *mut [u8; 16]; // stack - 0xb00 | stack - 0xb20 | x0 | x19 | x25 | x9
  let mut v84: *mut [u8; 16]; // stack - 0x8c0 | stack - 0xb00 | stack - 0xb20 | stack - 0xb40 | x0 | x19 | x20 | x24 | x25 | x27 | x5 | x9
  let mut v85: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x358 | stack - 0x3a0 | stack - 0x6b0 | stack - 0x718 | x26 | x27 | x28 | x8 | x9
  let mut v86: i64; // tmp_ldxn | x0 | x1 | x21 | x26 | x8 | x9
  let mut v87: *mut i64; // d0 | stack - 0xad0 | stack - 0xb30 | x27
  let mut v88: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x388 | stack - 0x6a0 | stack - 0x718 | stack - 0x740 | stack - 0x748 | stack - 0xab8 | stack - 0xb20 | stack - 0xb30 | x0 | x28 | x8 | x9
  let mut v89: *mut i64; // x28
  let mut v90: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x350 | stack - 0xa60 | stack - 0xba8 | x10 | x9
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x348 | stack - 0x6a0 | stack - 0xa58 | stack - 0xba0 | x10 | x8 | x9
  let mut v92: u32; // stack - 0xb94 | w0 | w12 | w9
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xa38 | stack - 0xb90 | x1 | x11 | x8
  let mut v94: u32; // stack - 0xb88
  let mut v95: [u8; 16]; // d0 | q0 | stack - 0xa88 | stack - 0xb78 | stack - 0xb80 | x9
  let mut v96: [u8; 16]; // stack - 0x370 | stack - 0x6f8 | stack - 0x710 | stack - 0xb6c | stack - 0xb70 | w13 | w8 | w9
  let mut v97: u32; // stack - 0xb54 | w8 | w9
  let mut v98: [u8; 16]; // d1 | q1 | stack - 0x36f | stack - 0x6f7 | stack - 0x70f | stack - 0xb4c | stack - 0xb50 | w0 | w11 | w9
  let mut v99: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x388 | stack - 0x6a0 | stack - 0x710 | stack - 0x98 | stack - 0xa98 | stack - 0xb38 | x0 | x1 | x10 | x11 | x8 | x9
  let mut v100: [u8; 16]; // q0 | stack - 0x370 | stack - 0x706 | stack - 0x708 | stack - 0xaa0 | stack - 0xb28 | stack - 0xb30 | x11
  let mut v101: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x398 | stack - 0x6a0 | stack - 0x738 | stack - 0xaa8 | stack - 0xb20 | x0 | x11 | x8 | x9
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x380 | stack - 0x6a0 | stack - 0x6b0 | stack - 0x6b8 | stack - 0x708 | stack - 0x88 | stack - 0xb18 | stack - 0xb30 | x10 | x11 | x26 | x8
  let mut v103: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x310 | stack - 0x398 | stack - 0xb10 | x10 | x11 | x8 | x9
  let mut v104: *mut i64; // stack - 0x318 | stack - 0x3a0 | stack - 0xb08 | x1 | x10 | x11 | x12 | x8 | x9
  let mut v105: [u8; 16]; // d0 | q0 | stack - 0xaf8 | stack - 0xb00 | x26 | x27 | x28 | x7 | x9
  let mut v106: *mut i64; // q0 | stack - 0xac8 | stack - 0xb28 | x3 | x8
  let mut v107: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x380 | stack - 0xab0 | x27
  let mut v108: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x398 | stack - 0x6a0 | stack - 0x738 | stack - 0xaa8 | stack - 0xb20 | x0 | x11 | x8 | x9
  let mut v109: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0xaa0
  let mut v110: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x388 | stack - 0x6a0 | stack - 0x710 | stack - 0x98 | stack - 0xa98 | stack - 0xb38 | x0 | x1 | x10 | x11 | x8 | x9
  let mut v111: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0xa90 | x9
  let mut v112: u64; // d1 | q0 | stack - 0x370 | stack - 0xa88 | stack - 0xb80 | x9
  let mut v113: u8; // stack - 0xa80
  let mut v114: u8; // stack - 0xa7f
  let mut v115: [u8; 6]; // stack - 0xa08 | stack - 0xa7e
  let mut v116: u16; // stack - 0xa02 | stack - 0xa78
  let mut v117: [u8; 6]; // stack - 0xa00 | stack - 0xa76
  let mut v118: u8; // stack - 0xa70
  let mut v119: u8; // stack - 0xa6f
  let mut v120: u8; // stack - 0xa6e
  let mut v121: u32; // stack - 0xa10 | stack - 0xa6d | w10
  let mut v122: u8; // stack - 0xa0c | stack - 0xa69 | w10
  let mut v123: u64; // d0 | q0 | stack - 0x338 | stack - 0x350 | stack - 0xa68 | x8
  let mut v124: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | stack - 0x350 | stack - 0xa60 | stack - 0xba8 | x10 | x9
  let mut v125: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x348 | stack - 0x6a0 | stack - 0xa58 | stack - 0xba0 | x10 | x8 | x9
  let mut v126: [u8; 16]; // d0 | d1 | d2 | q0 | stack - 0xa30 | stack - 0xa50
  let mut v127: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q1 | q2 | stack - 0xa20 | stack - 0xa40 | x10
  let mut v128: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0xa38 | stack - 0xb90 | x1 | x11 | x8
  let mut v129: [u8; 16]; // q0 | stack - 0xa30 | stack - 0xa50
  let mut v130: *mut *mut *mut *mut *mut *mut *mut i64; // q2 | stack - 0x860 | stack - 0xa20 | stack - 0xa40 | x10 | x8
  let mut v131: u32; // stack - 0x778 | stack - 0xa10 | stack - 0xa6d | w10 | w8
  let mut v132: u8; // stack - 0x774 | stack - 0xa0c | stack - 0xa69 | w10 | w8
  let mut v133: [u8; 6]; // stack - 0x850 | stack - 0xa08 | stack - 0xa7e
  let mut v134: u16; // stack - 0xa02 | stack - 0xa78
  let mut v135: [u8; 6]; // stack - 0xa00 | stack - 0xa76
  let mut v136: u64; // q0 | stack - 0x9f0
  let mut v137: u64; // d1 | stack - 0x9e8
  let mut v138: u64; // q1 | stack - 0x9e0
  let mut v139: u64; // d0 | stack - 0x9d8
  let mut v140: u64; // q0 | stack - 0x9d0
  let mut v141: [u8; 16]; // q1 | stack - 0x9c8
  let mut v142: u64; // d0 | stack - 0x9b8
  let mut v143: u64; // q0 | stack - 0x9b0
  let mut v144: u64; // d1 | stack - 0x9a8
  let mut v145: u64; // q1 | stack - 0x9a0
  let mut v146: u64; // d0 | stack - 0x998
  let mut v147: u64; // q0 | stack - 0x990
  let mut v148: u64; // d1 | stack - 0x988
  let mut v149: u64; // q1 | stack - 0x980
  let mut v150: u64; // d0 | stack - 0x978
  let mut v151: u64; // q0 | stack - 0x970
  let mut v152: u64; // d1 | stack - 0x968
  let mut v153: u64; // q1 | stack - 0x960
  let mut v154: u64; // d0 | stack - 0x958
  let mut v155: u64; // q0 | stack - 0x950
  let mut v156: u64; // d1 | stack - 0x948
  let mut v157: u64; // d0 | q1 | stack - 0x940
  let mut v158: u64; // d0 | q0 | stack - 0x938
  let mut v159: u64; // d1 | q0 | stack - 0x930
  let mut v160: u64; // d1 | q1 | stack - 0x928
  let mut v161: [u8; 16]; // d0 | q0 | q1 | stack - 0x920
  let mut v162: [u8; 16]; // q0 | q1 | stack - 0x910 | x8
  let mut v163: *mut u8; // stack - 0x8d0
  let mut v164: u64; // stack - 0x8c8
  let mut v165: *mut [u8; 16]; // stack - 0x8c0 | x0 | x20 | x24
  let mut v166: *mut u8; // stack - 0x8b8 | x8
  let mut v167: *mut i64; // q0 | stack - 0x838 | stack - 0x8a8 | x25
  let mut v168: u64; // stack - 0x810 | stack - 0x880 | x8
  let mut v169: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x330 | stack - 0x720 | stack - 0x780 | stack - 0x860 | x10 | x8 | x9
  let mut v170: [u8; 6]; // stack - 0x36e | stack - 0x6c8 | stack - 0x6f6 | stack - 0x70e | stack - 0x770 | stack - 0x850
  let mut v171: u16; // stack - 0x368 | stack - 0x6c2 | stack - 0x6f0 | stack - 0x708 | stack - 0x76a | stack - 0x84a
  let mut v172: [u8; 6]; // stack - 0x366 | stack - 0x6c0 | stack - 0x6ee | stack - 0x706 | stack - 0x768 | stack - 0x848
  let mut v173: *mut i64; // q0 | stack - 0x7e8 | stack - 0x838 | x0 | x25 | x8
  let mut v174: i64; // stack - 0x7e0 | stack - 0x830 | x8
  let mut v175: *mut i64; // d0 | stack - 0x828
  let mut v176: u64; // q0 | stack - 0x820
  let mut v177: u64; // stack - 0x810 | x8
  let mut v178: [u8; 16]; // q0 | stack - 0x808
  let mut v179: u64; // stack - 0x7f8 | x9
  let mut v180: *mut i64; // q0 | stack - 0x7e8 | stack - 0x838 | x8
  let mut v181: i64; // stack - 0x7e0 | stack - 0x830 | x8
  let mut v182: u64; // q0 | stack - 0x7c8 | stack - 0x820
  let mut v183: [u8; 16]; // q0 | stack - 0x7b0 | stack - 0x808
  let mut v184: u64; // stack - 0x7a0 | stack - 0x7f8 | x9
  let mut v185: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x720 | stack - 0x780 | x9
  let mut v186: u32; // stack - 0x35d | stack - 0x778 | w8 | w9
  let mut v187: u8; // stack - 0x359 | stack - 0x774 | w10 | w8
  let mut v188: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x740 | x0 | x27
  let mut v189: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x738 | x9
  let mut v190: u64; // stack - 0x728
  let mut v191: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x720 | stack - 0x780 | x9
  let mut v192: u8; // stack - 0x710 | w13
  let mut v193: u8; // stack - 0x70f | w11
  let mut v194: [u8; 6]; // stack - 0x6c8 | stack - 0x70e
  let mut v195: u16; // stack - 0x6c2 | stack - 0x708
  let mut v196: [u8; 6]; // stack - 0x6c0 | stack - 0x706
  let mut v197: u8; // stack - 0x6f8 | w9
  let mut v198: u8; // stack - 0x6f7 | w9
  let mut v199: [u8; 6]; // stack - 0x6f6 | stack - 0x770
  let mut v200: u16; // stack - 0x6f0 | stack - 0x76a
  let mut v201: [u8; 6]; // stack - 0x6ee | stack - 0x768
  let mut v202: u8; // stack - 0x6e8
  let mut v203: u8; // stack - 0x6e7
  let mut v204: u8; // stack - 0x6e6
  let mut v205: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x6d0 | stack - 0x6f0 | stack - 0x88 | x8
  let mut v206: [u8; 6]; // stack - 0x6c0 | stack - 0x706
  let mut v207: u16; // stack - 0x6ba
  let mut v208: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x6b8 | stack - 0x708 | stack - 0xb18 | stack - 0xb80 | x10 | x11 | x9
  let mut v209: u8; // stack - 0x6a8 | w26 | w27 | w28
  let mut v210: [u8; 7]; // stack - 0x6a7
  let mut v211: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x390 | stack - 0x6a0 | stack - 0xb20 | stack - 0xb30 | x28 | x8 | x9
  let mut v212: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x698 | stack - 0xb30 | x8
  let mut v213: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x690 | x8
  let mut v214: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x688
  let mut v215: [u8; 16]; // q0 | stack - 0x370 | stack - 0x680
  let mut v216: u64; // d0 | stack - 0x360 | stack - 0x670
  let mut v217: u64; // q0 | stack - 0x358 | stack - 0x668
  let mut v218: u64; // d1 | stack - 0x350 | stack - 0x660
  let mut v219: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x658
  let mut v220: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x650
  let mut v221: u64; // q0 | stack - 0x648
  let mut v222: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x308 | stack - 0x390 | stack - 0x6a0 | stack - 0xaa8 | stack - 0xb18 | stack - 0xb20 | x13 | x21 | x8 | x9
  let mut v223: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x388 | stack - 0x698 | stack - 0x748 | stack - 0xaa0 | stack - 0xab8 | stack - 0xb30 | stack - 0xb38 | x28 | x8
  let mut v224: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x380 | stack - 0x690 | stack - 0xa98 | stack - 0xab0 | stack - 0xb18 | x27 | x8
  let mut v225: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x378 | stack - 0x398 | stack - 0x688 | stack - 0x6a0 | stack - 0x6b8 | stack - 0x738 | stack - 0xa90 | stack - 0xaa8 | stack - 0xb20 | stack - 0xb80 | x0 | x11 | x8 | x9
  let mut v226: u8; // stack - 0x370 | w9
  let mut v227: u8; // stack - 0x36f | w9
  let mut v228: [u8; 6]; // stack - 0x36e
  let mut v229: [u8; 6]; // stack - 0x366 | stack - 0x848 | stack - 0xa7e
  let mut v230: u8; // stack - 0x360 | w9
  let mut v231: u8; // stack - 0x35f | stack - 0xb88 | w9
  let mut v232: u8; // stack - 0x35e | w9
  let mut v233: u32; // stack - 0x35d | w9
  let mut v234: u8; // stack - 0x359 | w10
  let mut v235: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x348 | stack - 0x658 | stack - 0xa60 | stack - 0xba0 | x10 | x9
  let mut v236: u64; // d0 | q0 | stack - 0x338 | stack - 0x648 | stack - 0xa50 | stack - 0xa68 | x8
  let mut v237: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x330 | stack - 0x350 | stack - 0xa60 | stack - 0xba8 | x10 | x9
  let mut v238: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x328 | stack - 0x348 | stack - 0x6a0 | stack - 0xa40 | stack - 0xa58 | stack - 0xba0 | x10 | x8 | x9
  let mut v239: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x320 | stack - 0xa38 | x8
  let mut v240: *mut i64; // stack - 0x318 | stack - 0x3a0 | stack - 0xb08 | x10 | x12
  let mut v241: *mut *mut *mut *mut *mut *mut *mut i64; // q2 | stack - 0x310 | stack - 0x398 | stack - 0xa20 | stack - 0xa40 | stack - 0xb10 | x10 | x11 | x8 | x9
  let mut v242: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x308 | stack - 0x390 | stack - 0xa38 | stack - 0xb18 | stack - 0xb90 | x1 | x11 | x13 | x21 | x8 | x9
  let mut v243: *mut i64; // stack - 0x300 | stack - 0x7d0 | x8 | x9
  let mut v244: i64; // stack - 0x210 | x8
  let mut v245: *mut [u8; 16]; // stack - 0x208 | x21 | x8
  let mut v246: u32; // stack - 0xa4 | w8
  let mut v247: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x368 | stack - 0x84a | stack - 0x90 | stack - 0xb38 | x0 | x10 | x8
  let mut v248: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x360 | stack - 0x6d0 | stack - 0x6f0 | stack - 0x88 | stack - 0xb80 | x8
  let mut v249: *mut *const (); // stack - 0x80
  
  v47 = *(&mut (*a1)[8] as *mut *mut [u8; 16]);
  v49 = *(a1[1] as *mut i64);
  v19 = 1;
  v163 = _delta_thread_thread_forking_is_unavailable_without_a_live_workspace__format_messages_requires___messages_FIRST_LAST__messages_requires___format_messagesdeltaprovide_at_least_one___thread____keyword__or___edited_pathno_cloud_credentials__sign_in_from_the_app__or_set_DELTA_IMPERSONATE_and_CLOUD_INTERNAL_API_KEYthread_mount_owners_schema_versionCREATE_TABLE_IF_NOT_EXISTS_app_thread_mount_owners___n____________thread_id_TEXT_NOT_NULL__n____________owner_TEXT_NOT_NULL__n____________state_json_TEXT_NOT_NULL__n____________history_id_BLOB_NOT_NULL__n____________thread_stub_BLOB__n____________PRIMARY_KEY__thread_id__owner__n__________;
  v166 = (v47 as i64 + v49 * 0x18) as *mut u8;
  v164 = 0xc;
  v16 = core::ptr::null_mut__;
  v210 = 0x1077819;
  v209 = 0x76;
  v211 = 0xc as *mut *mut *mut *mut *mut *mut *mut i64;
  v27 = a2;
  v26 = a3;
  v106 = a4;
  v165 = v47;
  __RNvNvMNtNtCs8oSmXJFo3OY_12clap_builder7builder7commandNtB4_7Command3new9new_inner(v10,&mut v16);
  v80 = v245;
  if v245 == v17 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCs8oSmXJFo3OY_12clap_builder7builder9arg_group8ArgGroupE8grow_oneBS_(&mut v17);
  }
  v53 = (v244 + v245 as i64 * 0x68) as *mut u64;
  *v53 = 0;
  v53[1] = 0x10778cb05 as u64;
  v53[2] = dat_106fe70a0;
  v53[3] = dat_106fe70a8;
  v53[4] = 8;
  v53[5] = 0;
  v53[6] = 0;
  v53[7] = 8;
  v53[8] = 0;
  v53[9] = 0;
  v53[10] = 8;
  v53[0xb] = 0;
  *(&mut v53[0xc] as *mut u16) = 0x100;
  v245 = &mut (*v245)[1] as *mut u8;
  memcpy(&mut v16,v10,0x308);
  __RNvXsk_NtCs8hsSsqM5tuH_9delta_app15thread_commandsNtB5_13ThreadCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive10Subcommand19augment_subcommands(v10,&mut v16);
  v246 |= 0x10200;
  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder7builder7commandNtB3_7Command20try_get_matches_fromINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chain5ChainINtNtNtB1v_7sources4once4OnceReEINtNtB1t_3map3MapINtNtNtB1x_5slice4iter4IterNtNtCshxvaOLs88l5_5alloc6string6StringENvMB3w_B3u_6as_strEEB2J_ECs8hsSsqM5tuH_9delta_app(&mut v18,v10,&mut v19);
  v79 = a1;
  if v18 != 0xffffffffffffffff as *mut i64 {
    v80 = v20;
    v21 = v18;
    v167 = v173;
    v168 = v177;
    __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(&mut v18,&mut v21);
    if v18 == 0xffffffffffffffff as *mut i64 {
      v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(10,_a_subcommand_is_required_but_one_was_not_provideddelta::SignInList_only_the_current_thread_s_published_subagent_threadsList_persisted_threads_and_cached_search_metadataAny_member__defaults_to_the_current_threadCURSORContinue_at_this_row_offsetFORMATShow_the_tree_containing_a_thread_without_loading_descendantsSearch_persisted_threads_and_print_matching_thread_metadata_as_JSONFind_threads_relevant_to_the_selected_threadFork_a_thread_and_its_worktrees_into_a_new_local_threadTHREAD_may_be_an_opaque_thread_ID__a_local_Delta_thread_URL_such_as_delta_dev___thread_ID__or_a_copied_Delta_cursor_URL__By_default_forks_the_latest_state__ignoring_any_URL_anchor__Use___revert_to_anchor_to_honor_the_anchor_in_a_copied_URL____at_version_for_an_exact_historical_snapshot__or___at_anchor_to_rewind_at_an_explicitly_encoded_transcript_point__Anchor_based_rewinds_omit_the_revert_event_by_default__Run__thread_sync__first_if_required_history_is_not_resident_Answer_a_natural_language_question_from_persisted_threadsSelect_the_transcript_projection_to_printFIRST_LASTInclusive_message_range__1_to_20_messages___requires___format_messagesCURRENTRead_the_live_current_thread_through_the_built_in_delta_thread_tool__requires___format_messages_and___messages_THREADSThread_id_or_creation_order_index_from__thread_list___can_be_repeatedPrint_selected_thread_transcript_fields_as_JSONStatusThread_id_or_creation_order_index_from__thread_list_Print_a_thread_s_local_sync_status_as_JSON__read_directly_from_storageNever_syncs_or_waits_on_sync__and_never_materializes_the_thread__so_it_stays_cheap_even_for_a_large_thread_delta::SignOutPromptTooLargeInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerdelta_settings_ui::OpenSettings__ThreadToolArgsfailed_to_write_whole_bufferdescription___is_deprecated__use_Display_,0x31) as *mut *mut *mut *mut *mut *mut *mut i64;
      /* kuna: unstructured goto to label_1007c9928 */ panic!("kuna: unstructured goto to label_1007c9928");
    }
    v83 = &mut v22;
    v24 = v18;
    v180 = v173;
    v181 = v174;
    v23 = v175;
    v182 = v176;
    v183._0_16_ = v178._0_16_;
    v184 = v179;
    v84 = v47;
    if v174 != 4 {
// label_1007c9758:
      if v174 != 6 { // branch-flip
// label_1007c979c:
        if v174 != 0xd { // branch-flip
// label_1007c97f4:
          if v174 == 4 {
            v2 = *(v180 as *mut i32);
            v173 = v180;
            /* kuna: unstructured goto to label_1007c9810 */ panic!("kuna: unstructured goto to label_1007c9810");
          }
// label_1007c982c:
          if v174 == 5 {
            if *(v180 as *mut i32) != 0x72657571 || *((v180 as i64 + 4) as *mut u8) != b'y' {
              /* kuna: unstructured goto to label_1007c98d4 */ panic!("kuna: unstructured goto to label_1007c98d4");
            }
            if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) == 0 {
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches15try_remove_manyNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB5_7matches11arg_matches6ValuesNtNtCshxvaOLs88l5_5alloc6string6StringEEECs8hsSsqM5tuH_9delta_app(&mut v16,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6,v10);
              if v16 != core::ptr::null_mut__ { // branch-flip
                v234 = ((v216 as u64) >> 0x38) as u8;
                v233 = ((v216 as u64) >> 0x18) as u32;
                v232 = ((v216 as u64) >> 0x10) as u8;
                v231 = ((v216 as u64) >> 8) as u8;
                v230 = v216 as u8;
                v5._8_8_ = v218;
                v5._0_8_ = v217;
                v235 = v219;
                v32 = v220;
                v236 = v221;
                v10._9_7_ = v210;
                v10[8] = v209;
                v10._0_8_ = v16 as u64;
                v222 = v211;
                v223 = v212;
                v225 = v214;
                v224 = v213;
                v229 = SUB166(v215._0_16_,10);
                v6 = SUB162(v215._0_16_,8);
                v228 = SUB166(v215._0_16_,2);
                v227 = SUB161(v215._0_16_,1);
                v226 = SUB161(v215._0_16_,0);
                __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches6ValuesB11_EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v31,v10);
              }
              else {
                v31 = core::ptr::null_mut__;
                v188 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
                v189 = core::ptr::null_mut__;
              }
              v85 = 0x107781e16 as *mut *mut *mut *mut *mut *mut *mut i64;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onejECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_limitthe_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,5);
              v12._0_16_ = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionjEECs8hsSsqM5tuH_9delta_app(_limitthe_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,5,v10);
              v44 = SUB168(v12._0_16_,8);
              v105._0_8_ = a8;
              if SUB168(v12._0_16_,0) != 1 {
                v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,0x37) as *mut *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_1007cacb4 */ panic!("kuna: unstructured goto to label_1007cacb4");
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_modeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,5);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v33,_modeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,5,v10);
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches15try_remove_manyNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_keywordsquestionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,8);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB5_7matches11arg_matches6ValuesNtNtCshxvaOLs88l5_5alloc6string6StringEEECs8hsSsqM5tuH_9delta_app(&mut v16,_keywordsquestionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,8,v10);
              if v16 != core::ptr::null_mut__ { // branch-flip
                v234 = ((v216 as u64) >> 0x38) as u8;
                v233 = ((v216 as u64) >> 0x18) as u32;
                v232 = ((v216 as u64) >> 0x10) as u8;
                v231 = ((v216 as u64) >> 8) as u8;
                v230 = v216 as u8;
                v5._8_8_ = v218;
                v5._0_8_ = v217;
                v235 = v219;
                v32 = v220;
                v236 = v221;
                v10._9_7_ = v210;
                v10[8] = v209;
                v10._0_8_ = v16 as u64;
                v222 = v211;
                v223 = v212;
                v225 = v214;
                v224 = v213;
                v229 = SUB166(v215._0_16_,10);
                v6 = SUB162(v215._0_16_,8);
                v228 = SUB166(v215._0_16_,2);
                v227 = SUB161(v215._0_16_,1);
                v226 = SUB161(v215._0_16_,0);
                __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches6ValuesB11_EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v29,v10);
              }
              else {
                v29._6_2_ = 0;
                v29._0_6_ = 0;
                v207 = 0;
                v206 = 8;
                v208 = core::ptr::null_mut__;
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches15try_remove_manyNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x107782462,0xb);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB5_7matches11arg_matches6ValuesNtNtCshxvaOLs88l5_5alloc6string6StringEEECs8hsSsqM5tuH_9delta_app(&mut v16,0x107782462,0xb,v10);
              if v16 != core::ptr::null_mut__ { // branch-flip
                v234 = ((v216 as u64) >> 0x38) as u8;
                v233 = ((v216 as u64) >> 0x18) as u32;
                v232 = ((v216 as u64) >> 0x10) as u8;
                v231 = ((v216 as u64) >> 8) as u8;
                v230 = v216 as u8;
                v5._8_8_ = v218;
                v5._0_8_ = v217;
                v235 = v219;
                v32 = v220;
                v236 = v221;
                v10._9_7_ = v210;
                v10[8] = v209;
                v10._0_8_ = v16 as u64;
                v222 = v211;
                v223 = v212;
                v225 = v214;
                v224 = v213;
                v229 = SUB166(v215._0_16_,10);
                v6 = SUB162(v215._0_16_,8);
                v228 = SUB166(v215._0_16_,2);
                v227 = SUB161(v215._0_16_,1);
                v226 = SUB161(v215._0_16_,0);
                __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches6ValuesB11_EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v30,v10);
              }
              else {
                v30 = core::ptr::null_mut__;
                v247 = 0x8 as *mut *const ();
                v248 = core::ptr::null_mut__;
              }
              v85 = 0x10778246d as *mut *mut *mut *mut *mut *mut *mut i64;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x10778246d,0xe);
              v42 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(0x10778246d,0xe,v10);
              v41 = v42 & 0xff;
              v93 = v44;
              if v41 == 2 {
                v51 = 0x10778247b;
                v52 = 0x40;
                /* kuna: unstructured goto to label_1007cac40 */ panic!("kuna: unstructured goto to label_1007cac40");
              }
              v85 = 0x1077824bb as *mut *mut *mut *mut *mut *mut *mut i64;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x1077824bb,0xb);
              v43 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(0x1077824bb,0xb,v10);
              v97 = v41;
              if v43 & 0xff == 2 {
                v51 = 0x1077824c6;
                v52 = 0x3d;
                /* kuna: unstructured goto to label_1007cac40 */ panic!("kuna: unstructured goto to label_1007cac40");
              }
              v94 = v43 & 0xff;
              v85 = 0x107782503 as *mut *mut *mut *mut *mut *mut *mut i64;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13thread_search5ScopeEB1J_(v10,&mut v23,0x107782503,5);
              v41 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13thread_search5ScopeEEB1U_(0x107782503,5,v10);
              if (v41 ^ 0xffffffff) & 0xff == 0 {
                /* kuna: unstructured goto to label_1007cac30 */ panic!("kuna: unstructured goto to label_1007cac30");
              }
              v76 = v208;
              v88 = CONCAT26(v29._6_2_,v29._0_6_) as *mut *mut *mut *mut *mut *mut *mut i64;
              v44 = CONCAT26(v207,v206) as *mut *mut *mut *mut *mut *mut *mut i64;
              v11._8_8_ = v247 as u64;
              v11._0_8_ = v30 as u64;
              v205 = v248;
              v45 = v44;
              v13 = v92;
              if v88 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                /* kuna: unstructured goto to label_1007cb7e4 */ panic!("kuna: unstructured goto to label_1007cb7e4");
              }
              v199 = SUB86((v247 as u64) >> 0x10,0);
              v198 = ((v247 as u64) >> 8) as u8;
              v197 = v247 as u8;
              v37 = v30 as *mut *const ();
              v100._0_8_ = v88 as u64;
              v194 = SUB86((v44 as u64) >> 0x10,0);
              v193 = SUB61(v206,1);
              v192 = v206 as u8;
              v201 = SUB86((v248 as u64) >> 0x10,0);
              v200 = SUB82(v248,0);
              v196 = SUB86((v208 as u64) >> 0x10,0);
              v195 = SUB82(v208,0);
              v202 = v42 as u8;
              v203 = v43 as u8;
              v92 = v41;
              v204 = v41 as u8;
              v85 = 0x106fed330 as *mut *mut *mut *mut *mut *mut *mut i64;
              v28 = v88;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_questionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,8);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v16,_questionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,8,v10);
              v99 = v44;
              if v16 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,0x3a) as *mut *mut *mut *mut *mut *mut *mut i64;
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28);
                if v88 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v88 as i64 * 0x18,8);
                }
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v37);
                v85 = 0x106fed330 as *mut *mut *mut *mut *mut *mut *mut i64;
                v13 = v41;
                if v37 as *mut *mut *mut *mut *mut *mut *mut i64 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1007cb7e4 */ panic!("kuna: unstructured goto to label_1007cb7e4");
                }
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v199,CONCAT11(v198,v197)),v37 as i64 * 0x18,8);
                /* kuna: unstructured goto to label_1007cb7e4 */ panic!("kuna: unstructured goto to label_1007cb7e4");
              }
              v90 = CONCAT71(v210,v209) as *mut *mut *mut *mut *mut *mut *mut i64;
              v91 = v211;
              v101 = v189;
              v185 = v191;
              v95._0_8_ = v37 as u64;
              v96._1_3_ = 0;
              v96[0] = v197;
              v98._1_3_ = 0;
              v98[0] = v198;
              v22._0_6_ = v199;
              v22._8_6_ = v201;
              v22._6_2_ = v200;
              v102 = v16;
              v45 = v188;
              if v31 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                /* kuna: unstructured goto to label_1007cacd8 */ panic!("kuna: unstructured goto to label_1007cacd8");
              }
              v104 = (v76 as u64 & 0xffffffffffffff00) as u64;
              v170 = v199;
              v172 = v201;
              v171 = v200;
              v83 = ((v188 as u64) >> 8) as *mut [u8; 16];
              v169 = v191;
              v103 = (v16 as u64 & 0xffffffffffffff00) as u64;
              v102 = v76;
              v85 = v16;
              v45 = v188;
              v88 = v31;
              /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
            }
            v174 = v181;
          }
          if v174 != 4 { // branch-flip
// label_1007c9894:
            if v174 == 6 {
              /* kuna: unstructured goto to label_1007c98a0 */ panic!("kuna: unstructured goto to label_1007c98a0");
            }
          }
          else if *(v180 as *mut i32) == 0x776f6873 {
            /* kuna: unstructured goto to label_1007c96ac */ panic!("kuna: unstructured goto to label_1007c96ac");
          }
        }
        else if *v180 == 0x6c65722d646e6966 && *((v180 as i64 + 5) as *mut i64) == 0x746e6176656c6572 {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) != 0 {
            v174 = v181;
            /* kuna: unstructured goto to label_1007c97f4 */ panic!("kuna: unstructured goto to label_1007c97f4");
          }
          v105._0_8_ = a8;
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onejECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_limitthe_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,5);
          v12._0_16_ = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionjEECs8hsSsqM5tuH_9delta_app(_limitthe_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,5,v10);
          if SUB168(v12._0_16_,0) & 1 != 0 { // branch-flip
            v85 = 0x107781e52 as *mut *mut *mut *mut *mut *mut *mut i64;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v16,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6,v10);
            v44 = CONCAT71(v210,v209) as *mut *mut *mut *mut *mut *mut *mut i64;
            v102 = v59;
            v45 = 0x107781e52 as *mut *mut *mut *mut *mut *mut *mut i64;
            v99 = SUB168(v12._0_16_,8);
            if v16 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
              v103 = core::ptr::null_mut__;
              v104 = core::ptr::null_mut__;
              v100._0_8_ = v211 as u64;
              v83 = ((v16 as u64) >> 8) as *mut [u8; 16];
              v88 = 0x8000000000000003 as *mut *mut *mut *mut *mut *mut *mut i64;
              v102 = v211;
              v45 = v16;
              v101 = v44;
              /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
            }
          }
          else {
            v44 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,0x37) as *mut *mut *mut *mut *mut *mut *mut i64;
            v102 = v67;
            v45 = 0x107781e16 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          v85 = v45;
          v45 = v44;
// label_1007caa90:
          v105._0_8_ = a8;
          v104 = core::ptr::null_mut__;
          v103 = core::ptr::null_mut__;
          v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
          v88 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
// label_1007cace8:
          loop {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(&mut v23);
            if v24 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v180,v24,1);
            }
            if v88 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
              v44 = (v45 as u64 & 0xff | (v83 as i64) << 8) as *mut *mut *mut *mut *mut *mut *mut i64;
              v133 = v170;
              v135 = ((*(&mut v80[0xb][6] as *mut u64) as u64) >> 0x10) as [u8; 6];
              v134 = *(&mut v80[0xb][6] as *mut u64) as u16;
              v131 = v186;
              v132 = v187;
              v129._0_16_ = v80[9];
              v130 = v169;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(&mut v21);
              if v88 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                /* kuna: unstructured goto to label_1007cad54 */ panic!("kuna: unstructured goto to label_1007cad54");
              }
              v123 = v103 as u64 | v85 as u64 & 0xff;
              v115 = v133;
              v111 = (v104 as u64 | v102 as u64 & 0xff) as *mut *mut *mut *mut *mut *mut *mut i64;
              v117 = v135;
              v116 = v134;
              v121 = v131;
              v122 = v132;
              v126._0_16_ = v129._0_16_;
              v8._0_16_ = v126._0_16_;
              v108 = v101;
              v109 = v100._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
              v110 = v99;
              v112 = v95._0_8_;
              v113 = SUB161(v96._0_16_,0);
              v114 = SUB161(v98._0_16_,0);
              v118 = v97 as u8;
              v119 = v94 as u8;
              v120 = v92 as u8;
              v124 = v90;
              v125 = v91;
              v127 = v130;
              v128 = v93;
              v46 = *(*(&mut a1[1][8] as *mut [u8; 16]) as *mut *mut i64);
              v103 = *(a1[2] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
              v12._0_16_ = *(&mut a1[1][8] as *mut [u8; 16]);
              v76 = *(&mut a1[2][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
              v86 = *(v27[2] as *mut i64);
              *(v27[2] as *mut i64) = v86 + 1;
              v35 = v88;
              v107 = v44;
              if v86 < 0 {
                (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))(); // jump-as-call, return-dupe
                return;
              }
              v71 = v27[2] as *mut i64;
              v86 = **((v105._0_8_ + 8) as *mut *mut i64);
              **((v105._0_8_ + 8) as *mut *mut i64) = v86 + 1;
              v23 = v71;
              if v86 < 0 {
                (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                return;
              }
              v80[0xc] = *((v105._0_8_ + 8) as *mut [u8; 16]);
              v48 = v88 as u64 ^ 0x8000000000000000;
              if 0 <= (v88 as i64) {
                v48 = 5;
              }
              v81 = a5;
              if v48 != 4 { // branch-flip
                if v48 == 5 {
                  v86 = __RNvNtNtCs8hsSsqM5tuH_9delta_app15thread_commands12thread_query29ensure_live_session_signed_in(a5,v105._0_8_);
                  if v86 != 0 {
                    *a0 = 0xffffffffffffffff;
                    a0[1] = v86;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs8hsSsqM5tuH_9delta_app15thread_commands12thread_query4ArgsEBH_(&mut v35);
                    v86 = *v18;
                    *v18 = v86 + -1;
                    LORelease();
                    v104 = v46;
                    /* kuna: unstructured goto to label_1007caebc */ panic!("kuna: unstructured goto to label_1007caebc");
                  }
                  v243 = v23;
                  v32 = v125;
                  v236 = v126._0_8_;
                  v237 = v126._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
                  v238 = v127;
                  v6._1_1_ = v114;
                  v6._0_1_ = v113;
                  v224 = v110;
                  v225 = v111;
                  v228 = SUB86((v112 as u64) >> 0x10,0);
                  v227 = ((v112 as u64) >> 8) as u8;
                  v226 = v112 as u8;
                  v229 = v115;
                  v5[1] = v119;
                  v5[0] = v118;
                  v5[2] = v120;
                  v5._3_4_ = v121;
                  v5[7] = v122;
                  v234 = ((v117 as [u8; 6]) >> 0x28) as u8;
                  v233 = ((v117 as [u8; 6]) >> 8) as u32;
                  v232 = v117 as u8;
                  v231 = ((v116 as u16) >> 8) as u8;
                  v230 = v116 as u8;
                  v5._8_8_ = v123;
                  v235 = v124;
                  v10._8_8_ = v107 as u64;
                  v10._0_8_ = v35 as u64;
                  v223 = v109;
                  v222 = v108;
                  v239 = v128;
                  v240 = v46;
                  v241 = v103;
                  v242 = v76;
                  __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor15spawn_dedicatedNCNvNtCs8hsSsqM5tuH_9delta_app15thread_commands27execute_thread_tool_request0NCNCB1m_00EB1q_(&mut v36,&mut v18,v10,0x109534ce8);
                  v157 = *(*a5 as *mut u64);
                  v158 = *(&mut (*a5)[8] as *mut u64);
                  v159 = *(a5[1] as *mut u64);
                  v160 = *(&mut a5[1][8] as *mut u64);
                  v161._0_16_ = *a6;
                  v162._0_16_ = a6[1];
                  v86 = *(v105._0_8_ as *mut i64);
                  if (v86 != -1 && (v48 = *((v86 + 8) as *mut u64), *((v86 + 8) as *mut u64) = v48 + 1, 0xffffffffffffffff <= v48)) {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v104 = *((v105._0_8_ + 8) as *mut *mut i64);
                  v38 = *v104;
                  *v104 = v38 + 1;
                  if v38 < 0 {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v103 = *((v105._0_8_ + 0x10) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
                  v46 = *((v105._0_8_ + 0x18) as *mut *mut i64);
                  v38 = *v46;
                  *v46 = v38 + 1;
                  if v38 < 0 {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v45 = (v105._0_8_ + 0x28) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v77 = *v45;
                  v38 = *((v105._0_8_ + 0x20) as *mut i64);
                  v3 = *((v105._0_8_ + 0x48) as *mut u16);
                  v39 = *v77;
                  *v77 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut i64;
                  if (v39 as i64) < 0 {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v1 = *((v105._0_8_ + 0x30) as *mut i64);
                  v71 = *((v105._0_8_ + 0x38) as *mut *mut i64);
                  v40 = *v71;
                  *v71 = v40 + 1;
                  if v40 < 0 {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v78 = *((v105._0_8_ + 0x40) as *mut i64);
                  v87 = *((v105._0_8_ + 0x50) as *mut *mut i64);
                  v40 = *v87;
                  *v87 = v40 + 1;
                  if v40 < 0 {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v72 = *((v105._0_8_ + 0x60) as *mut *mut i64);
                  v12._0_16_ = *((v105._0_8_ + 0x58) as *mut [u8; 16]);
                  if (v72 != core::ptr::null_mut__ && (v40 = *v72, *v72 = v40 + 1, v40 < 0)) {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x890,8) as *mut [u8; 16];
                  if v83 == core::ptr::null_mut__ {
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x890);
                    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bed0,0x26,0x10952dc68); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                  }
                  *(v83[0xc] as *mut u64) = v158;
                  *(&mut v83[0xc][8] as *mut u64) = v159;
                  *(v83[0xd] as *mut u64) = v160;
                  *(&mut v83[0xd][8] as *mut u64) = v161._0_8_;
                  *(v83[0xe] as *mut u64) = v161._8_8_;
                  *(&mut v83[0xe][8] as *mut u64) = v162._0_8_;
                  *(v83[8] as *mut u64) = v150;
                  *(&mut v83[8][8] as *mut u64) = v151;
                  *(v83[9] as *mut u64) = v152;
                  *(&mut v83[9][8] as *mut u64) = v153;
                  *(v83[10] as *mut u64) = v154;
                  *(&mut v83[10][8] as *mut u64) = v155;
                  *(v83[0xb] as *mut u64) = v156;
                  *(&mut v83[0xb][8] as *mut u64) = v157;
                  *(v83[4] as *mut u64) = v142;
                  *(&mut v83[4][8] as *mut u64) = v143;
                  *(v83[5] as *mut u64) = v144;
                  *(&mut v83[5][8] as *mut u64) = v145;
                  *(v83[6] as *mut u64) = v146;
                  *(&mut v83[6][8] as *mut u64) = v147;
                  *(v83[7] as *mut u64) = v148;
                  *(&mut v83[7][8] as *mut u64) = v149;
                  *(*v83 as *mut i64) = v36;
                  *(&mut (*v83)[8] as *mut u64) = v136;
                  *(v83[1] as *mut u64) = v137;
                  *(&mut v83[1][8] as *mut u64) = v138;
                  *(v83[2] as *mut u64) = v139;
                  *(&mut v83[2][8] as *mut u64) = v140;
                  v83[3] = v141._0_16_;
                  *(v83[0xf] as *mut u64) = v162._8_8_;
                  *(&mut v83[0xf][8] as *mut i64) = v86;
                  *(v83[0x10] as *mut *mut i64) = v104;
                  *(&mut v83[0x10][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v103;
                  *(v83[0x11] as *mut *mut i64) = v46;
                  *(&mut v83[0x11][8] as *mut i64) = v38;
                  *(v83[0x12] as *mut *mut *mut *mut *mut *mut *mut i64) = v77;
                  *(&mut v83[0x12][8] as *mut i64) = v1;
                  *(v83[0x13] as *mut *mut i64) = v71;
                  *(&mut v83[0x13][8] as *mut i64) = v78;
                  *(v83[0x14] as *mut u16) = v3;
                  *(&mut v83[0x14][8] as *mut *mut i64) = v87;
                  v83[0x15] = v12._0_16_;
                  v83[0x88][8] = 0;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                  v84 = a6;
                  if v53 != core::ptr::null_mut__ {
                    *v53 = v83 as u64;
                    v53[1] = 0x10952dc18;
                    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtB1D_6string6StringNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECs8hsSsqM5tuH_9delta_app(a0,v45,v53,0x10952dbf8,0x109534d00);
                    v86 = *v18;
                    *v18 = v86 + -1;
                    LORelease();
                    if v86 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v18);
                    }
                    v82 = 0;
                    v4 = 1;
                    /* kuna: unstructured goto to label_1007cb5f4 */ panic!("kuna: unstructured goto to label_1007cb5f4");
                  }
                  /* kuna: unstructured goto to label_1007cb84c */ panic!("kuna: unstructured goto to label_1007cb84c");
                }
                v235 = CONCAT62(v135,v134) as *mut *mut *mut *mut *mut *mut *mut i64;
                v7[8] = v118;
                v7._0_8_ = v235 as u64;
                v7[9] = v119;
                v7[10] = v120;
                v7._11_4_ = v131;
                v7[0xf] = v132;
                v237 = v90;
                v126._0_8_ = SUB168(v129._0_16_,0);
                v126._8_8_ = SUB168(v129._0_16_,8);
                v238 = v91;
                v239 = v126._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
                v240 = v126._8_8_ as *mut i64;
                v241 = v130;
                v225 = v101;
                v228 = SUB166(v100._0_16_,2);
                v227 = SUB161(v100._0_16_,1);
                v226 = SUB161(v100._0_16_,0);
                v5[8] = v113;
                v5._0_8_ = v95._0_8_;
                v5[9] = v114;
                v5._10_6_ = v133;
                v234 = ((v104 as u64) >> 0x38) as u8;
                v233 = ((v104 as u64) >> 0x18) as u32;
                v232 = ((v104 as u64) >> 0x10) as u8;
                v231 = ((v104 as u64) >> 8) as u8;
                v230 = v102 as u8;
                v229 = SUB86((v99 as u64) >> 0x10,0);
                v6 = SUB82(v99,0);
                v32 = SUB168(v7._0_16_,8);
                v242 = v93;
                v126._0_16_ = v8._0_16_;
                v10._0_16_ = v12._0_16_;
                v222 = v76;
                v223 = v88;
                v224 = v44;
                v236 = v123;
                v243 = v71;
                __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor15spawn_dedicatedNCNvNtCs8hsSsqM5tuH_9delta_app15thread_commands27execute_thread_tool_requests2_0NCNCB1m_s2_00EB1q_(a0,&mut v18,v10,0x109534d18);
                v86 = *v18;
                *v18 = v86 + -1;
                LORelease();
                if v86 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v18);
                }
                v82 = 1;
                v4 = 1;
              }
              else {
                v45 = &mut v35 as *mut *mut *mut *mut *mut *mut *mut i64;
                v104 = v46;
                if *(*a7 as *mut i32) == 0 {
                  /* kuna: unstructured goto to label_1007cb8bc */ panic!("kuna: unstructured goto to label_1007cb8bc");
                }
                v20[0]._0_16_ = *a7;
                v80[1] = a7[1];
                v28 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(v105._0_8_) as *mut *mut *mut *mut *mut *mut *mut i64;
                v12._0_16_ = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v28[2],0x10952dc38);
                v45 = SUB168(v12._0_16_,0);
                v210 = SUB167(v12._0_16_,9);
                v209 = SUB161(v12._0_16_,8);
                v45[0xad] = (v45[0xad] as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
                v16 = v45;
                v12._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v45[5],*(*a5 as *mut u32),*(&mut (*a5)[4] as *mut u32));
                v86 = SUB168(v12._0_16_,0);
                if v86 == 0 {
                  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bed0,0x26,0x10952dc68);
                }
                (**((SUB168(v12._0_16_,8) + 0x18) as *mut *mut *const ()))(v10);
                if v10._8_8_ != 0x22a9e62a4aef519b || v10._0_8_ != 0x24dcddb6fbfbadb6 {
                  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bed0,0x26,0x10952dc68);
                }
                v71 = *((v86 + 0x468) as *mut *mut i64);
                if v71 != core::ptr::null_mut__ { // branch-flip
                  v38 = *v71;
                  *v71 = v38 + 1;
                  if v38 < 0 {
                    (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                    return;
                  }
                  v84 = *((v86 + 0x468) as *mut *mut [u8; 16]);
                }
                else {
                  v84 = core::ptr::null_mut__;
                }
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v45);
                __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v16);
                *(CONCAT71(v210,v209) as *mut i64) = *(CONCAT71(v210,v209) as *mut i64) + 1;
                v77 = *v28;
                *v28 = (v77 as i64 + -1) as *mut *mut *mut *mut *mut *mut i64;
                if (v77 as i64 + -1) as *mut *mut *mut *mut *mut *mut i64 == core::ptr::null_mut__ {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v28);
                }
                v72 = v106;
                v87 = v26;
                v71 = v27;
                v45 = *(v105._0_8_ as *mut *mut *mut *mut *mut *mut *mut *mut i64);
                if (v45 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v77 = v45[1], v45[1] = (v77 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64, (0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64) <= v77)) {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                v75 = *((v105._0_8_ + 8) as *mut *mut i64);
                v86 = *v75;
                *v75 = v86 + 1;
                if v86 < 0 {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                v12._0_16_ = *((v105._0_8_ + 0x10) as *mut [u8; 16]);
                v86 = **((v105._0_8_ + 0x18) as *mut *mut i64);
                **((v105._0_8_ + 0x18) as *mut *mut i64) = v86 + 1;
                if v86 < 0 {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                v89 = (v105._0_8_ + 0x28) as *mut i64;
                v73 = *v89 as *mut i64;
                v3 = *((v105._0_8_ + 0x48) as *mut u16);
                v8._0_16_ = *((v105._0_8_ + 0x20) as *mut [u8; 16]);
                v86 = *v73;
                *v73 = v86 + 1;
                if v86 < 0 {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                v7._0_16_ = *((v105._0_8_ + 0x30) as *mut [u8; 16]);
                v86 = **((v105._0_8_ + 0x38) as *mut *mut i64);
                **((v105._0_8_ + 0x38) as *mut *mut i64) = v86 + 1;
                if v86 < 0 {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                v38 = *((v105._0_8_ + 0x40) as *mut i64);
                v73 = *((v105._0_8_ + 0x50) as *mut *mut i64);
                v86 = *v73;
                *v73 = v86 + 1;
                if v86 < 0 {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                v74 = *((v105._0_8_ + 0x60) as *mut *mut i64);
                v9._0_16_ = *((v105._0_8_ + 0x58) as *mut [u8; 16]);
                if (v74 != core::ptr::null_mut__ && (v86 = *v74, *v74 = v86 + 1, v86 < 0)) {
                  (*(SoftwareBreakpoint(1,0x1007cb908) as *mut *const ()))();
                  return;
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11300,0x10) as *mut [u8; 16];
                if v83 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1007cb858 */ panic!("kuna: unstructured goto to label_1007cb858");
                }
                *(v83[0x111b] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v45;
                *(&mut v83[0x111b][8] as *mut *mut i64) = v75;
                v98._0_8_ = SUB168(v12._0_16_,0);
                v98._8_8_ = SUB168(v12._0_16_,8);
                v95._0_8_ = SUB168(v7._0_16_,0);
                v95._8_8_ = SUB168(v7._0_16_,8);
                *(v83[0x111c] as *mut u64) = v98._0_8_;
                *(&mut v83[0x111c][8] as *mut u64) = v98._8_8_;
                v83[0x111d] = v8._0_16_;
                *(v83[0x111e] as *mut u64) = v95._0_8_;
                *(&mut v83[0x111e][8] as *mut u64) = v95._8_8_;
                *(v83[0x111f] as *mut i64) = v38;
                *(&mut v83[0x111f][8] as *mut u16) = v3;
                *(v83[0x1120] as *mut *mut i64) = v73;
                v105._0_8_ = SUB168(v9._0_16_,0);
                v105._8_8_ = SUB168(v9._0_16_,8);
                *(&mut v83[0x1120][8] as *mut u64) = v105._0_8_;
                *(v83[0x1121] as *mut u64) = v105._8_8_;
                *(&mut v83[0x1125][8] as *mut u64) = CONCAT17(v122,CONCAT43(v121,CONCAT12(v120,CONCAT11(v119,v118))));
                *(v83[0x1126] as *mut u64) = v123;
                *(&mut v83[0x1126][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v124;
                *(v83[0x1127] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v125;
                *(&mut v83[0x1127][8] as *mut u64) = v126._0_8_;
                *(v83[0x1128] as *mut u64) = v126._8_8_;
                *(&mut v83[0x1128][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v127;
                *(v83[0x1129] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v128;
                *(&mut v83[0x1121][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v107;
                *(v83[0x1122] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v108;
                *(&mut v83[0x1122][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v109;
                *(v83[0x1123] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v110;
                *(&mut v83[0x1123][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v111;
                *(v83[0x1124] as *mut u64) = v112;
                *(&mut v83[0x1124][8] as *mut u64) = CONCAT62(v115,CONCAT11(v114,v113));
                *(v83[0x1125] as *mut u64) = CONCAT62(v117,v116);
                *(&mut v83[0x1129][8] as *mut *mut i64) = v46;
                *(v83[0x112a] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v103;
                *(&mut v83[0x112a][8] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v76;
                *(v83[0x112b] as *mut *mut i64) = v71;
                *(&mut v83[0x112b][8] as *mut *mut i64) = v87;
                *(v83[0x112c] as *mut *mut i64) = v72;
                v12._0_16_ = v80[1];
                *(&mut v83[0x112c][8] as *mut [u8; 16]) = *v80;
                *(&mut v83[0x112d][8] as *mut [u8; 16]) = v12._0_16_;
                *(&mut v83[0x112e][8] as *mut *mut [u8; 16]) = v84;
                v83[0x112f][0] = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                v84 = a6;
                if v53 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1007cb84c */ panic!("kuna: unstructured goto to label_1007cb84c");
                }
                *v53 = v83 as u64;
                v53[1] = 0x10952dbd8;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtB1D_6string6StringNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECs8hsSsqM5tuH_9delta_app(a0,v89,v53,0x10952dbf8,0x109534cd0);
                v86 = *v18;
                *v18 = v86 + -1;
                LORelease();
                if v86 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v18);
                }
                v86 = *v23;
                *v23 = v86 + -1;
                LORelease();
                if v86 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v23);
                }
                v4 = 0;
                v82 = 1;
// label_1007cb5f4:
                if ((v35 as i64) <= -1 && (v35 as u64 & 0xfffffffffffffffe != 0x8000000000000004)) {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13ThreadCommandEBF_(&mut v35);
                }
              }
              if (v4 && (*(*a7 as *mut i32) != 0)) {
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a7);
                v86 = *((*a7 as i64 + 8) as *mut i64);
                if v86 != -1 {
                  v38 = *((v86 + 8) as *mut i64);
                  *((v86 + 8) as *mut i64) = v38 + -1;
                  LORelease();
                  if v38 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
                  }
                }
              }
              if v82 {
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a6);
                v86 = *(&mut (*a6)[8] as *mut i64);
                if v86 != -1 {
                  v38 = *((v86 + 8) as *mut i64);
                  *((v86 + 8) as *mut i64) = v38 + -1;
                  LORelease();
                  if v38 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
                  }
                }
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a5);
                v86 = *(&mut (*a5)[8] as *mut i64);
                if v86 != -1 {
                  v38 = *((v86 + 8) as *mut i64);
                  *((v86 + 8) as *mut i64) = v38 + -1;
                  LORelease();
                  if v38 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
                  }
                }
              }
              if v4 {
                v86 = *v26;
                *v26 = v86 + -1;
                if v86 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread11actor_cache15ActorCacheStateEE9drop_slowB1i_(&mut v26);
                }
                if v106 != core::ptr::null_mut__ {
                  v86 = *v106;
                  *v106 = v86 + -1;
                  LORelease();
                  if v86 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCselsIFnXOfRf_12delta_remote6remote16CloudDeltaRemoteE9drop_slowCsd3o7nXBhynO_6thread(&mut v26 as u64 | 8);
                  }
                }
                v86 = *v27;
                *v27 = v86 + -1;
                if v86 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client11LocalClientE9drop_slowCs53szLVEzziU_11licenses_ui(&mut v27);
                }
              }
              if v49 != 0 {
                v53 = &mut (*v47)[8] as *mut u64;
                loop {
                  if v53[-1] != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v53,v53[-1],1);
                  }
                  v53 = &mut v53[3];
                  v49 -= 1;
                  if !(v49 != 0) {
                    break;
                  }
                }
              }
              if *(*a1 as *mut i64) == 0 {
                return;
              }
              v49 = *(*a1 as *mut i64) * 0x18;
              v51 = 8;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v49,v51); // return-dupe
              return;
            }
// label_1007c992c:
            v46 = __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtNtCs8hsSsqM5tuH_9delta_app15thread_commands14ThreadToolArgsEBV_(v45 as u64 & 0xff | (v83 as i64) << 8) as *mut i64;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(&mut v21);
            v173 = v46;
            if *((v46 as i64 + 0xf9) as *mut u8) | 2 != 0xe {
              /* kuna: unstructured goto to label_1007c96dc */ panic!("kuna: unstructured goto to label_1007c96dc");
            }
// label_1007c9954:
            v16 = core::ptr::null_mut__;
            v210 = 0;
            v209 = 1;
            v211 = core::ptr::null_mut__;
            v222 = 0x60000020 as *mut *mut *mut *mut *mut *mut *mut i64;
            v10._8_8_ = 0x10952f2d8;
            v10._0_8_ = &mut v16 as u64;
            v18 = v46;
            if __RNvXs3_NtCs8oSmXJFo3OY_12clap_builder5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCs8hsSsqM5tuH_9delta_app(&mut v18,v10) == 0 {
              /* kuna: unstructured goto to label_1007c9998 */ panic!("kuna: unstructured goto to label_1007c9998");
            }
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107782916,0x37,v34,0x1095337f8,0x1095352a8);
// label_1007cac30:
            v51 = 0x107782508;
            v52 = 0x37;
// label_1007cac40:
            v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,v51,v52) as *mut *mut *mut *mut *mut *mut *mut i64;
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v30);
            if v30 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v247,v30 as i64 * 0x18,8);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v29);
            v13 = v92;
            if CONCAT26(v29._6_2_,v29._0_6_) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT26(v207,v206),CONCAT26(v29._6_2_,v29._0_6_) * 0x18,8);
            }
// label_1007cb7e4:
            if (v33 != -1 && (v92 = v13, v33 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,v33,1);
            }
// label_1007cacb4:
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v31);
            v102 = core::ptr::null_mut__;
            if v31 != core::ptr::null_mut__ {
              v51 = 8;
              v88 = v188;
              v44 = (v31 as i64 * 0x18) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_1007cacd4:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v44,v51);
              v102 = v70;
            }
// label_1007cacd8:
            v103 = core::ptr::null_mut__;
            v104 = core::ptr::null_mut__;
            v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
            v88 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          }
        }
      }
      else {
        if !(*(v180 as *mut i32) != 0x72616573 || *((v180 as i64 + 4) as *mut i16) != 0x6863) {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) != 0 {
            v174 = v181;
            /* kuna: unstructured goto to label_1007c979c */ panic!("kuna: unstructured goto to label_1007c979c");
          }
          v45 = 0x107781e16 as *mut *mut *mut *mut *mut *mut *mut i64;
          v81 = 0x5 as *mut [u8; 16];
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onejECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,_limitthe_following_required_argument_was_not_provided__limitthreaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,5);
          v30 = 0x107781e16 as *mut *mut *mut *mut *mut *mut *mut i64;
          v247 = 0x5 as *mut *const ();
          if v16 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
            v44 = CONCAT71(v210,v209) as *mut *mut *mut *mut *mut *mut *mut i64;
            v101 = v211;
            v45 = 0x107781f78 as *mut *mut *mut *mut *mut *mut *mut i64;
            v81 = 0x9 as *mut [u8; 16];
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,_subagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,9);
            v30 = 0x107781f78 as *mut *mut *mut *mut *mut *mut *mut i64;
            v247 = 0x9 as *mut *const ();
            if v16 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
              v85 = (v209 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v209 == 2 {
                v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_,0x3b) as *mut *mut *mut *mut *mut *mut *mut i64;
                v102 = v57;
                /* kuna: unstructured goto to label_1007caa90 */ panic!("kuna: unstructured goto to label_1007caa90");
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches15try_remove_manyNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_keywordsquestionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,8);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB5_7matches11arg_matches6ValuesNtNtCshxvaOLs88l5_5alloc6string6StringEEECs8hsSsqM5tuH_9delta_app(&mut v16,_keywordsquestionfinishedagent_idsequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,8,v10);
              if v16 != core::ptr::null_mut__ { // branch-flip
                v234 = ((v216 as u64) >> 0x38) as u8;
                v233 = ((v216 as u64) >> 0x18) as u32;
                v232 = ((v216 as u64) >> 0x10) as u8;
                v231 = ((v216 as u64) >> 8) as u8;
                v230 = v216 as u8;
                v5._8_8_ = v218;
                v5._0_8_ = v217;
                v235 = v219;
                v32 = v220;
                v236 = v221;
                v10._9_7_ = v210;
                v10[8] = v209;
                v10._0_8_ = v16 as u64;
                v222 = v211;
                v223 = v212;
                v225 = v214;
                v224 = v213;
                v229 = SUB166(v215._0_16_,10);
                v6 = SUB162(v215._0_16_,8);
                v228 = SUB166(v215._0_16_,2);
                v227 = SUB161(v215._0_16_,1);
                v226 = SUB161(v215._0_16_,0);
                __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches6ValuesB11_EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v30,v10);
              }
              else {
                v30 = core::ptr::null_mut__;
                v247 = 0x8 as *mut *const ();
                v248 = core::ptr::null_mut__;
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches15try_remove_manyNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x107782462,0xb);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB5_7matches11arg_matches6ValuesNtNtCshxvaOLs88l5_5alloc6string6StringEEECs8hsSsqM5tuH_9delta_app(&mut v16,0x107782462,0xb,v10);
              if v16 != core::ptr::null_mut__ { // branch-flip
                v234 = ((v216 as u64) >> 0x38) as u8;
                v233 = ((v216 as u64) >> 0x18) as u32;
                v232 = ((v216 as u64) >> 0x10) as u8;
                v231 = ((v216 as u64) >> 8) as u8;
                v230 = v216 as u8;
                v5._8_8_ = v218;
                v5._0_8_ = v217;
                v235 = v219;
                v32 = v220;
                v236 = v221;
                v10._9_7_ = v210;
                v10[8] = v209;
                v10._0_8_ = v16 as u64;
                v222 = v211;
                v223 = v212;
                v225 = v214;
                v224 = v213;
                v229 = SUB166(v215._0_16_,10);
                v6 = SUB162(v215._0_16_,8);
                v228 = SUB166(v215._0_16_,2);
                v227 = SUB161(v215._0_16_,1);
                v226 = SUB161(v215._0_16_,0);
                __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches6ValuesB11_EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v28,v10);
              }
              else {
                v28 = core::ptr::null_mut__;
                v194 = 0;
                v193 = 0;
                v192 = 8;
                v196 = 0;
                v195 = 0;
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x10778246d,0xe);
              v41 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(0x10778246d,0xe,v10) & 0xff;
              if v41 != 2 { // branch-flip
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x1077824bb,0xb);
                v42 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(0x1077824bb,0xb,v10);
                v97 = v41;
                if v42 & 0xff != 2 { // branch-flip
                  v94 = v42 & 0xff;
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13thread_search5ScopeEB1J_(v10,&mut v23,0x107782503,5);
                  v42 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13thread_search5ScopeEEB1U_(0x107782503,5,v10);
                  if (v42 ^ 0xffffffff) & 0xff != 0 {
                    v29._0_6_ = v194;
                    v206 = v196;
                    v29._6_2_ = v195;
                    v45 = v247 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v102 = v248;
                    if v30 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                      /* kuna: unstructured goto to label_1007caa90 */ panic!("kuna: unstructured goto to label_1007caa90");
                    }
                    v95._0_8_ = v28 as u64;
                    v96._1_3_ = 0;
                    v96[0] = v192;
                    v92 = v42;
                    v98._1_3_ = 0;
                    v98[0] = v193;
                    v100._0_8_ = v30 as u64;
                    v83 = core::ptr::null_mut__;
                    v170 = v194;
                    v172 = v196;
                    v171 = v195;
                    v104 = (v248 as u64 & 0xffffffffffffff00) as u64;
                    v88 = 0x8000000000000002 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v99 = v247 as *mut *mut *mut *mut *mut *mut *mut i64;
                    /* kuna: unstructured goto to label_1007ca394 */ panic!("kuna: unstructured goto to label_1007ca394");
                  }
                  v51 = 0x107782508;
                  v52 = 0x37;
                }
                else {
                  v51 = 0x1077824c6;
                  v52 = 0x3d;
                }
              }
              else {
                v51 = 0x10778247b;
                v52 = 0x40;
              }
              v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,v51,v52) as *mut *mut *mut *mut *mut *mut *mut i64;
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28);
              if v28 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v194,CONCAT11(v193,v192)),v28 as i64 * 0x18,8);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v30);
              v102 = core::ptr::null_mut__;
              if v30 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v247,v30 as i64 * 0x18,8);
                v102 = v69;
              }
              /* kuna: unstructured goto to label_1007caa90 */ panic!("kuna: unstructured goto to label_1007caa90");
            }
          }
          v10[8] = v209;
          v10._0_8_ = v16 as u64;
          v10._9_7_ = v210;
          v223 = v212;
          v79 = a6;
          v83 = a1;
// label_1007cb804:
          v224 = v213;
          v28 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
          v194 = 0x10123;
          v193 = 0x57;
          v192 = 0xb0;
          v196 = SUB86((v10 as u64) >> 0x10,0);
          v195 = SUB82(v10,0);
          v37 = __RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v222 = v211;
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109363862,&mut v28,0x109554470);
          v47 = a5;
// label_1007cb84c:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
          a1 = v79;
          a6 = v84;
          v84 = v83;
// label_1007cb858:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x11300);
          v83 = v84;
          /* kuna: unstructured goto to label_1007cb868 */ panic!("kuna: unstructured goto to label_1007cb868");
        }
// label_1007c98a0:
        if (*(v180 as *mut i32) == 0x74617473 && *((v180 as i64 + 4) as *mut i16) == 0x7375 && (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) & 1 == 0)) {
          v105._0_8_ = a8;
          v85 = 0x107781e52 as *mut *mut *mut *mut *mut *mut *mut i64;
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v16,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6,v10);
          if v16 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
            v103 = core::ptr::null_mut__;
            v104 = core::ptr::null_mut__;
            v100._0_8_ = v211 as u64;
            v83 = ((v16 as u64) >> 8) as *mut [u8; 16];
            v102 = v211;
            v45 = v16;
            v88 = 0x8000000000000007 as *mut *mut *mut *mut *mut *mut *mut i64;
            v101 = CONCAT71(v210,v209) as *mut *mut *mut *mut *mut *mut *mut i64;
            /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
          }
          v50 = _the_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_;
// label_1007ca374:
          v44 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,v50,0x38) as *mut *mut *mut *mut *mut *mut *mut i64;
          v102 = v68;
          v76 = v44;
// label_1007ca390:
          v104 = core::ptr::null_mut__;
          v88 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          v83 = ((v76 as u64) >> 8) as *mut [u8; 16];
// label_1007ca394:
          v105._0_8_ = a8;
          v103 = core::ptr::null_mut__;
          v45 = v44;
          /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
        }
      }
// label_1007c98d4:
      v10._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
      v10._0_8_ = &mut v24 as u64;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x10934f490,v10);
      v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(2,v25) as *mut *mut *mut *mut *mut *mut *mut i64;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(&mut v23);
      if v24 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v180,v24,1);
      }
// label_1007c9928:
      v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
      /* kuna: unstructured goto to label_1007c992c */ panic!("kuna: unstructured goto to label_1007c992c");
    }
    if *(v173 as *mut i32) == 0x7473696c {
      if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) & 1 == 0 {
        v105._0_8_ = a8;
        v45 = 0x107781f78 as *mut *mut *mut *mut *mut *mut *mut i64;
        v85 = 0x107781f78 as *mut *mut *mut *mut *mut *mut *mut i64;
        v81 = 0x9 as *mut [u8; 16];
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,_subagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,9);
        v30 = 0x107781f78 as *mut *mut *mut *mut *mut *mut *mut i64;
        v247 = 0x9 as *mut *const ();
        v15 = v47;
        v84 = a6;
        if v16 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
          v45 = (v209 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v209 != 2 { // branch-flip
            v88 = 0x8000000000000000 as *mut *mut *mut *mut *mut *mut *mut i64;
            v102 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          else {
            v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_,0x3b) as *mut *mut *mut *mut *mut *mut *mut i64;
            v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
            v88 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
            v102 = v54;
          }
          v104 = core::ptr::null_mut__;
          v103 = core::ptr::null_mut__;
          /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
        }
        /* kuna: unstructured goto to label_1007cb7ec */ panic!("kuna: unstructured goto to label_1007cb7ec");
      }
      v174 = v181;
      if v181 == 4 {
        v173 = v180;
        if *(v180 as *mut i32) == 0x65657274 {
          /* kuna: unstructured goto to label_1007c9740 */ panic!("kuna: unstructured goto to label_1007c9740");
        }
        /* kuna: unstructured goto to label_1007c9684 */ panic!("kuna: unstructured goto to label_1007c9684");
      }
      /* kuna: unstructured goto to label_1007c9758 */ panic!("kuna: unstructured goto to label_1007c9758");
    }
    if *(v173 as *mut i32) == 0x65657274 {
// label_1007c9740:
      if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) != 0 {
        v174 = v181;
        /* kuna: unstructured goto to label_1007c9758 */ panic!("kuna: unstructured goto to label_1007c9758");
      }
      v105._0_8_ = a8;
      v81 = 0x6 as *mut [u8; 16];
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,_threaddelta_app::titlebar::linux_controls::LinuxWindowControlsstruct_Pointstruct_Sizestruct_Boundsstruct_StoredStatestruct_OwnerProcessLanguageModelProviderNameJoining_this_thread_and_downloading_its_history_from_the_server_thread_titlethe_following_required_argument_was_not_provided__questionsubagentsLIMITCOUNTMaximum_number_of_relevant_threads_to_returnTHREADThread_id_or_creation_order_index__defaults_to_DELTA_CURRENT_THREAD_IDLanguageModelId_,6);
      v14 = v210;
      v30 = 0x107781e52 as *mut *mut *mut *mut *mut *mut *mut i64;
      v247 = 0x6 as *mut *const ();
      v15 = a5;
      v45 = 0x107781e52 as *mut *mut *mut *mut *mut *mut *mut i64;
      if v16 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
        v88 = v211;
        v85 = CONCAT71(v210,v209) as *mut *mut *mut *mut *mut *mut *mut i64;
        v101 = v211;
        v100._0_8_ = v212 as u64;
        v81 = 0x6 as *mut [u8; 16];
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onejECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,_cursorformatsearchfind_relevantquerya_subcommand_is_required_but_one_was_not_provideddelta::SignInList_only_the_current_thread_s_published_subagent_threadsList_persisted_threads_and_cached_search_metadataAny_member__defaults_to_the_current_threadCURSORContinue_at_this_row_offsetFORMATShow_the_tree_containing_a_thread_without_loading_descendantsSearch_persisted_threads_and_print_matching_thread_metadata_as_JSONFind_threads_relevant_to_the_selected_threadFork_a_thread_and_its_worktrees_into_a_new_local_threadTHREAD_may_be_an_opaque_thread_ID__a_local_Delta_thread_URL_such_as_delta_dev___thread_ID__or_a_copied_Delta_cursor_URL__By_default_forks_the_latest_state__ignoring_any_URL_anchor__Use___revert_to_anchor_to_honor_the_anchor_in_a_copied_URL____at_version_for_an_exact_historical_snapshot__or___at_anchor_to_rewind_at_an_explicitly_encoded_transcript_point__Anchor_based_rewinds_omit_the_revert_event_by_default__Run__thread_sync__first_if_required_history_is_not_resident_Answer_a_natural_language_question_from_persisted_threadsSelect_the_transcript_projection_to_printFIRST_LASTInclusive_message_range__1_to_20_messages___requires___format_messagesCURRENTRead_the_live_current_thread_through_the_built_in_delta_thread_tool__requires___format_messages_and___messages_THREADSThread_id_or_creation_order_index_from__thread_list___can_be_repeatedPrint_selected_thread_transcript_fields_as_JSONStatusThread_id_or_creation_order_index_from__thread_list_Print_a_thread_s_local_sync_status_as_JSON__read_directly_from_storageNever_syncs_or_waits_on_sync__and_never_materializes_the_thread__so_it_stays_cheap_even_for_a_large_thread_delta::SignOutPromptTooLargeInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerdelta_settings_ui::OpenSettings__ThreadToolArgsfailed_to_write_whole_bufferdescription___is_deprecated__use_Display_,6);
        v30 = 0x10778c3e2 as *mut *mut *mut *mut *mut *mut *mut i64;
        v247 = 0x6 as *mut *const ();
        v45 = v85;
        if v16 != 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
          /* kuna: unstructured goto to label_1007cb7ec */ panic!("kuna: unstructured goto to label_1007cb7ec");
        }
        if CONCAT71(v210,v209) != 1 {
          v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_,0x38) as *mut *mut *mut *mut *mut *mut *mut i64;
          v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
          v102 = (v85 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v102 <= (0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v85,1);
            v102 = v60;
          }
          v103 = core::ptr::null_mut__;
          v104 = core::ptr::null_mut__;
          v88 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
        }
        v99 = v211;
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEB1H_(v10,&mut v23,_formatsearchfind_relevantquerya_subcommand_is_required_but_one_was_not_provideddelta::SignInList_only_the_current_thread_s_published_subagent_threadsList_persisted_threads_and_cached_search_metadataAny_member__defaults_to_the_current_threadCURSORContinue_at_this_row_offsetFORMATShow_the_tree_containing_a_thread_without_loading_descendantsSearch_persisted_threads_and_print_matching_thread_metadata_as_JSONFind_threads_relevant_to_the_selected_threadFork_a_thread_and_its_worktrees_into_a_new_local_threadTHREAD_may_be_an_opaque_thread_ID__a_local_Delta_thread_URL_such_as_delta_dev___thread_ID__or_a_copied_Delta_cursor_URL__By_default_forks_the_latest_state__ignoring_any_URL_anchor__Use___revert_to_anchor_to_honor_the_anchor_in_a_copied_URL____at_version_for_an_exact_historical_snapshot__or___at_anchor_to_rewind_at_an_explicitly_encoded_transcript_point__Anchor_based_rewinds_omit_the_revert_event_by_default__Run__thread_sync__first_if_required_history_is_not_resident_Answer_a_natural_language_question_from_persisted_threadsSelect_the_transcript_projection_to_printFIRST_LASTInclusive_message_range__1_to_20_messages___requires___format_messagesCURRENTRead_the_live_current_thread_through_the_built_in_delta_thread_tool__requires___format_messages_and___messages_THREADSThread_id_or_creation_order_index_from__thread_list___can_be_repeatedPrint_selected_thread_transcript_fields_as_JSONStatusThread_id_or_creation_order_index_from__thread_list_Print_a_thread_s_local_sync_status_as_JSON__read_directly_from_storageNever_syncs_or_waits_on_sync__and_never_materializes_the_thread__so_it_stays_cheap_even_for_a_large_thread_delta::SignOutPromptTooLargeInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerdelta_settings_ui::OpenSettings__ThreadToolArgsfailed_to_write_whole_bufferdescription___is_deprecated__use_Display_,6);
        v41 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(_formatsearchfind_relevantquerya_subcommand_is_required_but_one_was_not_provideddelta::SignInList_only_the_current_thread_s_published_subagent_threadsList_persisted_threads_and_cached_search_metadataAny_member__defaults_to_the_current_threadCURSORContinue_at_this_row_offsetFORMATShow_the_tree_containing_a_thread_without_loading_descendantsSearch_persisted_threads_and_print_matching_thread_metadata_as_JSONFind_threads_relevant_to_the_selected_threadFork_a_thread_and_its_worktrees_into_a_new_local_threadTHREAD_may_be_an_opaque_thread_ID__a_local_Delta_thread_URL_such_as_delta_dev___thread_ID__or_a_copied_Delta_cursor_URL__By_default_forks_the_latest_state__ignoring_any_URL_anchor__Use___revert_to_anchor_to_honor_the_anchor_in_a_copied_URL____at_version_for_an_exact_historical_snapshot__or___at_anchor_to_rewind_at_an_explicitly_encoded_transcript_point__Anchor_based_rewinds_omit_the_revert_event_by_default__Run__thread_sync__first_if_required_history_is_not_resident_Answer_a_natural_language_question_from_persisted_threadsSelect_the_transcript_projection_to_printFIRST_LASTInclusive_message_range__1_to_20_messages___requires___format_messagesCURRENTRead_the_live_current_thread_through_the_built_in_delta_thread_tool__requires___format_messages_and___messages_THREADSThread_id_or_creation_order_index_from__thread_list___can_be_repeatedPrint_selected_thread_transcript_fields_as_JSONStatusThread_id_or_creation_order_index_from__thread_list_Print_a_thread_s_local_sync_status_as_JSON__read_directly_from_storageNever_syncs_or_waits_on_sync__and_never_materializes_the_thread__so_it_stays_cheap_even_for_a_large_thread_delta::SignOutPromptTooLargeInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerdelta_settings_ui::OpenSettings__ThreadToolArgsfailed_to_write_whole_bufferdescription___is_deprecated__use_Display_,6,v10) & 0xff;
        v102 = (v41 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
        if v41 != 2 {
          v103 = core::ptr::null_mut__;
          v104 = core::ptr::null_mut__;
          v83 = (v14 as u64) as *mut [u8; 16];
          v88 = 0x8000000000000001 as *mut *mut *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
        }
        v44 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_,0x38) as *mut *mut *mut *mut *mut *mut *mut i64;
        v102 = (v85 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
        v76 = v44;
        if v102 <= (0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v85,1);
          v102 = v55;
        }
        /* kuna: unstructured goto to label_1007ca390 */ panic!("kuna: unstructured goto to label_1007ca390");
      }
// label_1007cb7ec:
      a5 = v15;
      v10[8] = v209;
      v10._0_8_ = v16 as u64;
      v10._9_7_ = v210;
      v223 = v212;
      /* kuna: unstructured goto to label_1007cb804 */ panic!("kuna: unstructured goto to label_1007cb804");
    }
// label_1007c9684:
    v2 = *(v173 as *mut i32);
// label_1007c9810:
    if v2 != 0x6b726f66 {
      if *(v173 as *mut i32) != 0x776f6873 {
        /* kuna: unstructured goto to label_1007c98d4 */ panic!("kuna: unstructured goto to label_1007c98d4");
      }
// label_1007c96ac:
      if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) != 0 {
        v174 = v181;
        /* kuna: unstructured goto to label_1007c9894 */ panic!("kuna: unstructured goto to label_1007c9894");
      }
      v85 = 0x10778c3e8 as *mut *mut *mut *mut *mut *mut *mut i64;
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadShowFormatEB1H_(v10,&mut v23,_formatsearchfind_relevantquerya_subcommand_is_required_but_one_was_not_provideddelta::SignInList_only_the_current_thread_s_published_subagent_threadsList_persisted_threads_and_cached_search_metadataAny_member__defaults_to_the_current_threadCURSORContinue_at_this_row_offsetFORMATShow_the_tree_containing_a_thread_without_loading_descendantsSearch_persisted_threads_and_print_matching_thread_metadata_as_JSONFind_threads_relevant_to_the_selected_threadFork_a_thread_and_its_worktrees_into_a_new_local_threadTHREAD_may_be_an_opaque_thread_ID__a_local_Delta_thread_URL_such_as_delta_dev___thread_ID__or_a_copied_Delta_cursor_URL__By_default_forks_the_latest_state__ignoring_any_URL_anchor__Use___revert_to_anchor_to_honor_the_anchor_in_a_copied_URL____at_version_for_an_exact_historical_snapshot__or___at_anchor_to_rewind_at_an_explicitly_encoded_transcript_point__Anchor_based_rewinds_omit_the_revert_event_by_default__Run__thread_sync__first_if_required_history_is_not_resident_Answer_a_natural_language_question_from_persisted_threadsSelect_the_transcript_projection_to_printFIRST_LASTInclusive_message_range__1_to_20_messages___requires___format_messagesCURRENTRead_the_live_current_thread_through_the_built_in_delta_thread_tool__requires___format_messages_and___messages_THREADSThread_id_or_creation_order_index_from__thread_list___can_be_repeatedPrint_selected_thread_transcript_fields_as_JSONStatusThread_id_or_creation_order_index_from__thread_list_Print_a_thread_s_local_sync_status_as_JSON__read_directly_from_storageNever_syncs_or_waits_on_sync__and_never_materializes_the_thread__so_it_stays_cheap_even_for_a_large_thread_delta::SignOutPromptTooLargeInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerdelta_settings_ui::OpenSettings__ThreadToolArgsfailed_to_write_whole_bufferdescription___is_deprecated__use_Display_,6);
      v41 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadShowFormatEEB1S_(_formatsearchfind_relevantquerya_subcommand_is_required_but_one_was_not_provideddelta::SignInList_only_the_current_thread_s_published_subagent_threadsList_persisted_threads_and_cached_search_metadataAny_member__defaults_to_the_current_threadCURSORContinue_at_this_row_offsetFORMATShow_the_tree_containing_a_thread_without_loading_descendantsSearch_persisted_threads_and_print_matching_thread_metadata_as_JSONFind_threads_relevant_to_the_selected_threadFork_a_thread_and_its_worktrees_into_a_new_local_threadTHREAD_may_be_an_opaque_thread_ID__a_local_Delta_thread_URL_such_as_delta_dev___thread_ID__or_a_copied_Delta_cursor_URL__By_default_forks_the_latest_state__ignoring_any_URL_anchor__Use___revert_to_anchor_to_honor_the_anchor_in_a_copied_URL____at_version_for_an_exact_historical_snapshot__or___at_anchor_to_rewind_at_an_explicitly_encoded_transcript_point__Anchor_based_rewinds_omit_the_revert_event_by_default__Run__thread_sync__first_if_required_history_is_not_resident_Answer_a_natural_language_question_from_persisted_threadsSelect_the_transcript_projection_to_printFIRST_LASTInclusive_message_range__1_to_20_messages___requires___format_messagesCURRENTRead_the_live_current_thread_through_the_built_in_delta_thread_tool__requires___format_messages_and___messages_THREADSThread_id_or_creation_order_index_from__thread_list___can_be_repeatedPrint_selected_thread_transcript_fields_as_JSONStatusThread_id_or_creation_order_index_from__thread_list_Print_a_thread_s_local_sync_status_as_JSON__read_directly_from_storageNever_syncs_or_waits_on_sync__and_never_materializes_the_thread__so_it_stays_cheap_even_for_a_large_thread_delta::SignOutPromptTooLargeInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerdelta_settings_ui::OpenSettings__ThreadToolArgsfailed_to_write_whole_bufferdescription___is_deprecated__use_Display_,6,v10);
      v105._0_8_ = a8;
      if (v41 ^ 0xffffffff) & 0xff != 0 {
        v98._0_4_ = v41;
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,0x1077829d1,8);
        __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v30,0x1077829d1,8,v10);
        v85 = 0x10776d15d as *mut *mut *mut *mut *mut *mut *mut i64;
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_currentcreated_at_utcindexIncludeExclude_,7);
        v41 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(_currentcreated_at_utcindexIncludeExclude_,7,v10) & 0xff;
        if v41 == 2 {
          v45 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,_the_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_,0x39) as *mut *mut *mut *mut *mut *mut *mut i64;
          v102 = v58;
          if v30 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
            /* kuna: unstructured goto to label_1007cacd8 */ panic!("kuna: unstructured goto to label_1007cacd8");
          }
          v102 = v58;
          if v30 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1007cacd8 */ panic!("kuna: unstructured goto to label_1007cacd8");
          }
          v51 = 1;
          v88 = v247 as *mut *mut *mut *mut *mut *mut *mut i64;
          v44 = v30;
          /* kuna: unstructured goto to label_1007cacd4 */ panic!("kuna: unstructured goto to label_1007cacd4");
        }
        v96._0_4_ = v41;
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches15try_remove_manyNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v10,&mut v23,_threadsnext_cursortree_page_exceeds_the_byte_budgettree_cursor_is_beyond_the_end_of_the_treenode_compressed_bytesnode_typesscanned_nodesfile_counttotal_content_bytes_,7);
        __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB5_7matches11arg_matches6ValuesNtNtCshxvaOLs88l5_5alloc6string6StringEEECs8hsSsqM5tuH_9delta_app(&mut v16,_threadsnext_cursortree_page_exceeds_the_byte_budgettree_cursor_is_beyond_the_end_of_the_treenode_compressed_bytesnode_typesscanned_nodesfile_counttotal_content_bytes_,7,v10);
        if v16 != core::ptr::null_mut__ { // branch-flip
          v234 = ((v216 as u64) >> 0x38) as u8;
          v233 = ((v216 as u64) >> 0x18) as u32;
          v232 = ((v216 as u64) >> 0x10) as u8;
          v231 = ((v216 as u64) >> 8) as u8;
          v230 = v216 as u8;
          v5._8_8_ = v218;
          v5._0_8_ = v217;
          v235 = v219;
          v32 = v220;
          v236 = v221;
          v10._9_7_ = v210;
          v10[8] = v209;
          v10._0_8_ = v16 as u64;
          v222 = v211;
          v223 = v212;
          v225 = v214;
          v224 = v213;
          v229 = SUB166(v215._0_16_,10);
          v6 = SUB162(v215._0_16_,8);
          v228 = SUB166(v215._0_16_,2);
          v227 = SUB161(v215._0_16_,1);
          v226 = SUB161(v215._0_16_,0);
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches6ValuesB11_EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v28,v10);
          v101 = CONCAT62(v194,CONCAT11(v193,v192)) as *mut *mut *mut *mut *mut *mut *mut i64;
          v100._2_6_ = v196;
          v100._0_2_ = v195;
          v45 = v28;
        }
        else {
          v45 = core::ptr::null_mut__;
          v12._8_8_ = 0;
          v12._0_8_ = v100._8_8_;
          v100._0_16_ = v12._0_16_ << 0x40;
          v101 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        v99 = v30;
        v102 = v247 as *mut *mut *mut *mut *mut *mut *mut i64;
        v103 = core::ptr::null_mut__;
        v104 = (v247 as u64 & 0xffffffffffffff00) as u64;
        v95._0_8_ = v248 as u64;
        v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
        v85 = 0x10778175b as *mut *mut *mut *mut *mut *mut *mut i64;
        v88 = 0x8000000000000006 as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
      }
      v50 = _the_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__cursorLocal_time_out_of_range_for__NaiveDateTime_mid___lencalled__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_;
      /* kuna: unstructured goto to label_1007ca374 */ panic!("kuna: unstructured goto to label_1007ca374");
    }
    if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v23,1,0) != 0 {
      v174 = v181;
      /* kuna: unstructured goto to label_1007c982c */ panic!("kuna: unstructured goto to label_1007c982c");
    }
    v45 = 0x10776d439 as *mut *mut *mut *mut *mut *mut *mut i64;
    v81 = 0x6 as *mut [u8; 16];
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v28,&mut v23,_sourceexternal_idchaindelivered_withrouted_toco_authorsagenttargetdata_did_not_match_any_variant_of_untagged_enum_EncodedPathnativeanswerrelevancethresholdlate_frameblocking_worktask_pollduration_msdepthactioninput_kindcaused_invalidationwindow_idinvalidationsrequest_layout_msprepaint_msphaseself_mspresentmeasurement_versiontriggerduring_active_useactive_msdirty_to_present_mssealed_bybusy_fractionevent_countsmall_poll_total_msdropped_eventsjournal_discontinuouscontributorscontributors_elided_,6);
    v29._6_2_ = 0;
    v29._0_6_ = 0x10776d439;
    v207 = 0;
    v206 = 6;
    if v28 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
      v44 = v37 as *mut *mut *mut *mut *mut *mut *mut i64;
      v105._0_8_ = a8;
      v45 = CONCAT62(v194,CONCAT11(v193,v192)) as *mut *mut *mut *mut *mut *mut *mut i64;
      v85 = v45;
      if v45 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
        v101 = CONCAT62(v196,v195) as *mut *mut *mut *mut *mut *mut *mut i64;
        v100._0_8_ = v37 as u64;
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,0x107782e76,10);
        __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v29,0x107782e76,10,&mut v16);
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,0x107782e80,0xc);
        __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v30,0x107782e80,0xc,&mut v16);
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,0x107782e8c,9);
        __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v28,0x107782e8c,9,&mut v16);
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,0x106fe7300,0x10);
        v41 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(0x106fe7300,0x10,&mut v16) & 0xff;
        if v41 != 2 { // branch-flip
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs8hsSsqM5tuH_9delta_app15thread_commands15RevertNoticeArgEB1H_(&mut v16,&mut v23,0x107782ed7,0xd);
          v42 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs8hsSsqM5tuH_9delta_app15thread_commands16ThreadTreeFormatEEB1S_(0x107782ed7,0xd,&mut v16) & 0xff;
          if v42 != 2 {
            v88 = 0x8000000000000004 as *mut *mut *mut *mut *mut *mut *mut i64;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v23,_nameraw_inputinputis_input_completethought_signatureLanguageModelProviderIdstatussynceddiscoveredfailederrorlocalaccountthread_idjoin_iddelta_urlweb_urlmodeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,4);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs8hsSsqM5tuH_9delta_app(&mut v32,_nameraw_inputinputis_input_completethought_signatureLanguageModelProviderIdstatussynceddiscoveredfailederrorlocalaccountthread_idjoin_iddelta_urlweb_urlmodeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,4,&mut v16);
            v10._8_8_ = v101 as u64;
            v10._0_8_ = v45 as u64;
            v223 = CONCAT26(v29._6_2_,v29._0_6_) as *mut *mut *mut *mut *mut *mut *mut i64;
            v102 = CONCAT26(v207,v206) as *mut *mut *mut *mut *mut *mut *mut i64;
            v222 = v44;
            v95._0_8_ = v208 as u64;
            v225 = v208;
            v228 = SUB86((v30 as u64) >> 0x10,0);
            v227 = ((v30 as u64) >> 8) as u8;
            v226 = v30 as u8;
            v229 = SUB86((v247 as u64) >> 0x10,0);
            v6 = SUB82(v247,0);
            v90 = CONCAT62(v194,CONCAT11(v193,v192)) as *mut *mut *mut *mut *mut *mut *mut i64;
            v5._8_8_ = v90 as u64;
            v5._0_8_ = v28 as u64;
            v91 = CONCAT62(v196,v195) as *mut *mut *mut *mut *mut *mut *mut i64;
            v234 = ((v248 as u64) >> 0x38) as u8;
            v233 = ((v248 as u64) >> 0x18) as u32;
            v232 = ((v248 as u64) >> 0x10) as u8;
            v231 = ((v248 as u64) >> 8) as u8;
            v230 = v248 as u8;
            v96._1_3_ = 0;
            v96[0] = v226;
            v98._1_3_ = 0;
            v98[0] = v227;
            v171 = v6;
            v170 = v228;
            v97 = v230 as u32;
            v94 = v231 as u32;
            v92 = v232 as u32;
            v187 = v234;
            v186 = v233;
            v104 = (v102 as u64 & 0xffffffffffffff00) as u64;
            v103 = (v28 as u64 & 0xffffffffffffff00) as u64;
            v93 = (v41 as u64 | (v42 as u64) << 8) as *mut *mut *mut *mut *mut *mut *mut i64;
            v83 = ((v45 as u64) >> 8) as *mut [u8; 16];
            v169 = v237;
            v85 = v28;
            v99 = v223;
            v172 = v229;
            v224 = v102;
            v235 = v91;
            /* kuna: unstructured goto to label_1007cace8 */ panic!("kuna: unstructured goto to label_1007cace8");
          }
          v44 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x107782ee4,0x3f) as *mut *mut *mut *mut *mut *mut *mut i64;
          v102 = v62;
        }
        else {
          v44 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x107782e95,0x42) as *mut *mut *mut *mut *mut *mut *mut i64;
          v102 = v56;
        }
        if (v28 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v28 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v194,CONCAT11(v193,v192)),v28,1);
          v102 = v63;
        }
        if (v30 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 && (v30 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v247,v30,1);
          v102 = v64;
        }
        v86 = CONCAT26(v29._6_2_,v29._0_6_);
        if (v86 != -1 && (v86 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT26(v207,v206),v86,1);
          v102 = v65;
        }
        v76 = v44;
        if v45 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v45,1);
          v102 = v66;
        }
      }
      else {
        v44 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x107782e3e,0x38) as *mut *mut *mut *mut *mut *mut *mut i64;
        v102 = v61;
        v76 = v44;
      }
      /* kuna: unstructured goto to label_1007ca390 */ panic!("kuna: unstructured goto to label_1007ca390");
    }
// label_1007cb868:
    v8[8] = v192;
    v8._0_8_ = v28 as u64;
    v8[9] = v193;
    v8._10_6_ = v194;
    v9._2_6_ = v196;
    v9._0_2_ = v195;
    v9._8_8_ = v37 as u64;
    v83[0xc] = v8._0_16_;
    v83[0xd] = v9._0_16_;
    v213 = CONCAT62(v199,CONCAT11(v198,v197)) as *mut *mut *mut *mut *mut *mut *mut i64;
    v30 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
    v247 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v248 = &mut v16 as *mut *mut *mut *mut *mut *mut *mut i64;
    v249 = __RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109363862,&mut v30,0x109554470);
    a5 = v81;
// label_1007cb8bc:
    v51 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_thread_forking_is_unavailable_without_a_live_workspace__format_messages_requires___messages_FIRST_LAST__messages_requires___format_messagesdeltaprovide_at_least_one___thread____keyword__or___edited_pathno_cloud_credentials__sign_in_from_the_app__or_set_DELTA_IMPERSONATE_and_CLOUD_INTERNAL_API_KEYthread_mount_owners_schema_versionCREATE_TABLE_IF_NOT_EXISTS_app_thread_mount_owners___n____________thread_id_TEXT_NOT_NULL__n____________owner_TEXT_NOT_NULL__n____________state_json_TEXT_NOT_NULL__n____________history_id_BLOB_NOT_NULL__n____________thread_stub_BLOB__n____________PRIMARY_KEY__thread_id__owner__n__________,0x36);
    *a0 = 0xffffffffffffffff;
    a0[1] = v51;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app15thread_commands14ForkThreadArgsEBF_(&mut v45[1]);
    v86 = *v18;
    *v18 = v86 + -1;
    LORelease();
// label_1007caebc:
    if v86 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v18);
    }
    v86 = *v23;
    *v23 = v86 + -1;
    LORelease();
    if v86 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v23);
    }
    if v104 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v103,v104,1);
    }
    v4 = 0;
    if ((v35 as i64) <= -1 && (v35 as u64 & 0xfffffffffffffffe != 0x8000000000000004)) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13ThreadCommandEBF_(&mut v35);
      v4 = 0;
    }
    /* kuna: unstructured goto to label_1007c9a88 */ panic!("kuna: unstructured goto to label_1007c9a88");
  }
  v46 = v173;
  if *((v173 as i64 + 0xf9) as *mut u8) | 2 == 0xe {
    /* kuna: unstructured goto to label_1007c9954 */ panic!("kuna: unstructured goto to label_1007c9954");
  }
// label_1007c96dc:
  v44 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs8oSmXJFo3OY_12clap_builder5error5ErrorE4fromCs8hsSsqM5tuH_9delta_app(v173) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_1007cad54:
  *a0 = 0xffffffffffffffff;
  a0[1] = v44 as u64;
  /* kuna: unstructured goto to label_1007c9a80 */ panic!("kuna: unstructured goto to label_1007c9a80");
// label_1007c9998:
  v88 = v211;
  v45 = v16;
  v51 = CONCAT71(v210,v209);
  if v46[4] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[5],v46[4],1);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs8oSmXJFo3OY_12clap_builder5error7context12ContextValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v46[7]);
  if v46[7] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[8],v46[7] << 5,8);
  }
  if (*v46 != 2 && (v46[1] != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[2],v46[1],1);
  }
  v86 = v46[0xd];
  if v86 != 0 {
    v53 = v46[0xe] as *mut u64;
    if *v53 as *mut *const () != core::ptr::null_mut__ {
      (*(*v53 as *mut *const ()))(v86);
    }
    if v53[1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v53[1],v53[2]);
    }
  }
  v48 = v46[10];
  if (v48 <= 0xfffffffffffffffd && (v48 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[0xb],v48,1);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,0x100,8);
  *a0 = v45 as u64;
  a0[1] = v51;
  a0[2] = v88 as u64;
// label_1007c9a80:
  v4 = 1;
// label_1007c9a88:
  if *(*a7 as *mut i32) != 0 {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a7);
    v86 = *((*a7 as i64 + 8) as *mut i64);
    if v86 != -1 {
      v38 = *((v86 + 8) as *mut i64);
      *((v86 + 8) as *mut i64) = v38 + -1;
      LORelease();
      if v38 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
      }
    }
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a6);
  v86 = *(&mut (*a6)[8] as *mut i64);
  if v86 != -1 {
    v38 = *((v86 + 8) as *mut i64);
    *((v86 + 8) as *mut i64) = v38 + -1;
    LORelease();
    if v38 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
    }
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a5);
  v86 = *(&mut (*a5)[8] as *mut i64);
  if v86 != -1 {
    v38 = *((v86 + 8) as *mut i64);
    *((v86 + 8) as *mut i64) = v38 + -1;
    LORelease();
    if v38 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
    }
  }
  v86 = *v26;
  *v26 = v86 + -1;
  if v86 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread11actor_cache15ActorCacheStateEE9drop_slowB1i_(&mut v26);
  }
  if v106 != core::ptr::null_mut__ {
    v86 = *v106;
    *v106 = v86 + -1;
    LORelease();
    if v86 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCselsIFnXOfRf_12delta_remote6remote16CloudDeltaRemoteE9drop_slowCsd3o7nXBhynO_6thread(&mut v26 as u64 | 8);
    }
  }
  v86 = *v27;
  *v27 = v86 + -1;
  if v86 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client11LocalClientE9drop_slowCs53szLVEzziU_11licenses_ui(&mut v27);
  }
  if v49 != 0 {
    v53 = &mut (*v47)[8] as *mut u64;
    loop {
      if v53[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v53,v53[-1],1);
      }
      v53 = &mut v53[3];
      v49 -= 1;
      if !(v49 != 0) {
        break;
      }
    }
  }
  if *(*a1 as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,*(*a1 as *mut i64) * 0x18,8);
  }
  if !v4 {
    return;
  }
  v49 = *(&mut a1[1][8] as *mut i64);
  if v49 == 0 {
    return;
  }
  v47 = *(a1[2] as *mut *mut [u8; 16]);
  v51 = 1;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v49,v51);
  return;
}
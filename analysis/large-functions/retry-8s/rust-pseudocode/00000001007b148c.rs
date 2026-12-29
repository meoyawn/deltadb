// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1007b148c; symbol: __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList30build_thread_item_context_menu

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList30build_thread_item_context_menu(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: *mut u64, mut a3: *mut u64, mut a4: u64, mut a5: i32, mut a6: u8, mut a7: u8, mut a8: u8, mut a9: u8, mut a10: i64, mut a11: *mut u32) // return-dupe x4
{
  let mut v1: [u8; 16]; // q2 | stack - 0x1130 | stack - 0x1218 | stack - 0x1220 | stack - 0xcb0
  let mut v2: [u8; 16]; // q1 | stack - 0x10d8 | stack - 0x10e0
  let mut v3: [u8; 16]; // q1 | stack - 0x10d8 | stack - 0x10e0
  let mut v4: [u8; 16]; // q2 | stack - 0x10c8 | stack - 0x10d0
  let mut v5: [u8; 16]; // q2 | stack - 0x10c8 | stack - 0x10d0
  let mut v6: [u8; 16]; // q1 | stack - 0x10c8 | stack - 0x10d0
  let mut v7: [u8; 16]; // q0 | stack - 0x10b8 | stack - 0x10c0
  let mut v8: [u8; 16]; // q2 | stack - 0xea8 | stack - 0xeb0
  let mut v9: [u8; 16]; // q1 | stack - 0xe98 | stack - 0xea0
  let mut v10: [u8; 16]; // q0 | stack - 0xcf8 | stack - 0xd00
  let mut v11: [u8; 16]; // q0 | stack - 0x1140 | stack - 0xcd4 | stack - 0xcd8 | stack - 0xcdc | stack - 0xce0 | stack - 0xe98
  let mut v12: [u8; 16]; // q1 | stack - 0x1000
  let mut v13: [u8; 16]; // q0 | stack - 0x928 | stack - 0x930 | stack - 0xff0
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x821 | stack - 0x828 | stack - 0x830 | stack - 0x9c0 | stack - 0xe98
  let mut v15: [u8; 16]; // q0 | stack - 0x821 | stack - 0x828 | stack - 0x829
  let mut v16: [u8; 16]; // q0 | stack - 0x50c | stack - 0x691 | stack - 0x698 | stack - 0x69c | stack - 0x6a0
  let mut v17: [u8; 16]; // q1 | stack - 0x691 | stack - 0x698 | stack - 0x69c | stack - 0x6a0
  let mut v18: [u8; 16]; // q0 | stack - 0x691 | stack - 0x698 | stack - 0x699
  let mut v19: [u8; 16]; // q0 | stack - 0x691 | stack - 0x698 | stack - 0x699
  let mut v20: [u8; 16]; // q0 | stack - 0x691 | stack - 0x698 | stack - 0x699
  let mut v21: [u8; 16]; // q0 | stack - 0x691 | stack - 0x698 | stack - 0x699
  let mut v22: [u8; 16]; // d0 | d1 | q0 | q1 | q4 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x10f0 | stack - 0x1f0 | stack - 0x691 | stack - 0x698 | stack - 0x699 | stack - 0xed8 | stack - 0xee0 | x0 | x21 | x24 | x25 | x8
  let mut v23: [u8; 16]; // q0 | stack - 0x691 | stack - 0x698 | stack - 0x699
  let mut v24: [u8; 16]; // q2 | stack - 0x681 | stack - 0x688 | stack - 0x689 | stack - 0x690
  let mut v25: [u8; 16]; // q1 | stack - 0x504 | stack - 0x508 | stack - 0x50c | stack - 0x510
  let mut v26: [u8; 16]; // q0 | stack - 0x504 | stack - 0x508 | stack - 0x509 | stack - 0x6a0
  let mut v27: [u8; 16]; // q0 | stack - 0x504 | stack - 0x508 | stack - 0x509 | stack - 0x6a0
  let mut v28: [u8; 16]; // q1 | stack - 0x504 | stack - 0x508 | stack - 0x50c | stack - 0x510
  let mut v29: [u8; 16]; // q0 | stack - 0x504 | stack - 0x508 | stack - 0x509
  let mut v30: [u8; 16]; // q3 | stack - 0x504 | stack - 0x508 | stack - 0x50c | stack - 0x510
  let mut v31: [u8; 16]; // q3 | stack - 0x504 | stack - 0x508 | stack - 0x50c | stack - 0x510
  let mut v32: [u8; 16]; // d0 | q0 | stack - 0x504 | stack - 0x508 | stack - 0x510 | stack - 0x6a0 | stack - 0xe98
  let mut v33: [u8; 16]; // q0 | stack - 0x504 | stack - 0x508 | stack - 0x509
  let mut v34: [u8; 16]; // q0 | stack - 0x504 | stack - 0x508 | stack - 0x50c | stack - 0x510
  let mut v35: [u8; 16]; // q2 | stack - 0x4f4 | stack - 0x4f8 | stack - 0x4fc | stack - 0x500
  let mut v36: [u8; 16]; // q2 | stack - 0x4f4 | stack - 0x4f8 | stack - 0x4fc | stack - 0x500
  let mut v37: [u8; 16]; // q2 | stack - 0x4f4 | stack - 0x4f8 | stack - 0x4fc | stack - 0x500
  let mut v38: [u8; 16]; // q2 | stack - 0x4f4 | stack - 0x4f8 | stack - 0x4fc | stack - 0x500
  let mut v39: [u8; 16]; // q1 | stack - 0x4f4 | stack - 0x4f8 | stack - 0x4fc | stack - 0x500
  let mut v40: [u8; 16]; // q0 | q2 | q8 | stack - 0x374 | stack - 0x378 | stack - 0x37c | stack - 0x380 | stack - 0x500 | stack - 0xcd0 | stack - 0xed0 | x1:x0
  let mut v41: [u8; 16]; // q0 | stack - 0x374 | stack - 0x378 | stack - 0x379
  let mut v42: [u8; 16]; // q4 | stack - 0x374 | stack - 0x378 | stack - 0x37c | stack - 0x380
  let mut v43: [u8; 16]; // q1 | stack - 0x374 | stack - 0x378 | stack - 0x37c | stack - 0x380
  let mut v44: [u8; 16]; // q1 | stack - 0x374 | stack - 0x378 | stack - 0x37c | stack - 0x380
  let mut v45: [u8; 16]; // q0 | stack - 0x374 | stack - 0x378 | stack - 0x379
  let mut v46: [u8; 16]; // q0 | stack - 0x374 | stack - 0x378 | stack - 0x379
  let mut v47: [u8; 16]; // q0 | stack - 0x374 | stack - 0x378 | stack - 0x379
  let mut v48: [u8; 16]; // q0 | stack - 0x374 | stack - 0x378 | stack - 0x379
  let mut v49: [u8; 16]; // q0 | stack - 0x374 | stack - 0x378 | stack - 0x379
  let mut v50: [u8; 16]; // q1 | stack - 0x364 | stack - 0x368 | stack - 0x36c | stack - 0x370 | x1:x0
  let mut v51: [u8; 16]; // q0 | stack - 0x364 | stack - 0x368 | stack - 0x690
  let mut v52: [u8; 16]; // q3 | stack - 0x364 | stack - 0x368 | stack - 0x36c | stack - 0x370
  let mut v53: [u8; 16]; // q2 | stack - 0x364 | stack - 0x368 | stack - 0x36c | stack - 0x370
  let mut v54: [u8; 16]; // q2 | stack - 0x364 | stack - 0x368 | stack - 0x36c | stack - 0x370
  let mut v55: i64; // stack - 0xea0 | x22
  let mut v56: u32; // stack - 0x37c | stack - 0x50c | stack - 0xcd4
  let mut v57: *mut u32; // stack + 0x10 | stack - 0x6a0 | x23 | x25 | x26 | x28
  let mut v58: u64; // d10 | stack - 0x10f8 | stack - 0x1100 | stack - 0xed0 | x26 | x27
  let mut v59: u8; // stack - 0x10af | stack - 0x1238 | w23 | w8
  let mut v60: u8; // stack - 0x10af | w21 | w27
  let mut v61: [u8; 7]; // stack - 0x690
  let mut v62: u32; // stack - 0x378 | stack - 0x508
  let mut v63: u32; // stack - 0x374 | stack - 0x504
  let mut v64: u64; // stack - 0x358 | x19
  let mut v65: i64; // d0 | stack - 0x1080 | stack - 0x9c0
  let mut v66: u32; // stack - 0xcd8 | stack - 0xce0 | w1 | w8
  let mut v67: u32; // stack - 0xcd0
  let mut v68: u64; // stack - 0x37c | stack - 0x380 | stack - 0x50c | stack - 0x510 | stack - 0x69c | stack - 0x6a0 | w1 | w2
  let mut v69: u32; // stack - 0x370 | stack - 0x380 | stack - 0x510 | stack - 0x6a0 | stack - 0xce0 | w1 | w8
  let mut v70: u32; // stack - 0x380 | stack - 0x510 | stack - 0x6a0 | stack - 0xce0 | w1
  let mut v71: [u8; 32]; // stack - 0x1188
  let mut v72: *mut u32; // stack + 0x10 | stack - 0x1168 | stack - 0x6a0 | x21 | x23 | x25 | x26 | x28
  let mut v73: u64; // d11 | stack - 0x1160
  let mut v74: u64; // d0 | d1 | stack - 0x10e0 | stack - 0x11f0 | stack - 0x1f0 | stack - 0x360 | stack - 0x380 | stack - 0x510 | stack - 0x6a0 | stack - 0xee0
  let mut v75: u64; // d0 | stack - 0xd00 | stack - 0xec8
  let mut v76: *mut u32; // d0 | d1 | stack - 0x1230 | stack - 0xcc0
  let mut v77: *mut u32; // d0 | stack + 0x10 | stack - 0x1120 | stack - 0x1230 | stack - 0x6a0 | x19 | x23 | x25 | x26 | x28
  let mut v78: i64; // q0 | stack - 0x1118 | stack - 0x1228 | x0
  let mut v79: u32; // stack - 0x368 | stack - 0x4fc
  let mut v80: [u8; 16]; // d0 | q0 | q1 | q2 | q3 | stack - 0x10c8 | stack - 0x10d0 | stack - 0x1e0 | stack - 0x370 | stack - 0x380 | stack - 0xd00 | stack - 0xec8 | stack - 0xed0 | x19 | x22 | x26 | x8
  let mut v81: u64; // d8 | q0 | q1 | stack - 0x1b8 | stack - 0x348 | stack - 0xea8
  let mut v82: i64; // d0 | stack - 0x10a0 | stack - 0x380 | x25
  let mut v83: [u8; 16]; // stack - 0xb48
  let mut v84: i64; // d1 | stack - 0x1070 | stack - 0x9b0 | x8 | x9
  let mut v85: i64; // stack - 0xb38 | x8
  let mut v86: i64; // d1 | stack - 0x9b0 | x8
  let mut v87: u8; // stack - 0x830 | w8
  let mut v88: [u8; 7]; // stack - 0x820
  let mut v89: u32; // stack - 0x370 | stack - 0x380 | stack - 0x504 | stack - 0xcd0
  let mut v90: [u8; 7]; // stack - 0x690
  let mut v91: [u8; 16]; // d0 | q0 | q1 | stack - 0x1080 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x10f0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x374 | stack - 0x378 | stack - 0x37c | stack - 0x380 | stack - 0xea0 | stack - 0xea8 | x8
  let mut v92: *mut [u8; 16]; // stack - 0x300 | x0 | x19
  let mut v93: [u8; 7]; // stack - 0x698
  let mut v94: u32; // stack - 0x370 | stack - 0x500 | stack - 0xcd0
  let mut v95: *mut i64; // stack - 0x940 | x0 | x19
  let mut v96: bool; // tmpzr | zr
  let mut v97: i64; // tmp_ldxn | x8
  let mut v98: i64; // stack + 0x8 | stack - 0x1158 | stack - 0x1238 | stack - 0x810 | stack - 0xcc0 | tmp_ldxn | x0 | x19 | x20 | x22 | x8 | x9
  let mut v99: i32; // w0 | w19
  let mut v100: *mut u32; // stack - 0x1120 | x0 | x19 | x21
  let mut v101: *mut (); // stack - 0x378 | x0 | x25
  let mut v102: *mut u64; // stack - 0x1280 | x0 | x11 | x19 | x20 | x21 | x22 | x23 | x8
  let mut v103: *mut [u8; 16]; // stack - 0x1288 | stack - 0x1e8 | stack - 0xce0 | stack - 0xed8 | x0 | x19 | x20 | x21 | x22 | x27 | x9
  let mut v104: *mut u8; // stack - 0x1098 | x0 | x10 | x11 | x21 | x24 | x8 | x9
  let mut v105: *mut u64; // x0 | x19 | x21 | x8
  let mut v106: *mut i64; // x0 | x19
  let mut v107: *mut i64; // stack - 0x940 | x0 | x19
  let mut v108: *mut [u8; 16]; // stack - 0x300 | stack - 0xcd8 | stack - 0xce0 | x0 | x19 | x20 | x22 | x27 | x8
  let mut v109: u64; // d10 | d8 | stack - 0x1100 | stack - 0x1298 | stack - 0x360 | stack - 0x369 | stack - 0x4f0 | stack - 0x4f9 | stack - 0x508 | stack - 0x680 | stack - 0x689 | stack - 0xcc0 | stack - 0xce0 | stack - 0xea8 | stack - 0xed0 | stack - 0xed8 | stack - 0xee0 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x27 | x8
  let mut v110: *mut u32; // x8
  let mut v111: i64; // stack - 0x1268 | stack - 0xea0 | stack - 0xed0 | tmp_ldxn | x0 | x19 | x22 | x8 | x9
  let mut v112: i32; // w20
  let mut v113: u32; // stack - 0x370 | stack - 0x380 | stack - 0x500 | stack - 0x510 | stack - 0xcd8 | w21
  let mut v114: *mut u32; // stack - 0x1168 | stack - 0x12a0 | x0 | x21 | x8
  let mut v115: *mut u32; // stack - 0x12a0 | x21 | x8
  let mut v116: i64; // stack - 0xea0 | tmp_ldxn | x0 | x19 | x20 | x21 | x24 | x8
  let mut v117: i64; // tmp_ldxn | x1 | x24 | x25 | x8
  let mut v118: i64; // stack - 0x10a0 | stack - 0x510 | stack - 0xea0 | stack - 0xed0 | tmp_ldxn | x25 | x28 | x8
  let mut v119: *mut [u8; 16]; // stack - 0xcd8 | stack - 0xce0 | x22 | x27
  let mut v120: [u8; 16]; // d0 | q0
  let mut v121: [u8; 16]; // d0 | q0
  let mut v122: [u8; 16]; // d0 | q0
  let mut v123: [u8; 16]; // d0 | q0
  let mut v124: [u8; 16]; // d0 | q0
  let mut v125: f32; // s8 | s9
  let mut v126: u64; // d10 | d8 | stack - 0x10f8 | stack - 0x1100 | stack - 0x1290 | stack - 0x360 | stack - 0xea8 | x0 | x21 | x22 | x24 | x8 | x9
  let mut v127: u64; // d8 | stack - 0xcc0 | stack - 0xea8 | stack - 0xed8 | x21 | x25
  let mut v128: u64; // d8 | stack - 0x10f8 | stack - 0x360 | stack - 0xea8 | x22 | x24 | x27
  let mut v129: *mut (); // stack - 0x1278 | x0 | x8
  let mut v130: i64; // stack - 0x1270 | x8 | x9
  let mut v131: i64; // stack - 0x1260 | x27 | x9
  let mut v132: i64; // stack - 0x1258 | stack - 0x4e8 | x24 | x8
  let mut v133: i64; // q0 | q1 | stack - 0x1228 | stack - 0xcb8
  let mut v134: i64; // d1 | stack - 0x1220
  let mut v135: u64; // q1 | stack - 0x1218
  let mut v136: [u8; 16]; // q0 | q1 | stack - 0x1210
  let mut v137: [u8; 16]; // q0 | q1 | stack - 0x1200
  let mut v138: u64; // d0 | stack - 0x11f0
  let mut v139: u64; // q0 | stack - 0x11e8
  let mut v140: u64; // d1 | stack - 0x11e0
  let mut v141: u64; // q1 | stack - 0x11d8
  let mut v142: i64; // d0 | stack - 0x11d0
  let mut v143: u64; // q0 | stack - 0x11c8
  let mut v144: i64; // stack - 0x1158 | x0 | x22
  let mut v145: u64; // d0 | stack - 0x1150
  let mut v146: u64; // q0 | stack - 0x1148
  let mut v147: [u8; 16]; // q2 | stack - 0x1130
  let mut v148: i64; // d1 | stack - 0x1110 | stack - 0x1220 | x0
  let mut v149: u64; // q1 | stack - 0x1108 | stack - 0x1218
  let mut v150: [u8; 16]; // d10 | q0 | q1 | stack - 0x1100 | stack - 0x1210 | stack - 0xeb0 | x21 | x22 | x24 | x27
  let mut v151: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x10f0 | stack - 0x1200 | stack - 0x698 | stack - 0x6a0
  let mut v152: u64; // q0 | q1 | stack - 0x10d8 | stack - 0x11e8 | stack - 0x1e8 | stack - 0x358 | stack - 0x378 | stack - 0x508 | stack - 0x698 | stack - 0xed8
  let mut v153: u64; // d1 | stack - 0x10d0 | stack - 0x11e0
  let mut v154: u64; // q1 | stack - 0x10c8 | stack - 0x11d8
  let mut v155: i64; // d0 | stack - 0x10c0 | stack - 0x11d0
  let mut v156: u64; // q0 | stack - 0x10b8 | stack - 0x11c8
  let mut v157: u8; // stack - 0x10b0 | w22 | w7 | w8
  let mut v158: u8; // stack - 0x10af | stack - 0x1238 | w21 | w23 | w27 | w5 | w8
  let mut v159: u8; // stack - 0x10ae | w20 | w6 | w8
  let mut v160: *mut u8; // q0 | stack - 0x1098 | stack - 0x378 | x0 | x21
  let mut v161: u64; // d1 | stack - 0x1090 | stack - 0x370
  let mut v162: u64; // q1 | stack - 0x1088 | stack - 0x368
  let mut v163: *mut [u8; 16]; // q0 | stack - 0x1078 | x0 | x20 | x8
  let mut v164: u8; // stack - 0x1068 | stack - 0x9a8 | w8
  let mut v165: [u8; 7]; // stack - 0x1067 | stack - 0x9a7
  let mut v166: i64; // d0 | stack - 0x1060 | stack - 0x1d0 | stack - 0x9a0 | x19 | x8
  let mut v167: *mut [u8; 16]; // q0 | stack - 0x1058 | stack - 0x1c8 | stack - 0x998
  let mut v168: i64; // d1 | stack - 0x1050 | stack - 0x990
  let mut v169: u64; // q1 | stack - 0x1048
  let mut v170: u64; // d0 | stack - 0x1040 | stack - 0x980
  let mut v171: u64; // q0 | stack - 0x1038 | stack - 0x978
  let mut v172: u64; // d1 | stack - 0x1030
  let mut v173: u64; // q1 | stack - 0x1028 | stack - 0x968
  let mut v174: u64; // d0 | stack - 0x1020 | stack - 0x960
  let mut v175: u64; // q0 | stack - 0x1018
  let mut v176: u64; // d1 | stack - 0x1010 | stack - 0x950
  let mut v177: u64; // q1 | stack - 0x1008 | stack - 0x948
  let mut v178: u64; // d0 | stack - 0x920 | stack - 0xfe0
  let mut v179: u64; // q0 | stack - 0x918 | stack - 0xfd8
  let mut v180: u64; // d1 | stack - 0x910 | stack - 0xfd0
  let mut v181: u64; // q1 | stack - 0x908 | stack - 0xfc8
  let mut v182: u64; // d0 | stack - 0xfc0
  let mut v183: u64; // q0 | stack - 0x8f8 | stack - 0xfb8
  let mut v184: u64; // d1 | stack - 0xfb0
  let mut v185: u64; // q1 | stack - 0xfa8
  let mut v186: u64; // d0 | stack - 0x10f0 | stack - 0x6a0 | stack - 0xef0
  let mut v187: u64; // q0 | stack - 0x10e8 | stack - 0x698 | stack - 0xee8
  let mut v188: i64; // d0 | d1 | q0 | stack - 0x10c0 | stack - 0x1d0 | stack - 0xcf8 | stack - 0xec0 | x0
  let mut v189: u64; // q0 | q1 | stack - 0x10b8 | stack - 0x1c8 | stack - 0xeb8
  let mut v190: i64; // d0 | d1 | stack - 0x1c0 | stack - 0x350 | stack - 0xeb0
  let mut v191: i64; // d0 | d1 | stack - 0x10f0 | stack - 0x1b0 | stack - 0x340 | stack - 0xea0 | x21 | x22 | x24 | x28
  let mut v192: u64; // d0 | q0 | q1 | stack - 0x10e8 | stack - 0x1a8 | stack - 0x338 | stack - 0x380 | stack - 0x510 | stack - 0x6a0 | stack - 0x830 | stack - 0xe98
  let mut v193: u64; // d0 | d1 | q0 | stack - 0x1a0 | stack - 0x378 | stack - 0x508 | stack - 0x698 | stack - 0x828 | stack - 0xe90
  let mut v194: u64; // q0 | q1 | stack - 0x198 | stack - 0x328 | stack - 0xe88
  let mut v195: u64; // d0 | stack - 0x190 | stack - 0x320 | stack - 0xe80
  let mut v196: u64; // q0 | stack - 0x188 | stack - 0xe78
  let mut v197: u64; // d0 | d1 | stack - 0x180 | stack - 0x310 | stack - 0xe70
  let mut v198: u64; // q0 | q1 | stack - 0x178 | stack - 0x308 | stack - 0xe68
  let mut v199: u64; // d0 | stack - 0x170 | stack - 0xe60
  let mut v200: u64; // q0 | stack - 0x168 | stack - 0xe58
  let mut v201: u64; // d0 | d1 | stack - 0x160 | stack - 0xe50
  let mut v202: u64; // q0 | q1 | stack - 0x158 | stack - 0xe48
  let mut v203: u64; // d0 | stack - 0x150 | stack - 0x2e0 | stack - 0xe40
  let mut v204: u64; // q0 | stack - 0x148 | stack - 0x2d8 | stack - 0xe38
  let mut v205: u64; // d0 | d1 | stack - 0x140 | stack - 0x2d0 | stack - 0xe30
  let mut v206: u64; // q0 | q1 | stack - 0x138 | stack - 0x2c8 | stack - 0xe28
  let mut v207: u64; // d0 | stack - 0x130 | stack - 0xe20
  let mut v208: u64; // q0 | stack - 0x128 | stack - 0x2b8 | stack - 0xe18
  let mut v209: u64; // d0 | d1 | stack - 0x120 | stack - 0xe10
  let mut v210: u64; // q0 | q1 | stack - 0x118 | stack - 0xe08
  let mut v211: i64; // q0 | stack - 0xcf8
  let mut v212: [u8; 16]; // q1 | stack - 0xcf0 | stack - 0xeb8
  let mut v213: u32; // stack - 0x50c | stack - 0xcd4 | stack - 0xcdc | w9
  let mut v214: u32; // stack - 0xcd8
  let mut v215: u32; // stack - 0xcd4
  let mut v216: u32; // stack - 0xccc
  let mut v217: i64; // d0 | stack - 0xcc8 | x8
  let mut v218: [u8; 16]; // q1 | stack - 0x1228 | stack - 0xcb8 | stack - 0xcc0 | x21 | x22 | x27 | x8
  let mut v219: i64; // stack + 0x8 | stack - 0x1238 | stack - 0xb58 | x0 | x19 | x20 | x22 | x8
  let mut v220: *mut *mut u32; // stack - 0xb50 | x19
  let mut v221: i64; // stack - 0xb30 | x8
  let mut v222: i64; // stack - 0xb28 | x19 | x21 | x8
  let mut v223: u8; // stack - 0x9a8
  let mut v224: [u8; 7]; // stack - 0x9a7
  let mut v225: i64; // d0 | stack - 0x1080 | stack - 0x9a0 | x20 | x8
  let mut v226: *mut [u8; 16]; // q0 | stack - 0x1078 | stack - 0x998
  let mut v227: i64; // d1 | stack - 0x1070 | stack - 0x990 | x9
  let mut v228: u8; // stack - 0x988
  let mut v229: [u8; 7]; // stack - 0x987
  let mut v230: u64; // d0 | stack - 0x980
  let mut v231: u64; // q0 | stack - 0x978
  let mut v232: u8; // stack - 0x970
  let mut v233: [u8; 7]; // stack - 0x96f
  let mut v234: u64; // q1 | stack - 0x968
  let mut v235: u64; // d0 | stack - 0x960
  let mut v236: u8; // stack - 0x958
  let mut v237: [u8; 7]; // stack - 0x957
  let mut v238: u64; // d1 | stack - 0x950
  let mut v239: u64; // q1 | stack - 0x948
  let mut v240: u64; // stack - 0x938
  let mut v241: u64; // stack - 0x930
  let mut v242: u64; // stack - 0x928
  let mut v243: u64; // d0 | stack - 0x920
  let mut v244: u64; // q0 | stack - 0x918
  let mut v245: u64; // d1 | stack - 0x910
  let mut v246: u64; // q1 | stack - 0x908
  let mut v247: u32; // stack - 0x900
  let mut v248: u32; // stack - 0x8fc
  let mut v249: u64; // q0 | stack - 0x8f8
  let mut v250: u32; // stack - 0x8f0
  let mut v251: u32; // stack - 0x8ec
  let mut v252: u8; // stack - 0x8e8
  let mut v253: u8; // stack - 0x8e7
  let mut v254: u16; // stack - 0x8e6
  let mut v255: u32; // stack - 0x8e4
  let mut v256: [u8; 6]; // stack - 0x82f
  let mut v257: u8; // stack - 0x829 | stack - 0x830
  let mut v258: [u8; 7]; // stack - 0x698 | stack - 0x828
  let mut v259: u8; // stack - 0x691 | stack - 0x821
  let mut v260: u8; // stack - 0x819
  let mut v261: [u8; 7]; // stack - 0x818
  let mut v262: u8; // stack - 0x811
  let mut v263: i64; // stack - 0x810 | x19 | x22 | x8
  let mut v264: u8; // stack - 0x691
  let mut v265: u8; // stack - 0x689
  let mut v266: [u8; 7]; // stack - 0x688
  let mut v267: u8; // stack - 0x681
  let mut v268: [u8; 16]; // d0 | q0 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x680 | x19 | x21 | x23 | x8
  let mut v269: u32; // stack - 0x37c | stack - 0x50c | stack - 0x69c | stack - 0x6a0 | stack - 0xcdc
  let mut v270: u32; // stack - 0x378 | stack - 0x508 | stack - 0x69c | stack - 0xcd8
  let mut v271: u32; // stack - 0x374 | stack - 0x504 | stack - 0xcd4
  let mut v272: u32; // stack - 0x36c | stack - 0x4fc | stack - 0xccc
  let mut v273: u32; // stack - 0x368 | stack - 0x4f8
  let mut v274: u32; // stack - 0x364 | stack - 0x4f4
  let mut v275: [u8; 16]; // d0 | q0 | q1 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x1258 | stack - 0x360 | stack - 0x4f0 | x20 | x21 | x8
  let mut v276: [u8; 16]; // q0 | q1 | stack - 0x4e0
  let mut v277: u64; // d0 | d1 | stack - 0x4d0
  let mut v278: u64; // q0 | q1 | stack - 0x4c8
  let mut v279: u32; // stack - 0x36c | stack - 0x37c | stack - 0x50c | stack - 0x510 | stack - 0x69c | stack - 0xcdc | w2 | w9
  let mut v280: u32; // stack - 0x378 | stack - 0x508 | stack - 0x50c | stack - 0xcd8
  let mut v281: u32; // stack - 0x374 | stack - 0x504 | stack - 0x508 | stack - 0xcd4
  let mut v282: u32; // stack - 0x36c | stack - 0x37c | stack - 0x500 | stack - 0xccc
  let mut v283: u32; // stack - 0x364
  let mut v284: [u8; 16]; // d0 | d1 | d2 | q0 | q1 | q2 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x1f0 | stack - 0x358 | stack - 0x360 | x19 | x20 | x22 | x23 | x27 | x8
  let mut v285: [u8; 16]; // d1 | q1 | q2 | stack - 0x10c8 | stack - 0x10d0 | stack - 0x1e0 | stack - 0x350 | x8
  let mut v286: [u8; 16]; // d0 | q0 | q1 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x340
  let mut v287: u8; // stack - 0x330
  let mut v288: [u8; 7]; // stack - 0x32f
  let mut v289: u64; // q1 | stack - 0x328
  let mut v290: u64; // d0 | stack - 0x320
  let mut v291: u8; // stack - 0x318
  let mut v292: [u8; 7]; // stack - 0x317
  let mut v293: u64; // d1 | stack - 0x310
  let mut v294: u64; // q1 | stack - 0x308
  let mut v295: u64; // stack - 0x2f8
  let mut v296: u64; // stack - 0x2f0
  let mut v297: u64; // stack - 0x2e8
  let mut v298: u64; // d0 | stack - 0x2e0
  let mut v299: u64; // q0 | stack - 0x2d8
  let mut v300: u64; // d1 | stack - 0x2d0
  let mut v301: u64; // q1 | stack - 0x2c8
  let mut v302: u32; // stack - 0x2c0
  let mut v303: u32; // stack - 0x2bc
  let mut v304: u64; // q0 | stack - 0x2b8
  let mut v305: u32; // stack - 0x2b0
  let mut v306: u32; // stack - 0x2ac
  let mut v307: u8; // stack - 0x2a8
  let mut v308: u8; // stack - 0x2a7
  let mut v309: u16; // stack - 0x2a6
  let mut v310: u32; // stack - 0x2a4
  let mut v311: [u8; 16]; // d0 | q0 | q1 | q2 | stack - 0x1067 | stack - 0x1068 | stack - 0x1070 | stack - 0x10c8 | stack - 0x10d0 | stack - 0x1e0 | stack - 0x350 | stack - 0x364 | stack - 0x368 | stack - 0x36c | stack - 0x370 | stack - 0xe90 | stack - 0xe98 | w8 | x8
  let mut v312: [u8; 16]; // d0 | q0 | stack - 0x1060 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x1d0 | stack - 0x360
  let mut v313: i64; // d0 | d1 | stack - 0x1050 | stack - 0x1c0 | stack - 0x350
  let mut v314: u64; // q0 | q1 | stack - 0x1048 | stack - 0x1b8 | stack - 0x348
  let mut v315: u64; // d0 | stack - 0x1040 | stack - 0x1b0 | stack - 0x340
  let mut v316: u64; // q0 | stack - 0x1038 | stack - 0x1a8 | stack - 0x338
  let mut v317: u64; // d0 | d1 | stack - 0x1030 | stack - 0x1a0
  let mut v318: u64; // q0 | q1 | stack - 0x1028 | stack - 0x198 | stack - 0x328
  let mut v319: u64; // d0 | stack - 0x1020 | stack - 0x190 | stack - 0x320
  let mut v320: u64; // q0 | stack - 0x1018 | stack - 0x188
  let mut v321: u64; // d0 | d1 | stack - 0x1010 | stack - 0x180 | stack - 0x310
  let mut v322: u64; // q0 | q1 | stack - 0x1008 | stack - 0x178 | stack - 0x308
  let mut v323: [u8; 16]; // d0 | q0 | q1 | stack - 0x1000 | stack - 0x170
  let mut v324: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x160 | stack - 0x2e8 | stack - 0x2f0 | stack - 0xff0
  let mut v325: u64; // d0 | stack - 0x150 | stack - 0x2e0 | stack - 0xfe0
  let mut v326: u64; // q0 | stack - 0x148 | stack - 0x2d8 | stack - 0xfd8
  let mut v327: u64; // d0 | d1 | stack - 0x140 | stack - 0x2d0 | stack - 0xfd0
  let mut v328: u64; // q0 | q1 | stack - 0x138 | stack - 0x2c8 | stack - 0xfc8
  let mut v329: u64; // d0 | stack - 0x130 | stack - 0xfc0
  let mut v330: u64; // q0 | stack - 0x128 | stack - 0x2b8 | stack - 0xfb8
  let mut v331: u64; // d0 | d1 | stack - 0x120 | stack - 0xfb0
  let mut v332: u64; // q0 | q1 | stack - 0x118 | stack - 0xfa8
  
  v57 = a11;
  v98 = a10;
  v65 = 0;
  v114 = &mut v66;
  if a9 & 1 == 0 {
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v66,a1);
    if v66 != 0 { // branch-flip
      v283 = ((v217 as u64) >> 0x20) as u32;
      v79 = v217 as u32;
      v282 = v216;
      v89 = v67;
      v69 = v66;
      v279 = v213;
      v281 = v215;
      v280 = v214;
      v68._0_4_ = CONCAT31(v68._1_3_,1);
      v70 &= 0xffffff00;
      v213 = ((&mut v68 as u64) >> 0x20) as u32;
      v66 = &mut v68 as u32;
      v215 = ((&mut v69 as u64) >> 0x20) as u32;
      v214 = &mut v69 as u32;
      v216 = ((&mut v70 as u64) >> 0x20) as u32;
      v67 = &mut v70 as u32;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v57,&mut v69,0x10776be88,0x22,&mut v66,0x109530048);
      if v70 & 1 != 0 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v69);
        v116 = CONCAT44(v281,v280);
        if v116 != -1 {
          v111 = *((v116 + 8) as *mut i64);
          *((v116 + 8) as *mut i64) = v111 + -1;
          LORelease();
          if v111 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,0x50,8);
          }
        }
        if a4 & 1 == 0 {
          /* kuna: unstructured goto to label_1007b16fc */ panic!("kuna: unstructured goto to label_1007b16fc");
        }
        /* kuna: unstructured goto to label_1007b3204 */ panic!("kuna: unstructured goto to label_1007b3204");
      }
// label_1007b4388:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10952f838);
// label_1007b4394:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
    }
    else {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v66);
      v109 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10776c4fd,0xf,&mut v66);
      v213 = ((v109 as u64) >> 0x20) as u32;
      v66 = v109 as u32;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v66);
      if a4 & 1 != 0 {
// label_1007b3204:
        *(&mut v57[0x15a] as *mut i64) = *(&mut v57[0x15a] as *mut i64) + 1;
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuECs8hsSsqM5tuH_9delta_app(v14,&mut v57[10]);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v87,v14);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v93,v14);
        v68._4_4_ = ((v57 as u64) >> 0x20) as u32;
        v68._0_4_ = v57 as u32;
        __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9new_inner(&mut v66,v98,&mut v68);
        v219 = v98;
        v220 = &mut v68 as *mut *mut u32; // branch-flip
        if a4 & 1 != 0 {
          v276._0_16_ = *a1;
          v277 = *(a1[1] as *mut u64);
          v278 = *(&mut a1[1][8] as *mut u64);
          v40._0_16_ = *(&mut a3[2] as *mut [u8; 16]);
          v269 = ((*a3 as u64) >> 0x20) as u32;
          v70 = *a3 as u32;
          v271 = ((a3[1] as u64) >> 0x20) as u32;
          v270 = a3[1] as u32;
          v274 = SUB164(v40._0_16_,0xc);
          v273 = SUB164(v40._0_16_,8);
          v272 = SUB164(v40._0_16_,4);
          v94 = SUB164(v40._0_16_,0);
          v275._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v69,0x10776e8c3,0xb);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
          v113 = v89;
          if v102 != core::ptr::null_mut__ {
            v37._4_4_ = v272;
            v37._0_4_ = v94;
            v37._8_4_ = v273;
            v37._12_4_ = v274;
            v30._4_4_ = v269;
            v30._0_4_ = v70;
            v30._8_4_ = v270;
            v30._12_4_ = v271;
            *(&mut v102[4] as *mut [u8; 16]) = v37._0_16_;
            v102[6] = v275._0_8_;
            v102[7] = v275._8_8_;
            *(&mut v102[8] as *mut [u8; 16]) = v276._0_16_;
            v102[10] = v277;
            v102[0xb] = v278;
            *v102 = 1;
            v102[1] = 1;
            *(&mut v102[2] as *mut [u8; 16]) = v30._0_16_;
            v109 = CONCAT44(v282,v89);
            v47._8_4_ = v280;
            v47._0_8_ = CONCAT44(v279,v69);
            v47._12_4_ = v281;
            v56 = v281 >> 8;
            v89 = SUB164(v47._0_16_,9);
            v281 = CONCAT13(v280 as u8,(v279 >> 8) as [u8; 3]);
            v280 = (CONCAT44(v279,v69) >> 8) as u32;
            v279 = CONCAT13(v69 as u8,v279 as [u8; 3]);
            v283._0_3_ = (v282 >> 8) as [u8; 3];
            v79 = ((v109 as u64) >> 8) as u32;
            v282._3_1_ = v113 as u8;
            v282 = CONCAT13(v282._3_1_,v56 as [u8; 3]);
            v98 = v218._0_8_;
            if v218._0_8_ == CONCAT44(v216,v67) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v67);
            }
            v110 = (v217 + v98 * 0xe0) as *mut u32;
            *v110 = 2;
            *(&mut v110[6] as *mut u8) = 2;
            *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v279,v69);
            *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v281,v280);
            *(&mut v110[10] as *mut u64) = CONCAT35(v282 as [u8; 3],CONCAT41(v89,v281._3_1_));
            *(&mut v110[0xc] as *mut u64) = CONCAT35(v283 as [u8; 3],CONCAT41(v79,v282._3_1_));
            *(&mut v110[0xe] as *mut u8) = 0xff;
            *(&mut v110[0x14] as *mut u8) = 0xff;
            *(&mut v110[0x1a] as *mut u8) = 0xff;
            v109 = 0x10952e6d0;
// label_1007b342c:
            *(&mut v110[0x20] as *mut *mut u64) = v102;
            *(&mut v110[0x22] as *mut u64) = v109;
            *(&mut v110[0x24] as *mut u64) = 0;
            *(&mut v110[0x28] as *mut u64) = 0;
            *(&mut v110[0x2c] as *mut u64) = 0;
            v110[0x30] = 0xffffffff;
            v110[0x35] = 0xffffffff;
            *(&mut v110[0x36] as *mut u8) = 2;
            *((v110 as i64 + 0xda) as *mut u16) = 1;
            *(&mut v110[0x37] as *mut u8) = 0;
            v218._0_8_ = v98 + 1;
            memcpy(&mut v69,&mut v66,0x188);
            v98 = CONCAT17(v265,v90);
            if v98 != -1 {
              v116 = *((v98 + 8) as *mut i64);
              *((v98 + 8) as *mut i64) = v116 + -1;
              LORelease();
              if v116 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,0x50,8);
              }
            }
            if *(&mut v57[0x52] as *mut i64) != 0 { // branch-flip
              v217 = *((*(&mut v57[0x50] as *mut i64) + *(&mut v57[0x52] as *mut i64) * 8 + -8) as *mut i64);
            }
            else {
              v217 = 0;
            }
            v216 = SUB164(dat_10776b7d0,0xc);
            v67 = SUB164(dat_10776b7d0,8);
            v215 = SUB164(dat_10776b7d0,4);
            v214 = SUB164(dat_10776b7d0,0);
            v66 = 5;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v57,&mut v66);
            __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuECs8hsSsqM5tuH_9delta_app(a0,&mut v57[10],v14,&mut v69);
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v57);
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a2);
            v98 = a2[1];
            if v98 == -1 {
              return;
            }
            /* kuna: unstructured goto to label_1007b42d0 */ panic!("kuna: unstructured goto to label_1007b42d0");
          }
        }
        else {
          v276._0_16_ = *a1;
          v277 = *(a1[1] as *mut u64);
          v278 = *(&mut a1[1][8] as *mut u64);
          v40._0_16_ = *(&mut a3[2] as *mut [u8; 16]);
          v269 = ((*a3 as u64) >> 0x20) as u32;
          v70 = *a3 as u32;
          v271 = ((a3[1] as u64) >> 0x20) as u32;
          v270 = a3[1] as u32;
          v274 = SUB164(v40._0_16_,0xc);
          v273 = SUB164(v40._0_16_,8);
          v272 = SUB164(v40._0_16_,4);
          v94 = SUB164(v40._0_16_,0);
          v275._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v69,0x10776e8a4,0xd);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
          v113 = v89;
          if v102 != core::ptr::null_mut__ {
            v38._4_4_ = v272;
            v38._0_4_ = v94;
            v38._8_4_ = v273;
            v38._12_4_ = v274;
            v31._4_4_ = v269;
            v31._0_4_ = v70;
            v31._8_4_ = v270;
            v31._12_4_ = v271;
            *(&mut v102[4] as *mut [u8; 16]) = v38._0_16_;
            v102[6] = v275._0_8_;
            v102[7] = v275._8_8_;
            *(&mut v102[8] as *mut [u8; 16]) = v276._0_16_;
            v102[10] = v277;
            v102[0xb] = v278;
            *v102 = 1;
            v102[1] = 1;
            *(&mut v102[2] as *mut [u8; 16]) = v31._0_16_;
            v109 = CONCAT44(v282,v89);
            v48._8_4_ = v280;
            v48._0_8_ = CONCAT44(v279,v69);
            v48._12_4_ = v281;
            v56 = v281 >> 8;
            v89 = SUB164(v48._0_16_,9);
            v281 = CONCAT13(v280 as u8,(v279 >> 8) as [u8; 3]);
            v280 = (CONCAT44(v279,v69) >> 8) as u32;
            v279 = CONCAT13(v69 as u8,v279 as [u8; 3]);
            v283._0_3_ = (v282 >> 8) as [u8; 3];
            v79 = ((v109 as u64) >> 8) as u32;
            v282._3_1_ = v113 as u8;
            v282 = CONCAT13(v282._3_1_,v56 as [u8; 3]);
            v98 = v218._0_8_;
            if v218._0_8_ == CONCAT44(v216,v67) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v67);
            }
            v110 = (v217 + v98 * 0xe0) as *mut u32;
            *v110 = 2;
            *(&mut v110[6] as *mut u8) = 2;
            *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v279,v69);
            *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v281,v280);
            *(&mut v110[10] as *mut u64) = CONCAT35(v282 as [u8; 3],CONCAT41(v89,v281._3_1_));
            *(&mut v110[0xc] as *mut u64) = CONCAT35(v283 as [u8; 3],CONCAT41(v79,v282._3_1_));
            *(&mut v110[0xe] as *mut u8) = 0xff;
            *(&mut v110[0x14] as *mut u8) = 0xff;
            *(&mut v110[0x1a] as *mut u8) = 0xff;
            v109 = 0x10952e700;
            /* kuna: unstructured goto to label_1007b342c */ panic!("kuna: unstructured goto to label_1007b342c");
          }
        }
// label_1007b434c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
        /* kuna: unstructured goto to label_1007b4358 */ panic!("kuna: unstructured goto to label_1007b4358");
      }
// label_1007b16fc:
      if a5 != 0 {
        /* kuna: unstructured goto to label_1007b3204 */ panic!("kuna: unstructured goto to label_1007b3204");
      }
      v76 = *a2 as *mut u32;
      v133 = a2[1];
      v134 = a2[2];
      v135 = a2[3];
      v138 = *a3;
      v139 = a3[1];
      v140 = a3[2];
      v141 = a3[3];
      v142 = a3[4];
      v143 = a3[5];
      v136._0_16_ = *a1;
      v137._0_16_ = a1[1];
      *(&mut v57[0x15a] as *mut i64) = *(&mut v57[0x15a] as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuECs8hsSsqM5tuH_9delta_app(v71,&mut v57[10]);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v71);
      v74 = v138;
      v152 = v139;
      v153 = v140;
      v154 = v141;
      v155 = v142;
      v156 = v143;
      v77 = v76;
      v78 = v133;
      v148 = v134;
      v149 = v135;
      v150._0_16_ = v136._0_16_;
      v151._0_16_ = v137._0_16_;
      v157 = a8;
      v158 = a6;
      v159 = a7;
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v73,v71);
      v72 = v57;
      __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9new_inner(&mut v66,v98,&mut v72);
      v219 = v98;
      v125 = *((v98 + 0x1b38) as *mut f32);
      v220 = &mut v72;
      v40._0_16_ = __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size(v98);
      v114 = v72;
      v50._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v72[10],v77 as u64 & 0xffffffff,v77._4_4_);
      if (SUB168(v50._0_16_,0) == 0 || ((**((SUB168(v50._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v69), CONCAT44(v281,v280) != 0xc9d60661509f9b0 || CONCAT44(v279,v69) != -0x7d03343d044ebdfb)) {
        /* kuna: unstructured goto to label_1007b43b0 */ panic!("kuna: unstructured goto to label_1007b43b0");
      }
      v99 = __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace16is_thread_pinned(SUB168(v50._0_16_,0),&mut v74);
      v50._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v114[10],v77 as u64 & 0xffffffff,v77._4_4_);
      v100 = SUB168(v50._0_16_,0);
      if (v100 == core::ptr::null_mut__ || ((**((SUB168(v50._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v69), v114 = v100, CONCAT44(v281,v280) != 0xc9d60661509f9b0 || CONCAT44(v279,v69) != -0x7d03343d044ebdfb)) {
        /* kuna: unstructured goto to label_1007b43b0 */ panic!("kuna: unstructured goto to label_1007b43b0");
      }
      v98 = __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace10get_thread(v100,&mut v74);
      if v98 != 0 { // branch-flip
        v112 = *((v98 + 0x50) as *mut i32);
      }
      else {
        v112 = 0;
      }
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v82,&mut v77);
      v96 = v157 & 1 == 0;
      v109 = 0xf;
      if v96 {
        v109 = 5;
      }
      v104 = _Copy_Share_LinkPinUnpinView_DetailsCopy_ContentCopy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_;
      if v96 {
        v104 = _ShareCopy_Share_LinkPinUnpinView_DetailsCopy_ContentCopy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_;
      }
      v50._0_16_ = __RNvXs4_NtCs8IpwkmZUuEM_11thread_view6actionNtB5_11ShareThreadNtNtCsknDSj2gI8Pz_4gpui6action6Action11boxed_clone(1);
      v126 = v150._0_8_;
      v279 = SUB164(v151._0_16_,4);
      v69 = SUB164(v151._0_16_,0);
      v281 = SUB164(v151._0_16_,0xc);
      v280 = SUB164(v151._0_16_,8);
      v58 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v264 = SUB161(v151._0_16_,0xf);
      v93 = SUB167(v151._0_16_,8);
      v269 = ((v74 as u64) >> 0x20) as u32;
      v70 = v74 as u32;
      v271 = ((v152 as u64) >> 0x20) as u32;
      v270 = v152 as u32;
      v274 = ((v154 as u64) >> 0x20) as u32;
      v273 = v154 as u32;
      v272 = ((v153 as u64) >> 0x20) as u32;
      v94 = v153 as u32;
      v275._8_8_ = v156;
      v275._0_8_ = v155;
      v68._0_4_ = v69;
      v68._4_4_ = v279;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v69,v104,v109);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v113 = v89;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      v25._4_4_ = v269;
      v25._0_4_ = v70;
      v25._8_4_ = v270;
      v25._12_4_ = v271;
      v35._4_4_ = v272;
      v35._0_4_ = v94;
      v35._8_4_ = v273;
      v35._12_4_ = v274;
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v25._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v35._0_16_;
      v102[6] = v275._0_8_;
      v102[7] = v275._8_8_;
      v102[8] = v126;
      v102[9] = v58;
      v102[10] = CONCAT44(v68._4_4_,v68 as u32);
      v102[0xb] = CONCAT17(v264,v93);
      v109 = CONCAT44(v282,v89);
      v41._8_4_ = v280;
      v41._0_8_ = CONCAT44(v279,v69);
      v41._12_4_ = v281;
      v56 = v281 >> 8;
      v89 = SUB164(v41._0_16_,9);
      v281 = CONCAT13(v280 as u8,(v279 >> 8) as [u8; 3]);
      v280 = (CONCAT44(v279,v69) >> 8) as u32;
      v279 = CONCAT13(v69 as u8,v279 as [u8; 3]);
      v283._0_3_ = (v282 >> 8) as [u8; 3];
      v79 = ((v109 as u64) >> 8) as u32;
      v282._3_1_ = v113 as u8;
      v282 = CONCAT13(v282._3_1_,v56 as [u8; 3]);
      v109 = v218._0_8_;
      if v218._0_8_ == CONCAT44(v216,v67) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v67);
      }
      v110 = (v217 + v109 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v279,v69);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v281,v280);
      *(&mut v110[10] as *mut u64) = CONCAT35(v282 as [u8; 3],CONCAT41(v89,v281._3_1_));
      *(&mut v110[0xc] as *mut u64) = CONCAT35(v283 as [u8; 3],CONCAT41(v79,v282._3_1_));
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e730;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut i64) = SUB168(v50._0_16_,0);
      *(&mut v110[0x2a] as *mut i64) = SUB168(v50._0_16_,8);
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v218._0_8_ = v109 + 1;
      memcpy(&mut v69,&mut v66,0x188);
      __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9separator(&mut v65,&mut v69);
      v59 = v158;
      if v158 & 1 == 0 {
        v109 = 5;
        v104 = _UnpinView_DetailsCopy_ContentCopy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_;
        if v99 == 0 {
          v109 = 3;
          v104 = _PinUnpinView_DetailsCopy_ContentCopy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_;
        }
        v279 = ((v82 as u64) >> 0x20) as u32;
        v69 = v82 as u32;
        v281 = ((v160 as u64) >> 0x20) as u32;
        v280 = v160 as u32;
        v282 = ((v161 as u64) >> 0x20) as u32;
        v89 = v161 as u32;
        v283 = ((v162 as u64) >> 0x20) as u32;
        v79 = v162 as u32;
        v285._8_8_ = v154;
        v285._0_8_ = v153;
        v284._8_8_ = v152;
        v284._0_8_ = v74;
        v286._8_8_ = v156;
        v286._0_8_ = v155;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v70,v104,v109);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
        if v102 != core::ptr::null_mut__ {
          v52._4_4_ = v282;
          v52._0_4_ = v89;
          v52._8_4_ = v79;
          v52._12_4_ = v283;
          v42._4_4_ = v279;
          v42._0_4_ = v69;
          v42._8_4_ = v280;
          v42._12_4_ = v281;
          *(&mut v102[4] as *mut [u8; 16]) = v52._0_16_;
          v102[6] = v284._0_8_;
          v102[7] = v284._8_8_;
          *(&mut v102[8] as *mut [u8; 16]) = v285._0_16_;
          *(&mut v102[10] as *mut [u8; 16]) = v286._0_16_;
          *v102 = 1;
          v102[1] = 1;
          *(&mut v102[2] as *mut [u8; 16]) = v42._0_16_;
          *(&mut v102[0xc] as *mut u8) = v99 as u8;
          v26._8_4_ = v270;
          v26._0_8_ = CONCAT44(v269,v70);
          v26._12_4_ = v271;
          v264 = (v271 >> 0x18) as u8;
          v93 = SUB167(v26._0_16_,8);
          v68._4_4_ = v269;
          v68._0_4_ = v70;
          v274._0_3_ = (v272 >> 8) as [u8; 3];
          v273 = (CONCAT44(v272,v94) >> 8) as u32;
          v272._0_3_ = (v271 >> 8) as [u8; 3];
          v272 = CONCAT13(v94 as u8,v272 as [u8; 3]);
          v94 = SUB164(v26._0_16_,9);
          v271 = CONCAT13(v270 as u8,(v269 >> 8) as [u8; 3]);
          v270 = (CONCAT44(v269,v70) >> 8) as u32;
          v269 = CONCAT13(v70 as u8,v269 as [u8; 3]);
          if v166 == v84 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v84);
          }
          v110 = (CONCAT71(v165,v164) + v166 * 0xe0) as *mut u32;
          *v110 = 2;
          *(&mut v110[6] as *mut u8) = 2;
          *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v269,v70);
          *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v271,v270);
          *(&mut v110[10] as *mut u64) = CONCAT35(v272 as [u8; 3],CONCAT41(v94,v271._3_1_));
          *(&mut v110[0xc] as *mut u64) = CONCAT35(v274 as [u8; 3],CONCAT41(v273,v272._3_1_));
          *(&mut v110[0xe] as *mut u8) = 0xff;
          *(&mut v110[0x14] as *mut u8) = 0xff;
          *(&mut v110[0x1a] as *mut u8) = 0xff;
          *(&mut v110[0x20] as *mut *mut u64) = v102;
          *(&mut v110[0x22] as *mut u64) = 0x10952e880;
          *(&mut v110[0x24] as *mut u64) = 0;
          *(&mut v110[0x28] as *mut u64) = 1;
          *(&mut v110[0x2a] as *mut u64) = 0x109552cc8;
          *(&mut v110[0x2c] as *mut u64) = 0;
          v110[0x30] = 0xffffffff;
          v110[0x35] = 0xffffffff;
          *(&mut v110[0x36] as *mut u8) = 2;
          *((v110 as i64 + 0xda) as *mut u16) = 1;
          *(&mut v110[0x37] as *mut u8) = 0;
          v166 += 1;
          memcpy(v83,&mut v65,0x188);
          /* kuna: unstructured goto to label_1007b1ec4 */ panic!("kuna: unstructured goto to label_1007b1ec4");
        }
        /* kuna: unstructured goto to label_1007b437c */ panic!("kuna: unstructured goto to label_1007b437c");
      }
      memcpy(v83,&mut v65,0x188);
// label_1007b1ec4:
      v98 = v144;
      v109 = v150._0_8_;
      v279 = SUB164(v151._0_16_,4);
      v56 = v279;
      v69 = SUB164(v151._0_16_,0);
      v113 = v69;
      v281 = SUB164(v151._0_16_,0xc);
      v63 = v281;
      v280 = SUB164(v151._0_16_,8);
      v62 = v280;
      v126 = v150._8_8_;
      if ((v150._8_8_ != -1 && (v116 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v116 + 1, v116 < 0)) || ((v144 != -1 && (v116 = *((v144 + 8) as *mut i64), *((v144 + 8) as *mut i64) = v116 + 1, v70 = v69, v269 = v279, v270 = v280, v271 = v281, v116 < 0)))) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v257 = SUB161(v151._0_16_,7);
      v256 = SUB166(v151._0_16_,1);
      v87 = SUB161(v151._0_16_,0);
      v259 = SUB161(v151._0_16_,0xf);
      v258 = SUB167(v151._0_16_,8);
      v279 = ((v74 as u64) >> 0x20) as u32;
      v69 = v74 as u32;
      v281 = ((v152 as u64) >> 0x20) as u32;
      v280 = v152 as u32;
      v283 = ((v154 as u64) >> 0x20) as u32;
      v79 = v154 as u32;
      v282 = ((v153 as u64) >> 0x20) as u32;
      v89 = v153 as u32;
      v284._8_8_ = v156;
      v284._0_8_ = v155;
      v70 = v113;
      v269 = v56;
      v270 = v62;
      v271 = v63;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,0x10778ce7c,4);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8) as *mut u64;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b4394 */ panic!("kuna: unstructured goto to label_1007b4394");
      }
      v43._4_4_ = v279;
      v43._0_4_ = v69;
      v43._8_4_ = v280;
      v43._12_4_ = v281;
      v53._4_4_ = v282;
      v53._0_4_ = v89;
      v53._8_4_ = v79;
      v53._12_4_ = v283;
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v43._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v53._0_16_;
      v102[6] = v284._0_8_;
      v102[7] = v284._8_8_;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = CONCAT17(v257,CONCAT61(v256,v87));
      v102[0xb] = CONCAT17(v259,v258);
      v102[0xc] = v73;
      v102[0xd] = v98;
      v102[0xe] = v145;
      v102[0xf] = v146;
      v16._4_4_ = v68._4_4_;
      v16._0_4_ = v68 as u32;
      v16._8_7_ = v93;
      v16[0xf] = v264;
      v94 = SUB164(v16._0_16_,0xc);
      v271 = v93 as u32;
      v270 = v68._4_4_;
      v269 = v68 as u32;
      v273 = (CONCAT17(v265,v90) >> 0x20) as u32;
      v272 = v90 as u32;
      if v222 == v85 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v85);
      }
      v110 = (v221 + v222 * 0xe0) as *mut u32;
      *v110 = 0xc;
      *(&mut v110[1] as *mut u64) = CONCAT44(v269,v70);
      *(&mut v110[3] as *mut u64) = CONCAT44(v271,v270);
      *(&mut v110[4] as *mut u64) = CONCAT44(v94,v271);
      *(&mut v110[6] as *mut u64) = CONCAT44(v273,v272);
      *(&mut v110[8] as *mut *mut u64) = v102;
      *(&mut v110[10] as *mut u64) = 0x10952e970;
      v110[0xc] = 0xffffffff;
      *(&mut v110[0x11] as *mut u16) = 0xffff;
      v222 += 1;
      memcpy(v14,v83,0x188);
      v109 = 0xf;
      if v112 == 0 {
        v109 = 8;
      }
      v126 = 0x10776e8e4;
      if v112 == 0 {
        v126 = 0x10778cdc8;
      }
      v58 = v150._0_8_;
      v279 = SUB164(v151._0_16_,4);
      v69 = SUB164(v151._0_16_,0);
      v281 = SUB164(v151._0_16_,0xc);
      v280 = SUB164(v151._0_16_,8);
      v128 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v91._0_16_ = v151._0_16_;
      v279 = ((v74 as u64) >> 0x20) as u32;
      v69 = v74 as u32;
      v281 = ((v152 as u64) >> 0x20) as u32;
      v280 = v152 as u32;
      v283 = ((v154 as u64) >> 0x20) as u32;
      v79 = v154 as u32;
      v282 = ((v153 as u64) >> 0x20) as u32;
      v89 = v153 as u32;
      v284._8_8_ = v156;
      v284._0_8_ = v155;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v70,v126,v109);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b437c */ panic!("kuna: unstructured goto to label_1007b437c");
      }
      *v102 = 1;
      v102[1] = 1;
      v102[2] = v58;
      v102[3] = v128;
      v44._4_4_ = v279;
      v44._0_4_ = v69;
      v44._8_4_ = v280;
      v44._12_4_ = v281;
      v54._4_4_ = v282;
      v54._0_4_ = v89;
      v54._8_4_ = v79;
      v54._12_4_ = v283;
      v102[4] = v91._0_8_;
      v102[5] = v91._8_8_;
      *(&mut v102[6] as *mut [u8; 16]) = v44._0_16_;
      *(&mut v102[8] as *mut [u8; 16]) = v54._0_16_;
      v102[10] = v284._0_8_;
      v102[0xb] = v284._8_8_;
      *(&mut v102[0xc] as *mut u8) = v112 as u8;
      v27._8_4_ = v270;
      v27._0_8_ = CONCAT44(v269,v70);
      v27._12_4_ = v271;
      v264 = (v271 >> 0x18) as u8;
      v93 = SUB167(v27._0_16_,8);
      v68._4_4_ = v269;
      v68._0_4_ = v70;
      v274._0_3_ = (v272 >> 8) as [u8; 3];
      v273 = (CONCAT44(v272,v94) >> 8) as u32;
      v272._0_3_ = (v271 >> 8) as [u8; 3];
      v272 = CONCAT13(v94 as u8,v272 as [u8; 3]);
      v94 = SUB164(v27._0_16_,9);
      v271 = CONCAT13(v270 as u8,(v269 >> 8) as [u8; 3]);
      v270 = (CONCAT44(v269,v70) >> 8) as u32;
      v269 = CONCAT13(v70 as u8,v269 as [u8; 3]);
      if v225 == v86 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v86);
      }
      v110 = (CONCAT71(v224,v223) + v225 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v269,v70);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v271,v270);
      *(&mut v110[10] as *mut u64) = CONCAT35(v272 as [u8; 3],CONCAT41(v94,v271._3_1_));
      *(&mut v110[0xc] as *mut u64) = CONCAT35(v274 as [u8; 3],CONCAT41(v273,v272._3_1_));
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e760;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut u64) = 1;
      *(&mut v110[0x2a] as *mut u64) = 0x109552d78;
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v225 += 1;
      memcpy(&mut v87,v14,0x188);
      v109 = v150._0_8_;
      v279 = SUB164(v151._0_16_,4);
      v69 = SUB164(v151._0_16_,0);
      v281 = SUB164(v151._0_16_,0xc);
      v280 = SUB164(v151._0_16_,8);
      v126 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v264 = SUB161(v151._0_16_,0xf);
      v93 = SUB167(v151._0_16_,8);
      v269 = ((v74 as u64) >> 0x20) as u32;
      v70 = v74 as u32;
      v271 = ((v152 as u64) >> 0x20) as u32;
      v270 = v152 as u32;
      v274 = ((v154 as u64) >> 0x20) as u32;
      v273 = v154 as u32;
      v272 = ((v153 as u64) >> 0x20) as u32;
      v94 = v153 as u32;
      v275._8_8_ = v156;
      v275._0_8_ = v155;
      v68._0_4_ = v69;
      v68._4_4_ = v279;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v69,_RenameDeleteSetModeSetLineEndingsCommitSetGitVersionUpdateMetadataResetWorktreeSetWorktreeHeadSetWorktreeMergeBaseversionsources_,6);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v113 = v89;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      v28._4_4_ = v269;
      v28._0_4_ = v70;
      v28._8_4_ = v270;
      v28._12_4_ = v271;
      v36._4_4_ = v272;
      v36._0_4_ = v94;
      v36._8_4_ = v273;
      v36._12_4_ = v274;
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v28._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v36._0_16_;
      v102[6] = v275._0_8_;
      v102[7] = v275._8_8_;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = CONCAT44(v68._4_4_,v68 as u32);
      v102[0xb] = CONCAT17(v264,v93);
      v109 = CONCAT44(v282,v89);
      v45._8_4_ = v280;
      v45._0_8_ = CONCAT44(v279,v69);
      v45._12_4_ = v281;
      v56 = v281 >> 8;
      v89 = SUB164(v45._0_16_,9);
      v281 = CONCAT13(v280 as u8,(v279 >> 8) as [u8; 3]);
      v280 = (CONCAT44(v279,v69) >> 8) as u32;
      v279 = CONCAT13(v69 as u8,v279 as [u8; 3]);
      v283._0_3_ = (v282 >> 8) as [u8; 3];
      v79 = ((v109 as u64) >> 8) as u32;
      v282._3_1_ = v113 as u8;
      v282 = CONCAT13(v282._3_1_,v56 as [u8; 3]);
      if v263 == CONCAT17(v260,v88) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v88);
      }
      v110 = (CONCAT17(v262,v261) + v263 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v279,v69);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v281,v280);
      *(&mut v110[10] as *mut u64) = CONCAT35(v282 as [u8; 3],CONCAT41(v89,v281._3_1_));
      *(&mut v110[0xc] as *mut u64) = CONCAT35(v283 as [u8; 3],CONCAT41(v79,v282._3_1_));
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e790;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut u64) = 1;
      *(&mut v110[0x2a] as *mut u64) = 0x109553220;
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v263 += 1;
      memcpy(&mut v69,&mut v87,0x188);
      v109 = v150._0_8_;
      v269 = SUB164(v151._0_16_,4);
      v70 = SUB164(v151._0_16_,0);
      v271 = SUB164(v151._0_16_,0xc);
      v270 = SUB164(v151._0_16_,8);
      v126 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v91._0_16_ = v151._0_16_;
      v68._4_4_ = ((v74 as u64) >> 0x20) as u32;
      v68._0_4_ = v74 as u32;
      v264 = ((v152 as u64) >> 0x38) as u8;
      v93 = v152 as [u8; 7];
      v267 = ((v154 as u64) >> 0x38) as u8;
      v266 = v154 as [u8; 7];
      v265 = ((v153 as u64) >> 0x38) as u8;
      v90 = v153 as [u8; 7];
      v268._8_8_ = v156;
      v268._0_8_ = v155;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v70,0x10776b830,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v113 = v94;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      v17._4_4_ = v68._4_4_;
      v17._0_4_ = v68 as u32;
      v17._8_7_ = v93;
      v17[0xf] = v264;
      v24[7] = v265;
      v24._0_7_ = v90;
      v24._8_7_ = v266;
      v24[0xf] = v267;
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v17._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v24._0_16_;
      v102[6] = v268._0_8_;
      v102[7] = v268._8_8_;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = v91._0_8_;
      v102[0xb] = v91._8_8_;
      v109 = CONCAT44(v272,v94);
      v29._8_4_ = v270;
      v29._0_8_ = CONCAT44(v269,v70);
      v29._12_4_ = v271;
      v56 = v271 >> 8;
      v94 = SUB164(v29._0_16_,9);
      v271 = CONCAT13(v270 as u8,(v269 >> 8) as [u8; 3]);
      v270 = (CONCAT44(v269,v70) >> 8) as u32;
      v269 = CONCAT13(v70 as u8,v269 as [u8; 3]);
      v274._0_3_ = (v272 >> 8) as [u8; 3];
      v273 = ((v109 as u64) >> 8) as u32;
      v272._3_1_ = v113 as u8;
      v272 = CONCAT13(v272._3_1_,v56 as [u8; 3]);
      v109 = v284._0_8_;
      if v284._0_8_ == CONCAT44(v282,v89) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
      }
      v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v269,v70);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v271,v270);
      *(&mut v110[10] as *mut u64) = CONCAT35(v272 as [u8; 3],CONCAT41(v94,v271._3_1_));
      *(&mut v110[0xc] as *mut u64) = CONCAT35(v274 as [u8; 3],CONCAT41(v273,v272._3_1_));
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e7c0;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut u64) = 1;
      *(&mut v110[0x2a] as *mut u64) = 0x109553258;
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v284._0_8_ = v109 + 1;
      memcpy(&mut v70,&mut v69,0x188);
      if v159 & 1 == 0 {
        memcpy(&mut v69,&mut v70,0x188);
        v109 = v150._0_8_;
        v126 = v150._8_8_;
        if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
          (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
          return;
        }
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,0x10776e0e6,0xe);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
        v61 = v90;
        if v102 != core::ptr::null_mut__ {
          v2._8_8_ = v152;
          v2._0_8_ = v74;
          v4._8_8_ = v154;
          v4._0_8_ = v153;
          *v102 = 1;
          v102[1] = 1;
          *(&mut v102[2] as *mut [u8; 16]) = v2._0_16_;
          *(&mut v102[4] as *mut [u8; 16]) = v4._0_16_;
          v102[6] = v155;
          v102[7] = v156;
          v102[8] = v109;
          v102[9] = v126;
          v102[10] = v151._0_8_;
          v102[0xb] = v151._8_8_;
          v109 = CONCAT17(v265,v90);
          v18._8_7_ = v93;
          v18._0_8_ = CONCAT44(v68._4_4_,v68 as u32);
          v18[0xf] = v264;
          v90 = SUB167(v18._0_16_,9);
          v264 = v93 as u8;
          v93 = (CONCAT44(v68._4_4_,v68 as u32) >> 8) as [u8; 7];
          v68._4_4_ = CONCAT13((v68 as u32) as u8,v68._4_3_);
          v266 = ((v109 as u64) >> 8) as [u8; 7];
          v265 = v61 as u8;
          v109 = v284._0_8_;
          if v284._0_8_ == CONCAT44(v282,v89) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
          }
          v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
          *v110 = 2;
          *(&mut v110[6] as *mut u8) = 2;
          *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v68._4_4_,v68 as u32);
          *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v264,v93);
          *(&mut v110[10] as *mut u64) = CONCAT71(v90,v264);
          *(&mut v110[0xc] as *mut u64) = CONCAT71(v266,v265);
          *(&mut v110[0xe] as *mut u8) = 0xff;
          *(&mut v110[0x14] as *mut u8) = 0xff;
          *(&mut v110[0x1a] as *mut u8) = 0xff;
          *(&mut v110[0x20] as *mut *mut u64) = v102;
          *(&mut v110[0x22] as *mut u64) = 0x10952e580;
          *(&mut v110[0x24] as *mut u64) = 0;
          *(&mut v110[0x28] as *mut u64) = 1;
          *(&mut v110[0x2a] as *mut u64) = 0x109552db0;
          *(&mut v110[0x2c] as *mut u64) = 0;
          v110[0x30] = 0xffffffff;
          v110[0x35] = 0xffffffff;
          *(&mut v110[0x36] as *mut u8) = 2;
          *((v110 as i64 + 0xda) as *mut u16) = 1;
          *(&mut v110[0x37] as *mut u8) = 0;
          v284._0_8_ = v109 + 1;
          memcpy(&mut v70,&mut v69,0x188);
          if v159 == 1 {
            /* kuna: unstructured goto to label_1007b259c */ panic!("kuna: unstructured goto to label_1007b259c");
          }
          /* kuna: unstructured goto to label_1007b26d0 */ panic!("kuna: unstructured goto to label_1007b26d0");
        }
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
// label_1007b259c:
      memcpy(&mut v69,&mut v70,0x188);
      v109 = v150._0_8_;
      v126 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,0x10776e0f4,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v61 = v90;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      v3._8_8_ = v152;
      v3._0_8_ = v74;
      v5._8_8_ = v154;
      v5._0_8_ = v153;
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v3._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v5._0_16_;
      v102[6] = v155;
      v102[7] = v156;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = v151._0_8_;
      v102[0xb] = v151._8_8_;
      v109 = CONCAT17(v265,v90);
      v19._8_7_ = v93;
      v19._0_8_ = CONCAT44(v68._4_4_,v68 as u32);
      v19[0xf] = v264;
      v90 = SUB167(v19._0_16_,9);
      v264 = v93 as u8;
      v93 = (CONCAT44(v68._4_4_,v68 as u32) >> 8) as [u8; 7];
      v68._4_4_ = CONCAT13((v68 as u32) as u8,v68._4_3_);
      v266 = ((v109 as u64) >> 8) as [u8; 7];
      v265 = v61 as u8;
      v109 = v284._0_8_;
      if v284._0_8_ == CONCAT44(v282,v89) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
      }
      v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v68._4_4_,v68 as u32);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v264,v93);
      *(&mut v110[10] as *mut u64) = CONCAT71(v90,v264);
      *(&mut v110[0xc] as *mut u64) = CONCAT71(v266,v265);
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e5b0;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut u64) = 1;
      *(&mut v110[0x2a] as *mut u64) = 0x109552db0;
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v284._0_8_ = v109 + 1;
      memcpy(&mut v70,&mut v69,0x188);
// label_1007b26d0:
      __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9separator(&mut v69,&mut v70);
      v109 = v150._0_8_;
      v68._4_4_ = SUB164(v151._0_16_,4);
      v68._0_4_ = SUB164(v151._0_16_,0);
      v264 = SUB161(v151._0_16_,0xf);
      v93 = SUB167(v151._0_16_,8);
      v126 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v22._0_16_ = v151._0_16_;
      v311._8_8_ = v154;
      v311._0_8_ = v153;
      v91._8_8_ = v152;
      v91._0_8_ = v74;
      v312._8_8_ = v156;
      v312._0_8_ = v155;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,_View_DetailsCopy_ContentCopy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v61 = v90;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v91._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v311._0_16_;
      v102[6] = v312._0_8_;
      v102[7] = v312._8_8_;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = v22._0_8_;
      v102[0xb] = v22._8_8_;
      v109 = CONCAT17(v265,v90);
      v20._8_7_ = v93;
      v20._0_8_ = CONCAT44(v68._4_4_,v68 as u32);
      v20[0xf] = v264;
      v90 = SUB167(v20._0_16_,9);
      v264 = v93 as u8;
      v93 = (CONCAT44(v68._4_4_,v68 as u32) >> 8) as [u8; 7];
      v68._4_4_ = CONCAT13((v68 as u32) as u8,v68._4_3_);
      v266 = ((v109 as u64) >> 8) as [u8; 7];
      v265 = v61 as u8;
      v109 = v284._0_8_;
      if v284._0_8_ == CONCAT44(v282,v89) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
      }
      v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v68._4_4_,v68 as u32);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v264,v93);
      *(&mut v110[10] as *mut u64) = CONCAT71(v90,v264);
      *(&mut v110[0xc] as *mut u64) = CONCAT71(v266,v265);
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e7f0;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut u64) = 1;
      *(&mut v110[0x2a] as *mut u64) = 0x109553290;
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v284._0_8_ = v109 + 1;
      memcpy(&mut v68,&mut v69,0x188);
      v50._0_16_ = __RNvXs1c_NtCs8IpwkmZUuEM_11thread_view6actionNtB6_17CopyThreadContentNtNtCsknDSj2gI8Pz_4gpui6action6Action11boxed_clone(1);
      v109 = v150._0_8_;
      v279 = SUB164(v151._0_16_,4);
      v69 = SUB164(v151._0_16_,0);
      v281 = SUB164(v151._0_16_,0xc);
      v280 = SUB164(v151._0_16_,8);
      v126 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v22._0_16_ = v151._0_16_;
      v311._8_8_ = v154;
      v311._0_8_ = v153;
      v91._8_8_ = v152;
      v91._0_8_ = v74;
      v312._8_8_ = v156;
      v312._0_8_ = v155;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v69,_Copy_ContentCopy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v113 = v89;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v91._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v311._0_16_;
      v102[6] = v312._0_8_;
      v102[7] = v312._8_8_;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = v22._0_8_;
      v102[0xb] = v22._8_8_;
      v109 = CONCAT44(v282,v89);
      v46._8_4_ = v280;
      v46._0_8_ = CONCAT44(v279,v69);
      v46._12_4_ = v281;
      v56 = v281 >> 8;
      v89 = SUB164(v46._0_16_,9);
      v281 = CONCAT13(v280 as u8,(v279 >> 8) as [u8; 3]);
      v280 = (CONCAT44(v279,v69) >> 8) as u32;
      v279 = CONCAT13(v69 as u8,v279 as [u8; 3]);
      v283._0_3_ = (v282 >> 8) as [u8; 3];
      v79 = ((v109 as u64) >> 8) as u32;
      v282._3_1_ = v113 as u8;
      v282 = CONCAT13(v282._3_1_,v56 as [u8; 3]);
      v109 = v268._0_8_;
      if v268._0_8_ == CONCAT17(v265,v90) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v90);
      }
      v110 = (CONCAT17(v267,v266) + v109 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v279,v69);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v281,v280);
      *(&mut v110[10] as *mut u64) = CONCAT35(v282 as [u8; 3],CONCAT41(v89,v281._3_1_));
      *(&mut v110[0xc] as *mut u64) = CONCAT35(v283 as [u8; 3],CONCAT41(v79,v282._3_1_));
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e820;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut i64) = SUB168(v50._0_16_,0);
      *(&mut v110[0x2a] as *mut i64) = SUB168(v50._0_16_,8);
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v268._0_8_ = v109 + 1;
      memcpy(&mut v69,&mut v68,0x188);
      v50._0_16_ = __RNvXs1j_NtCs8IpwkmZUuEM_11thread_view6actionNtB6_16CopyThreadAsJsonNtNtCsknDSj2gI8Pz_4gpui6action6Action11boxed_clone(1);
      v109 = v150._0_8_;
      v68._4_4_ = SUB164(v151._0_16_,4);
      v68._0_4_ = SUB164(v151._0_16_,0);
      v264 = SUB161(v151._0_16_,0xf);
      v93 = SUB167(v151._0_16_,8);
      v126 = v150._8_8_;
      if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
      v22._0_16_ = v151._0_16_;
      v311._8_8_ = v154;
      v311._0_8_ = v153;
      v91._8_8_ = v152;
      v91._0_8_ = v74;
      v312._8_8_ = v156;
      v312._0_8_ = v155;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,_Copy_as_JSONDelete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u64;
      v61 = v90;
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
      }
      *v102 = 1;
      v102[1] = 1;
      *(&mut v102[2] as *mut [u8; 16]) = v91._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v311._0_16_;
      v102[6] = v312._0_8_;
      v102[7] = v312._8_8_;
      v102[8] = v109;
      v102[9] = v126;
      v102[10] = v22._0_8_;
      v102[0xb] = v22._8_8_;
      v109 = CONCAT17(v265,v90);
      v21._8_7_ = v93;
      v21._0_8_ = CONCAT44(v68._4_4_,v68 as u32);
      v21[0xf] = v264;
      v90 = SUB167(v21._0_16_,9);
      v264 = v93 as u8;
      v93 = (CONCAT44(v68._4_4_,v68 as u32) >> 8) as [u8; 7];
      v68._4_4_ = CONCAT13((v68 as u32) as u8,v68._4_3_);
      v266 = ((v109 as u64) >> 8) as [u8; 7];
      v265 = v61 as u8;
      v109 = v284._0_8_;
      if v284._0_8_ == CONCAT44(v282,v89) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
      }
      v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
      *v110 = 2;
      *(&mut v110[6] as *mut u8) = 2;
      *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v68._4_4_,v68 as u32);
      *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v264,v93);
      *(&mut v110[10] as *mut u64) = CONCAT71(v90,v264);
      *(&mut v110[0xc] as *mut u64) = CONCAT71(v266,v265);
      *(&mut v110[0xe] as *mut u8) = 0xff;
      *(&mut v110[0x14] as *mut u8) = 0xff;
      *(&mut v110[0x1a] as *mut u8) = 0xff;
      *(&mut v110[0x20] as *mut *mut u64) = v102;
      *(&mut v110[0x22] as *mut u64) = 0x10952e850;
      *(&mut v110[0x24] as *mut u64) = 0;
      *(&mut v110[0x28] as *mut i64) = SUB168(v50._0_16_,0);
      *(&mut v110[0x2a] as *mut i64) = SUB168(v50._0_16_,8);
      *(&mut v110[0x2c] as *mut u64) = 0;
      v110[0x30] = 0xffffffff;
      v110[0x35] = 0xffffffff;
      *(&mut v110[0x36] as *mut u8) = 2;
      *((v110 as i64 + 0xda) as *mut u16) = 1;
      *(&mut v110[0x37] as *mut u8) = 0;
      v284._0_8_ = v109 + 1;
      memcpy(&mut v68,&mut v69,0x188);
      __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9separator(&mut v69,&mut v68);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v75,&mut v77);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
      if v102 != core::ptr::null_mut__ {
        v6._8_8_ = v154;
        v6._0_8_ = v153;
        *v102 = v74;
        v102[1] = v152;
        *(&mut v102[2] as *mut [u8; 16]) = v6._0_16_;
        v7._8_8_ = v156;
        v7._0_8_ = v155;
        *(&mut v102[4] as *mut [u8; 16]) = v7._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v105 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
        if v105 != core::ptr::null_mut__ {
          *v105 = 1;
          v105[1] = v102 as u64;
          v105[2] = 1;
          v10._8_8_ = v211;
          v10._0_8_ = v75;
          *(&mut v105[3] as *mut [u8; 16]) = v10._0_16_;
          *(&mut v105[5] as *mut [u8; 16]) = v212._0_16_;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v103 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
          if v103 != core::ptr::null_mut__ {
            v121._8_8_ = 1;
            v121._0_8_ = 1;
            *v103 = v121._0_16_;
            v109 = v284._0_8_;
            if v284._0_8_ == CONCAT44(v282,v89) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
            }
            v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
            *v110 = 0xb;
            *(&mut v110[6] as *mut u8) = 2;
            *(&mut v110[8] as *mut *mut u64) = v105;
            *(&mut v110[10] as *mut u64) = 0x1095345b0;
            *(&mut v110[0xc] as *mut *mut [u8; 16]) = v103;
            *(&mut v110[0xe] as *mut u64) = 0x1095345e0;
            *(&mut v110[0x10] as *mut u8) = 0;
            v284._0_8_ = v109 + 1;
            memcpy(&mut v68,&mut v69,0x188);
            __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9separator(&mut v69,&mut v68);
            v60 = v158;
            v113 = v158 as u32;
            v109 = 9;
            if v113 == 0 {
              v109 = 7;
            }
            v126 = 0x10776e107;
            if v113 == 0 {
              v126 = 0x10776e100;
            }
            v58 = v150._0_8_;
            v68._4_4_ = SUB164(v151._0_16_,4);
            v68._0_4_ = SUB164(v151._0_16_,0);
            v264 = SUB161(v151._0_16_,0xf);
            v93 = SUB167(v151._0_16_,8);
            v128 = v150._8_8_;
            if (v150._8_8_ != -1 && (v98 = *((v150._8_8_ + 8) as *mut i64), *((v150._8_8_ + 8) as *mut i64) = v98 + 1, v98 < 0)) {
              (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
              return;
            }
            v186 = v151._0_8_;
            v187 = v151._8_8_;
            v311._8_8_ = v154;
            v311._0_8_ = v153;
            v91._8_8_ = v152;
            v91._0_8_ = v74;
            v312._8_8_ = v156;
            v312._0_8_ = v155;
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,v126,v109);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
            if v102 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1007b437c */ panic!("kuna: unstructured goto to label_1007b437c");
            }
            *v102 = 1;
            v102[1] = 1;
            v102[2] = v58;
            v102[3] = v128;
            v102[4] = v186;
            v102[5] = v187;
            *(&mut v102[6] as *mut [u8; 16]) = v91._0_16_;
            *(&mut v102[8] as *mut [u8; 16]) = v311._0_16_;
            v102[10] = v312._0_8_;
            v102[0xb] = v312._8_8_;
            *(&mut v102[0xc] as *mut u8) = v60;
            v22._8_7_ = v93;
            v22._0_8_ = CONCAT44(v68._4_4_,v68 as u32);
            v22[0xf] = v264;
            v266 = (CONCAT17(v265,v90) >> 8) as [u8; 7];
            v265 = v90 as u8;
            v90 = SUB167(v22._0_16_,9);
            v264 = v93 as u8;
            v93 = (CONCAT44(v68._4_4_,v68 as u32) >> 8) as [u8; 7];
            v68._4_4_ = CONCAT13((v68 as u32) as u8,v68._4_3_);
            v109 = v284._0_8_;
            if v284._0_8_ == CONCAT44(v282,v89) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
            }
            v110 = (CONCAT44(v283,v79) + v109 * 0xe0) as *mut u32;
            *v110 = 2;
            *(&mut v110[6] as *mut u8) = 2;
            *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v68._4_4_,v68 as u32);
            *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v264,v93);
            *(&mut v110[10] as *mut u64) = CONCAT71(v90,v264);
            *(&mut v110[0xc] as *mut u64) = CONCAT71(v266,v265);
            *(&mut v110[0xe] as *mut u8) = 0xff;
            *(&mut v110[0x14] as *mut u8) = 0xff;
            *(&mut v110[0x1a] as *mut u8) = 0xff;
            *(&mut v110[0x20] as *mut *mut u64) = v102;
            *(&mut v110[0x22] as *mut u64) = 0x10952e8b0;
            *(&mut v110[0x24] as *mut u64) = 0;
            *(&mut v110[0x28] as *mut u64) = (v113 ^ 1) as u64;
            *(&mut v110[0x2a] as *mut u64) = 0x109552fa0;
            *(&mut v110[0x2c] as *mut u64) = 0;
            v110[0x30] = 0xffffffff;
            v110[0x35] = 0xffffffff;
            *(&mut v110[0x36] as *mut u8) = 2;
            *((v110 as i64 + 0xda) as *mut u16) = 1;
            *(&mut v110[0x37] as *mut u8) = 0;
            v284._0_8_ = v109 + 1;
            memcpy(&mut v68,&mut v69,0x188);
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v91,_Delete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_,0xe);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v103 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
            if v103 != core::ptr::null_mut__ {
              *(*v103 as *mut u64) = 1;
              *(&mut (*v103)[8] as *mut u64) = 1;
              v307 = 2;
              v284._0_16_ = v91._0_16_;
              v285[8] = 0xff;
              v285._0_8_ = v311._0_8_;
              v287 = 0xff;
              v309 = 0;
              v69 = 2;
              v306 = 0xffffffff;
              v302 = 0xffffffff;
              v92 = v103;
              v295 = 0x10952eef8;
              v296 = 0;
              v298 = 0;
              v79 = CONCAT31(v79._1_3_,2);
              v291 = 0xff;
              v300 = 0;
              v310 &= 0xffffff00;
              v81 = SUB168(v150._0_16_,8);
              v190 = SUB168(v150._0_16_,0);
              v191 = v151._0_8_;
              v192 = v151._8_8_;
              v80._8_8_ = v154;
              v80._0_8_ = v153;
              v22._8_8_ = v152;
              v22._0_8_ = v74;
              v189 = v156;
              v188 = v155;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v108 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
              if v108 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1007b434c */ panic!("kuna: unstructured goto to label_1007b434c");
              }
              v122._8_8_ = 1;
              v122._0_8_ = 1;
              v8._8_8_ = v81;
              v8._0_8_ = v190;
              v125 = v125 / SUB164(v40._0_16_,0);
              v108[2] = v80._0_16_;
              *(v108[3] as *mut i64) = v188;
              *(&mut v108[3][8] as *mut u64) = v189;
              v9._8_8_ = v192;
              v9._0_8_ = v191;
              v108[4] = v8._0_16_;
              v108[5] = v9._0_16_;
              *v108 = v122._0_16_;
              v108[1] = v22._0_16_;
              v98 = *(*v103 as *mut i64) + -1;
              *(*v103 as *mut i64) = v98;
              if v98 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v92);
              }
              v295 = 0x10952f0a8;
              v325 = v298;
              v326 = v299;
              v327 = v300;
              v328 = v301;
              v329 = CONCAT44(v303,v302);
              v331 = CONCAT44(v306,v305);
              v332 = CONCAT44(v310,CONCAT22(v309,CONCAT11(v308,v307)));
              v330 = v304;
              v320 = CONCAT71(v292,v291);
              v319 = v290;
              v321 = v293;
              v322 = v294;
              v312._0_16_ = v284._0_16_;
              v313 = v285._0_8_;
              v314 = v285._8_8_;
              v317 = CONCAT71(v288,v287);
              v315 = v286._0_8_;
              v316 = v286._8_8_;
              v318 = v289;
              v91._4_4_ = v279;
              v91._0_4_ = v69;
              v91._12_4_ = v281;
              v91._8_4_ = v280;
              v311._4_4_ = v282;
              v311._0_4_ = v89;
              v311._12_4_ = v283;
              v311._8_4_ = v79;
              v324._8_8_ = v297;
              v324._0_8_ = v296;
              v323._8_8_ = 0x10952f0a8;
              v323._0_8_ = v108 as u64;
              v92 = v108;
              if v125 <= 50.0 {
// label_1007b2fa4:
                v203 = v325;
                v204 = v326;
                v205 = v327;
                v206 = v328;
                v207 = v329;
                v208 = v330;
                v209 = v331;
                v210 = v332;
                v195 = v319;
                v196 = v320;
                v197 = v321;
                v198 = v322;
                v199 = v323._0_8_;
                v200 = v323._8_8_;
                v201 = v324._0_8_;
                v202 = v324._8_8_;
                v188 = v312._0_8_;
                v189 = v312._8_8_;
                v190 = v313;
                v81 = v314;
                v191 = v315;
                v192 = v316;
                v193 = v317;
                v194 = v318;
                v22._0_16_ = v91._0_16_;
                v80._0_16_ = v311._0_16_;
                v109 = v268._0_8_;
                if v268._0_8_ == CONCAT17(v265,v90) {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v90);
                }
                v102 = (CONCAT17(v267,v266) + v109 * 0xe0) as *mut u64;
                v102[0x14] = v203;
                v102[0x15] = v204;
                v102[0x16] = v205;
                v102[0x17] = v206;
                v102[0x18] = v207;
                v102[0x19] = v208;
                v102[0x1a] = v209;
                v102[0x1b] = v210;
                v102[0xc] = v195;
                v102[0xd] = v196;
                v102[0xe] = v197;
                v102[0xf] = v198;
                v102[0x10] = v199;
                v102[0x11] = v200;
                v102[0x12] = v201;
                v102[0x13] = v202;
                v102[4] = v188;
                v102[5] = v189;
                v102[6] = v190;
                v102[7] = v81;
                v102[8] = v191;
                v102[9] = v192;
                v102[10] = v193;
                v102[0xb] = v194;
                *v102 = v22._0_8_;
                v102[1] = v22._8_8_;
                v102[2] = v80._0_8_;
                v102[3] = v80._8_8_;
                v268._0_8_ = v109 + 1;
                memcpy(&mut v69,&mut v68,0x188);
                if (v59 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v82), v160 != 0xffffffffffffffff as *mut u8)) {
                  v98 = *(&mut v160[8] as *mut i64);
                  *(&mut v160[8] as *mut i64) = v98 + -1;
                  LORelease();
                  if v98 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v160,0x50,8);
                  }
                }
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v77);
                if v78 != -1 {
                  v98 = *((v78 + 8) as *mut i64);
                  *((v78 + 8) as *mut i64) = v98 + -1;
                  LORelease();
                  if v98 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,0x50,8);
                  }
                }
                if v144 != -1 {
                  v98 = *((v144 + 8) as *mut i64);
                  *((v144 + 8) as *mut i64) = v98 + -1;
                  LORelease();
                  if v98 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v144,0x50,8);
                  }
                }
                if *(&mut v57[0x52] as *mut i64) != 0 { // branch-flip
                  v217 = *((*(&mut v57[0x50] as *mut i64) + *(&mut v57[0x52] as *mut i64) * 8 + -8) as *mut u64);
                }
                else {
                  v217 = 0;
                }
                v1._0_16_ = v147._0_16_;
                v216 = SUB164(dat_10776b7d0,0xc);
                v67 = SUB164(dat_10776b7d0,8);
                v215 = SUB164(dat_10776b7d0,4);
                v214 = SUB164(dat_10776b7d0,0);
                v66 = 5;
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v57,&mut v66);
                __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuECs8hsSsqM5tuH_9delta_app(a0,&mut v57[10],v71,&mut v69);
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v57);
                return;
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v103 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
              if v103 != core::ptr::null_mut__ {
                v123._8_8_ = 1;
                v123._0_8_ = 1;
                *v103 = v123._0_16_;
                if v311[8] != 0x2 {
                  v98 = *(v91._8_8_ as *mut i64);
                  *(v91._8_8_ as *mut i64) = v98 + -1;
                  if v98 + -1 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(v91 as u64 | 8);
                  }
                }
                v91._8_8_ = v103 as u64;
                v311[8] = 1;
                v311._0_8_ = 0x10952ee68;
                /* kuna: unstructured goto to label_1007b2fa4 */ panic!("kuna: unstructured goto to label_1007b2fa4");
              }
            }
          }
          /* kuna: unstructured goto to label_1007b4358 */ panic!("kuna: unstructured goto to label_1007b4358");
        }
        /* kuna: unstructured goto to label_1007b4370 */ panic!("kuna: unstructured goto to label_1007b4370");
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
    (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
    return;
  }
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v66,a1);
  if v66 != 0 { // branch-flip
    v270 = v214;
    v269 = v213;
    v271 = v215;
    v274 = ((v217 as u64) >> 0x20) as u32;
    v273 = v217 as u32;
    v272 = v216;
    v94 = v67;
    v70 = v66;
    v40._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v57[10],v66,v213);
    v116 = SUB168(v40._0_16_,0);
    if (v116 != 0 && ((**((SUB168(v40._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v66), CONCAT44(v215,v214) == -0xdc84cfd98528786 && CONCAT44(v213,v66) == 0x1ad5ee85971bff61)) {
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCsd3o7nXBhynO_6thread8ThreadIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2b_5slice4iter4IterNtNtCs8hsSsqM5tuH_9delta_app11thread_list6NavRowENCNvMsc_B3x_NtB3x_10ThreadList20navigable_thread_ids0EE9from_iterB3z_(&mut v66,*((v116 + 0x4f8) as *mut i64),*((v116 + 0x4f8) as *mut i64) + *((v116 + 0x500) as *mut i64) * 0xe0);
      v56 = v215;
      v113 = v214;
      v111 = CONCAT44(v216,v67);
      v103 = CONCAT44(v215,v214) as *mut [u8; 16];
      v109 = CONCAT44(v213,v66);
      v108 = v103;
      if v111 != 0 {
        v117 = 0;
        v119 = v103;
        loop {
          v108 = &mut (*v103)[v117] as *mut [u8; 16];
          v279 = ((*(*v108 as *mut u64) as u64) >> 0x20) as u32;
          v69 = *(*v108 as *mut u64) as u32;
          v281 = ((*(&mut (*v108)[8] as *mut u64) as u64) >> 0x20) as u32;
          v280 = *(&mut (*v108)[8] as *mut u64) as u32;
          v282 = ((*(v108[1] as *mut u64) as u64) >> 0x20) as u32;
          v89 = *(v108[1] as *mut u64) as u32;
          v283 = ((*(&mut v108[1][8] as *mut u64) as u64) >> 0x20) as u32;
          v79 = *(&mut v108[1][8] as *mut u64) as u32;
          v284._0_16_ = v108[2];
          v213 = v56;
          v66 = v113;
          v215 = ((v119 as u64) >> 0x20) as u32;
          v214 = v119 as u32;
          v40._0_16_ = *v108;
          v218._0_16_ = v108[1];
          v1._0_16_ = v108[2];
          v217 = SUB168(v40._0_16_,8);
          v216 = SUB164(v40._0_16_,4);
          v67 = SUB164(v40._0_16_,0);
          v108 = v119;
          if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE12contains_keyBO_ECs8hsSsqM5tuH_9delta_app(v116 + 0x3b0,&mut v67) != 0 {
            v40._4_4_ = v279;
            v40._0_4_ = v69;
            v40._8_4_ = v280;
            v40._12_4_ = v281;
            *(v119[1] as *mut u64) = CONCAT44(v282,v89);
            *(&mut v119[1][8] as *mut u64) = CONCAT44(v283,v79);
            *(v119[2] as *mut u64) = v284._0_8_;
            *(&mut v119[2][8] as *mut u64) = v284._8_8_;
            v108 = &mut v119[3];
            *v119 = v40._0_16_;
          }
          v117 += 0x30;
          v119 = v108;
          if !(v111 * 0x30 - v117 != 0) {
            break;
          }
        }
      }
      v111 = (((v108 as i64 - v103 as i64) as u64) >> 4) * -0x5555555555555555;
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v70);
      v116 = CONCAT44(v271,v270);
      if v116 != -1 {
        v117 = *((v116 + 8) as *mut i64);
        *((v116 + 8) as *mut i64) = v117 + -1;
        LORelease();
        if v117 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,0x50,8);
        }
      }
      v126 = *(*a1 as *mut u64);
      v213 = ((*(a1[1] as *mut u64) as u64) >> 0x20) as u32;
      v66 = *(a1[1] as *mut u64) as u32;
      v215 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 0x20) as u32;
      v214 = *(&mut a1[1][8] as *mut u64) as u32;
      v116 = *((*a1 as i64 + 8) as *mut i64);
      /* kuna: unstructured goto to label_1007b18f0 */ panic!("kuna: unstructured goto to label_1007b18f0");
    }
// label_1007b43d4:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776be88,0x22,0x10952dc68);
  }
  else {
    v111 = 0;
    v109 = 0;
    v103 = 0x8 as *mut [u8; 16];
    v126 = *(*a1 as *mut u64);
    v213 = ((*(a1[1] as *mut u64) as u64) >> 0x20) as u32;
    v66 = *(a1[1] as *mut u64) as u32;
    v215 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 0x20) as u32;
    v214 = *(&mut a1[1][8] as *mut u64) as u32;
    v116 = *((*a1 as i64 + 8) as *mut i64);
// label_1007b18f0:
    if v116 != -1 {
      v117 = *((v116 + 8) as *mut i64);
      *((v116 + 8) as *mut i64) = v117 + 1;
      if v117 < 0 {
        (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
        return;
      }
    }
    v11._4_4_ = v213;
    v11._0_4_ = v66;
    v11._8_4_ = v214;
    v11._12_4_ = v215;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v75,a2);
    *(&mut v57[0x15a] as *mut i64) = *(&mut v57[0x15a] as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuECs8hsSsqM5tuH_9delta_app(&mut v72,&mut v57[10]);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v76,&mut v72);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v78,&mut v72);
    v77 = v57;
    v22._8_8_ = v103 as u64;
    v22._0_8_ = v109;
    v80._8_8_ = v75;
    v80._0_8_ = v111;
    v188 = v211;
    v190 = SUB168(v212._0_16_,8);
    v189 = SUB168(v212._0_16_,0);
    v81 = v126;
    v193 = SUB168(v11._0_16_,8);
    v192 = SUB168(v11._0_16_,0);
    v191 = v116;
    __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9new_inner(&mut v66,v98,&mut v77);
    v100 = v77;
    v219 = v98;
    v220 = &mut v77 as *mut *mut u32;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v79,&mut v80[8]);
    v40._0_16_ = v80._0_16_;
    if v80._0_8_ == 0 {
      v101 = 0x8 as *mut ();
// label_1007b1a20:
      v279 = SUB164(v40._0_16_,4);
      v69 = SUB164(v40._0_16_,0);
      v281 = ((v101 as u64) >> 0x20) as u32;
      v280 = v101 as u32;
      v89 = v69;
      v282 = v279;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
      if v102 == core::ptr::null_mut__ {
// label_1007b4370:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
// label_1007b437c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68);
        /* kuna: unstructured goto to label_1007b4388 */ panic!("kuna: unstructured goto to label_1007b4388");
      }
      v50._4_4_ = v282;
      v50._0_4_ = v89;
      v50._8_4_ = v79;
      v50._12_4_ = v283;
      *v102 = CONCAT44(v279,v69);
      v102[1] = CONCAT44(v281,v280);
      *(&mut v102[2] as *mut [u8; 16]) = v50._0_16_;
      *(&mut v102[4] as *mut [u8; 16]) = v284._0_16_;
      v102[6] = v285._0_8_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v103 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
      if v103 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007b4358 */ panic!("kuna: unstructured goto to label_1007b4358");
      }
      v120._8_8_ = 1;
      v120._0_8_ = 1;
      *v103 = v120._0_16_;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v69,&mut v81);
      if v69 != 0 { // branch-flip
        v51._8_4_ = v79;
        v51._0_8_ = CONCAT44(v282,v89);
        v51._12_4_ = v283;
        v267 = ((v283 as u32) >> 0x18) as u8;
        v266 = SUB167(v51._0_16_,8);
        v265 = (v282 >> 0x18) as u8;
        v90 = CONCAT44(v282,v89) as [u8; 7];
        v68._0_4_ = v69;
        v68._4_4_ = v279;
        v264 = (v281 >> 0x18) as u8;
        v93 = CONCAT44(v281,v280) as [u8; 7];
        v114 = v22._8_8_ as *mut u32;
        v109 = v80._0_8_;
        v40._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v100[10]);
        if (SUB168(v40._0_16_,0) == 0 || ((**((SUB168(v40._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v69), CONCAT44(v281,v280) != -0xdc84cfd98528786 || CONCAT44(v279,v69) != 0x1ad5ee85971bff61)) {
          /* kuna: unstructured goto to label_1007b43d4 */ panic!("kuna: unstructured goto to label_1007b43d4");
        }
        __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtBc_5slice4iter4IterNtCsd3o7nXBhynO_6thread8ThreadIdEENtNtNtBa_6traits8iterator8Iterator9partitionINtNtCshxvaOLs88l5_5alloc3vec3VecB1n_ENCNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB3n_10ThreadList19partition_by_unread0EB3p_(&mut v69,v114,&mut (v114 as u64)[v109 * 0xc] as *mut u32,SUB168(v40._0_16_,0),v100);
        v269 = v279;
        v70 = v69;
        v271 = v281;
        v270 = v280;
        v274 = v283;
        v273 = v79;
        v272 = v282;
        v94 = v89;
        v275._0_16_ = v284._0_16_;
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v68);
        v116 = CONCAT17(v264,v93);
        if v116 != -1 {
          v111 = *((v116 + 8) as *mut i64);
          *((v116 + 8) as *mut i64) = v111 + -1;
          LORelease();
          if v111 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,0x50,8);
          }
        }
        v116 = CONCAT44(v269,v70);
        if v116 == -1 {
          /* kuna: unstructured goto to label_1007b3550 */ panic!("kuna: unstructured goto to label_1007b3550");
        }
        v109 = CONCAT44(v271,v270);
        v131 = CONCAT44(v272,v94);
        v130 = CONCAT44(v274,v273);
        v115 = v275._0_8_ as *mut u32;
        v132 = v275._8_8_;
        v40._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v100[10],v80._8_4_,v80._12_4_);
        v117 = SUB168(v40._0_16_,8);
        v111 = SUB168(v40._0_16_,0);
      }
      else {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v69);
        v109 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10776c4fd,0xf,&mut v69);
        v271 = ((v109 as u64) >> 0x20) as u32;
        v270 = v109 as u32;
        v269 = 0xffffffff;
        v70 = 0xffffffff;
// label_1007b3550:
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v70 as u64 | 8);
        v116 = 0;
        v130 = 0;
        v109 = 8;
        v115 = 0x8 as *mut u32;
        v131 = 0;
        v132 = 0;
        v40._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v100[10],v80._8_4_,v80._12_4_);
        v117 = SUB168(v40._0_16_,8);
        v111 = SUB168(v40._0_16_,0);
      }
      v114 = v115;
      if v111 != 0 {
        (**((v117 + 0x18) as *mut *mut *const ()))(&mut v69);
        if CONCAT44(v281,v280) == 0xc9d60661509f9b0 && CONCAT44(v279,v69) == -0x7d03343d044ebdfb {
          __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtBc_5slice4iter4IterNtCsd3o7nXBhynO_6thread8ThreadIdEENtNtNtBa_6traits8iterator8Iterator9partitionINtNtCshxvaOLs88l5_5alloc3vec3VecB1n_ENCNCNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB3p_10ThreadList35build_selected_threads_context_menu0s_0EB3r_(&mut v69,v22._8_8_,v22._8_8_ + v80._0_8_ * 0x30,v111);
          v111 = CONCAT44(v279,v69);
          v126 = CONCAT44(v281,v280);
          v117 = CONCAT44(v282,v89);
          v55 = CONCAT44(v283,v79);
          v128 = v284._0_8_;
          v64 = v284._8_8_;
          v58 = v80._0_8_;
          if v80._0_8_ != 0 { // branch-flip
            v127 = v22._8_8_;
            v114 = (v80._0_8_ * 0x30) as *mut u32;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v129 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v114,8) as *mut ();
            if v129 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1007b43f8 */ panic!("kuna: unstructured goto to label_1007b43f8");
            }
            memcpy(v129,v127 as *mut (),v114 as u64);
            v118 = v80._0_8_;
            if v80._0_8_ != 1 {
              /* kuna: unstructured goto to label_1007b36c4 */ panic!("kuna: unstructured goto to label_1007b36c4");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v104 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut u8;
            if v104 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v104[0x10] = b'd';
            *(v104 as *mut [u8; 16]) = s_10776f3cc._230_16_;
            v118 = 0x11;
            v82 = 0x11;
            v160 = v104;
            v161 = 0x11;
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v70,v104,0x11);
// label_1007b3714:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v118,1);
          }
          else {
            v118 = 0;
            v129 = 0x8 as *mut ();
// label_1007b36c4:
            v269 = ((v118 as u64) >> 0x20) as u32;
            v70 = v118 as u32;
            v279 = ((&mut v70 as u64) >> 0x20) as u32;
            v69 = &mut v70 as u32;
            v281 = 1;
            v280 = 0x6d3c274;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v82,0x10935919d,&mut v69);
            v104 = v160;
            v118 = v82;
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v70,v160,v161);
            if v118 != 0 {
              /* kuna: unstructured goto to label_1007b3714 */ panic!("kuna: unstructured goto to label_1007b3714");
            }
          }
          v89 = v271;
          v281 = v270;
          v280 = v269;
          v279 = v70;
          v79 = v272;
          v282 = v94;
          v127 = v218._0_8_;
          if v218._0_8_ == CONCAT44(v216,v67) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v67);
          }
          v110 = (v217 + v127 * 0xe0) as *mut u32;
          *v110 = 7;
          *(&mut v110[1] as *mut u64) = CONCAT44(v279,v69);
          *(&mut v110[3] as *mut u64) = CONCAT44(v281,v280);
          *(&mut v110[4] as *mut u64) = CONCAT44(v89,v281);
          *(&mut v110[6] as *mut u64) = CONCAT44(v79,v282);
          v218._0_8_ = v127 + 1;
          memcpy(v83,&mut v66,0x188);
          if v64 != 0 { // branch-flip
            v118 = v191;
            v279 = ((v192 as u64) >> 0x20) as u32;
            v69 = v192 as u32;
            v281 = ((v193 as u64) >> 0x20) as u32;
            v280 = v193 as u32;
            if (v191 != -1 && (v97 = *((v191 + 8) as *mut i64), *((v191 + 8) as *mut i64) = v97 + 1, v97 < 0)) {
              (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
              return;
            }
            v271 = v281;
            v270 = v280;
            v127 = v81;
            v70 = v69;
            v269 = v279;
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v69,0x10776e100,7);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v105 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
            if v105 != core::ptr::null_mut__ {
              *v105 = 1;
              v105[1] = 1;
              v105[2] = v55;
              v105[3] = v128;
              v105[4] = v64;
              v105[5] = v127;
              v105[6] = v118;
              v105[7] = CONCAT44(v269,v70);
              v105[8] = CONCAT44(v271,v270);
              v49._8_4_ = v280;
              v49._0_8_ = CONCAT44(v279,v69);
              v49._12_4_ = v281;
              v283._0_3_ = (v282 >> 8) as [u8; 3];
              v79 = (CONCAT44(v282,v89) >> 8) as u32;
              v282._0_3_ = (v281 >> 8) as [u8; 3];
              v282 = CONCAT13(v89 as u8,v282 as [u8; 3]);
              v89 = SUB164(v49._0_16_,9);
              v281 = CONCAT13(v280 as u8,(v279 >> 8) as [u8; 3]);
              v280 = (CONCAT44(v279,v69) >> 8) as u32;
              v279 = CONCAT13(v69 as u8,v279 as [u8; 3]);
              if v222 == v85 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v85);
              }
              v110 = (v221 + v222 * 0xe0) as *mut u32;
              *v110 = 2;
              *(&mut v110[6] as *mut u8) = 2;
              *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v279,v69);
              *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v281,v280);
              *(&mut v110[10] as *mut u64) = CONCAT35(v282 as [u8; 3],CONCAT41(v89,v281._3_1_));
              *(&mut v110[0xc] as *mut u64) = CONCAT35(v283 as [u8; 3],CONCAT41(v79,v282._3_1_));
              *(&mut v110[0xe] as *mut u8) = 0xff;
              *(&mut v110[0x14] as *mut u8) = 0xff;
              *(&mut v110[0x1a] as *mut u8) = 0xff;
              *(&mut v110[0x20] as *mut *mut u64) = v105;
              *(&mut v110[0x22] as *mut u64) = 0x10952e5e0;
              *(&mut v110[0x24] as *mut u64) = 0;
              *(&mut v110[0x28] as *mut u64) = 0;
              *(&mut v110[0x2c] as *mut u64) = 0;
              v110[0x30] = 0xffffffff;
              v110[0x35] = 0xffffffff;
              *(&mut v110[0x36] as *mut u8) = 2;
              *((v110 as i64 + 0xda) as *mut u16) = 1;
              *(&mut v110[0x37] as *mut u8) = 0;
              v222 += 1;
              memcpy(&mut v69,v83,0x188);
              /* kuna: unstructured goto to label_1007b3908 */ panic!("kuna: unstructured goto to label_1007b3908");
            }
          }
          else {
            memcpy(&mut v69,&mut v66,0x188);
            if v55 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128,v55 * 0x30,8);
            }
// label_1007b3908:
            v55 = v191;
            if v117 != 0 { // branch-flip
              v269 = ((v192 as u64) >> 0x20) as u32;
              v70 = v192 as u32;
              v271 = ((v193 as u64) >> 0x20) as u32;
              v270 = v193 as u32;
              if (v191 != -1 && (v118 = *((v191 + 8) as *mut i64), *((v191 + 8) as *mut i64) = v118 + 1, v118 < 0)) {
                (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
                return;
              }
              v32._8_4_ = v270;
              v32._0_8_ = v192;
              v32._12_4_ = v271;
              v264 = ((v193 as u64) >> 0x38) as u8;
              v93 = SUB167(v32._0_16_,8);
              v128 = v81;
              v68._0_4_ = v70;
              v68._4_4_ = v269;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v70,0x10776e107,9);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v105 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
              if v105 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1007b4364 */ panic!("kuna: unstructured goto to label_1007b4364");
              }
              *v105 = 1;
              v105[1] = 1;
              v105[2] = v111;
              v105[3] = v126;
              v105[4] = v117;
              v105[5] = v128;
              v105[6] = v55;
              v105[7] = CONCAT44(v68._4_4_,v68 as u32);
              v105[8] = CONCAT17(v264,v93);
              v33._8_4_ = v270;
              v33._0_8_ = CONCAT44(v269,v70);
              v33._12_4_ = v271;
              v274._0_3_ = (v272 >> 8) as [u8; 3];
              v273 = (CONCAT44(v272,v94) >> 8) as u32;
              v272._0_3_ = (v271 >> 8) as [u8; 3];
              v272 = CONCAT13(v94 as u8,v272 as [u8; 3]);
              v94 = SUB164(v33._0_16_,9);
              v271 = CONCAT13(v270 as u8,(v269 >> 8) as [u8; 3]);
              v270 = (CONCAT44(v269,v70) >> 8) as u32;
              v269 = CONCAT13(v70 as u8,v269 as [u8; 3]);
              v126 = v284._0_8_;
              if v284._0_8_ == CONCAT44(v282,v89) {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v89);
              }
              v110 = (CONCAT44(v283,v79) + v126 * 0xe0) as *mut u32;
              *v110 = 2;
              *(&mut v110[6] as *mut u8) = 2;
              *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v269,v70);
              *((v110 as i64 + 0x21) as *mut u64) = CONCAT44(v271,v270);
              *(&mut v110[10] as *mut u64) = CONCAT35(v272 as [u8; 3],CONCAT41(v94,v271._3_1_));
              *(&mut v110[0xc] as *mut u64) = CONCAT35(v274 as [u8; 3],CONCAT41(v273,v272._3_1_));
              *(&mut v110[0xe] as *mut u8) = 0xff;
              *(&mut v110[0x14] as *mut u8) = 0xff;
              *(&mut v110[0x1a] as *mut u8) = 0xff;
              *(&mut v110[0x20] as *mut *mut u64) = v105;
              *(&mut v110[0x22] as *mut u64) = 0x10952e610;
              *(&mut v110[0x24] as *mut u64) = 0;
              *(&mut v110[0x28] as *mut u64) = 0;
              *(&mut v110[0x2c] as *mut u64) = 0;
              v110[0x30] = 0xffffffff;
              v110[0x35] = 0xffffffff;
              *(&mut v110[0x36] as *mut u8) = 2;
              *((v110 as i64 + 0xda) as *mut u16) = 1;
              *(&mut v110[0x37] as *mut u8) = 0;
              v284._0_8_ = v126 + 1;
              memcpy(&mut v70,&mut v69,0x188);
            }
            else {
              memcpy(&mut v70,&mut v69,0x188);
              if v111 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126,v111 * 0x30,8);
              }
            }
            v111 = v191;
            if v131 != 0 { // branch-flip
              v68._4_4_ = ((v192 as u64) >> 0x20) as u32;
              v68._0_4_ = v192 as u32;
              v264 = ((v193 as u64) >> 0x38) as u8;
              v93 = v193 as [u8; 7];
              if (v191 != -1 && (v117 = *((v191 + 8) as *mut i64), *((v191 + 8) as *mut i64) = v117 + 1, v117 < 0)) {
                (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
                return;
              }
              v259 = v264;
              v258 = v93;
              v257 = ((v192 as u64) >> 0x38) as u8;
              v256 = ((v192 as u64) >> 8) as [u8; 6];
              v87 = v192 as u8;
              v126 = v81;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v68,0x10776e0f4,0xc);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v105 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
              if v105 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1007b4364 */ panic!("kuna: unstructured goto to label_1007b4364");
              }
              *v105 = 1;
              v105[1] = 1;
              v105[2] = v116;
              v105[3] = v109;
              v105[4] = v131;
              v105[5] = v126;
              v105[6] = v111;
              v105[7] = CONCAT17(v257,CONCAT61(v256,v87));
              v105[8] = CONCAT17(v259,v258);
              v23._8_7_ = v93;
              v23._0_8_ = CONCAT44(v68._4_4_,v68 as u32);
              v23[0xf] = v264;
              v266 = (CONCAT17(v265,v90) >> 8) as [u8; 7];
              v265 = v90 as u8;
              v90 = SUB167(v23._0_16_,9);
              v264 = v93 as u8;
              v93 = (CONCAT44(v68._4_4_,v68 as u32) >> 8) as [u8; 7];
              v68._4_4_ = CONCAT13((v68 as u32) as u8,v68._4_3_);
              v109 = v275._0_8_;
              if v275._0_8_ == CONCAT44(v272,v94) {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v94);
              }
              v110 = (CONCAT44(v274,v273) + v109 * 0xe0) as *mut u32;
              *v110 = 2;
              *(&mut v110[6] as *mut u8) = 2;
              *((v110 as i64 + 0x19) as *mut u64) = CONCAT44(v68._4_4_,v68 as u32);
              *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v264,v93);
              *(&mut v110[10] as *mut u64) = CONCAT71(v90,v264);
              *(&mut v110[0xc] as *mut u64) = CONCAT71(v266,v265);
              *(&mut v110[0xe] as *mut u8) = 0xff;
              *(&mut v110[0x14] as *mut u8) = 0xff;
              *(&mut v110[0x1a] as *mut u8) = 0xff;
              *(&mut v110[0x20] as *mut *mut u64) = v105;
              *(&mut v110[0x22] as *mut u64) = 0x10952e640;
              *(&mut v110[0x24] as *mut u64) = 0;
              *(&mut v110[0x28] as *mut u64) = 0;
              *(&mut v110[0x2c] as *mut u64) = 0;
              v110[0x30] = 0xffffffff;
              v110[0x35] = 0xffffffff;
              *(&mut v110[0x36] as *mut u8) = 2;
              *((v110 as i64 + 0xda) as *mut u16) = 1;
              *(&mut v110[0x37] as *mut u8) = 0;
              v275._0_8_ = v109 + 1;
              memcpy(&mut v68,&mut v70,0x188);
            }
            else {
              memcpy(&mut v68,&mut v70,0x188);
              if v116 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v116 * 0x30,8);
              }
            }
            v116 = v191;
            if v132 != 0 { // branch-flip
              v257 = ((v192 as u64) >> 0x38) as u8;
              v256 = ((v192 as u64) >> 8) as [u8; 6];
              v87 = v192 as u8;
              v259 = ((v193 as u64) >> 0x38) as u8;
              v258 = v193 as [u8; 7];
              if (v191 != -1 && (v111 = *((v191 + 8) as *mut i64), *((v191 + 8) as *mut i64) = v111 + 1, v111 < 0)) {
                (*(SoftwareBreakpoint(1,0x1007b43b0) as *mut *const ()))();
                return;
              }
              v14._8_7_ = v258;
              v14._0_8_ = v192;
              v14[0xf] = v259;
              v109 = v81;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v87,0x10776e0e6,0xe);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v105 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
              if v105 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1007b4364 */ panic!("kuna: unstructured goto to label_1007b4364");
              }
              *v105 = 1;
              v105[1] = 1;
              v105[2] = v130;
              v105[3] = v115 as u64;
              v105[4] = v132;
              v105[5] = v109;
              v105[6] = v116;
              v105[7] = v14._0_8_;
              v105[8] = v14._8_8_;
              v109 = CONCAT17(v257,CONCAT61(v256,v87));
              v15._8_7_ = v258;
              v15._0_8_ = v109;
              v15[0xf] = v259;
              v261 = (CONCAT17(v260,v88) >> 8) as [u8; 7];
              v260 = v88 as u8;
              v88 = SUB167(v15._0_16_,9);
              v259 = v258 as u8;
              v258 = ((v109 as u64) >> 8) as [u8; 7];
              v257 = v87;
              v109 = v268._0_8_;
              if v268._0_8_ == CONCAT17(v265,v90) {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v90);
              }
              v110 = (CONCAT17(v267,v266) + v109 * 0xe0) as *mut u32;
              *v110 = 2;
              *(&mut v110[6] as *mut u8) = 2;
              *((v110 as i64 + 0x19) as *mut u64) = CONCAT17(v257,CONCAT61(v256,v87));
              *((v110 as i64 + 0x21) as *mut u64) = CONCAT17(v259,v258);
              *(&mut v110[10] as *mut u64) = CONCAT71(v88,v259);
              *(&mut v110[0xc] as *mut u64) = CONCAT71(v261,v260);
              *(&mut v110[0xe] as *mut u8) = 0xff;
              *(&mut v110[0x14] as *mut u8) = 0xff;
              *(&mut v110[0x1a] as *mut u8) = 0xff;
              *(&mut v110[0x20] as *mut *mut u64) = v105;
              *(&mut v110[0x22] as *mut u64) = 0x10952e670;
              *(&mut v110[0x24] as *mut u64) = 0;
              *(&mut v110[0x28] as *mut u64) = 0;
              *(&mut v110[0x2c] as *mut u64) = 0;
              v110[0x30] = 0xffffffff;
              v110[0x35] = 0xffffffff;
              *(&mut v110[0x36] as *mut u8) = 2;
              *((v110 as i64 + 0xda) as *mut u16) = 1;
              *(&mut v110[0x37] as *mut u8) = 0;
              v268._0_8_ = v109 + 1;
              memcpy(&mut v87,&mut v68,0x188);
            }
            else {
              memcpy(&mut v87,&mut v68,0x188);
              if v130 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v115,v130 * 0x30,8);
              }
            }
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v65,_Delete_Locally1_Thread_Selectedthe_copied_attached_subagent_is_missingStopped_when_the_thread_was_forked_The_linked_diff_comment_is_no_longer_available_Archive_ThreadThe_screenshot_no_longer_exists_Screenshots_must_be_5_MB_or_smaller_The_screenshot_filename_is_not_valid_node_countunknown_,0xe);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v106 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
            if v106 != core::ptr::null_mut__ { // branch-flip
              *v106 = 1;
              v106[1] = 1;
              v252 = 2;
              v225 = v65;
              v226 = v163;
              v227 = v84;
              v228 = 0xff;
              v232 = 0xff;
              v254 = 0;
              v14._0_4_ = 2;
              v251 = 0xffffffff;
              v247 = 0xffffffff;
              v95 = v106;
              v240 = 0x10952eef8;
              v241 = 0;
              v243 = 0;
              v223 = 0x2;
              v236 = 0xff;
              v245 = 0;
              v255 &= 0xffffff00;
              v91._8_8_ = v191;
              v91._0_8_ = v81;
              v311._8_8_ = v193;
              v311._0_8_ = v192;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v107 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
              if v107 != core::ptr::null_mut__ {
                *v107 = 1;
                v107[1] = 1;
                v107[2] = v58;
                v107[3] = v129 as i64;
                v107[4] = v58;
                *(&mut v107[5] as *mut [u8; 16]) = v91._0_16_;
                *(&mut v107[7] as *mut [u8; 16]) = v311._0_16_;
                v116 = *v106;
                *v106 = v116 + -1;
                if v116 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v95);
                }
                v240 = 0x10952f0d8;
                v178 = v243;
                v179 = v244;
                v180 = v245;
                v181 = v246;
                v182 = CONCAT44(v248,v247);
                v184 = CONCAT44(v251,v250);
                v185 = CONCAT44(v255,CONCAT22(v254,CONCAT11(v253,v252)));
                v183 = v249;
                v175 = CONCAT71(v237,v236);
                v174 = v235;
                v176 = v238;
                v177 = v239;
                v169 = CONCAT71(v229,v228);
                v166 = v225;
                v167 = v226;
                v168 = v227;
                v172 = CONCAT71(v233,v232);
                v170 = v230;
                v171 = v231;
                v173 = v234;
                v65 = v14._0_8_;
                v163 = v14._8_8_ as *mut [u8; 16];
                v84 = v86;
                v165 = v224;
                v164 = v223;
                v13._8_8_ = v242;
                v13._0_8_ = v241;
                v12._8_8_ = 0x10952f0d8;
                v12._0_8_ = v107 as u64;
                v125 = *((v98 + 0x1b38) as *mut f32);
                v95 = v107;
                if !(v125 / __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size(v98) as f32 <= 50.0) {
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v108 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
                  if v108 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_1007b4358 */ panic!("kuna: unstructured goto to label_1007b4358");
                  }
                  v124._8_8_ = 1;
                  v124._0_8_ = 1;
                  *v108 = v124._0_16_;
                  if (v164 != 0x2 && (v98 = *(*v163 as *mut i64) + -1, *(*v163 as *mut i64) = v98, v98 == 0)) {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v65 as u64 | 8);
                  }
                  v163 = v108;
                  v84 = 0x10952ee98;
                  v164 = 0x1;
                }
                v325 = v178;
                v326 = v179;
                v327 = v180;
                v328 = v181;
                v329 = v182;
                v330 = v183;
                v331 = v184;
                v332 = v185;
                v319 = v174;
                v320 = v175;
                v321 = v176;
                v322 = v177;
                v323._0_16_ = v12._0_16_;
                v324._0_16_ = v13._0_16_;
                v312._8_8_ = v167 as u64;
                v312._0_8_ = v166;
                v313 = v168;
                v314 = v169;
                v315 = v170;
                v316 = v171;
                v317 = v172;
                v318 = v173;
                v91._8_8_ = v163 as u64;
                v91._0_8_ = v65;
                v311[8] = v164;
                v311._0_8_ = v84;
                v311._9_7_ = v165;
                if v263 == CONCAT17(v260,v88) {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v88);
                }
                v105 = (CONCAT17(v262,v261) + v263 * 0xe0) as *mut u64;
                v105[0x14] = v325;
                v105[0x15] = v326;
                v105[0x16] = v327;
                v105[0x17] = v328;
                v105[0x18] = v329;
                v105[0x19] = v330;
                v105[0x1a] = v331;
                v105[0x1b] = v332;
                v105[0xc] = v319;
                v105[0xd] = v320;
                v105[0xe] = v321;
                v105[0xf] = v322;
                v105[0x10] = v323._0_8_;
                v105[0x11] = v323._8_8_;
                v105[0x12] = v324._0_8_;
                v105[0x13] = v324._8_8_;
                v105[4] = v312._0_8_;
                v105[5] = v312._8_8_;
                v105[6] = v313;
                v105[7] = v314;
                v105[8] = v315;
                v105[9] = v316;
                v105[10] = v317;
                v105[0xb] = v318;
                *v105 = v91._0_8_;
                v105[1] = v91._8_8_;
                v105[2] = v311._0_8_;
                v105[3] = v311._8_8_;
                v263 += 1;
                memcpy(v14,&mut v87,0x188);
                __RNvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB5_11ContextMenu9separator(&mut v87,v14);
                v98 = v263;
                if v263 == CONCAT17(v260,v88) {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsEUXNfmgVVH_2ui10components12context_menu15ContextMenuItemE8grow_oneBS_(&mut v88);
                }
                v110 = (CONCAT17(v262,v261) + v98 * 0xe0) as *mut u32;
                *v110 = 0xb;
                *(&mut v110[6] as *mut u8) = 2;
                *(&mut v110[8] as *mut *mut u64) = v102;
                *(&mut v110[10] as *mut u64) = 0x1095345b0;
                *(&mut v110[0xc] as *mut *mut [u8; 16]) = v103;
                *(&mut v110[0xe] as *mut u64) = 0x1095345e0;
                *(&mut v110[0x10] as *mut u8) = 0;
                v263 = v98 + 1;
                memcpy(v14,&mut v87,0x188);
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v80[8]);
                if v188 != -1 {
                  v98 = *((v188 + 8) as *mut i64);
                  *((v188 + 8) as *mut i64) = v98 + -1;
                  LORelease();
                  if v98 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v188,0x50,8);
                  }
                }
                if v22._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22._8_8_,v22._0_8_ * 0x30,8);
                }
                if v148 != -1 {
                  v98 = *((v148 + 8) as *mut i64);
                  *((v148 + 8) as *mut i64) = v98 + -1;
                  LORelease();
                  if v98 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v148,0x50,8);
                  }
                }
                if *(&mut v57[0x52] as *mut i64) != 0 { // branch-flip
                  v217 = *((*(&mut v57[0x50] as *mut i64) + *(&mut v57[0x52] as *mut i64) * 8 + -8) as *mut i64);
                }
                else {
                  v217 = 0;
                }
                v1._8_8_ = v135;
                v1._0_8_ = v134;
                v218._8_8_ = v133;
                v218._0_8_ = v76 as u64;
                v216 = SUB164(dat_10776b7d0,0xc);
                v67 = SUB164(dat_10776b7d0,8);
                v215 = SUB164(dat_10776b7d0,4);
                v214 = SUB164(dat_10776b7d0,0);
                v66 = 5;
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v57,&mut v66);
                __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuECs8hsSsqM5tuH_9delta_app(&mut v70,&mut v57[10],&mut v72,v14);
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v57);
                __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v66,a1);
                if v66 != 0 { // branch-flip
                  v283 = ((v217 as u64) >> 0x20) as u32;
                  v79 = v217 as u32;
                  v282 = v216;
                  v89 = v67;
                  v69 = v66;
                  v279 = v213;
                  v281 = v215;
                  v280 = v214;
                  v68._4_4_ = ((&mut v70 as u64) >> 0x20) as u32;
                  v68._0_4_ = &mut v70 as u32;
                  v87 = 0;
                  v213 = ((&mut v68 as u64) >> 0x20) as u32;
                  v66 = &mut v68 as u32;
                  v215 = ((&mut v69 as u64) >> 0x20) as u32;
                  v214 = &mut v69 as u32;
                  v216 = ((&mut v87 as u64) >> 0x20) as u32;
                  v67 = &mut v87 as u32;
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v57,&mut v69,0x10776be88,0x22,&mut v66,0x109530070);
                  if v87 & 1 == 0 {
                    /* kuna: unstructured goto to label_1007b4388 */ panic!("kuna: unstructured goto to label_1007b4388");
                  }
                  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v69);
                  v98 = CONCAT44(v281,v280);
                  if v98 != -1 {
                    v116 = *((v98 + 8) as *mut i64);
                    *((v98 + 8) as *mut i64) = v116 + -1;
                    LORelease();
                    if v116 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,0x50,8);
                    }
                  }
                }
                else {
                  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v66);
                  v109 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10776c4fd,0xf,&mut v66);
                  v213 = ((v109 as u64) >> 0x20) as u32;
                  v66 = v109 as u32;
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v66);
                }
                v34._4_4_ = v269;
                v34._0_4_ = v70;
                v34._8_4_ = v270;
                v34._12_4_ = v271;
                v39._4_4_ = v272;
                v39._0_4_ = v94;
                v39._8_4_ = v273;
                v39._12_4_ = v274;
                *a0 = v34._0_16_;
                a0[1] = v39._0_16_;
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a2);
                v98 = a2[1];
                if v98 != -1 {
                  v116 = *((v98 + 8) as *mut i64);
                  *((v98 + 8) as *mut i64) = v116 + -1;
                  LORelease();
                  if v116 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,0x50,8);
                  }
                }
                v98 = *((*a1 as i64 + 8) as *mut i64);
                if v98 == -1 {
                  return;
                }
// label_1007b42d0:
                v116 = *((v98 + 8) as *mut i64);
                *((v98 + 8) as *mut i64) = v116 + -1;
                LORelease();
                if v116 != 1 {
                  return;
                }
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,0x50,8);
                return;
              }
            }
            else {
// label_1007b4358:
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            }
          }
// label_1007b4364:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
          /* kuna: unstructured goto to label_1007b4370 */ panic!("kuna: unstructured goto to label_1007b4370");
        }
      }
// label_1007b43b0:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bf22,0x1f,0x10952dc68);
      /* kuna: unstructured goto to label_1007b43d4 */ panic!("kuna: unstructured goto to label_1007b43d4");
    }
    v109 = v22._8_8_;
    v114 = (v80._0_8_ * 0x30) as *mut u32;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v101 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v114,8) as *mut ();
    if v101 != core::ptr::null_mut__ {
      memcpy(v101,v109 as *mut (),v114 as u64);
      /* kuna: unstructured goto to label_1007b1a20 */ panic!("kuna: unstructured goto to label_1007b1a20");
    }
  }
// label_1007b43f8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v114);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
}
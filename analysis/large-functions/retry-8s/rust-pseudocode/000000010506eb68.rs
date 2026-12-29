// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10506eb68; symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector13order_changes

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector13order_changes(mut a0: *mut [u8; 16], mut a1: i64, mut a2: *mut (), mut a3: u64) // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: [u8; 16]; // q0 | stack - 0x470 | stack - 0xac8 | stack - 0xad0
  let mut v3: [u8; 16]; // q1 | stack - 0x460 | stack - 0xab8 | stack - 0xac0
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x367 | stack - 0x368 | stack - 0x3e0
  let mut v5: [u8; 16]; // d1 | q0 | q1 | stack - 0x367 | stack - 0x368 | stack - 0x3b0
  let mut v6: [u8; 16]; // q0 | q2 | stack - 0x367 | stack - 0x368 | stack - 0x380
  let mut v7: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0x370 | stack - 0x968 | stack - 0xdd0
  let mut v8: u8; // stack - 0xc4f | w24
  let mut v9: [u8; 16]; // q0 | q1 | ram 0x1098a9790 | stack - 0x360 | stack - 0xde0
  let mut v10: [u64; 2]; // stack - 0x81
  let mut v11: i64; // d0 | stack - 0xd68 | stack - 0xda8 | x8 | x9
  let mut v12: *mut u64; // d0 | d3 | stack - 0x368 | stack - 0x370 | stack - 0x968 | stack - 0x980 | stack - 0xa0 | stack - 0xd88 | stack - 0xde8 | x19 | x20 | x22 | x23 | x26 | x8 | x9
  let mut v13: i64; // stack - 0xd38 | stack - 0xd98 | x8 | x9
  let mut v14: *mut u64; // d0 | stack - 0x370 | stack - 0x980 | stack - 0xd78 | x1 | x19 | x23 | x8
  let mut v15: u64; // d1 | stack - 0x6c0
  let mut v16: [i64; 59]; // stack - 0x898 | x8
  let mut v17: *mut u64; // d0 | d1 | q0 | q1 | q2 | stack - 0x350 | stack - 0x358 | stack - 0x960 | stack - 0x968 | stack - 0xdc0 | stack - 0xdd8 | x24 | x8
  let mut v18: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0x370 | stack - 0x968 | stack - 0xd20 | stack - 0xd78 | stack - 0xdd0 | x19 | x20 | x21 | x22 | x24 | x27 | x8 | x9
  let mut v19: u64; // d0 | stack - 0x410
  let mut v20: *mut u64; // d0 | stack - 0x360 | stack - 0xd10 | stack - 0xde0 | x10 | x8
  let mut v21: u64; // d0 | stack - 0x3f8
  let mut v22: [u8; 8]; // stack - 0xcf8
  let mut v23: i64; // stack - 0xc98 | x8
  let mut v24: u64; // d1 | stack - 0x3c8
  let mut v25: [u8; 8]; // stack - 0xce0
  let mut v26: i64; // stack - 0xc80 | x8
  let mut v27: [i64; 3]; // stack - 0xc68 | x8
  let mut v28: *mut u64; // d0 | d1 | stack - 0xa0 | x1 | x20 | x8
  let mut v29: [u8; 8]; // stack - 0xcc8
  let mut v30: [u8; 8]; // stack - 0xcb0
  let mut v31: u8; // stack - 0x368 | stack - 0xc30 | w8
  let mut v32: u8; // stack - 0xc30 | w8
  let mut v33: u64; // stack - 0xc38 | x8 | x9
  let mut v34: *mut u64; // d1 | q0 | stack - 0x360 | stack - 0x368 | stack - 0x970 | stack - 0x978 | stack - 0xc28 | x1 | x10 | x25
  let mut v35: u64; // d0 | stack - 0xbf0 | x20 | x23
  let mut v36: [u64; 2]; // stack - 0x938
  let mut v37: u64; // d0 | stack - 0xaf0 | stack - 0xd90 | x8
  let mut v38: u64; // stack - 0xd00 | x24 | x9
  let mut v39: *mut u64; // d0 | d1 | d2 | q0 | q1 | stack - 0x358 | stack - 0x360 | stack - 0x90 | stack - 0x968 | stack - 0x970 | stack - 0xc28 | stack - 0xda0 | stack - 0xde0 | x1 | x10 | x19 | x21 | x24 | x8 | x9
  let mut v40: *mut u64; // d0 | d1 | q1 | stack - 0x348 | stack - 0x350 | stack - 0x960
  let mut v41: i32; // w0
  let mut v42: *mut (); // x0 | x1 | x10 | x23
  let mut v43: u64; // x22 | x8
  let mut v44: u64; // d0 | stack - 0xbf0 | stack - 0xd00 | x19 | x20 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v45: *mut i64; // stack - 0xae8 | stack - 0xd88 | x27 | x8
  let mut v46: u8; // b8 | d8 | h8 | s8 | w9
  let mut v47: i64; // stack - 0xd58 | stack - 0xda0 | x1 | x20 | x21 | x22 | x9
  let mut v48: u64; // d0 | stack - 0xbe0 | stack - 0xd00 | x11 | x12 | x19 | x2 | x20 | x21 | x23 | x24 | x25 | x8 | x9
  let mut v49: i64; // x9
  let mut v50: *mut u64; // stack - 0x370 | stack - 0x90 | stack - 0x968 | stack - 0x970 | x19 | x26 | x9
  let mut v51: *mut i64; // stack - 0xd78 | x8 | x9
  let mut v52: *mut u64; // x10 | x22
  let mut v53: *mut u64; // stack - 0x370 | stack - 0x90 | stack - 0xd08 | stack - 0xd90 | stack - 0xdb8 | x10 | x19 | x20 | x22 | x23 | x24 | x26 | x27 | x8
  let mut v54: i64; // d0 | d9 | stack - 0x918 | stack - 0xd28 | stack - 0xd80 | stack - 0xd90 | stack - 0xd98 | x1 | x10 | x11 | x19 | x20 | x22 | x24 | x26 | x8 | x9
  let mut v55: *mut u64; // stack - 0x370 | stack - 0x98 | stack - 0xd08 | x10 | x20 | x23 | x26 | x9
  let mut v56: *mut u64; // stack - 0x360 | stack - 0x970 | stack - 0xbe8 | stack - 0xda0 | x10 | x12 | x13 | x19 | x20 | x21 | x22 | x26 | x9
  let mut v57: *mut u64; // stack - 0x368 | stack - 0x370 | stack - 0x90 | stack - 0x968 | stack - 0x978 | stack - 0xbe8 | stack - 0xd88 | stack - 0xde8 | x0 | x10 | x12 | x13 | x19 | x20 | x21 | x22 | x23 | x25 | x26 | x8 | x9
  let mut v58: *mut u64; // q0 | stack - 0x358 | stack - 0x978 | stack - 0xdd8 | x10 | x25
  let mut v59: *mut u64; // d0 | stack - 0x360 | stack - 0x978 | stack - 0xde0 | x10 | x25
  let mut v60: u8; // stack - 0xc50 | stack - 0xd98 | w10 | w11 | w23 | w9
  let mut v61: bool; // tmpzr | w12 | zr
  let mut v62: *mut i64; // stack - 0xae8 | stack - 0xd88 | x19 | x27 | x8
  let mut v63: *mut u64; // stack - 0x360 | stack - 0x370 | stack - 0x90 | stack - 0x980 | stack - 0xa0 | stack - 0xbe8 | stack - 0xd78 | stack - 0xdb8 | x1 | x10 | x12 | x13 | x19 | x20 | x21 | x22 | x24 | x26 | x8
  let mut v64: u8; // b8 | d8 | h8 | h9 | s8 | w20 | w22
  let mut v65: *mut u64; // stack - 0xd30 | stack - 0xd60 | stack - 0xd78 | stack - 0xd98 | x10 | x20 | x21 | x8 | x9
  let mut v66: *mut i64; // stack - 0xae8 | stack - 0xd88 | stack - 0xda0 | x20 | x27 | x8 | x9
  let mut v67: *mut u64; // stack - 0x360 | stack - 0x370 | stack - 0x90 | stack - 0xd08 | stack - 0xda0 | stack - 0xdb0 | x10 | x19 | x21 | x23 | x24 | x25 | x26 | x8
  let mut v68: *mut u64; // stack - 0xd30 | stack - 0xd78 | x1 | x21 | x8 | x9
  let mut v69: *mut u64; // stack - 0xd30 | stack - 0xd78 | stack - 0xd88 | x20 | x21 | x8
  let mut v70: *mut u64; // stack - 0xd60 | stack - 0xd70 | stack - 0xd98 | x20 | x21 | x8
  let mut v71: *mut u64; // d0 | stack - 0x370 | stack - 0x98 | stack - 0x980 | x10 | x22 | x23 | x26 | x9
  let mut v72: *mut u64; // stack - 0xd90 | stack - 0xdb8 | x19 | x22 | x8
  let mut v73: *mut u64; // stack - 0x370 | stack - 0x968 | stack - 0xd88 | x20 | x22 | x8 | x9
  let mut v74: u64; // d0 | stack - 0xae0 | stack - 0xaf0 | stack - 0xbe0 | stack - 0xd20 | stack - 0xd78 | stack - 0xd90 | x10 | x11 | x19 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v75: u64; // d0 | x11 | x12 | x24 | x26 | x27 | x8 | x9
  let mut v76: *mut u64; // q0 | stack - 0x358 | stack - 0x360 | stack - 0xda0 | stack - 0xdc0 | stack - 0xdd8 | x10 | x19 | x21 | x24 | x8
  let mut v77: i64; // d0 | stack - 0x920 | stack - 0xd28 | stack - 0xd38 | stack - 0xd70 | stack - 0xd78 | stack - 0xd98 | x1 | x10 | x19 | x22 | x23 | x25 | x8 | x9
  let mut v78: *mut u64; // stack - 0x98 | stack - 0xd70 | stack - 0xdb0 | x19 | x23 | x25 | x26 | x8 | x9
  let mut v79: *mut i64; // stack - 0xae8 | stack - 0xd88 | x27 | x8
  let mut v80: u64; // d0 | stack - 0xd18 | stack - 0xd20 | x22 | x24 | x27
  let mut v81: i64; // d0 | x19 | x8
  let mut v82: u8; // b9 | s9
  let mut v83: u64; // d0 | d9 | stack - 0xd18 | stack - 0xd20 | x21 | x22 | x24
  let mut v84: u64; // d0 | d9 | stack - 0xd18 | x19 | x20
  let mut v85: u8; // h9 | s9
  let mut v86: u8; // d9 | s9
  let mut v87: u8; // d9 | s9
  let mut v88: u8; // d9
  let mut v89: u8; // d9
  let mut v90: u8; // d9
  let mut v91: u8; // d9
  let mut v92: *mut u64; // stack - 0xdb0 | x25 | x26 | x8
  let mut v93: *mut (); // stack - 0xd80 | x10 | x8 | x9
  let mut v94: *mut u64; // q0 | stack - 0xd60 | stack - 0xd98 | x21
  let mut v95: i64; // stack - 0xd58 | x8 | x9
  let mut v96: *mut u64; // d0 | stack - 0x358 | stack - 0xd50
  let mut v97: *mut u64; // q0 | stack - 0x350 | stack - 0xd48
  let mut v98: *mut u64; // stack - 0x348 | stack - 0xd40 | x8
  let mut v99: *mut u64; // stack - 0xd30 | stack - 0xd78 | x21 | x8
  let mut v100: i64; // stack - 0xd28 | x19 | x22 | x24 | x8
  let mut v101: *mut u64; // q0 | stack - 0x358 | stack - 0xd08 | stack - 0xdd8 | x10 | x23 | x8
  let mut v102: *mut (); // stack - 0xcf0
  let mut v103: u64; // stack - 0xce8 | x8
  let mut v104: *mut (); // stack - 0xcd8
  let mut v105: u64; // stack - 0xcd0 | x8
  let mut v106: u64; // stack - 0xcc0
  let mut v107: i64; // stack - 0xcb8 | x8
  let mut v108: *mut (); // stack - 0xca8
  let mut v109: u64; // stack - 0xca0 | x8
  let mut v110: *mut (); // stack - 0xc90
  let mut v111: u64; // stack - 0xc88 | x8
  let mut v112: *mut (); // stack - 0xc78
  let mut v113: u64; // stack - 0xc70 | x8
  let mut v114: u8; // stack - 0xc50 | stack - 0xd98 | w23 | w9
  let mut v115: u8; // stack - 0xc4f | w24
  let mut v116: [u8; 16]; // q0 | stack - 0x3a0 | stack - 0xc4e
  let mut v117: u32; // stack - 0x390 | stack - 0xc3e | w8
  let mut v118: [u8; 7]; // stack - 0xc2f
  let mut v119: *mut u64; // q0 | stack - 0xc28 | x1
  let mut v120: u64; // stack - 0xc20 | x2
  let mut v121: u64; // d0 | stack - 0xc00
  let mut v122: u64; // q0 | stack - 0xbf8
  let mut v123: *mut u64; // q0 | stack - 0xbe8 | x10 | x13 | x26
  let mut v124: u64; // d1 | stack - 0xbe0 | x23 | x9
  let mut v125: u64; // q1 | stack - 0xbd8
  let mut v126: u64; // d0 | stack - 0xbd0
  let mut v127: u64; // q0 | stack - 0xbc8
  let mut v128: u64; // d1 | stack - 0xbc0
  let mut v129: u64; // q1 | stack - 0xbb8
  let mut v130: u64; // d0 | stack - 0xbb0
  let mut v131: u64; // q0 | stack - 0xba8
  let mut v132: u64; // d1 | stack - 0xba0
  let mut v133: u64; // q1 | stack - 0xb98
  let mut v134: u64; // d0 | stack - 0xb90
  let mut v135: u64; // q0 | stack - 0xb88
  let mut v136: u64; // d1 | stack - 0xb80
  let mut v137: u64; // q1 | stack - 0xb78
  let mut v138: u64; // d0 | stack - 0xb70
  let mut v139: u64; // q0 | stack - 0xb68
  let mut v140: u64; // d1 | stack - 0xb60
  let mut v141: u64; // q1 | stack - 0xb58
  let mut v142: u64; // d0 | stack - 0xb50
  let mut v143: u64; // q0 | stack - 0xb48
  let mut v144: u64; // d1 | stack - 0xb40
  let mut v145: u64; // q1 | stack - 0xb38
  let mut v146: u64; // d0 | stack - 0xb30
  let mut v147: u64; // q0 | stack - 0xb28
  let mut v148: u64; // d1 | stack - 0xb20
  let mut v149: u64; // q1 | stack - 0xb18
  let mut v150: u64; // d0 | stack - 0xb10
  let mut v151: u64; // q0 | stack - 0xb08
  let mut v152: u64; // d1 | stack - 0xb00
  let mut v153: u64; // q1 | stack - 0xaf8
  let mut v154: *mut i64; // q0 | stack - 0xae8 | stack - 0xd88 | x27 | x8
  let mut v155: u64; // d1 | stack - 0xae0 | x19 | x8
  let mut v156: u64; // q1 | stack - 0xad8
  let mut v157: u64; // d0 | stack - 0xad0
  let mut v158: u64; // q0 | stack - 0xac8
  let mut v159: u64; // d1 | stack - 0xac0
  let mut v160: u64; // q1 | stack - 0xab8
  let mut v161: u64; // d0 | stack - 0xab0
  let mut v162: u64; // q0 | stack - 0xaa8
  let mut v163: u64; // d1 | stack - 0xaa0
  let mut v164: u64; // q1 | stack - 0xa98
  let mut v165: u64; // d0 | stack - 0xa90
  let mut v166: u64; // q0 | stack - 0xa88
  let mut v167: u64; // d1 | stack - 0xa80
  let mut v168: u64; // q1 | stack - 0xa78
  let mut v169: u64; // d0 | d1 | stack - 0x3a0 | stack - 0xa70
  let mut v170: u64; // q0 | q1 | stack - 0x398 | stack - 0xa68
  let mut v171: u32; // stack - 0x390 | stack - 0xa60 | w8 | w9
  let mut v172: [u8; 16]; // d1 | q1 | q2 | stack - 0x380 | stack - 0xa50
  let mut v173: u64; // d0 | d1 | stack - 0x3b0 | stack - 0xa40
  let mut v174: u64; // q0 | q1 | stack - 0x3a8 | stack - 0xa38
  let mut v175: u64; // d0 | d1 | stack - 0x3e0 | stack - 0xa30
  let mut v176: u64; // q0 | q1 | stack - 0x3d8 | stack - 0xa28
  let mut v177: u64; // d0 | d1 | stack - 0x6c0 | stack - 0xa20
  let mut v178: u64; // q0 | q1 | stack - 0x6b8 | stack - 0xa18
  let mut v179: u64; // stack - 0x6b0 | stack - 0xa10 | x8 | x9
  let mut v180: *mut u64; // d0 | d1 | stack - 0xa0 | stack - 0xa00
  let mut v181: *mut u64; // q0 | q1 | stack - 0x98 | stack - 0x9f8
  let mut v182: *mut u64; // stack - 0x90 | stack - 0x9f0 | x8 | x9
  let mut v183: u64; // d0 | d1 | stack - 0x3c8 | stack - 0x9e0
  let mut v184: u64; // q0 | q1 | stack - 0x3c0 | stack - 0x9d8
  let mut v185: u64; // stack - 0x3b8 | stack - 0x9d0 | x8 | x9
  let mut v186: u64; // d0 | stack - 0x3f8 | stack - 0x9c0
  let mut v187: u64; // q0 | stack - 0x3f0 | stack - 0x9b8
  let mut v188: u64; // stack - 0x3e8 | stack - 0x9b0 | x8 | x9
  let mut v189: u64; // d0 | stack - 0x410 | stack - 0x9a0
  let mut v190: u64; // q0 | stack - 0x408 | stack - 0x998
  let mut v191: u64; // stack - 0x400 | stack - 0x990 | x8 | x9
  let mut v192: *mut u64; // d1 | q1 | stack - 0x358 | stack - 0x968 | stack - 0x970 | x1 | x26 | x9
  let mut v193: *mut u64; // d0 | q1 | stack - 0x350 | stack - 0x370 | stack - 0x960 | stack - 0x968
  let mut v194: *mut u64; // d0 | d1 | stack - 0x348 | stack - 0x960
  let mut v195: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x1098a9790 | stack - 0x338 | stack - 0x340 | stack - 0x360 | stack - 0x950 | stack - 0x958 | stack - 0xc00 | stack - 0xde0 | x1 | x8
  let mut v196: u64; // q0 | q1 | stack - 0x330 | stack - 0x948 | stack - 0xbf8
  let mut v197: i64; // stack - 0x940 | x1
  let mut v198: i64; // stack - 0x928 | x8
  let mut v199: i64; // stack - 0x920 | x23
  let mut v200: i64; // stack - 0x918 | x19
  let mut v201: i64; // stack - 0x910 | x1
  let mut v202: u64; // stack - 0x908
  let mut v203: i64; // stack - 0x8f8 | x1
  let mut v204: u64; // stack - 0x8f0
  let mut v205: i64; // stack - 0x8e0 | x1
  let mut v206: u64; // stack - 0x8d8
  let mut v207: i64; // stack - 0x8c8 | x1
  let mut v208: u64; // stack - 0x8c0
  let mut v209: u64; // q1 | stack - 0x6b8
  let mut v210: u64; // stack - 0x6b0 | x8
  let mut v211: u64; // d0 | stack - 0x590 | stack - 0xbf0
  let mut v212: *mut u64; // q0 | stack - 0x588 | stack - 0xbe8
  let mut v213: u64; // d1 | stack - 0x580 | stack - 0xbe0
  let mut v214: u64; // q1 | stack - 0x578 | stack - 0xbd8
  let mut v215: u64; // d0 | stack - 0x570 | stack - 0xbd0
  let mut v216: u64; // q0 | stack - 0x568 | stack - 0xbc8
  let mut v217: u64; // d1 | stack - 0x560 | stack - 0xbc0
  let mut v218: u64; // q1 | stack - 0x558 | stack - 0xbb8
  let mut v219: u64; // d0 | stack - 0x550 | stack - 0xbb0
  let mut v220: u64; // q0 | stack - 0x548 | stack - 0xba8
  let mut v221: u64; // d1 | stack - 0x540 | stack - 0xba0
  let mut v222: u64; // q1 | stack - 0x538 | stack - 0xb98
  let mut v223: u64; // d0 | stack - 0x530 | stack - 0xb90
  let mut v224: u64; // q0 | stack - 0x528 | stack - 0xb88
  let mut v225: u64; // d1 | stack - 0x520 | stack - 0xb80
  let mut v226: u64; // q1 | stack - 0x518 | stack - 0xb78
  let mut v227: u64; // d0 | stack - 0x510 | stack - 0xb70
  let mut v228: u64; // q0 | stack - 0x508 | stack - 0xb68
  let mut v229: u64; // d1 | stack - 0x500 | stack - 0xb60
  let mut v230: u64; // q1 | stack - 0x4f8 | stack - 0xb58
  let mut v231: u64; // d0 | stack - 0x4f0 | stack - 0xb50
  let mut v232: u64; // q0 | stack - 0x4e8 | stack - 0xb48
  let mut v233: u64; // d1 | stack - 0x4e0 | stack - 0xb40
  let mut v234: u64; // q1 | stack - 0x4d8 | stack - 0xb38
  let mut v235: u64; // d0 | stack - 0x4d0 | stack - 0xb30
  let mut v236: u64; // q0 | stack - 0x4c8 | stack - 0xb28
  let mut v237: u64; // d1 | stack - 0x4c0 | stack - 0xb20
  let mut v238: u64; // q1 | stack - 0x4b8 | stack - 0xb18
  let mut v239: u64; // d0 | stack - 0x4b0 | stack - 0xb10
  let mut v240: u64; // q0 | stack - 0x4a8 | stack - 0xb08
  let mut v241: u64; // d1 | stack - 0x4a0 | stack - 0xb00
  let mut v242: u64; // q1 | stack - 0x498 | stack - 0xaf8
  let mut v243: u64; // d0 | stack - 0x490 | stack - 0xaf0
  let mut v244: u64; // stack - 0x488
  let mut v245: u64; // d1 | stack - 0x480 | stack - 0xae0
  let mut v246: u64; // q1 | stack - 0x478 | stack - 0xad8
  let mut v247: u64; // d0 | stack - 0x450 | stack - 0xab0
  let mut v248: u64; // q0 | stack - 0x448 | stack - 0xaa8
  let mut v249: u64; // d1 | stack - 0x440 | stack - 0xaa0
  let mut v250: u64; // q1 | stack - 0x438 | stack - 0xa98
  let mut v251: u64; // d0 | stack - 0x430 | stack - 0xa90
  let mut v252: u64; // q0 | stack - 0x428 | stack - 0xa88
  let mut v253: u64; // d1 | stack - 0x420 | stack - 0xa80
  let mut v254: u64; // q1 | stack - 0x418 | stack - 0xa78
  let mut v255: u64; // q0 | stack - 0x408
  let mut v256: u64; // stack - 0x400 | x8
  let mut v257: u64; // q0 | stack - 0x3f0
  let mut v258: u64; // stack - 0x3e8 | x8
  let mut v259: u64; // q1 | stack - 0x3c0
  let mut v260: u64; // stack - 0x3b8 | x8
  let mut v261: [u8; 16]; // d1 | q0 | q1 | stack - 0x3a0 | stack - 0xc4e
  let mut v262: u32; // stack - 0x390 | stack - 0xc3e | w8
  let mut v263: [u8; 7]; // stack - 0x367 | stack - 0xc2f
  let mut v264: *mut u64; // d0 | q0 | stack - 0x348 | x8
  let mut v265: u64; // d0 | d1 | q0 | stack - 0x340 | stack - 0x950 | stack - 0x958 | x8
  let mut v266: u64; // d0 | d1 | q0 | q1 | stack - 0x330 | stack - 0x338 | stack - 0x948 | stack - 0x950 | stack - 0xbf8 | stack - 0xc00
  let mut v267: u64; // q0 | q1 | stack - 0x330 | stack - 0xbf8
  let mut v268: *mut u64; // q0 | q1 | stack - 0x368 | stack - 0x98 | x0 | x23 | x26 | x8 | x9
  let mut v269: *mut u64; // stack - 0x90 | x19 | x24 | x25 | x8
  
  v92 = (a1 + 0x1000) as *mut u64;
  v63 = *((a2 as i64 + 0x28) as *mut *mut u64);
  v57 = *((a2 as i64 + 0x30) as *mut *mut u64);
  v74 = *((a2 as i64 + 0x38) as *mut u64);
  *((a2 as i64 + 0x28) as *mut u64) = 0;
  *((a2 as i64 + 0x30) as *mut u64) = 8;
  *((a2 as i64 + 0x38) as *mut u64) = 0;
  v12 = v10;
  if 2 <= v74 {
    if 0x15 <= v74 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTjNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCNvMs4_B13_NtB13_13ItemProjector13order_changes0E0INtNtB21_3vec3VecBZ_EEB15_(v57,v74,&mut v12);
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTjNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyjNCNvMs4_B1q_NtB1q_13ItemProjector13order_changes0E0EB1s_(v57,v74,1,&mut v12);
    }
  }
  v263 = ((v57 as u64) >> 8) as [u8; 7];
  v31 = SUB81(v57,0);
  v17 = &mut v57[v74 * 0x2b];
  v12 = v57;
  v39 = v63;
  __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterTjNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeEENCNvMs4_B2p_NtB2p_13ItemProjector13order_changess_0EB2n_EB2r_(&mut v11,&mut v12);
  if *((a1 + 0x14a0) as *mut u8) & 1 == 0 {
    *(*a0 as *mut i64) = v11;
    *(&mut (*a0)[8] as *mut *mut u64) = v94;
    *(a0[1] as *mut i64) = v95;
    return;
  }
  *((a1 + 0x14a0) as *mut u8) = 0;
  __RNvMs_NtNtCsd3o7nXBhynO_6thread14item_projector8commentsNtB6_13ItemProjector18delivered_comments(&mut v12,a1,a2,a3);
  v56 = v39;
  v57 = v12;
  v63 = CONCAT71(v263,v31) as *mut u64;
  v96 = v17;
  v97 = v40;
  v98 = v264;
  if *((a1 + 0x1440) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 + 0x1448) as *mut u64),*((a1 + 0x1440) as *mut i64) << 7,8);
  }
  *((a1 + 0x1440) as *mut *mut u64) = v96;
  *((a1 + 0x1448) as *mut *mut u64) = v97;
  *((a1 + 0x1450) as *mut *mut u64) = v98;
  v9 = dat_1098a9790;
  v7._0_16_ = dat_1098a9780;
  v263 = SUB167(dat_1098a9780,9);
  v31 = SUB161(dat_1098a9780,8);
  v12 = SUB168(dat_1098a9780,0);
  v50 = v12;
  v17 = SUB168(dat_1098a9790,8);
  v58 = v17;
  v39 = SUB168(dat_1098a9790,0);
  v59 = v39;
  if v56 != core::ptr::null_mut__ {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECsd3o7nXBhynO_6thread(&mut v12,v56,&mut v40,1);
    v73 = &mut v63[2];
    v76 = v56;
    loop {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,v73);
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(&mut v12,&mut v14);
      v73 = &mut v73[0x56];
      v76 = (v76 as i64 + -1) as *mut u64;
      if !(v76 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v76 = v17;
  v73 = v12;
  v93 = CONCAT71(v263,v31) as *mut ();
  v13 = 0;
  v99 = 0x8 as *mut u64;
  v100 = 0;
  v77 = *((a1 + 0x1470) as *mut i64);
  v67 = v56;
  if v77 != 0 {
    v78 = *((a1 + 0x1458) as *mut *mut u64);
    v72 = &mut v78[1];
    v74 = *v78;
    v74 = CONCAT17(-(0 <= (v74 as i64)),CONCAT16(-(b'\0' <= ((v74 >> 0x30) as u8)),CONCAT15(-(b'\0' <= ((v74 >> 0x28) as u8)),CONCAT14(-(b'\0' <= ((v74 >> 0x20) as u8)),CONCAT13(-(b'\0' <= ((v74 >> 0x18) as u8)),CONCAT12(-(b'\0' <= ((v74 >> 0x10) as u8)),CONCAT11(-(b'\0' <= ((v74 >> 8) as u8)),-(b'\0' <= (v74 as u8))))))))) & 0x8080808080808080;
    if v17 != core::ptr::null_mut__ { // branch-flip
      v67 = 0xffffffffffffe980 as *mut u64;
      loop {
        while v74 == 0 {
          v53 = &mut v72[1];
          v74 = *v72;
          v78 = &mut v78[-0x2d0];
          v74 = CONCAT17(-(0 <= (v74 as i64)),CONCAT16(-(b'\0' <= ((v74 >> 0x30) as u8)),CONCAT15(-(b'\0' <= ((v74 >> 0x28) as u8)),CONCAT14(-(b'\0' <= ((v74 >> 0x20) as u8)),CONCAT13(-(b'\0' <= ((v74 >> 0x18) as u8)),CONCAT12(-(b'\0' <= ((v74 >> 0x10) as u8)),CONCAT11(-(b'\0' <= ((v74 >> 8) as u8)),-(b'\0' <= (v74 as u8))))))))) & 0x8080808080808080;
          v72 = v53;
        }
        v44 = 0;
        v48 = (v74 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v74 >> 7 & 0xff00ff00ff00ff) << 8;
        v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
        v55 = &mut v78[-(((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) as i32) as i64 * 0x5a];
        v71 = v55[-0x59] as *mut u64;
        v75 = v55[-0x58];
        v48 = v75;
        v53 = v71;
        if 8 <= v75 {
          v44 = 0;
          v52 = v71;
          loop {
            v53 = &mut v52[1];
            v44 = (*v52 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
            v48 -= 8;
            v52 = v53;
            if !(7 < v48) {
              break;
            }
          }
        }
        v52 = v53;
        if 4 <= v48 {
          v52 = (v53 as i64 + 4) as *mut u64;
          v44 = (*(v53 as *mut u32) as u64 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
          v48 -= 4;
        }
        while v48 != 0 {
          v53 = (v52 as i64 + 1) as *mut u64;
          v44 = (*(v52 as *mut u8) as u64 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
          v48 -= 1;
          v52 = v53;
        }
        v54 = 0;
        v74 = v74 - 1 & v74;
        v77 -= 1;
        v48 = ((v44 >> 0x3b | v44 << 5) ^ 0xff) * 0x517cc1b727220a95;
        v46 = (v48 >> 0x39) as u8;
        loop {
          v48 &= v93 as u64;
          v83 = *((v73 as i64 + v48) as *mut u64);
          v64 = ((v83 as u64) >> 8) as u8;
          v82 = ((v83 as u64) >> 0x10) as u8;
          v85 = ((v83 as u64) >> 0x18) as u8;
          v86 = ((v83 as u64) >> 0x20) as u8;
          v87 = ((v83 as u64) >> 0x28) as u8;
          v88 = ((v83 as u64) >> 0x30) as u8;
          v89 = ((v83 as u64) >> 0x38) as u8;
          v44 = CONCAT17(-(v89 == v46),CONCAT16(-(v88 == v46),CONCAT15(-(v87 == v46),CONCAT14(-(v86 == v46),CONCAT13(-(v85 == v46),CONCAT12(-(v82 == v46),CONCAT11(-(v64 == v46),-(v83 as u8 == v46)))))))) & 0x8080808080808080;
          if v44 != 0 {
            loop {
              v43 = (v44 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v44 >> 7 & 0xff00ff00ff00ff) << 8;
              v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
              v43 = v48 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v93 as u64;
              if (v75 == v73[v43 * -3 + -1] && (v42 = v73[v43 * -3 + -2] as *mut (), memcmp(v71,v42,v75) == 0)) {
                /* kuna: unstructured goto to label_10506ee84 */ panic!("kuna: unstructured goto to label_10506ee84");
              }
              v44 = v44 - 1 & v44;
              if !(v44 != 0) {
                break;
              }
            }
          }
          if NEON_umaxv(CONCAT17(-(v89 == 0xff),CONCAT16(-(v88 == 0xff),CONCAT15(-(v87 == 0xff),CONCAT14(-(v86 == 0xff),CONCAT13(-(v85 == 0xff),CONCAT12(-(v82 == 0xff),CONCAT11(-(v64 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v54 += 8;
          v48 += v54;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v55[-0x5a]);
        v54 = v100;
        if v100 == v13 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v13);
        }
        v65 = &mut v99[v54 * 0x2a];
        *v65 = 5;
        v65[1] = v12 as u64;
        v65[2] = CONCAT71(v263,v31);
        v65[3] = v39 as u64;
        v100 = v54 + 1;
        v54 = *((a1 + 0x1458) as *mut i64);
        v47 = (v54 - v55 as i64 >> 4) * 0x4fa4fa4fa4fa4fa5;
        v65 = (v54 + (v47 - 8 & *((a1 + 0x1460) as *mut u64))) as *mut u64;
        v83 = *v65;
        v80 = *((v54 + v47) as *mut u64);
        v48 = CONCAT17(-(((v80 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v80 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v80 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v80 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v80 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v80 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v80 as u64) >> 8) as u8 == 0xff),-(v80 as u8 == 0xff))))))));
        v48 = (v48 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v48 & 0x5555555555555555) << 1;
        v48 = (v48 & 0xcccccccccccccccc) >> 2 | (v48 & 0x3333333333333333) << 2;
        v48 = (v48 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v48 & 0xf0f0f0f0f0f0f0f) << 4;
        v48 = (v48 & 0xff00ff00ff00ff00) >> 8 | (v48 & 0xff00ff00ff00ff) << 8;
        v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v60 = 0x80;
        }
        else {
          *((a1 + 0x1468) as *mut i64) = *((a1 + 0x1468) as *mut i64) + 1;
          v60 = 0xff;
        }
        *((v54 + v47) as *mut u8) = v60;
        *(&mut v65[1] as *mut u8) = v60;
        *((a1 + 0x1470) as *mut i64) = *((a1 + 0x1470) as *mut i64) + -1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtNtCshxvaOLs88l5_5alloc6string6StringNtNtNtCsd3o7nXBhynO_6thread14item_projector8comments11SentCommentEEB1k_(&mut v55[-0x5a]);
// label_10506ee84:
        if !(v77 != 0) {
          break;
        }
      }
    }
    else {
      v67 = 0x4fa4fa4fa4fa4fa5 as *mut u64;
      loop {
        while v74 == 0 {
          v53 = &mut v72[1];
          v74 = *v72;
          v78 = &mut v78[-0x2d0];
          v74 = CONCAT17(-(0 <= (v74 as i64)),CONCAT16(-(b'\0' <= ((v74 >> 0x30) as u8)),CONCAT15(-(b'\0' <= ((v74 >> 0x28) as u8)),CONCAT14(-(b'\0' <= ((v74 >> 0x20) as u8)),CONCAT13(-(b'\0' <= ((v74 >> 0x18) as u8)),CONCAT12(-(b'\0' <= ((v74 >> 0x10) as u8)),CONCAT11(-(b'\0' <= ((v74 >> 8) as u8)),-(b'\0' <= (v74 as u8))))))))) & 0x8080808080808080;
          v72 = v53;
        }
        v48 = (v74 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v74 >> 7 & 0xff00ff00ff00ff) << 8;
        v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
        v53 = &mut v78[-(((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) as i32) as i64 * 0x5a];
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v53[-0x5a]);
        v54 = v100;
        if v100 == v13 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v13);
        }
        v65 = &mut v99[v54 * 0x2a];
        *v65 = 5;
        v65[1] = v12 as u64;
        v65[2] = CONCAT71(v263,v31);
        v65[3] = v39 as u64;
        v100 = v54 + 1;
        v54 = *((a1 + 0x1458) as *mut i64);
        v47 = (v54 - v53 as i64 >> 4) * 0x4fa4fa4fa4fa4fa5;
        v65 = (v54 + (v47 - 8 & *((a1 + 0x1460) as *mut u64))) as *mut u64;
        v83 = *v65;
        v80 = *((v54 + v47) as *mut u64);
        v48 = CONCAT17(-(((v80 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v80 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v80 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v80 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v80 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v80 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v80 as u64) >> 8) as u8 == 0xff),-(v80 as u8 == 0xff))))))));
        v48 = (v48 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v48 & 0x5555555555555555) << 1;
        v48 = (v48 & 0xcccccccccccccccc) >> 2 | (v48 & 0x3333333333333333) << 2;
        v48 = (v48 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v48 & 0xf0f0f0f0f0f0f0f) << 4;
        v48 = (v48 & 0xff00ff00ff00ff00) >> 8 | (v48 & 0xff00ff00ff00ff) << 8;
        v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v60 = 0x80;
        }
        else {
          *((a1 + 0x1468) as *mut i64) = *((a1 + 0x1468) as *mut i64) + 1;
          v60 = 0xff;
        }
        v74 = v74 - 1 & v74;
        v77 -= 1;
        *((v54 + v47) as *mut u8) = v60;
        *(&mut v65[1] as *mut u8) = v60;
        *((a1 + 0x1470) as *mut i64) = *((a1 + 0x1470) as *mut i64) + -1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtNtCshxvaOLs88l5_5alloc6string6StringNtNtNtCsd3o7nXBhynO_6thread14item_projector8comments11SentCommentEEB1k_(&mut v53[-0x5a]);
        if !(v77 != 0) {
          break;
        }
      }
    }
  }
  v72 = v63;
  if v56 != core::ptr::null_mut__ {
    v66 = (a1 + 0x1468) as *mut i64;
    v53 = v63;
// label_10506f3c4:
    v67 = v18 as *mut u64;
    v72 = &mut v53[0x56];
    v74 = *v53;
    if v74 != 2 {
      v72 = &mut v53[0x56];
      v18._0_8_ = v74;
      memcpy(&mut v18[8],&mut v53[1],0x128);
      v146 = v53[0x3e];
      v147 = v53[0x3f];
      v148 = v53[0x40];
      v149 = v53[0x41];
      v150 = v53[0x42];
      v151 = v53[0x43];
      v152 = v53[0x44];
      v153 = v53[0x45];
      v138 = v53[0x36];
      v139 = v53[0x37];
      v140 = v53[0x38];
      v141 = v53[0x39];
      v142 = v53[0x3a];
      v143 = v53[0x3b];
      v144 = v53[0x3c];
      v145 = v53[0x3d];
      v130 = v53[0x2e];
      v131 = v53[0x2f];
      v132 = v53[0x30];
      v133 = v53[0x31];
      v134 = v53[0x32];
      v135 = v53[0x33];
      v136 = v53[0x34];
      v137 = v53[0x35];
      v35 = v53[0x26];
      v123 = v53[0x27] as *mut u64;
      v124 = v53[0x28];
      v125 = v53[0x29];
      v126 = v53[0x2a];
      v127 = v53[0x2b];
      v128 = v53[0x2c];
      v129 = v53[0x2d];
      v161 = v53[0x4e];
      v162 = v53[0x4f];
      v163 = v53[0x50];
      v164 = v53[0x51];
      v165 = v53[0x52];
      v166 = v53[0x53];
      v167 = v53[0x54];
      v168 = v53[0x55];
      v37 = v53[0x46];
      v154 = v53[0x47] as u64;
      v155 = v53[0x48];
      v156 = v53[0x49];
      v157 = v53[0x4a];
      v158 = v53[0x4b];
      v159 = v53[0x4c];
      v160 = v53[0x4d];
      if *((a1 + 0x1470) as *mut i64) != 0 {
        v44 = v38;
        v67 = v101;
        v48 = v38;
        if 8 <= v38 { // branch-flip
          v75 = 0;
          v55 = v101;
          loop {
            v53 = &mut v55[1];
            v75 = (*v55 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
            v48 -= 8;
            v55 = v53;
            if !(7 < v48) {
              break;
            }
          }
        }
        else {
          v75 = 0;
          v53 = v101;
        }
        v55 = v53;
        if 3 < v48 {
          v55 = (v53 as i64 + 4) as *mut u64;
          v75 = (*(v53 as *mut u32) as u64 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
          v48 -= 4;
        }
        while v48 != 0 {
          v53 = (v55 as i64 + 1) as *mut u64;
          v75 = (*(v55 as *mut u8) as u64 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
          v48 -= 1;
          v55 = v53;
        }
        v77 = 0;
        v75 = ((v75 >> 0x3b | v75 << 5) ^ 0xff) * 0x517cc1b727220a95;
        v43 = *((a1 + 0x1460) as *mut u64);
        v54 = *((a1 + 0x1458) as *mut i64);
        v46 = (v75 >> 0x39) as u8;
        v75 &= v43;
        v83 = *((v54 + v75) as *mut u64);
        v48 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v83 as u64) >> 8) as u8 == v46),-(v83 as u8 == v46)))))))) & 0x8080808080808080;
        loop {
          if v48 == 0 {
            if NEON_umaxv(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 == 0 {
              v77 += 8;
              v75 = v75 + v77 & v43;
              v83 = *((v54 + v75) as *mut u64);
              v48 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v83 as u64) >> 8) as u8 == v46),-(v83 as u8 == v46)))))))) & 0x8080808080808080;
              continue;
            }
            break;
          }
          v1 = (v48 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v48 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v47 = v54 + (v75 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v43) * -0x2d0;
          if (v44 == *((v47 + -0x2c0) as *mut u64) && (v42 = *((v47 + -0x2c8) as *mut *mut ()), memcmp(v67,v42,v44) == 0)) {
            if (*((v47 + -8) as *mut u8) & 1 != 0 || ((((*((v47 + -0x298) as *mut u64) != v44 || (v42 = *((v47 + -0x2a0) as *mut *mut ()), memcmp(v42,v67,v44) != 0)) || (v48 = *((v47 + -0x280) as *mut u64), v48 != v103)) || (v42 = *((v47 + -0x288) as *mut *mut ()), memcmp(v42,v102,v48) != 0)))) {
              break;
            }
            if *((v47 + -0x230) as *mut i64) != -1 { // branch-flip
              if ((v23 == -1 || (v48 = *((v47 + -0x220) as *mut u64), v48 != v111)) || (v42 = *((v47 + -0x228) as *mut *mut ()), memcmp(v42,v110,v48) != 0)) {
                break;
              }
            }
            else if v23 != -1 {
              break;
            }
            v48 = *((v47 + -0x268) as *mut u64);
            if (v48 != v105 || (v42 = *((v47 + -0x270) as *mut *mut ()), memcmp(v42,v104,v48) != 0)) {
              break;
            }
            if *((v47 + -0x218) as *mut i64) != -1 { // branch-flip
              if ((v26 == -1 || (v48 = *((v47 + -0x208) as *mut u64), v48 != v113)) || (v42 = *((v47 + -0x210) as *mut *mut ()), memcmp(v42,v112,v48) != 0)) {
                break;
              }
            }
            else if v26 != -1 {
              break;
            }
            if ((__RNvXs8_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_11WatchAuthorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v47 + -0x200,v27) == 0 || (*((v47 + -0x250) as *mut i64) != v107)) || (v41 = __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCsd3o7nXBhynO_6thread14item_projector11WatchAuthorINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(*((v47 + -600) as *mut u64),v106,*((v47 + -0x250) as *mut i64)), v41 == 0)) {
              break;
            }
            if *((v47 + -0x2b8) as *mut i64) != 1 { // branch-flip
              if v74 & 1 != 0 {
                break;
              }
            }
            else if (v74 & 1 == 0 || (*((v47 + -0x2b0) as *mut i64) != v18._8_8_)) {
              break;
            }
            v48 = *((v47 + -0x238) as *mut u64);
            if (v48 == v109 && (v42 = *((v47 + -0x240) as *mut *mut ()), memcmp(v42,v108,v48) == 0)) {
              v48 = *((v47 + -0x1d0) as *mut u64);
              if (v48 != 0xffffffffffffffff && (v33 != 0xffffffffffffffff)) {
                if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq((v47 + -0x1d0) as *mut u64,&mut v33) & 1 != 0 {
                  /* kuna: unstructured goto to label_10506f98c */ panic!("kuna: unstructured goto to label_10506f98c");
                }
              }
              else if v33 & v48 == 0xffffffffffffffff {
                /* kuna: unstructured goto to label_10506f98c */ panic!("kuna: unstructured goto to label_10506f98c");
              }
            }
            break;
          }
          v48 = v48 - 1 & v48;
        }
      }
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut v20);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v22);
      if v23 != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v23);
        v67 = v12;
        v4._1_7_ = v263;
        v4[0] = v31;
        v4._8_8_ = v39 as u64;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24,v25);
      }
      else {
        v67 = 0xffffffffffffffff as *mut u64;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24,v25);
      }
      if v26 != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v26);
        v5._1_7_ = v263;
        v5[0] = v31;
        v5._8_8_ = v39 as u64;
        v8 = v115;
        v53 = v12;
      }
      else {
        v53 = 0xffffffffffffffff as *mut u64;
        v8 = v115;
      }
      if v8 != 0x2 {
        v261._0_16_ = v116._0_16_;
        v262 = v117;
      }
      v115 = v8;
      if v27[0] != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v27);
        v6._1_7_ = v263;
        v6[0] = v31;
        v6._8_8_ = v39 as u64;
        v55 = v12;
      }
      else {
        v55 = 0xffffffffffffffff as *mut u64;
      }
      v60 = v114;
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread14item_projector11WatchAuthorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBJ_(&mut v28,v29);
      v83 = v18._8_8_;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,v30);
      if v33 != 0xffffffffffffffff { // branch-flip
        v48 = v33 ^ 0x8000000000000000;
        if 0 <= (v33 as i64) {
          v48 = 5;
        }
        if 3 <= (v48 as i64) { // branch-flip
          if v48 != 3 { // branch-flip
            if v48 != 4 { // branch-flip
              v194 = SUB168(v7._0_16_,8);
              v195._0_16_ = v9;
              v14 = core::ptr::null_mut__;
              v34 = 0x8 as *mut u64;
              v192 = core::ptr::null_mut__;
              v193 = v50;
              __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsd3o7nXBhynO_6thread(&mut v14,&mut v33);
              v263 = ((v34 as u64) >> 8) as [u8; 7];
              v31 = SUB81(v34,0);
              v39 = v192;
              v17 = v193;
              v40 = v194;
              v264 = v195._0_8_ as *mut u64;
              v265 = v195._8_8_;
              v266 = v121;
              v267 = v122;
            }
            else {
              __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v31,v119,v120);
              v14 = 0x8000000000000004 as *mut u64;
            }
          }
          else {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v31,&mut v32);
            v14 = 0x8000000000000003 as *mut u64;
          }
        }
        else if v48 != 0 { // branch-flip
          if v48 != 1 { // branch-flip
            v263 = v118;
            v31 = v32;
            v39 = v119;
            v14 = 0x8000000000000002 as *mut u64;
          }
          else {
            v31 = v32;
            v14 = 0x8000000000000001 as *mut u64;
          }
        }
        else {
          v14 = 0x8000000000000000 as *mut u64;
        }
        v34 = v39;
        v192 = v17;
        v193 = v40;
        v194 = v264;
        v195._8_8_ = v266;
        v195._0_8_ = v265;
        v196 = v267;
        v71 = v14;
        v14 = CONCAT71(v263,v31) as *mut u64;
      }
      else {
        v71 = 0xffffffffffffffff as *mut u64;
      }
      v77 = v100;
      v189 = v19;
      v190 = v255;
      v191 = v256;
      v186 = v21;
      v187 = v257;
      v188 = v258;
      v183 = v24;
      v184 = v259;
      v185 = v260;
      v172._0_16_ = v6._0_16_;
      v173 = v5._0_8_;
      v174 = v5._8_8_;
      v171 = v262;
      v169 = v261._0_8_;
      v170 = v261._8_8_;
      v182 = v269;
      v180 = v28;
      v181 = v268;
      v179 = v210;
      v175 = v4._0_8_;
      v176 = v4._8_8_;
      v177 = v15;
      v178 = v209;
      v40 = v194;
      v264 = v195._0_8_ as *mut u64;
      v265 = v195._8_8_;
      v266 = v196;
      v263 = ((v34 as u64) >> 8) as [u8; 7];
      v31 = SUB81(v34,0);
      v12 = v14;
      v17 = v193;
      v39 = v192;
      if v100 == v13 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v13);
      }
      v65 = &mut v99[v77 * 0x2a];
      *v65 = 4;
      v65[1] = v74;
      v65[2] = v83;
      v65[3] = v189;
      v65[4] = v190;
      v65[5] = v191;
      v65[6] = v186;
      v65[7] = v187;
      v65[8] = v188;
      v65[9] = v183;
      v65[10] = v184;
      v65[0xb] = v185;
      v65[0xe] = v182 as u64;
      v65[0xc] = v180 as u64;
      v65[0xd] = v181 as u64;
      v65[0xf] = v177;
      v65[0x10] = v178;
      v65[0x11] = v179;
      v65[0x12] = v67 as u64;
      v65[0x13] = v175;
      v65[0x14] = v176;
      v65[0x15] = v53 as u64;
      v65[0x16] = v173;
      v65[0x17] = v174;
      v65[0x18] = v55 as u64;
      v65[0x19] = v172._0_8_;
      v65[0x1a] = v172._8_8_;
      *(&mut v65[0x1b] as *mut u8) = v60;
      *((v65 as i64 + 0xd9) as *mut u8) = v8;
      *((v65 as i64 + 0xda) as *mut u64) = v169;
      *((v65 as i64 + 0xe2) as *mut u64) = v170;
      *((v65 as i64 + 0xea) as *mut u32) = v171;
      v65[0x1e] = v71 as u64;
      v65[0x1f] = v12 as u64;
      v65[0x20] = CONCAT71(v263,v31);
      v65[0x23] = v40 as u64;
      v65[0x24] = v264 as u64;
      v65[0x25] = v265;
      v65[0x26] = v266;
      v65[0x21] = v39 as u64;
      v65[0x22] = v17 as u64;
      v100 = v77 + 1;
// label_10506f98c:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v20);
      memcpy(&mut v15,v18,0x130);
      v53 = v269;
      v78 = v268;
      v235 = v146;
      v236 = v147;
      v237 = v148;
      v238 = v149;
      v239 = v150;
      v240 = v151;
      v241 = v152;
      v242 = v153;
      v227 = v138;
      v228 = v139;
      v229 = v140;
      v230 = v141;
      v231 = v142;
      v232 = v143;
      v233 = v144;
      v234 = v145;
      v219 = v130;
      v220 = v131;
      v221 = v132;
      v222 = v133;
      v223 = v134;
      v224 = v135;
      v225 = v136;
      v226 = v137;
      v211 = v35;
      v212 = v123;
      v213 = v124;
      v214 = v125;
      v215 = v126;
      v216 = v127;
      v217 = v128;
      v218 = v129;
      v247 = v161;
      v248 = v162;
      v249 = v163;
      v250 = v164;
      v251 = v165;
      v252 = v166;
      v253 = v167;
      v254 = v168;
      v243 = v37;
      v244 = v154 as u64;
      v245 = v155;
      v246 = v156;
      v2._8_8_ = v158;
      v2._0_8_ = v157;
      v3._8_8_ = v160;
      v3._0_8_ = v159;
      v67 = v269;
      if 8 <= v269 { // branch-flip
        v74 = 0;
        v71 = v268;
        loop {
          v55 = &mut v71[1];
          v74 = (*v71 ^ (v74 >> 0x3b | v74 << 5)) * 0x517cc1b727220a95;
          v67 = &mut v67[-1];
          v71 = v55;
          if !((0x7 as *mut u64) < v67) {
            break;
          }
        }
      }
      else {
        v74 = 0;
        v55 = v268;
      }
      v71 = v55;
      if (0x4 as *mut u64) <= v67 {
        v71 = (v55 as i64 + 4) as *mut u64;
        v74 = (*(v55 as *mut u32) as u64 ^ (v74 >> 0x3b | v74 << 5)) * 0x517cc1b727220a95;
        v67 = (v67 as i64 + -4) as *mut u64;
      }
      while v67 != core::ptr::null_mut__ {
        v55 = (v71 as i64 + 1) as *mut u64;
        v74 = (*(v71 as *mut u8) as u64 ^ (v74 >> 0x3b | v74 << 5)) * 0x517cc1b727220a95;
        v67 = (v67 as i64 + -1) as *mut u64;
        v71 = v55;
      }
      if *v66 == 0 {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringNtNtNtCsd3o7nXBhynO_6thread14item_projector8comments11SentCommentEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1s_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1y_(a1 + 0x1458,1,a1 + 0x1478,1);
      }
      v61 = 0;
      v77 = 0;
      v74 = ((v74 >> 0x3b | v74 << 5) ^ 0xff) * 0x517cc1b727220a95;
      v62 = *((a1 + 0x1458) as *mut *mut i64);
      v48 = *((a1 + 0x1460) as *mut u64);
      v46 = (v74 >> 0x38) as u8;
      v64 = v46 >> 1;
      loop {
        v74 &= v48;
        v54 = *((v62 as i64 + v74) as *mut i64);
        v82 = v54 as u8;
        v85 = ((v54 as u64) >> 8) as u8;
        v86 = ((v54 as u64) >> 0x10) as u8;
        v87 = ((v54 as u64) >> 0x18) as u8;
        v88 = ((v54 as u64) >> 0x20) as u8;
        v89 = ((v54 as u64) >> 0x28) as u8;
        v90 = ((v54 as u64) >> 0x30) as u8;
        v91 = ((v54 as u64) >> 0x38) as u8;
        v44 = CONCAT17(-(v91 == v64),CONCAT16(-(v90 == v64),CONCAT15(-(v89 == v64),CONCAT14(-(v88 == v64),CONCAT13(-(v87 == v64),CONCAT12(-(v86 == v64),CONCAT11(-(v85 == v64),-(v82 == v64)))))))) & 0x8080808080808080;
        if v44 != 0 {
          loop {
            v75 = (v44 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v44 >> 7 & 0xff00ff00ff00ff) << 8;
            v75 = (v75 & 0xffff0000ffff0000) >> 0x10 | (v75 & 0xffff0000ffff) << 0x10;
            v75 = v74 + ((LZCOUNT(v75 >> 0x20 | v75 << 0x20) as u64) >> 3) & v48;
            if (v53 == v62[v75 * -0x5a + -0x58] as *mut u64 && (v42 = v62[v75 * -0x5a + -0x59] as *mut (), memcmp(v78,v42,v53 as u64) == 0)) {
              memcpy(&mut v14,&mut v62[v75 * -0x5a + -0x57],0x2b8);
              memcpy(&mut v62[v75 * -0x5a + -0x57],&mut v15,0x2b0);
              *(&mut v62[v75 * -0x5a + -1] as *mut u8) = 0;
              if v28 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v28,1);
              }
              if v14 != 0x2 as *mut u64 {
                if v192 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v193,v192,1);
                }
                if v195._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v195._8_8_,v195._0_8_,1);
                }
                if (v203 != -1 && (v203 != 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v204,v203,1);
                }
                if v197 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36[0],v197,1);
                }
                if (v205 != -1 && (v205 != 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v206,v205,1);
                }
                if (v207 != -1 && (v207 != 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v208,v207,1);
                }
                v77 = v199;
                if v200 != 0 {
                  v65 = (v199 + 8) as *mut u64;
                  v54 = v200;
                  loop {
                    v47 = v65[-1];
                    if v47 != -1 && v47 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v65,v47,1);
                    }
                    v65 = &mut v65[6];
                    v54 -= 1;
                    if !(v54 != 0) {
                      break;
                    }
                  }
                }
                if v198 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v198 * 0x30,8);
                }
                if v201 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v202,v201,1);
                }
                if v16[0] != -1 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v16);
                }
              }
              /* kuna: unstructured goto to label_10506f3b8 */ panic!("kuna: unstructured goto to label_10506f3b8");
            }
            v44 = v44 - 1 & v44;
            if !(v44 != 0) {
              break;
            }
          }
        }
        v67 = v92;
        if v61 {
// label_10506f198:
          if NEON_umaxv(CONCAT17(-(v91 == 0xff),CONCAT16(-(v90 == 0xff),CONCAT15(-(v89 == 0xff),CONCAT14(-(v88 == 0xff),CONCAT13(-(v87 == 0xff),CONCAT12(-(v86 == 0xff),CONCAT11(-(v85 == 0xff),-(v82 == 0xff)))))))),1) & 1 != 0 {
            /* kuna: unstructured goto to label_10506f334 */ panic!("kuna: unstructured goto to label_10506f334");
          }
          v61 = 1;
          v92 = v67;
        }
        else {
          v44 = CONCAT17(-(v54 < 0),CONCAT16(-((v90 as u8) < b'\0'),CONCAT15(-((v89 as u8) < b'\0'),CONCAT14(-((v88 as u8) < b'\0'),CONCAT13(-((v87 as u8) < b'\0'),CONCAT12(-((v86 as u8) < b'\0'),CONCAT11(-((v85 as u8) < b'\0'),-((v82 as u8) < b'\0'))))))));
          if v44 != 0 {
            v44 = (v44 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v44 & 0x5555555555555555) << 1;
            v44 = (v44 & 0xcccccccccccccccc) >> 2 | (v44 & 0x3333333333333333) << 2;
            v44 = (v44 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v44 & 0xf0f0f0f0f0f0f0f) << 4;
            v44 = (v44 & 0xff00ff00ff00ff00) >> 8 | (v44 & 0xff00ff00ff00ff) << 8;
            v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
            v67 = (v74 + ((LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3) & v48) as *mut u64;
            /* kuna: unstructured goto to label_10506f198 */ panic!("kuna: unstructured goto to label_10506f198");
          }
          v61 = 0;
        }
        v77 += 8;
        v74 = v77 + v74;
      }
    }
    /* kuna: unstructured goto to label_10506fcb0 */ panic!("kuna: unstructured goto to label_10506fcb0");
  }
// label_10506fcb0:
  v74 = &mut v63[v56 as i64 * 0x56] as i64 - v72 as i64;
  if v74 != 0 {
    v74 /= 0x2b0;
    loop {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCsd3o7nXBhynO_6thread14item_projector8comments12WatchCommentEBH_(v72);
      v72 = &mut v72[0x56];
      v74 -= 1;
      if !(v74 != 0) {
        break;
      }
    }
  }
// label_10506fce8:
  if v57 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v57 as i64 * 0x2b0,8);
  }
  v54 = v100;
  v65 = v99;
  v77 = v13;
  if v93 != core::ptr::null_mut__ {
    if v76 != core::ptr::null_mut__ {
      v63 = &mut v73[1];
      v74 = *v73;
      v74 = CONCAT17(-(0 <= (v74 as i64)),CONCAT16(-(b'\0' <= ((v74 >> 0x30) as u8)),CONCAT15(-(b'\0' <= ((v74 >> 0x28) as u8)),CONCAT14(-(b'\0' <= ((v74 >> 0x20) as u8)),CONCAT13(-(b'\0' <= ((v74 >> 0x18) as u8)),CONCAT12(-(b'\0' <= ((v74 >> 0x10) as u8)),CONCAT11(-(b'\0' <= ((v74 >> 8) as u8)),-(b'\0' <= (v74 as u8))))))))) & 0x8080808080808080;
      v67 = 0x18 as *mut u64;
      v57 = v73;
      loop {
        while v74 == 0 {
          v56 = &mut v63[1];
          v74 = *v63;
          v57 = &mut v57[-0x18];
          v74 = CONCAT17(-(0 <= (v74 as i64)),CONCAT16(-(b'\0' <= ((v74 >> 0x30) as u8)),CONCAT15(-(b'\0' <= ((v74 >> 0x28) as u8)),CONCAT14(-(b'\0' <= ((v74 >> 0x20) as u8)),CONCAT13(-(b'\0' <= ((v74 >> 0x18) as u8)),CONCAT12(-(b'\0' <= ((v74 >> 0x10) as u8)),CONCAT11(-(b'\0' <= ((v74 >> 8) as u8)),-(b'\0' <= (v74 as u8))))))))) & 0x8080808080808080;
          v63 = v56;
        }
        v48 = (v74 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v74 >> 7 & 0xff00ff00ff00ff) << 8;
        v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
        v41 = ((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) as i32;
        if v57[-v41 as i64 * 3 + -3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57[-v41 as i64 * 3 + -2],v57[-v41 as i64 * 3 + -3],1);
        }
        v74 = v74 - 1 & v74;
        v76 = (v76 as i64 + -1) as *mut u64;
        if !(v76 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    v47 = v93 as i64 * 0x19 + 0x21;
    if v47 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v73[v93 as i64 * -3 + -3],v47,8);
    }
  }
  v63 = (v95 + v54) as *mut u64;
  v47 = v95;
  if v63 <= (0x61861861861861 as *mut u64) {
    /* kuna: unstructured goto to label_10506fdf8 */ panic!("kuna: unstructured goto to label_10506fdf8");
  }
  v83 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v83,v67);
    v47 = v49;
// label_10506fdf8:
    if v63 == core::ptr::null_mut__ {
      v268 = 0x8 as *mut u64;
      break;
    }
    v67 = (v63 as i64 * 0x150) as *mut u64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v83 = 8;
    v268 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v67,8) as i64;
    if !(v268 == core::ptr::null_mut__) {
      break;
    }
  }
  v269 = core::ptr::null_mut__;
  v18._0_16_ = v7._0_16_;
  v20 = v59;
  v101 = v58;
  v37 = 0;
  v154 = 0x8 as *mut i64;
  v70 = &mut v65[v54 * 0x2a];
  v155 = 0;
  v69 = v65; // branch-flip
  v28 = v63;
  if v54 != 0 {
    v68 = v65;
    loop {
      loop {
        v69 = &mut v68[0x2a];
        v63 = *v68 as *mut u64;
        memcpy(&mut v15,&mut v68[1],0x148);
        if v63 == 0xffffffffffffffff as *mut u64 {
          /* kuna: unstructured goto to label_10507034c */ panic!("kuna: unstructured goto to label_10507034c");
        }
        v14 = v63;
        memcpy(&mut v34,&mut v15,0x148);
        v68 = v69;
        if v63 != 0x4 as *mut u64 {
          break;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,v36);
        if v101 != core::ptr::null_mut__ {
          v48 = v124;
          v63 = v123;
          v74 = v124;
          if 8 <= v124 { // branch-flip
            v44 = 0;
            v56 = v123;
            loop {
              v57 = &mut v56[1];
              v44 = (*v56 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
              v74 -= 8;
              v56 = v57;
              if !(7 < v74) {
                break;
              }
            }
          }
          else {
            v44 = 0;
            v57 = v123;
          }
          v56 = v57;
          if 3 < v74 {
            v56 = (v57 as i64 + 4) as *mut u64;
            v44 = (*(v57 as *mut u32) as u64 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
            v74 -= 4;
          }
          while v74 != 0 {
            v57 = (v56 as i64 + 1) as *mut u64;
            v44 = (*(v56 as *mut u8) as u64 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
            v74 -= 1;
            v56 = v57;
          }
          v54 = 0;
          v44 = ((v44 >> 0x3b | v44 << 5) ^ 0xff) * 0x517cc1b727220a95;
          v80 = v18._0_8_;
          v84 = v18._8_8_;
          v46 = (v44 >> 0x39) as u8;
          v44 &= v18._8_8_;
          v83 = *((v18._0_8_ + v44) as *mut u64);
          v74 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v83 as u64) >> 8) as u8 == v46),-(v83 as u8 == v46)))))))) & 0x8080808080808080;
// label_10506ff74:
          if v74 != 0 {
            v75 = (v74 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v74 >> 7 & 0xff00ff00ff00ff) << 8;
            v75 = (v75 & 0xffff0000ffff0000) >> 0x10 | (v75 & 0xffff0000ffff) << 0x10;
            v81 = v80 + (v44 + ((LZCOUNT(v75 >> 0x20 | v75 << 0x20) as u64) >> 3) & v84) * -0x30;
            if v48 == *((v81 + -0x20) as *mut u64) {
              v42 = *((v81 + -0x28) as *mut *mut ());
              if memcmp(v63,v42,v48) == 0 {
                /* kuna: unstructured goto to label_105070070 */ panic!("kuna: unstructured goto to label_105070070");
              }
            }
            v74 = v74 - 1 & v74;
            /* kuna: unstructured goto to label_10506ff74 */ panic!("kuna: unstructured goto to label_10506ff74");
          }
          if NEON_umaxv(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 == 0 {
            v54 += 8;
            v44 = v44 + v54 & v84;
            v83 = *((v80 + v44) as *mut u64);
            v74 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v83 as u64) >> 8) as u8 == v46),-(v83 as u8 == v46)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_10506ff74 */ panic!("kuna: unstructured goto to label_10506ff74");
          }
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v35);
        v74 = v155;
        if v155 == v37 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v37);
        }
        v66 = &mut v154[v74 * 3];
        *v66 = v12 as i64;
        v66[1] = CONCAT71(v263,v31);
        v66[2] = v39 as i64;
        v155 = v74 + 1;
        v63 = v123;
        v48 = v124;
// label_105070070:
        v44 = v35;
        v74 = v48;
        if 8 <= v48 { // branch-flip
          v75 = 0;
          v56 = v63;
          loop {
            v57 = &mut v56[1];
            v75 = (*v56 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
            v74 -= 8;
            v56 = v57;
            if !(7 < v74) {
              break;
            }
          }
        }
        else {
          v75 = 0;
          v57 = v63;
        }
        v56 = v57;
        if 3 < v74 {
          v56 = (v57 as i64 + 4) as *mut u64;
          v75 = (*(v57 as *mut u32) as u64 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
          v74 -= 4;
        }
        while v74 != 0 {
          v57 = (v56 as i64 + 1) as *mut u64;
          v75 = (*(v56 as *mut u8) as u64 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
          v74 -= 1;
          v56 = v57;
        }
        v54 = 0;
        v78 = (((v75 >> 0x3b | v75 << 5) ^ 0xff) * 0x517cc1b727220a95) as *mut u64;
        v83 = v18._0_8_;
        v80 = v18._8_8_;
        v46 = ((v78 as u64) >> 0x38) as u8;
        v64 = v46 >> 1;
        v74 = v78 as u64 & v18._8_8_;
        v84 = *((v18._0_8_ + v74) as *mut u64);
        v42 = (CONCAT17(-(((v84 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v84 as u64) >> 8) as u8 == v64),-(v84 as u8 == v64)))))))) & 0x8080808080808080) as *mut ();
        if v42 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105070174 */ panic!("kuna: unstructured goto to label_105070174");
        }
// label_105070104:
        loop {
          v93 = v42;
          v75 = ((v93 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v93 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
          v75 = (v75 & 0xffff0000ffff0000) >> 0x10 | (v75 & 0xffff0000ffff) << 0x10;
          v57 = (v83 + (v74 + ((LZCOUNT(v75 >> 0x20 | v75 << 0x20) as u64) >> 3) & v80) * -0x30) as *mut u64;
          if (v57[-4] == v48 && (v42 = v57[-5] as *mut (), memcmp(v42,v63,v48) == 0)) {
            if v44 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v44,1);
            }
            /* kuna: unstructured goto to label_1050702ac */ panic!("kuna: unstructured goto to label_1050702ac");
          }
          v42 = (v93 as i64 - 1 & v93 as u64) as *mut ();
          if !(v42 != core::ptr::null_mut__) {
            break;
          }
        }
// label_105070174:
        if NEON_umaxv(CONCAT17(-(((v84 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v84 as u64) >> 8) as u8 == 0xff),-(v84 as u8 == 0xff)))))))),1) & 1 == 0 {
          /* kuna: unstructured goto to label_105070188 */ panic!("kuna: unstructured goto to label_105070188");
        }
        if v20 == core::ptr::null_mut__ {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtBU_3vec3VecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1s_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EB1M_(v18,1,&mut v38,1);
        }
        if v44 != 0xffffffffffffffff { // branch-flip
          v74 = v18._8_8_ & v78 as u64;
          v54 = *((v18._0_8_ + v74) as *mut i64);
          v75 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
          if v75 == 0 {
            v54 = 8;
            loop {
              v74 = v74 + v54 & v18._8_8_;
              v81 = *((v18._0_8_ + v74) as *mut i64);
              v75 = CONCAT17(-(v81 < 0),CONCAT16(-((((v81 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v81 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v81 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v81 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v81 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v81 as u64) >> 8) as u8) < b'\0'),-((v81 as u8) < b'\0'))))))));
              v54 += 8;
              if !(v75 == 0) {
                break;
              }
            }
          }
          v75 = (v75 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v75 & 0x5555555555555555) << 1;
          v75 = (v75 & 0xcccccccccccccccc) >> 2 | (v75 & 0x3333333333333333) << 2;
          v75 = (v75 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v75 & 0xf0f0f0f0f0f0f0f) << 4;
          v75 = (v75 & 0xff00ff00ff00ff00) >> 8 | (v75 & 0xff00ff00ff00ff) << 8;
          v75 = (v75 & 0xffff0000ffff0000) >> 0x10 | (v75 & 0xffff0000ffff) << 0x10;
          v75 = v74 + ((LZCOUNT(v75 >> 0x20 | v75 << 0x20) as u64) >> 3) & v18._8_8_;
          v74 = *((v18._0_8_ + v75) as *mut u8) as u64;
          if b'\0' <= *((v18._0_8_ + v75) as *mut u8) {
            v54 = *(v18._0_8_ as *mut i64);
            v74 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
            v74 = (v74 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v74 & 0x5555555555555555) << 1;
            v74 = (v74 & 0xcccccccccccccccc) >> 2 | (v74 & 0x3333333333333333) << 2;
            v74 = (v74 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v74 & 0xf0f0f0f0f0f0f0f) << 4;
            v74 = (v74 & 0xff00ff00ff00ff00) >> 8 | (v74 & 0xff00ff00ff00ff) << 8;
            v74 = (v74 & 0xffff0000ffff0000) >> 0x10 | (v74 & 0xffff0000ffff) << 0x10;
            v75 = (LZCOUNT(v74 >> 0x20 | v74 << 0x20) as u64) >> 3;
            v74 = *((v18._0_8_ + v75) as *mut u8) as u64;
          }
          v46 >>= 1;
          *((v18._0_8_ + v75) as *mut u8) = v46;
          *((v18._0_8_ + (v75 - 8 & v18._8_8_) + 8) as *mut u8) = v46;
          v57 = (v18._0_8_ + v75 * -6 * 8) as *mut u64;
          v57[-6] = v44;
          v57[-5] = v63 as u64;
          v57[-4] = v48;
          v57[-3] = 0;
          v57[-2] = 8;
          v57[-1] = 0;
          v20 = (v20 as i64 - (v74 & 1)) as *mut u64;
          v101 = (v101 as i64 + 1) as *mut u64;
        }
        else {
          v57 = v63;
        }
// label_1050702ac:
        memcpy(&mut v12,&mut v14,0x150);
        v74 = v57[-1];
        if v74 == v57[-3] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v57[-3]);
        }
        memcpy((v57[-2] + v74 * 0x150) as *mut (),&mut v12,0x150);
        v57[-1] = v74 + 1;
        if v69 == v70 {
          /* kuna: unstructured goto to label_105070380 */ panic!("kuna: unstructured goto to label_105070380");
        }
      }
      v63 = v269;
      if v269 == v28 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v28);
      }
      memmove((v268 as i64 + v63 as i64 * 0x150) as *mut (),&mut v14,0x150);
      v269 = (v63 as i64 + 1) as *mut u64;
      if !(v69 != v70) {
        break;
      }
    }
  }
  else {
// label_10507034c:
    if v70 as i64 - v69 as i64 != 0 {
      v74 = (v70 as i64 - v69 as i64) as u64 / 0x150;
      loop {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeEBF_(v69);
        v69 = &mut v69[0x2a];
        v74 -= 1;
        if !(v74 != 0) {
          break;
        }
      }
    }
  }
// label_105070380:
  if v77 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v77 * 0x150,8);
  }
  v69 = &mut v94[v47 * 0x2a];
  v65 = v94; // branch-flip
  if v47 != 0 {
    v70 = v94;
    loop {
      loop {
        v65 = &mut v70[0x2a];
        v63 = *v70 as *mut u64;
        if v63 == 0xffffffffffffffff as *mut u64 {
          /* kuna: unstructured goto to label_105070734 */ panic!("kuna: unstructured goto to label_105070734");
        }
        v12 = v63;
        memcpy(&mut v31,&mut v70[1],0x148);
        v70 = v65;
        if (0x2 as *mut u64) <= v63 {
          break;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v39);
        v50 = v269;
        v56 = v192;
        v57 = v34;
        v63 = v14;
        if v269 == v28 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v28);
        }
        memmove((v268 as i64 + v50 as i64 * 0x150) as *mut (),&mut v12,0x150);
        v269 = (v50 as i64 + 1) as *mut u64;
        v50 = v56;
        if 8 <= v56 { // branch-flip
          v74 = 0;
          v58 = v57;
          loop {
            v59 = &mut v58[1];
            v74 = (*v58 ^ (v74 >> 0x3b | v74 << 5)) * 0x517cc1b727220a95;
            v50 = &mut v50[-1];
            v58 = v59;
            if !((0x7 as *mut u64) < v50) {
              break;
            }
          }
        }
        else {
          v74 = 0;
          v59 = v57;
        }
        v58 = v59;
        if (0x3 as *mut u64) < v50 {
          v58 = (v59 as i64 + 4) as *mut u64;
          v74 = (*(v59 as *mut u32) as u64 ^ (v74 >> 0x3b | v74 << 5)) * 0x517cc1b727220a95;
          v50 = (v50 as i64 + -4) as *mut u64;
        }
        while v50 != core::ptr::null_mut__ {
          v59 = (v58 as i64 + 1) as *mut u64;
          v74 = (*(v58 as *mut u8) as u64 ^ (v74 >> 0x3b | v74 << 5)) * 0x517cc1b727220a95;
          v50 = (v50 as i64 + -1) as *mut u64;
          v58 = v59;
        }
        v77 = 0;
        v48 = ((v74 >> 0x3b | v74 << 5) ^ 0xff) * 0x517cc1b727220a95;
        v83 = v18._0_8_;
        v80 = v18._8_8_;
        v46 = (v48 >> 0x39) as u8;
        v48 &= v18._8_8_;
        v84 = *((v18._0_8_ + v48) as *mut u64);
        v74 = CONCAT17(-(((v84 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v84 as u64) >> 8) as u8 == v46),-(v84 as u8 == v46)))))))) & 0x8080808080808080;
        if v74 == 0 {
          /* kuna: unstructured goto to label_105070554 */ panic!("kuna: unstructured goto to label_105070554");
        }
        loop {
          v44 = (v74 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v74 >> 7 & 0xff00ff00ff00ff) << 8;
          v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
          v44 = v48 + ((LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3) & v80;
          v54 = v83 + v44 * -0x30;
          if (v56 == *((v54 + -0x20) as *mut *mut u64) && (v42 = *((v54 + -0x28) as *mut *mut ()), memcmp(v57,v42,v56 as u64) == 0)) {
            break;
          }
          v74 = v74 - 1 & v74;
          if v74 == 0 {
// label_105070554:
            loop {
              if NEON_umaxv(CONCAT17(-(((v84 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v84 as u64) >> 8) as u8 == 0xff),-(v84 as u8 == 0xff)))))))),1) & 1 != 0 {
                v47 = -1;
                /* kuna: unstructured goto to label_10507070c */ panic!("kuna: unstructured goto to label_10507070c");
              }
              v77 += 8;
              v48 = v48 + v77 & v80;
              v84 = *((v83 + v48) as *mut u64);
              v74 = CONCAT17(-(((v84 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v84 as u64) >> 8) as u8 == v46),-(v84 as u8 == v46)))))))) & 0x8080808080808080;
              if !(v74 == 0) {
                break;
              }
            }
          }
        }
        v77 = (((v44 * 0x30) as i64) >> 4) * -0x5555555555555555;
        v68 = (v83 + (v77 - 8 & v80)) as *mut u64;
        v80 = *v68;
        v84 = *((v83 + v77) as *mut u64);
        v74 = CONCAT17(-(((v84 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v84 as u64) >> 8) as u8 == 0xff),-(v84 as u8 == 0xff))))))));
        v74 = (v74 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v74 & 0x5555555555555555) << 1;
        v74 = (v74 & 0xcccccccccccccccc) >> 2 | (v74 & 0x3333333333333333) << 2;
        v74 = (v74 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v74 & 0xf0f0f0f0f0f0f0f) << 4;
        v74 = (v74 & 0xff00ff00ff00ff00) >> 8 | (v74 & 0xff00ff00ff00ff) << 8;
        v74 = (v74 & 0xffff0000ffff0000) >> 0x10 | (v74 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v74 >> 0x20 | v74 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v80 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v80 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v80 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v80 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v80 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v80 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v80 as u64) >> 8) as u8 == 0xff),-(v80 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v60 = 0x80;
        }
        else {
          v20 = (v20 as i64 + 1) as *mut u64;
          v60 = 0xff;
        }
        *((v83 + v77) as *mut u8) = v60;
        *(&mut v68[1] as *mut u8) = v60;
        v101 = (v101 as i64 + -1) as *mut u64;
        v77 = *((v54 + -0x30) as *mut i64);
        if v77 != -1 { // branch-flip
          v47 = *((v54 + -0x18) as *mut i64);
          v93 = *((v54 + -0x10) as *mut *mut ());
          v78 = *((v54 + -8) as *mut *mut u64);
          if v77 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v54 + -0x28) as *mut u64),v77,1);
          }
        }
        else {
          v47 = -1;
        }
// label_10507070c:
        if v63 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v63,1);
        }
        if v47 != -1 {
          if v78 <= ((v28 as i64 - v269 as i64) as *mut u64) { // branch-flip
            v63 = v269;
            if v78 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1050706c0 */ panic!("kuna: unstructured goto to label_1050706c0");
            }
          }
          else {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v28,v269,v78,8,0x150);
// label_1050706c0:
            v63 = v269;
            memcpy((v268 as i64 + v269 as i64 * 0x150) as *mut (),v93,v78 as i64 * 0x150);
          }
          v269 = (v63 as i64 + v78 as i64) as *mut u64;
          if v47 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v93,v47 * 0x150,8);
          }
        }
        if v65 == v69 {
          /* kuna: unstructured goto to label_105070768 */ panic!("kuna: unstructured goto to label_105070768");
        }
      }
      v63 = v269;
      if v269 == v28 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeE8grow_oneBQ_(&mut v28);
      }
      memmove((v268 as i64 + v63 as i64 * 0x150) as *mut (),&mut v12,0x150);
      v269 = (v63 as i64 + 1) as *mut u64;
      if !(v65 != v69) {
        break;
      }
    }
  }
  else {
// label_105070734:
    if v69 as i64 - v65 as i64 != 0 {
      v74 = (v69 as i64 - v65 as i64) as u64 / 0x150;
      loop {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeEBF_(v65);
        v65 = &mut v65[0x2a];
        v74 -= 1;
        if !(v74 != 0) {
          break;
        }
      }
    }
  }
// label_105070768:
  if v11 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v11 * 0x150,8);
  }
  v62 = v154;
  v74 = v37;
  v51 = &mut v154[v155 * 3];
  v66 = v154;
  if v155 == 0 {
// label_105070a58:
    v48 = v51 as i64 - v66 as i64;
    if v48 != 0 {
      v48 /= 0x18;
      v66 = &mut v66[1];
      loop {
        if v66[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v66,v66[-1],1);
        }
        v66 = &mut v66[3];
        v48 -= 1;
        if !(v48 != 0) {
          break;
        }
      }
    }
// label_105070aa0:
    if v74 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v74 * 0x18,8);
    }
    v7._8_8_ = v268 as u64;
    v7._0_8_ = v28 as u64;
    *a0 = v7._0_16_;
    *(a0[1] as *mut *mut u64) = v269;
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtBT_3vec3VecNtNtCsd3o7nXBhynO_6thread14item_projector10ItemChangeEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1L_(v18);
    return;
  }
  v45 = v154;
  v79 = v154;
// label_1050707c0:
  v66 = &mut v79[3];
  v77 = *v79;
  if v77 != -1 {
    v63 = v45[1] as *mut u64;
    v48 = v45[2];
    v44 = v48;
    if 8 <= v48 { // branch-flip
      v75 = 0;
      v56 = v63;
      loop {
        v57 = &mut v56[1];
        v75 = (*v56 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
        v44 -= 8;
        v56 = v57;
        if !(7 < v44) {
          break;
        }
      }
    }
    else {
      v75 = 0;
      v57 = v63;
    }
    v56 = v57;
    if 4 <= v44 {
      v56 = (v57 as i64 + 4) as *mut u64;
      v75 = (*(v57 as *mut u32) as u64 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
      v44 -= 4;
    }
    while v44 != 0 {
      v57 = (v56 as i64 + 1) as *mut u64;
      v75 = (*(v56 as *mut u8) as u64 ^ (v75 >> 0x3b | v75 << 5)) * 0x517cc1b727220a95;
      v44 -= 1;
      v56 = v57;
    }
    v54 = 0;
    v75 = ((v75 >> 0x3b | v75 << 5) ^ 0xff) * 0x517cc1b727220a95;
    v80 = v18._0_8_;
    v84 = v18._8_8_;
    v46 = (v75 >> 0x39) as u8;
    v75 &= v18._8_8_;
    v83 = *((v18._0_8_ + v75) as *mut u64);
    v44 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v83 as u64) >> 8) as u8 == v46),-(v83 as u8 == v46))))))));
    loop {
      v44 &= 0x8080808080808080;
      if v44 != 0 {
        loop {
          v43 = (v44 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v44 >> 7 & 0xff00ff00ff00ff) << 8;
          v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
          v43 = v75 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v84;
          v47 = v80 + v43 * -0x30;
          if (v48 == *((v47 + -0x20) as *mut u64) && (v42 = *((v47 + -0x28) as *mut *mut ()), memcmp(v63,v42,v48) == 0)) {
            v54 = (((v43 * 0x30) as i64) >> 4) * -0x5555555555555555;
            v65 = (v80 + (v54 - 8 & v84)) as *mut u64;
            v83 = *v65;
            v84 = *((v80 + v54) as *mut u64);
            v48 = CONCAT17(-(((v84 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v84 as u64) >> 8) as u8 == 0xff),-(v84 as u8 == 0xff))))))));
            v48 = (v48 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v48 & 0x5555555555555555) << 1;
            v48 = (v48 & 0xcccccccccccccccc) >> 2 | (v48 & 0x3333333333333333) << 2;
            v48 = (v48 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v48 & 0xf0f0f0f0f0f0f0f) << 4;
            v48 = (v48 & 0xff00ff00ff00ff00) >> 8 | (v48 & 0xff00ff00ff00ff) << 8;
            v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
            if 8 <= ((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
              v60 = 0x80;
            }
            else {
              v20 = (v20 as i64 + 1) as *mut u64;
              v60 = 0xff;
            }
            *((v80 + v54) as *mut u8) = v60;
            *(&mut v65[1] as *mut u8) = v60;
            v101 = (v101 as i64 + -1) as *mut u64;
            v54 = *((v47 + -0x30) as *mut i64);
            if v54 != -1 {
              v81 = *((v47 + -0x18) as *mut i64);
              v42 = *((v47 + -0x10) as *mut *mut ());
              v48 = *((v47 + -8) as *mut u64);
              if v54 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v47 + -0x28) as *mut u64),v54,1);
              }
              if v81 != -1 {
                if v48 <= ((v28 as i64 - v269 as i64) as u64) { // branch-flip
                  v57 = v269;
                  if v48 != 0 {
                    /* kuna: unstructured goto to label_1050709e0 */ panic!("kuna: unstructured goto to label_1050709e0");
                  }
                }
                else {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v28,v269,v48,8,0x150);
// label_1050709e0:
                  v57 = v269;
                  memcpy((v268 as i64 + v269 as i64 * 0x150) as *mut (),v42,v48 * 0x150);
                }
                v269 = (v57 as i64 + v48) as *mut u64;
                if v81 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v81 * 0x150,8);
                }
              }
            }
            /* kuna: unstructured goto to label_105070a20 */ panic!("kuna: unstructured goto to label_105070a20");
          }
          v44 = v44 - 1 & v44;
          if !(v44 != 0) {
            break;
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_105070a20 */ panic!("kuna: unstructured goto to label_105070a20");
      }
      v54 += 8;
      v75 = v75 + v54 & v84;
      v83 = *((v80 + v75) as *mut u64);
      v44 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v83 as u64) >> 8) as u8 == v46),-(v83 as u8 == v46))))))));
    }
  }
  /* kuna: unstructured goto to label_105070a58 */ panic!("kuna: unstructured goto to label_105070a58");
// label_10506f334:
  v74 = *((v62 as i64 + v67 as i64) as *mut u8) as u64;
  if b'\0' <= *((v62 as i64 + v67 as i64) as *mut u8) {
    v77 = *v62;
    v74 = CONCAT17(-(v77 < 0),CONCAT16(-((((v77 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v77 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v77 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v77 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v77 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v77 as u64) >> 8) as u8) < b'\0'),-((v77 as u8) < b'\0'))))))));
    v74 = (v74 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v74 & 0x5555555555555555) << 1;
    v74 = (v74 & 0xcccccccccccccccc) >> 2 | (v74 & 0x3333333333333333) << 2;
    v74 = (v74 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v74 & 0xf0f0f0f0f0f0f0f) << 4;
    v74 = (v74 & 0xff00ff00ff00ff00) >> 8 | (v74 & 0xff00ff00ff00ff) << 8;
    v74 = (v74 & 0xffff0000ffff0000) >> 0x10 | (v74 & 0xffff0000ffff) << 0x10;
    v67 = ((LZCOUNT(v74 >> 0x20 | v74 << 0x20) as u64) >> 3) as *mut u64;
    v74 = *((v62 as i64 + v67 as i64) as *mut u8) as u64;
  }
  v12 = v28;
  v263 = ((v268 as u64) >> 8) as [u8; 7];
  v31 = SUB81(v268,0);
  v39 = v269;
  memcpy(&mut v17,&mut v15,0x2b0);
  *((v62 as i64 + v67 as i64) as *mut u8) = v46 >> 1;
  *((v62 as i64 + (&mut v67[-1] as u64 & v48) + 8) as *mut u8) = v46 >> 1;
  *v66 = *v66 - (v74 & 1);
  *((a1 + 0x1470) as *mut i64) = *((a1 + 0x1470) as *mut i64) + 1;
  memcpy(&mut v62[v67 as i64 * -0x5a + -0x5a],&mut v12,0x2c8);
  *(&mut v62[v67 as i64 * -0x5a + -1] as *mut u8) = 0;
  v78 = v67;
// label_10506f3b8:
  v67 = v18 as *mut u64;
  v53 = v72;
  if v72 == &mut v63[v56 as i64 * 0x56] {
    /* kuna: unstructured goto to label_10506fce8 */ panic!("kuna: unstructured goto to label_10506fce8");
  }
  /* kuna: unstructured goto to label_10506f3c4 */ panic!("kuna: unstructured goto to label_10506f3c4");
// label_105070188:
  v54 += 8;
  v74 = v74 + v54 & v80;
  v84 = *((v83 + v74) as *mut u64);
  v42 = (CONCAT17(-(((v84 as u64) >> 0x38) as u8 == v64),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == v64),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == v64),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == v64),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == v64),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == v64),CONCAT11(-(((v84 as u64) >> 8) as u8 == v64),-(v84 as u8 == v64)))))))) & 0x8080808080808080) as *mut ();
  if v42 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105070104 */ panic!("kuna: unstructured goto to label_105070104");
  }
  /* kuna: unstructured goto to label_105070174 */ panic!("kuna: unstructured goto to label_105070174");
// label_105070a20:
  if v77 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v77,1);
  }
  v45 = v66;
  v79 = v66;
  if v66 == v51 {
    /* kuna: unstructured goto to label_105070aa0 */ panic!("kuna: unstructured goto to label_105070aa0");
  }
  /* kuna: unstructured goto to label_1050707c0 */ panic!("kuna: unstructured goto to label_1050707c0");
}
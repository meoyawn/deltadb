// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105232858
// Symbol: __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread26receive_agent_message_from
// Demangled: <thread::Thread>::receive_agent_message_from

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread26receive_agent_message_from(mut a0: *mut u16, mut a1: *mut u32, mut a2: *mut u32, mut a3: u64, mut a4: u64, mut a5: *mut u64, mut a6: *mut u32, mut a7: *mut i64, mut a8: u64, mut a9: *mut i64) // return-dupe
{
  let mut v1: u64; // x25 | x8
  let mut v2: *mut *mut u8; // stack - 0x100 | x9
  let mut v3: *mut [u8; 16]; // stack - 0x290 | stack - 0xa0 | stack - 0xb8 | stack - 0xc8 | stack - 0xd0 | x20 | x8
  let mut v4: *mut [u8; 16]; // stack - 0xa0 | stack - 0xb8 | stack - 0xc8 | stack - 0xd0 | x20 | x24
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x1f0 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x90
  let mut v6: [u8; 16]; // q0 | q1 | stack - 0x1e0 | stack - 0x3e0 | stack - 0x568 | stack - 0x570
  let mut v7: [u8; 16]; // q0 | stack - 0x3e1 | stack - 0x3e7 | stack - 0x760 | stack - 0x9a8 | stack - 0x9b0 | stack - 0x9b8 | x1 | x10 | x19 | x21 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x3e1 | stack - 0x3e7 | stack - 0x3e8 | stack - 0x3ec | stack - 0x3f0 | stack - 0x8b0 | stack - 0x988 | stack - 0x998 | x19 | x21 | x28 | x8 | x9
  let mut v9: i64; // x19 | x21
  let mut v10: [u8; 16]; // d1 | q1 | stack - 0x3b6 | stack - 0x3b8 | stack - 0x900
  let mut v11: [u8; 16]; // d1 | q1 | stack - 0x3b6 | stack - 0x3b8 | stack - 0x5e0
  let mut v12: [u8; 9]; // tmp
  let mut v13: u8; // stack - 0x3c9 | stack - 0x3f0 | w22
  let mut v14: u8; // stack - 0x3d1 | stack - 0x3f0 | w19
  let mut v15: [u8; 7]; // stack - 0x3d0
  let mut v16: u8; // stack - 0x3c8
  let mut v17: [u8; 7]; // stack - 0x3c7
  let mut v18: u16; // stack - 0x3b8
  let mut v19: [u8; 6]; // stack - 0x3b6
  let mut v20: u64; // stack - 0x260 | stack - 0x268 | stack - 0x3a0
  let mut v21: u64; // stack - 0x258 | stack - 0x260 | stack - 0x398
  let mut v22: u64; // stack - 0x250 | stack - 0x258 | stack - 0x388
  let mut v23: *mut i64; // stack - 0x210 | stack - 0x380
  let mut v24: u64; // stack - 0x248 | stack - 0x250 | stack - 0x378
  let mut v25: *mut u8; // stack - 0x278 | stack - 0x370 | x20 | x25
  let mut v26: u64; // stack - 0x240 | stack - 0x248 | stack - 0x368
  let mut v27: u64; // stack - 0x238 | stack - 0x240 | stack - 0x360
  let mut v28: u64; // stack - 0x230 | stack - 0x238 | stack - 0x358
  let mut v29: u64; // stack - 0x228 | stack - 0x230 | stack - 0x350
  let mut v30: u64; // stack - 0x218 | stack - 0x228 | stack - 0x348
  let mut v31: u64; // stack - 0x208 | stack - 0x218 | stack - 0x340
  let mut v32: u64; // stack - 0x1f8 | stack - 0x208 | stack - 0x338
  let mut v33: u64; // stack - 0x1c8 | stack - 0x1f8 | stack - 0x330
  let mut v34: u64; // stack - 0x1c0 | stack - 0x1c8 | stack - 0x328
  let mut v35: u64; // stack - 0x1b8 | stack - 0x1c0 | stack - 0x320
  let mut v36: u64; // stack - 0x1b0 | stack - 0x1b8 | stack - 0x318
  let mut v37: u64; // stack - 0x1a8 | stack - 0x1b0 | stack - 0x310
  let mut v38: u64; // stack - 0x198 | stack - 0x1a8 | stack - 0x308
  let mut v39: u64; // stack - 0x188 | stack - 0x198 | stack - 0x300
  let mut v40: u64; // stack - 0x178 | stack - 0x188 | stack - 0x2f8
  let mut v41: u64; // stack - 0x170 | stack - 0x178 | stack - 0x298
  let mut v42: u8; // stack - 0x280
  let mut v43: u32; // stack - 0x27f
  let mut v44: [u8; 3]; // stack - 0x27b
  let mut v45: u64; // stack - 0x168 | stack - 0x170 | stack - 0x270
  let mut v46: u64; // stack - 0x160 | stack - 0x168 | stack - 0x268
  let mut v47: u64; // stack - 0x158 | stack - 0x160 | stack - 0x260
  let mut v48: u64; // stack - 0x150 | stack - 0x158 | stack - 0x258
  let mut v49: u64; // stack - 0x148 | stack - 0x150 | stack - 0x250
  let mut v50: u64; // stack - 0x140 | stack - 0x148 | stack - 0x248
  let mut v51: u64; // stack - 0x138 | stack - 0x140 | stack - 0x240
  let mut v52: u64; // stack - 0x130 | stack - 0x138 | stack - 0x238
  let mut v53: u64; // stack - 0x128 | stack - 0x130 | stack - 0x230
  let mut v54: u64; // stack - 0x120 | stack - 0x128 | stack - 0x228
  let mut v55: *mut i64; // stack - 0x1a0 | stack - 0x220
  let mut v56: u64; // stack - 0x118 | stack - 0x120 | stack - 0x218
  let mut v57: *mut i64; // stack - 0x190 | stack - 0x210
  let mut v58: u64; // stack - 0x110 | stack - 0x118 | stack - 0x208
  let mut v59: u8; // stack - 0x200
  let mut v60: u32; // stack - 0x1ff
  let mut v61: [u8; 3]; // stack - 0x1fb
  let mut v62: u64; // stack - 0x108 | stack - 0x110 | stack - 0x1f8
  let mut v63: u64; // stack - 0x108 | stack - 0x1c8 | stack - 0xf0
  let mut v64: u64; // stack - 0x1c0 | stack - 0xe8 | stack - 0xf0
  let mut v65: u64; // stack - 0x1b8 | stack - 0xd8 | stack - 0xe8
  let mut v66: u64; // stack - 0x1b0 | stack - 0xc0 | stack - 0xd8
  let mut v67: u64; // stack - 0x1a8 | stack - 0xc0
  let mut v68: *mut i64; // stack - 0x1a0
  let mut v69: u64; // stack - 0x198
  let mut v70: *mut i64; // stack - 0x190
  let mut v71: u64; // stack - 0x188
  let mut v72: *mut u8; // stack - 0x180 | stack - 0xf8
  let mut v73: u64; // stack - 0x178
  let mut v74: u64; // stack - 0x170
  let mut v75: u64; // stack - 0x168
  let mut v76: u64; // stack - 0x160
  let mut v77: u64; // stack - 0x158
  let mut v78: u64; // stack - 0x150
  let mut v79: u64; // stack - 0x148
  let mut v80: u64; // stack - 0x140
  let mut v81: u64; // stack - 0x138
  let mut v82: u64; // stack - 0x130
  let mut v83: u64; // stack - 0x128
  let mut v84: u64; // stack - 0x120
  let mut v85: u64; // stack - 0x118
  let mut v86: u64; // stack - 0x110
  let mut v87: u64; // stack - 0x108
  let mut v88: *mut u8; // stack - 0xf8
  let mut v89: u64; // stack - 0xf0
  let mut v90: u64; // stack - 0xe8
  let mut v91: u64; // stack - 0xd8
  let mut v92: u64; // stack - 0xc0
  let mut v93: *mut u32; // stack - 0xb0
  let mut v94: u64; // stack - 0xa8
  let mut v95: u64; // stack - 0x98 | x25 | x26
  let mut v96: [u8; 16]; // stack - 0x90
  let mut v97: u64; // stack - 0x758 | stack - 0x9b8 | x10 | x8
  let mut v98: u32; // stack - 0x3f0 | w19 | w22 | w8
  let mut v99: *mut u8; // d1 | stack - 0x3c0
  let mut v100: *mut u32; // d0 | stack - 0x580 | stack - 0x9c8 | x19 | x23 | x8
  let mut v101: [u8; 16]; // q0 | stack - 0x3e1 | stack - 0x3e7 | stack - 0x3e8 | stack - 0x7f8 | stack - 0x800 | stack - 0x888 | w8 | x20 | x28 | x8
  let mut v102: i64; // stack - 0x898 | x1
  let mut v103: i64; // stack - 0x880 | x1 | x8
  let mut v104: i64; // stack - 0x868 | x1
  let mut v105: [u8; 16]; // q0 | stack - 0x760 | stack - 0x850 | x1
  let mut v106: i64; // stack - 0x830
  let mut v107: [u8; 21]; // stack - 0x816
  let mut v108: [u8; 16]; // q0 | stack - 0x960
  let mut v109: u8; // stack - 0x801 | w0
  let mut v110: *mut i64; // d0 | stack - 0x6d8 | stack - 0x8d0 | x8
  let mut v111: *mut i64; // d1 | stack - 0x6c8 | stack - 0x8c0 | x8
  let mut v112: i64; // d0 | stack - 0x738 | stack - 0x930 | x8
  let mut v113: u64; // stack - 0xa8 | x24 | x8
  let mut v114: [u8; 16]; // q0 | ram 0x1098ad080 | stack - 0xd0 | x9
  let mut v115: [u8; 16]; // stack - 0x90
  let mut v116: *mut u8; // stack - 0x370 | stack - 0x400 | x20 | x23 | x25
  let mut v117: u8; // stack - 0x3f1
  let mut v118: u64; // stack - 0x770 | stack - 0x828 | x8
  let mut v119: [u8; 17]; // stack - 0x71
  let mut v120: *mut i64; // d0 | d1 | stack - 0x390 | stack - 0x8d0 | x8
  let mut v121: *mut i64; // d0 | d1 | stack - 0x380 | stack - 0x8c0 | x8
  let mut v122: i64; // d0 | stack - 0x930 | x8
  let mut v123: i64; // stack - 0x3d8 | stack - 0x3e8 | stack - 0x7f0 | stack - 0x880 | stack - 0x930 | tmp_ldxn | x19 | x21 | x8
  let mut v124: i64; // stack - 0x970 | tmp_ldxn | x23 | x8
  let mut v125: *mut u32; // stack - 0x8a8 | x0 | x20 | x28
  let mut v126: *mut u8; // x0
  let mut v127: i64; // stack - 0x668 | stack - 0x680 | stack - 0x760 | stack - 0x830 | stack - 0x9b0 | tmp_ldxn | x1 | x11 | x19 | x20 | x24 | x26 | x8 | x9
  let mut v128: *mut i64; // stack + 0x0 | stack - 0x220 | stack - 0x390 | x24 | x8
  let mut v129: u64; // stack - 0x288 | stack - 0x98 | x25 | x26 | x8
  let mut v130: *mut u8; // d1 | stack - 0x3c0 | stack - 0xf8 | x10 | x19 | x20 | x23 | x8
  let mut v131: u64; // stack - 0x1f8 | stack - 0x298 | stack - 0x3b0 | stack - 0x3e1 | stack - 0x828 | stack - 0x8a0 | stack - 0x9a0 | x0 | x1 | x12 | x21 | x8
  let mut v132: *mut u64; // stack - 0x688 | stack - 0xe0 | x0 | x10 | x20 | x21
  let mut v133: *mut u8; // stack - 0x1d0 | stack - 0x278 | stack - 0x370 | stack - 0x400 | x20 | x23 | x25
  let mut v134: *mut u64; // stack - 0xe0 | x0 | x20 | x21
  let mut v135: u32; // w22
  let mut v136: *mut u32; // stack - 0x580 | stack - 0x800 | stack - 0x890 | stack - 0x968 | stack - 0x9c8 | stack - 0xb0 | x10 | x19 | x23 | x5 | x8
  let mut v137: *mut u8; // stack - 0x180 | stack - 0x1d0 | stack - 0x278 | x20 | x23
  let mut v138: *mut [u8; 16]; // stack - 0xa0 | x24
  let mut v139: u64; // d0 | stack - 0x270 | stack - 0x298 | stack - 0x3a8 | stack - 0x3d9 | stack - 0x758 | stack - 0x7f8 | stack - 0x888 | stack - 0xa8 | x21 | x24 | x28
  let mut v140: u64; // d0 | stack - 0x3f0 | stack - 0x760 | stack - 0x9b0 | x1 | x8
  let mut v141: u64; // q0 | stack - 0x268 | stack - 0x270 | stack - 0x3e8 | stack - 0x750 | stack - 0x9d0 | x10 | x8
  let mut v142: *mut u32; // stack - 0x580 | stack - 0x758 | stack - 0x9c8 | x23 | x8
  let mut v143: *mut u32; // stack - 0x3d0 | stack - 0x3e0 | stack - 0x9c0 | x0 | x20 | x28
  let mut v144: u64; // stack - 0x760 | stack - 0x9a8 | x8
  let mut v145: i64; // stack - 0x8b0 | stack - 0x998 | x19 | x21 | x9
  let mut v146: u64; // stack - 0x8a8 | stack - 0x988 | x28 | x8
  let mut v147: *mut u16; // stack - 0x980 | x20 | x21 | x8 | x9
  let mut v148: u64; // stack - 0x978 | x8 | x9
  let mut v149: i64; // stack - 0x800 | stack - 0x970 | x1 | x23 | x8
  let mut v150: *mut u32; // stack - 0x968 | x10 | x19 | x23 | x5 | x8
  let mut v151: [u8; 16]; // q1 | stack - 0x950
  let mut v152: [u8; 16]; // q0 | stack - 0x940
  let mut v153: u64; // q0 | stack - 0x928 | x9
  let mut v154: u64; // d0 | d1 | stack - 0x920
  let mut v155: u64; // q0 | q1 | stack - 0x918
  let mut v156: u64; // d0 | d1 | stack - 0x910
  let mut v157: u64; // q0 | q1 | stack - 0x908
  let mut v158: [u8; 16]; // d0 | q0 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x8f0 | x1
  let mut v159: u64; // d0 | d1 | stack - 0x3a0 | stack - 0x8e0
  let mut v160: u64; // q0 | q1 | stack - 0x398 | stack - 0x8d8
  let mut v161: u64; // q0 | q1 | stack - 0x388 | stack - 0x8c8
  let mut v162: u64; // q0 | q1 | stack - 0x378 | stack - 0x8b8
  let mut v163: u64; // stack - 0x8a0 | stack - 0x9a0 | x8
  let mut v164: *mut u32; // stack - 0x800 | stack - 0x890 | x23
  let mut v165: u64; // stack - 0x7f8 | stack - 0x888 | x28 | x8
  let mut v166: u64; // stack - 0x878
  let mut v167: u64; // stack - 0x870 | x10
  let mut v168: u64; // stack - 0x860
  let mut v169: u64; // stack - 0x750 | stack - 0x840 | x8
  let mut v170: u64; // stack - 0x828 | x8
  let mut v171: u64; // stack - 0x820 | x9
  let mut v172: i64; // stack - 0x570 | stack - 0x7f0 | x21 | x8
  let mut v173: u64; // stack - 0x768 | stack - 0x820 | x9
  let mut v174: u64; // d1 | stack - 0x750 | stack - 0x9d0 | x10 | x8
  let mut v175: [u8; 7]; // stack - 0x748
  let mut v176: u8; // stack - 0x3c8 | stack - 0x3d1 | stack - 0x741
  let mut v177: [u8; 7]; // stack - 0x3c7 | stack - 0x3d0 | stack - 0x740
  let mut v178: u8; // stack - 0x739
  let mut v179: u64; // q0 | stack - 0x730 | stack - 0x928
  let mut v180: u64; // d1 | stack - 0x728 | stack - 0x920
  let mut v181: u64; // q1 | stack - 0x720 | stack - 0x918
  let mut v182: u64; // d0 | stack - 0x718 | stack - 0x910
  let mut v183: u64; // q0 | stack - 0x710 | stack - 0x908
  let mut v184: u64; // d1 | stack - 0x708 | stack - 0x900
  let mut v185: u64; // q1 | stack - 0x700 | stack - 0x8f8
  let mut v186: u64; // d0 | stack - 0x6f8 | stack - 0x8f0
  let mut v187: i64; // q0 | stack - 0x6f0 | stack - 0x8e8 | x1
  let mut v188: u64; // d1 | stack - 0x6e8 | stack - 0x8e0
  let mut v189: u64; // q1 | stack - 0x6e0 | stack - 0x8d8
  let mut v190: u64; // q0 | stack - 0x6d0 | stack - 0x8c8
  let mut v191: u64; // q1 | stack - 0x6c0 | stack - 0x8b8
  let mut v192: u64; // d1 | stack - 0x6b8 | x8
  let mut v193: u64; // q1 | stack - 0x6b0 | x8
  let mut v194: u64; // d0 | stack - 0x6a8
  let mut v195: u64; // q0 | stack - 0x6a0
  let mut v196: u64; // stack - 0x698 | x8
  let mut v197: i64; // d0 | stack - 0x690 | x8
  let mut v198: *mut u64; // q0 | stack - 0x688 | x20
  let mut v199: i64; // d1 | stack - 0x680 | x19
  let mut v200: i64; // q1 | stack - 0x678 | x8
  let mut v201: i64; // d0 | stack - 0x670 | x8
  let mut v202: i64; // q0 | stack - 0x668 | x19
  let mut v203: [u8; 16]; // q1 | stack - 0x660 | stack - 0x898 | x1
  let mut v204: u64; // stack - 0x650 | stack - 0x888 | x8
  let mut v205: [u8; 16]; // q0 | stack - 0x648 | stack - 0x878 | stack - 0x880 | x1
  let mut v206: u64; // stack - 0x638 | stack - 0x870 | x10
  let mut v207: u64; // stack - 0x630 | stack - 0x990 | x19 | x2
  let mut v208: u64; // stack - 0x628 | x22 | x3
  let mut v209: *mut u8; // stack - 0x620 | x8
  let mut v210: *mut u8; // stack - 0x618 | x9
  let mut v211: *mut u8; // stack - 0x610 | x8
  let mut v212: u64; // d0 | stack - 0x600
  let mut v213: u64; // q0 | stack - 0x5f8
  let mut v214: u64; // d1 | stack - 0x5f0
  let mut v215: u64; // q1 | stack - 0x5e8
  let mut v216: u64; // d0 | stack - 0x5d0
  let mut v217: u64; // q0 | stack - 0x5c8
  let mut v218: u64; // d0 | stack - 0x3a0 | stack - 0x5c0
  let mut v219: u64; // q0 | stack - 0x398 | stack - 0x5b8
  let mut v220: *mut i64; // d1 | stack - 0x390 | stack - 0x5b0
  let mut v221: u64; // q1 | stack - 0x388 | stack - 0x5a8
  let mut v222: *mut i64; // d0 | stack - 0x380 | stack - 0x5a0
  let mut v223: u64; // q0 | stack - 0x378 | stack - 0x598
  let mut v224: u32; // stack - 0x408 | stack - 0x588 | w8
  let mut v225: [u8; 3]; // stack - 0x584
  let mut v226: *mut *const (); // q0 | stack - 0x578 | x9
  let mut v227: i64; // d1 | stack - 0x570 | x8
  let mut v228: u64; // q1 | stack - 0x568
  let mut v229: *mut u8; // d1 | stack - 0x3c0 | stack - 0x560
  let mut v230: u64; // q1 | stack - 0x558
  let mut v231: u64; // d0 | stack - 0x3b0 | stack - 0x550
  let mut v232: u64; // q0 | stack - 0x3a8 | stack - 0x548
  let mut v233: u64; // d0 | d1 | stack - 0x3a0 | stack - 0x540
  let mut v234: u64; // q0 | q1 | stack - 0x398 | stack - 0x538
  let mut v235: *mut i64; // d0 | d1 | stack - 0x390 | stack - 0x530
  let mut v236: u64; // q0 | q1 | stack - 0x388 | stack - 0x528
  let mut v237: *mut i64; // d1 | stack - 0x380 | stack - 0x520
  let mut v238: u64; // q1 | stack - 0x378 | stack - 0x518
  let mut v239: *mut u8; // d0 | stack - 0x370 | stack - 0x510
  let mut v240: u64; // q0 | stack - 0x368 | stack - 0x508
  let mut v241: u64; // d0 | d1 | stack - 0x360 | stack - 0x500
  let mut v242: u64; // q0 | q1 | stack - 0x358 | stack - 0x4f8
  let mut v243: u64; // d0 | d1 | stack - 0x350 | stack - 0x4f0
  let mut v244: u64; // q0 | q1 | stack - 0x348 | stack - 0x4e8
  let mut v245: u64; // d1 | stack - 0x340 | stack - 0x4e0
  let mut v246: u64; // q1 | stack - 0x338 | stack - 0x4d8
  let mut v247: u64; // d0 | stack - 0x330 | stack - 0x4d0
  let mut v248: u64; // q0 | stack - 0x328 | stack - 0x4c8
  let mut v249: u64; // d0 | d1 | stack - 0x320 | stack - 0x4c0
  let mut v250: u64; // q0 | q1 | stack - 0x318 | stack - 0x4b8
  let mut v251: u64; // d0 | d1 | stack - 0x310 | stack - 0x4b0
  let mut v252: u64; // q0 | q1 | stack - 0x308 | stack - 0x4a8
  let mut v253: u64; // d0 | stack - 0x300 | stack - 0x4a0
  let mut v254: u64; // q0 | stack - 0x2f8 | stack - 0x498
  let mut v255: u32; // stack - 0x1ff | stack - 0x488 | w10
  let mut v256: [u8; 3]; // stack - 0x484
  let mut v257: u64; // d0 | stack - 0x480 | stack - 0x600
  let mut v258: u64; // q0 | stack - 0x478 | stack - 0x5f8
  let mut v259: u64; // d1 | stack - 0x470 | stack - 0x5f0
  let mut v260: u64; // q1 | stack - 0x468 | stack - 0x5e8
  let mut v261: u64; // d1 | stack - 0x460 | stack - 0x5e0
  let mut v262: u64; // q1 | stack - 0x458 | stack - 0x5d8
  let mut v263: u64; // d0 | stack - 0x450 | stack - 0x5d0
  let mut v264: u64; // q0 | stack - 0x448 | stack - 0x5c8
  let mut v265: u64; // d0 | stack - 0x440 | stack - 0x5c0
  let mut v266: u64; // q0 | stack - 0x438 | stack - 0x5b8
  let mut v267: *mut i64; // d1 | stack - 0x430 | stack - 0x5b0
  let mut v268: u64; // q1 | stack - 0x428 | stack - 0x5a8
  let mut v269: *mut i64; // d0 | stack - 0x420 | stack - 0x5a0
  let mut v270: u64; // q0 | stack - 0x418 | stack - 0x598
  let mut v271: u32; // stack - 0x27f | stack - 0x408 | stack - 0x588 | w11 | w8
  let mut v272: [u8; 3]; // stack - 0x404 | stack - 0x584
  let mut v273: u32; // stack - 0x3ec | stack - 0x485 | stack - 0x585 | w8
  let mut v274: u8; // stack - 0x3d8 | stack - 0x3e8 | w10
  let mut v275: [u8; 6]; // stack - 0x3d7 | stack - 0x3e7
  let mut v276: u8; // stack - 0x3d1 | stack - 0x3e1
  let mut v277: [u8; 7]; // stack - 0x3d0 | stack - 0x3e0
  let mut v278: u8; // stack - 0x3c9 | stack - 0x3d9
  let mut v279: u8; // stack - 0x3d8 | stack - 0x3e1 | stack - 0x3e8
  let mut v280: [u8; 6]; // stack - 0x3d7 | stack - 0x3e7
  let mut v281: u8; // stack - 0x3c8 | stack - 0x3d1 | stack - 0x741
  let mut v282: [u8; 7]; // stack - 0x3c7 | stack - 0x3d0 | stack - 0x740
  let mut v283: u8; // stack - 0x3c9
  let mut v284: u8; // stack - 0x3c8
  let mut v285: [u8; 7]; // stack - 0x3c7
  let mut v286: u16; // stack - 0x3b8
  let mut v287: [u8; 6]; // stack - 0x3b6
  let mut v288: u64; // d0 | stack - 0x3b0 | stack - 0x5d0
  let mut v289: u64; // q0 | stack - 0x3a8 | stack - 0x5c8
  let mut v290: u64; // d0 | stack - 0x3a0
  let mut v291: u64; // q0 | stack - 0x398
  let mut v292: *mut i64; // d1 | stack - 0x390
  let mut v293: u64; // q1 | stack - 0x388
  let mut v294: *mut i64; // d0 | d1 | stack - 0x380
  let mut v295: u64; // q0 | q1 | stack - 0x378
  let mut v296: *mut u8; // d0 | stack - 0x370 | x20 | x25
  let mut v297: u64; // q0 | stack - 0x368
  let mut v298: u64; // d0 | stack - 0x360
  let mut v299: u64; // q0 | stack - 0x358
  let mut v300: u64; // d1 | stack - 0x350
  let mut v301: u64; // q1 | stack - 0x348
  let mut v302: u64; // d1 | stack - 0x340
  let mut v303: u64; // q1 | stack - 0x338
  let mut v304: u64; // d0 | stack - 0x330
  let mut v305: u64; // q0 | stack - 0x328
  let mut v306: u64; // d0 | stack - 0x320
  let mut v307: u64; // q0 | stack - 0x318
  let mut v308: u64; // d1 | stack - 0x310
  let mut v309: u64; // q1 | stack - 0x308
  let mut v310: u64; // d0 | stack - 0x300
  let mut v311: u64; // q0 | stack - 0x2f8
  let mut v312: u64; // stack - 0x298 | stack - 0xa8 | x8
  let mut v313: *mut [u8; 16]; // d0 | stack - 0x290 | stack - 0xa0
  let mut v314: u64; // q0 | stack - 0x288 | stack - 0x98
  let mut v315: u8; // stack - 0x280 | stack - 0x3f0 | w22
  let mut v316: u32; // stack - 0x27f | stack - 0x408 | w11
  let mut v317: [u8; 3]; // stack - 0x27b | stack - 0x404
  let mut v318: *mut u8; // stack - 0x278
  let mut v319: u64; // d0 | stack - 0x270 | stack - 0x480
  let mut v320: u64; // q0 | stack - 0x268 | stack - 0x478
  let mut v321: u64; // d1 | stack - 0x260 | stack - 0x470
  let mut v322: u64; // q1 | stack - 0x258 | stack - 0x468
  let mut v323: u64; // d1 | stack - 0x250 | stack - 0x460
  let mut v324: u64; // q1 | stack - 0x248 | stack - 0x458
  let mut v325: u64; // d0 | stack - 0x240 | stack - 0x450
  let mut v326: u64; // q0 | stack - 0x238 | stack - 0x448
  let mut v327: u64; // d0 | stack - 0x230 | stack - 0x440
  let mut v328: u64; // q0 | stack - 0x228 | stack - 0x438
  let mut v329: *mut i64; // d1 | stack - 0x220 | stack - 0x430
  let mut v330: u64; // q1 | stack - 0x218 | stack - 0x428
  let mut v331: *mut i64; // d0 | stack - 0x210 | stack - 0x420
  let mut v332: u64; // q0 | stack - 0x208 | stack - 0x418
  let mut v333: u8; // stack - 0x200 | stack - 0x3f0 | w19
  let mut v334: u32; // stack - 0x1ff | stack - 0x488 | w10
  let mut v335: [u8; 3]; // stack - 0x1fb | stack - 0x484
  let mut v336: u64; // stack - 0x1f8
  let mut v337: [u8; 16]; // stack - 0x1f0
  let mut v338: [u8; 16]; // stack - 0x1e0
  let mut v339: *mut u8; // d1 | stack - 0x1d0 | stack - 0x560
  let mut v340: u64; // q1 | stack - 0x1c8 | stack - 0x558
  let mut v341: u64; // d0 | stack - 0x1c0 | stack - 0x550
  let mut v342: u64; // q0 | stack - 0x1b8 | stack - 0x548
  let mut v343: u64; // d1 | stack - 0x1b0 | stack - 0x540
  let mut v344: u64; // q1 | stack - 0x1a8 | stack - 0x538
  let mut v345: *mut i64; // d0 | stack - 0x1a0 | stack - 0x530
  let mut v346: u64; // q0 | stack - 0x198 | stack - 0x528
  let mut v347: *mut i64; // d1 | stack - 0x190 | stack - 0x520
  let mut v348: u64; // q1 | stack - 0x188 | stack - 0x518
  let mut v349: *mut u8; // d0 | stack - 0x180 | stack - 0x510
  let mut v350: u64; // q0 | stack - 0x178 | stack - 0x508
  let mut v351: u64; // d1 | stack - 0x170 | stack - 0x500
  let mut v352: u64; // q1 | stack - 0x168 | stack - 0x4f8
  let mut v353: u64; // d0 | stack - 0x160 | stack - 0x4f0
  let mut v354: u64; // q0 | stack - 0x158 | stack - 0x4e8
  let mut v355: u64; // d1 | stack - 0x150 | stack - 0x4e0
  let mut v356: u64; // q1 | stack - 0x148 | stack - 0x4d8
  let mut v357: u64; // d0 | stack - 0x140 | stack - 0x4d0
  let mut v358: u64; // q0 | stack - 0x138 | stack - 0x4c8
  let mut v359: u64; // d1 | stack - 0x130 | stack - 0x4c0
  let mut v360: u64; // q1 | stack - 0x128 | stack - 0x4b8
  let mut v361: u64; // d0 | stack - 0x120 | stack - 0x4b0
  let mut v362: u64; // q0 | stack - 0x118 | stack - 0x4a8
  let mut v363: u64; // d0 | stack - 0x110 | stack - 0x4a0
  let mut v364: u64; // q0 | stack - 0x108 | stack - 0x498
  let mut v365: *mut *mut u8; // stack - 0x100
  let mut v366: *mut u8; // stack - 0xf8
  let mut v367: u64; // stack - 0x758 | stack - 0x9b8 | stack - 0xf0 | x10 | x8
  let mut v368: u64; // stack - 0x750 | stack - 0x9d0 | stack - 0xe8 | x10 | x8
  let mut v369: *mut u64; // stack - 0xe0
  let mut v370: u64; // stack - 0xd8
  let mut v371: u64; // d1 | ram 0x1098ad090 | stack - 0xa8 | stack - 0xc0 | x24
  let mut v372: *mut [u8; 16]; // stack - 0xb8
  let mut v373: *mut u32; // stack - 0xb0
  let mut v374: *mut [u8; 16]; // d0 | stack - 0xa0 | stack - 0xc8 | stack - 0xd0 | x20
  let mut v375: u64; // q0 | stack - 0x98 | x25 | x26
  
  v128 = a9;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_13buffer_anchor12BufferAnchorENCNvMsg_NtBR_9subagentsNtBR_6Thread33materialized_agent_message_anchor0EBR_(&mut v98,&mut a1[4],a4);
  if v98 as u8 != 0xff {
    *a0 = 0x100;
    v127 = *v128;
    if v127 == -1 || v127 == 0 {
      /* kuna: unstructured goto to label_1052328e4 */ panic!("kuna: unstructured goto to label_1052328e4");
    }
// label_1052328d8:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128[1],v127,1);
    /* kuna: unstructured goto to label_1052328e4 */ panic!("kuna: unstructured goto to label_1052328e4");
  }
  v136 = a6;
  if *a1 & 1 == 0 {
    /* kuna: unstructured goto to label_105232b2c */ panic!("kuna: unstructured goto to label_105232b2c");
  }
  v127 = *(&mut a1[0x4c8] as *mut i64);
  if 0x7fffffffffffffff <= *((v127 + 0x10) as *mut u64) {
// label_1052339c0:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aac98);
// label_1052339cc:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aacb0);
// label_1052339d8:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyRepositoryDeltaVersionErrorDiffAnchorkey__InsertionIdis_basePointrowcolumnSaved_location_keys_must_contain_12_or_32_bytes_,0x37,v119,0x1098ad3b8,0x1098adec8);
// label_1052339fc:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v98);
    *(&mut v147[4] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread(_unsupported_agent_message_kindcompletedstoppedunsupported_agent_completion_statusthe_composer_boundary_is_not_visiblenot_a_subthreadcould_not_anchor_the_received_message_s_preceding_separatorcould_not_anchor_the_end_of_the_preceding_separatorthe_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_,0x1e,&mut v98);
    *(v147 as *mut u8) = 1;
    if ((v103 - 1) as u64) <= 0xfffffffffffffffd {
// label_105233a3c:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v166,v103,1);
    }
// label_105233a48:
    if v102 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v102,1);
    }
    if v149 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v149,1);
    }
    if v145 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v146,v145,1);
    }
    a6 = v150;
    if v148 == 4 {
      if (v158._8_8_ != -1 && (v158._8_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v159,v158._8_8_,1);
      }
      if v120 != core::ptr::null_mut__ {
        v127 = *v120;
        *v120 = v127 + -1;
        LORelease();
        if v127 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v120);
        }
        v127 = *v121;
        *v121 = v127 + -1;
        LORelease();
        if v127 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v121);
        }
      }
      if v122 != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread7harness13AgentIdentityEBF_(&mut v122);
      }
    }
// label_1052328e4:
    v132 = a7[1] as *mut u64;
    v127 = a7[2];
    if v127 != 0 {
      v134 = v132;
      loop {
        v123 = *(*v134 as *mut i64);
        *(*v134 as *mut i64) = v123 + -1;
        LORelease();
        if v123 != 1 { // branch-flip
          v123 = *(v134[2] as *mut i64);
          *(v134[2] as *mut i64) = v123 + -1;
          LORelease();
          if v123 != 1 {
            /* kuna: unstructured goto to label_105232934 */ panic!("kuna: unstructured goto to label_105232934");
          }
// label_105232970:
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v134[2]);
          v123 = *(v134[4] as *mut i64);
          *(v134[4] as *mut i64) = v123 + -1;
          LORelease();
          if v123 == 1 {
            /* kuna: unstructured goto to label_105232948 */ panic!("kuna: unstructured goto to label_105232948");
          }
// label_10523298c:
          v123 = v134[0xb];
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v134);
          v123 = *(v134[2] as *mut i64);
          *(v134[2] as *mut i64) = v123 + -1;
          LORelease();
          if v123 == 1 {
            /* kuna: unstructured goto to label_105232970 */ panic!("kuna: unstructured goto to label_105232970");
          }
// label_105232934:
          v123 = *(v134[4] as *mut i64);
          *(v134[4] as *mut i64) = v123 + -1;
          LORelease();
          if v123 != 1 {
            /* kuna: unstructured goto to label_10523298c */ panic!("kuna: unstructured goto to label_10523298c");
          }
// label_105232948:
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v134[4]);
          v123 = v134[0xb];
        }
        if v123 != 0 {
          (**((v123 + 0x20) as *mut *mut *const ()))(v134[0xe],v134[0xc],v134[0xd]);
        }
        v134 = &mut v134[0xf];
        v127 -= 1;
        if !(v127 != 0) {
          break;
        }
      }
    }
    if *a7 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,*a7 * 0x78,8);
    }
    v127 = a7[4];
    v123 = a7[5];
    if v123 != 0 {
      v132 = (v127 + 0x18) as *mut u64;
      loop {
        v128 = v132[-3] as *mut i64;
        v124 = *v128;
        *v128 = v124 + -1;
        LORelease();
        if v124 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v132[-3]);
        }
        if *(&mut v132[-1] as *mut u8) != b'\0' {
          v124 = *(*v132 as *mut i64);
          *(*v132 as *mut i64) = v124 + -1;
          LORelease();
          if v124 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v132);
          }
        }
        v132 = &mut v132[5];
        v123 -= 1;
        if !(v123 != 0) {
          break;
        }
      }
    }
    if a7[3] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,a7[3] * 0x28,8);
    }
    if *(a6 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a6[2] as *mut u64),*(a6 as *mut i64),1);
    }
    v129 = *a5;
    v127 = v129 - 4;
    if v129 <= 3 {
      v127 = 1;
    }
    if v127 != 0 {
      if (v127 == 1 && (v129 != 3)) {
        return;
      }
      (**((a5[1] + 0x20) as *mut *mut *const ()))(a5[4],a5[2],a5[3]);
      return;
    }
    return;
  }
  v130 = *(&mut a1[2] as *mut *mut u8);
  v139 = *((v127 + 0x460) as *mut u64);
  v280 = ((v139 as u64) >> 0x10) as [u8; 6];
  v279 = ((v139 as u64) >> 8) as u8;
  v278 = v139 as u8;
  v282 = ((*((v127 + 0x468) as *mut u64) as u64) >> 8) as [u8; 7];
  v177 = v282;
  v281 = *((v127 + 0x468) as *mut u64) as u8;
  v131 = *((v127 + 0xc0) as *mut u64);
  v277 = ((v131 as u64) >> 8) as [u8; 7];
  v140 = *(((v127 + 0xb1) as *mut [u8; 9]) as *mut u64);
  v141 = *((v127 + 0xb9) as *mut u64);
  v12 = *((v127 + 0xb1) as *mut [u8; 9]);
  v273 = ((v140 as u64) >> 0x20) as u32;
  v98 = v140 as u32;
  v276 = ((v141 as u64) >> 0x38) as u8;
  v275 = ((v141 as u64) >> 8) as [u8; 6];
  v274 = v141 as u8;
  v7._9_6_ = v275;
  v7._0_9_ = v12;
  v7[0xf] = v276;
  v174 = CONCAT17(v278,v277);
  v175 = ((v139 as u64) >> 8) as [u8; 7];
  v176 = v281;
  if *((v127 + 0xb0) as *mut u8) != 0x2 {
    v273 = ((*((v127 + 0xa8) as *mut u64) as u64) >> 0x20) as u32;
    v98 = *((v127 + 0xa8) as *mut u64) as u32;
    v279 = v276;
    v278 = ((v141 as u64) >> 0x30) as u8;
    v277 = CONCAT52(((v141 as u64) >> 8) as [u8; 5],((v12 as [u8; 9]) >> 0x38) as i16);
    v276 = ((v12 as [u8; 9]) >> 0x30) as u8;
    v275 = v12 as [u8; 6];
    v13 = ((v139 as u64) >> 0x38) as u8;
    v282 = v139 as [u8; 7];
    v280 = ((v131 as u64) >> 8) as [u8; 6];
    v274 = *((v127 + 0xb0) as *mut u8);
    v14 = ((v131 as u64) >> 0x38) as u8;
    if __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatebNCNvMsg_NtBR_9subagentsNtBR_6Thread26receive_agent_message_from0EBR_(&mut a1[0x268],&mut v99) & 1 == 0 {
      /* kuna: unstructured goto to label_105232b2c */ panic!("kuna: unstructured goto to label_105232b2c");
    }
    v131 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread(_Message_not_delivered__the_subagent_s_completion_is_still_being_integrated__If_integration_has_failed__use_Retry_or_stop_the_child_before_sending_more_work__Otherwise__send_an_explicit_follow_up_after_completion_the_message_sender_actor_is_missing_its_model_metadataunsupported_agent_message_kindcompletedstoppedunsupported_agent_completion_statusthe_composer_boundary_is_not_visiblenot_a_subthreadcould_not_anchor_the_received_message_s_preceding_separatorcould_not_anchor_the_end_of_the_preceding_separatorthe_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_,0xd4);
// label_105233b50:
    *(&mut a0[4] as *mut u64) = v131;
    *(a0 as *mut u8) = 1;
    v127 = *v128;
    if v127 == -1 || v127 == 0 {
      /* kuna: unstructured goto to label_1052328e4 */ panic!("kuna: unstructured goto to label_1052328e4");
    }
    /* kuna: unstructured goto to label_1052328d8 */ panic!("kuna: unstructured goto to label_1052328d8");
  }
// label_105232b2c:
  v127 = *(&mut a2[0x264] as *mut i64);
  if 0x7fffffffffffffff <= *((v127 + 0x10) as *mut u64) {
    /* kuna: unstructured goto to label_1052339c0 */ panic!("kuna: unstructured goto to label_1052339c0");
  }
  v152._0_16_ = *((v127 + 0x460) as *mut [u8; 16]);
  if 0x7fffffffffffffff <= *((v127 + 0x10) as *mut u64) {
    /* kuna: unstructured goto to label_1052339cc */ panic!("kuna: unstructured goto to label_1052339cc");
  }
  v108._0_16_ = *((v127 + 0xa8) as *mut [u8; 16]);
  v151._0_16_ = *((v127 + 0xb8) as *mut [u8; 16]);
  v148 = *a5;
  v127 = v148 - 4;
  v147 = a0;
  v150 = a6;
  if v127 == 0 {
    __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBR_15message_segment18AgentActorMetadataENCNvMsF_BR_NtBR_6Thread20agent_actor_metadata0EBR_(&mut v98,&mut a2[4],a3);
    v123 = CONCAT44(v273,v98);
    if v123 == -2 {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
      v131 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread(_the_message_sender_actor_is_missing_its_model_metadataunsupported_agent_message_kindcompletedstoppedunsupported_agent_completion_statusthe_composer_boundary_is_not_visiblenot_a_subthreadcould_not_anchor_the_received_message_s_preceding_separatorcould_not_anchor_the_end_of_the_preceding_separatorthe_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_,0x36,v7);
      /* kuna: unstructured goto to label_105233b50 */ panic!("kuna: unstructured goto to label_105233b50");
    }
    v153 = CONCAT17(v276,CONCAT61(v275,v274));
    v159 = v290;
    v160 = v291;
    v120 = v292;
    v161 = v293;
    v121 = v294;
    v162 = v295;
    v154 = CONCAT17(v278,v277);
    v155 = CONCAT17(v281,CONCAT61(v280,v279));
    v156 = CONCAT17(v283,v282);
    v157 = CONCAT71(v285,v284);
    v158._8_8_ = v289;
    v158._0_8_ = v288;
    v10._8_2_ = v286;
    v10._0_8_ = v99 as u64;
    v10._10_6_ = v287;
    v122 = v123;
    if a8 & 1 != 0 {
      /* kuna: unstructured goto to label_105232bd0 */ panic!("kuna: unstructured goto to label_105232bd0");
    }
// label_105232c84:
    if *a2 & 1 == 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v125 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
      if v125 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v125 = 0x746f6f72;
      v8._8_8_ = v125 as u64;
      v8._0_8_ = 4;
      v163 = 4;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v143 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
      if v143 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
      }
      v144 = 0;
      *v143 = 0x746f6f52;
      v149 = 4;
      v123 = 4;
      /* kuna: unstructured goto to label_105232d9c */ panic!("kuna: unstructured goto to label_105232d9c");
    }
    v136 = *(&mut a2[2] as *mut *mut u32);
    v273 = 0;
    v98 = 0;
    v276 = b'\0';
    v275 = 0;
    v274 = 0x1;
    v278 = 0;
    v277 = 0;
    v7._8_8_ = __RNvXs6_NtNtCs8Mbv00yxnRz_4core3fmt3numjNtB7_8LowerHex3fmt as u64;
    v7._0_8_ = &mut v100 as u64;
    v100 = v136;
    if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v98,0x1098ade98,0x1090f743e,v7) == 0 {
      v8._4_4_ = v273;
      v8._0_4_ = v98;
      v8[8] = v274;
      v8._9_6_ = v275;
      v8[0xf] = v276;
      v163 = CONCAT17(v278,v277);
      v273 = 0;
      v98 = 0;
      v276 = b'\0';
      v275 = 0;
      v274 = 0x1;
      v278 = 0;
      v277 = 0;
      v7._8_8_ = __RNvXs6_NtNtCs8Mbv00yxnRz_4core3fmt3numjNtB7_8LowerHex3fmt as u64;
      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v98,0x1098ade98,0x1090f743e,v7) == 0 {
        v149 = CONCAT44(v273,v98);
        v143 = CONCAT17(v276,CONCAT61(v275,v274)) as *mut u32;
        v144 = 1;
        v123 = CONCAT17(v278,v277);
        v142 = v136;
        /* kuna: unstructured goto to label_105232d9c */ panic!("kuna: unstructured goto to label_105232d9c");
      }
    }
    /* kuna: unstructured goto to label_1052339d8 */ panic!("kuna: unstructured goto to label_1052339d8");
  }
  v122 = -2;
  if a8 & 1 == 0 {
    /* kuna: unstructured goto to label_105232c84 */ panic!("kuna: unstructured goto to label_105232c84");
  }
// label_105232bd0:
  v123 = *(&mut a2[0x264] as *mut i64);
  if 0x7fffffffffffffff <= *((v123 + 0x10) as *mut u64) {
    /* kuna: unstructured goto to label_1052339c0 */ panic!("kuna: unstructured goto to label_1052339c0");
  }
  v5._0_16_ = *((v123 + 0x460) as *mut [u8; 16]);
  v285 = SUB167(v5._0_16_,9);
  v284 = SUB161(v5._0_16_,8);
  v283 = SUB161(v5._0_16_,7);
  v282 = SUB167(v5._0_16_,0);
  if 0x7fffffffffffffff <= *((v123 + 0x10) as *mut u64) {
    /* kuna: unstructured goto to label_1052339cc */ panic!("kuna: unstructured goto to label_1052339cc");
  }
  v5._0_16_ = *((v123 + 0xa8) as *mut [u8; 16]);
  v6._0_16_ = *((v123 + 0xb8) as *mut [u8; 16]);
  v276 = SUB161(v5._0_16_,0xf);
  v275 = SUB166(v5._0_16_,9);
  v274 = SUB161(v5._0_16_,8);
  v273 = SUB164(v5._0_16_,4);
  v98 = SUB164(v5._0_16_,0);
  v281 = SUB161(v6._0_16_,0xf);
  v280 = SUB166(v6._0_16_,9);
  v279 = SUB161(v6._0_16_,8);
  v278 = SUB161(v6._0_16_,7);
  v277 = SUB167(v6._0_16_,0);
  v100 = core::ptr::null_mut__;
  v226 = 0x1 as *mut *const ();
  v227 = 0;
  v174 = 0x60000020;
  v7._8_8_ = 0x1098ade98;
  v7._0_8_ = &mut v100 as u64;
  if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v98,v7) != 0 {
    /* kuna: unstructured goto to label_1052339d8 */ panic!("kuna: unstructured goto to label_1052339d8");
  }
  v101._8_8_ = v226 as u64;
  v101._0_8_ = v100 as u64;
  v172 = v227;
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v101);
  v144 = 0;
  v149 = v101._0_8_;
  v143 = v101._8_8_ as *mut u32;
  v123 = v172;
// label_105232d9c:
  v131 = v163;
  v145 = v8._0_8_;
  v146 = v8._8_8_;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENCNvMsF_BR_NtBR_6Thread4name0EBR_(&mut v98,&mut a2[4]);
  v124 = CONCAT44(v273,v98);
  if v124 != -1 {
    v125 = CONCAT17(v276,CONCAT61(v275,v274)) as *mut u32;
    v9 = CONCAT17(v278,v277);
    if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(v125,v9),8) != 0 { // branch-flip
      if v149 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v149,1);
      }
      v143 = v125;
      v123 = v9;
      v149 = v124;
    }
    else if v124 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v125,v124,1);
    }
  }
  v273 = 0;
  v98 = 0;
  v276 = ((v123 as u64) >> 0x38) as u8;
  v275 = ((v123 as u64) >> 8) as [u8; 6];
  v274 = v123 as u8;
  v278 = ((v143 as u64) >> 0x38) as u8;
  v277 = SUB87(v143,0);
  v285 = (((v143 as i64 + v123) as u64) >> 8) as [u8; 7];
  v284 = (v143 as i64 + v123) as u8;
  v99 = core::ptr::null_mut__;
  v286 = 1;
  v279 = v274;
  v280 = v275;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsd3o7nXBhynO_6thread(v7,&mut v98);
  v139 = v7._8_8_;
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsd3o7nXBhynO_6thread(&mut v102,v7._8_8_,v174,0x1090f1e36,1);
  if v7._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,v7._0_8_ << 4,8);
  }
  v139 = v165;
  v136 = v164;
  v123 = *v128;
  if v123 == -1 {
    if v148 != 1 {
      v103 = -1;
      if v148 <= 3 {
        v127 = 1;
      }
      /* kuna: unstructured goto to label_105232f30 */ panic!("kuna: unstructured goto to label_105232f30");
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v103,a6);
    v101._8_8_ = v165;
    v101._0_8_ = v164 as u64;
// label_105232f04:
    v100 = 0x1090f9419 as *mut u32;
    v226 = 0x6 as *mut *const ();
    v136 = v164;
    v139 = v165;
    /* kuna: unstructured goto to label_105232f74 */ panic!("kuna: unstructured goto to label_105232f74");
  }
  v167 = SUB168(*(&mut v128[1] as *mut [u8; 16]),8);
  v166 = SUB168(*(&mut v128[1] as *mut [u8; 16]),0);
  if v148 <= 3 {
    v127 = 1;
  }
// label_105232f30:
  if v127 != 0 { // branch-flip
    v101._8_8_ = v165;
    v101._0_8_ = v164 as u64;
    if v127 != 1 { // branch-flip
// label_105232fb8:
      v7._0_8_ = 0xffffffffffffffff;
    }
    else {
      if 2 <= (v148 as i64) { // branch-flip
        if v148 != 2 {
          /* kuna: unstructured goto to label_105232fb8 */ panic!("kuna: unstructured goto to label_105232fb8");
        }
        v100 = 0x1090f941f as *mut u32;
        v226 = 0x7 as *mut *const ();
      }
      else {
        if v148 != 0 {
          /* kuna: unstructured goto to label_105232f04 */ panic!("kuna: unstructured goto to label_105232f04");
        }
        v100 = 0x1090f9410 as *mut u32;
        v226 = 0x9 as *mut *const ();
      }
// label_105232f74:
      v273 = ((&mut v100 as u64) >> 0x20) as u32;
      v98 = &mut v100 as u32;
      v276 = b'\0';
      v275 = 0x1053479;
      v274 = b'h';
      v278 = ((v101 as u64) >> 0x38) as u8;
      v277 = SUB87(v101,0);
      v281 = b'\0';
      v280 = 0x1053479;
      v279 = b'h';
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10940dd45,&mut v98);
      v127 = 1;
    }
  }
  else {
    v101._8_8_ = v165;
    v101._0_8_ = v164 as u64;
    v273 = ((v101 as u64) >> 0x20) as u32;
    v98 = v101 as u32;
    v276 = b'\0';
    v275 = 0x1053479;
    v274 = b'h';
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10940dd2a,&mut v98);
  }
  v141 = v174;
  v140 = v7._0_8_;
  if v7._0_8_ == -1 {
    /* kuna: unstructured goto to label_1052339fc */ panic!("kuna: unstructured goto to label_1052339fc");
  }
  v97 = v7._8_8_;
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v104,v136,v139);
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v98,v146,v131);
  v226 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v100 = &mut v98;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x109406514,&mut v100);
  if CONCAT44(v273,v98) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v276,CONCAT61(v275,v274)),CONCAT44(v273,v98),1);
  }
  v105._0_16_ = v7._0_16_;
  v169 = v174;
  if v127 != 0 {
    if v127 == 1 {
      if 2 <= (v148 as i64) { // branch-flip
        if v148 != 2 {
          v126 = _unsupported_agent_completion_statusthe_composer_boundary_is_not_visiblenot_a_subthreadcould_not_anchor_the_received_message_s_preceding_separatorcould_not_anchor_the_end_of_the_preceding_separatorthe_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_;
          v131 = 0x23;
          /* kuna: unstructured goto to label_105233b7c */ panic!("kuna: unstructured goto to label_105233b7c");
        }
        v100 = 0x1090f2621 as *mut u32;
        v226 = 0x7 as *mut *const ();
      }
      else if v148 != 0 { // branch-flip
        v100 = 0x1090f2437 as *mut u32;
        v226 = 0x6 as *mut *const ();
      }
      else {
        v100 = 0x1090f2618 as *mut u32;
        v226 = 0x9 as *mut *const ();
      }
      v130 = v7;
      __RNvNtCsd3o7nXBhynO_6thread7comment19escape_comment_text(v7,*(&mut a6[2] as *mut u64),*(&mut a6[4] as *mut u64));
      v273 = ((&mut v104 as u64) >> 0x20) as u32;
      v98 = &mut v104 as u32;
      v276 = b'\0';
      v275 = 0x10524a6;
      v274 = b't';
      v278 = ((v105 as u64) >> 0x38) as u8;
      v277 = SUB87(v105,0);
      v281 = b'\0';
      v280 = 0x10524a6;
      v279 = b't';
      v283 = ((&mut v100 as u64) >> 0x38) as u8;
      v282 = SUB87(&mut v100,0);
      v285 = 0x1053479;
      v284 = b'h';
      v287 = 0x10524;
      v286 = 0xa674;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v106,0x109406556,&mut v98);
      /* kuna: unstructured goto to label_105233738 */ panic!("kuna: unstructured goto to label_105233738");
    }
    v126 = _unsupported_agent_message_kindcompletedstoppedunsupported_agent_completion_statusthe_composer_boundary_is_not_visiblenot_a_subthreadcould_not_anchor_the_received_message_s_preceding_separatorcould_not_anchor_the_end_of_the_preceding_separatorthe_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_;
    v131 = 0x1e;
// label_105233b7c:
    *(&mut a0[4] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread(v126,v131);
    *(a0 as *mut u8) = 1;
    if v105._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105._8_8_,v105._0_8_,1);
    }
    if v104 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,v104,1);
    }
    if v140 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v140,1);
    }
    if 1 <= v103 {
      /* kuna: unstructured goto to label_105233a3c */ panic!("kuna: unstructured goto to label_105233a3c");
    }
    /* kuna: unstructured goto to label_105233a48 */ panic!("kuna: unstructured goto to label_105233a48");
  }
  __RNvNtCsd3o7nXBhynO_6thread7comment19escape_comment_text(v7,*(&mut a6[2] as *mut u64),*(&mut a6[4] as *mut u64));
  v273 = ((&mut v104 as u64) >> 0x20) as u32;
  v98 = &mut v104 as u32;
  v276 = b'\0';
  v275 = 0x10524a6;
  v274 = b't';
  v278 = ((v105 as u64) >> 0x38) as u8;
  v277 = SUB87(v105,0);
  v281 = b'\0';
  v280 = 0x10524a6;
  v279 = b't';
  v283 = ((v7 as u64) >> 0x38) as u8;
  v282 = SUB87(v7,0);
  v285 = 0x10524a6;
  v284 = b't';
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v106,0x109406525,&mut v98);
// label_105233738:
  if v127 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v127,1);
  }
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock8actor_id(v107,*(&mut a1[0x262] as *mut i64) + 0x538);
  if *(a1 as *mut i64) != 1 { // branch-flip
// label_10523311c:
    if __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateyNCNvMs2_NtBR_10generationNtBR_6Thread16generation_epoch0EBR_(&mut a1[4]) != 0 {
      /* kuna: unstructured goto to label_105233128 */ panic!("kuna: unstructured goto to label_105233128");
    }
    v109 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread25has_trailing_agent_prompt(a1);
  }
  else {
    if 0x7fffffffffffffff <= *((*(&mut a1[0x4c8] as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_1052339c0 */ panic!("kuna: unstructured goto to label_1052339c0");
    }
    if *((*(&mut a1[0x4c8] as *mut i64) + 0xb0) as *mut u8) == 0x2 {
      /* kuna: unstructured goto to label_10523311c */ panic!("kuna: unstructured goto to label_10523311c");
    }
// label_105233128:
    v109 = 0;
  }
  v118 = v170;
  v173 = v171;
  v197 = *a7;
  v198 = a7[1] as *mut u64;
  v199 = a7[2];
  v200 = a7[3];
  v186 = v158._0_8_;
  v187 = v158._8_8_;
  v188 = v159;
  v189 = v160;
  v110 = v120;
  v190 = v161;
  v111 = v121;
  v191 = v162;
  v112 = v122;
  v179 = v153;
  v180 = v154;
  v181 = v155;
  v182 = v156;
  v183 = v157;
  v184 = v10._0_8_;
  v185 = v10._8_8_;
  v192 = *a5;
  v193 = a5[1];
  v194 = a5[2];
  v195 = a5[3];
  v201 = a7[4];
  v202 = a7[5];
  v209 = v108;
  v210 = v107;
  v211 = &mut v109;
  v7._8_8_ = v142 as u64;
  v7._0_8_ = v144;
  v196 = a5[4];
  v203._8_8_ = v164 as u64;
  v203._0_8_ = v102;
  v205._8_8_ = v166;
  v205._0_8_ = v103;
  v204 = v165;
  v206 = v167;
  v207 = a3;
  v208 = a4;
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread26received_message_insertion(&mut v98,a1);
  v13 = v98 as u8;
  v135 = v98 & 0xff;
  if v135 != 0xfe {
    v25 = v296;
    v225 = ((v273 as u32) >> 8) as [u8; 3];
    v224._0_3_ = (v98 >> 8) as [u8; 3];
    v224._3_1_ = v273 as u8;
    v130 = CONCAT17(v276,CONCAT61(v275,v274)) as *mut u8;
    v218 = v290;
    v219 = v291;
    v220 = v292;
    v221 = v293;
    v222 = v294;
    v223 = v295;
    v212 = CONCAT17(v278,v277);
    v213 = CONCAT17(v281,CONCAT61(v280,v279));
    v214 = CONCAT17(v283,v282);
    v215 = CONCAT71(v285,v284);
    v11._8_2_ = v286;
    v11._0_8_ = v99 as u64;
    v11._10_6_ = v287;
    __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread36received_message_preceding_separator(&mut v98,a1,v98 as u8,v130);
    v14 = v98 as u8;
    if v98 as u8 != 0xfe {
      v256 = ((v273 as u32) >> 8) as [u8; 3];
      v255._0_3_ = (v98 >> 8) as [u8; 3];
      v255._3_1_ = v273 as u8;
      v131 = CONCAT17(v276,CONCAT61(v275,v274));
      v249 = v306;
      v250 = v307;
      v251 = v308;
      v252 = v309;
      v253 = v310;
      v254 = v311;
      v241 = v298;
      v242 = v299;
      v243 = v300;
      v244 = v301;
      v247 = v304;
      v248 = v305;
      v245 = v302;
      v246 = v303;
      v233 = v290;
      v234 = v291;
      v235 = v292;
      v236 = v293;
      v239 = v296;
      v240 = v297;
      v237 = v294;
      v238 = v295;
      v100 = CONCAT17(v278,v277) as *mut u32;
      v226 = CONCAT17(v281,CONCAT61(v280,v279)) as *mut *const ();
      v227 = CONCAT17(v283,v282);
      v228 = CONCAT71(v285,v284);
      v230 = CONCAT62(v287,v286);
      v231 = v288;
      v232 = v289;
      v229 = v99;
      v133 = v130;
      v137 = v7;
      if v135 != 0xff {
        v272 = v225;
        v271 = v224;
        v265 = v218;
        v266 = v219;
        v267 = v220;
        v268 = v221;
        v269 = v222;
        v270 = v223;
        v257 = v212;
        v258 = v213;
        v259 = v214;
        v260 = v215;
        v263 = v216;
        v264 = v217;
        v261 = v11._0_8_;
        v262 = v11._8_8_;
        v133 = v25;
        v137 = v130;
      }
      memcpy(&mut v98,v7,0x158);
      v117 = 1;
      v116 = v133;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB8_8worktree13WorktreeLabelENCNvMsa_NtBR_9worktreesNtBR_6Thread24recorded_worktree_labels0EBR_(&mut v113,&mut a1[4]);
      v95 = v375;
      v3 = v374;
      v114._0_16_ = dat_1098ad080;
      v371 = dat_1098ad090;
      v372 = dat_1098ad098 as *mut [u8; 16];
      v129 = 0;
      if v375 != 0 {
        v4 = v374;
        loop {
          v138 = &mut v4[1];
          v5._0_16_ = *v4;
          v1 = v129 + 1;
          if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabeluINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(v114,v115) != 0 {
            if v1 < v95 {
              v127 = !v129 + v95;
              loop {
                v5._0_16_ = *v138;
                if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabeluINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(v114,v115) & 1 == 0 {
                  v3[v129] = *v138;
                  v129 += 1;
                }
                v138 = &mut v138[1];
                v127 -= 1;
                if !(v127 != 0) {
                  break;
                }
              }
            }
            /* kuna: unstructured goto to label_1052337b8 */ panic!("kuna: unstructured goto to label_1052337b8");
          }
          v129 = v1;
          v4 = v138;
          if !(v95 != v1) {
            break;
          }
        }
        v129 = v95;
      }
// label_1052337b8:
      v139 = v113;
      if (v114._8_8_ != 0 && (v127 = v114._8_8_ * 0x11 + 0x19, v127 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114._0_8_ + v114._8_8_ * -0x10 + -0x10,v127,8);
      }
      v3 = &mut v3[v129];
      v371 = v139;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB4_9into_iter8IntoIterB12_ENCNvMsa_B1S_NtB1U_6Thread25current_worktree_versions0EE9from_iterB1U_(&mut v113,v114);
      v313 = v374;
      v314 = v375;
      v2 = &mut v116;
      v315 = v13;
      v317 = v272;
      v316 = v271;
      v327 = v265;
      v328 = v266;
      v329 = v267;
      v330 = v268;
      v331 = v269;
      v332 = v270;
      v319 = v257;
      v320 = v258;
      v321 = v259;
      v322 = v260;
      v325 = v263;
      v326 = v264;
      v323 = v261;
      v324 = v262;
      v130 = &mut v117;
      v367 = v97;
      v368 = v141;
      v132 = &mut v118;
      v370 = 1;
      v333 = v14;
      v335 = v256;
      v334 = v255;
      v363 = v253;
      v364 = v254;
      v361 = v251;
      v362 = v252;
      v359 = v249;
      v360 = v250;
      v357 = v247;
      v358 = v248;
      v355 = v245;
      v356 = v246;
      v353 = v243;
      v354 = v244;
      v351 = v241;
      v352 = v242;
      v349 = v239;
      v350 = v240;
      v347 = v237;
      v348 = v238;
      v345 = v235;
      v346 = v236;
      v343 = v233;
      v344 = v234;
      v341 = v231;
      v342 = v232;
      v339 = v229;
      v340 = v230;
      v6._8_8_ = v228;
      v6._0_8_ = v227;
      v5._8_8_ = v226 as u64;
      v5._0_8_ = v100 as u64;
      v312 = v113;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6result6ResultTNtNtB8_13buffer_anchor12BufferAnchorINtNtNtB1B_3ops5range5RangejEENtCs6SvTSpOxgPN_6anyhow5ErrorENCINvMsg_NtBR_9subagentsNtBR_6Thread35insert_received_message_at_locationNCNvB3M_26receive_agent_message_froms1_0Es_0EBR_(v101,&mut a1[4],&mut v98);
      /* kuna: unstructured goto to label_105233518 */ panic!("kuna: unstructured goto to label_105233518");
    }
  }
  v101._9_6_ = v275;
  v101[8] = v274;
  v101[0xf] = v276;
  v101[0] = 0xff;
  if v199 != 0 {
    v127 = v199;
    v132 = v198;
    loop {
      v123 = *(*v132 as *mut i64);
      *(*v132 as *mut i64) = v123 + -1;
      LORelease();
      if v123 != 1 { // branch-flip
        v123 = *(v132[2] as *mut i64);
        *(v132[2] as *mut i64) = v123 + -1;
        LORelease();
        if v123 != 1 {
          /* kuna: unstructured goto to label_1052332dc */ panic!("kuna: unstructured goto to label_1052332dc");
        }
// label_105233318:
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v132[2]);
        v123 = *(v132[4] as *mut i64);
        *(v132[4] as *mut i64) = v123 + -1;
        LORelease();
        if v123 == 1 {
          /* kuna: unstructured goto to label_1052332f0 */ panic!("kuna: unstructured goto to label_1052332f0");
        }
// label_105233334:
        v123 = v132[0xb];
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v132);
        v123 = *(v132[2] as *mut i64);
        *(v132[2] as *mut i64) = v123 + -1;
        LORelease();
        if v123 == 1 {
          /* kuna: unstructured goto to label_105233318 */ panic!("kuna: unstructured goto to label_105233318");
        }
// label_1052332dc:
        v123 = *(v132[4] as *mut i64);
        *(v132[4] as *mut i64) = v123 + -1;
        LORelease();
        if v123 != 1 {
          /* kuna: unstructured goto to label_105233334 */ panic!("kuna: unstructured goto to label_105233334");
        }
// label_1052332f0:
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v132[4]);
        v123 = v132[0xb];
      }
      if v123 != 0 {
        (**((v123 + 0x20) as *mut *mut *const ()))(v132[0xe],v132[0xc],v132[0xd]);
      }
      v132 = &mut v132[0xf];
      v127 -= 1;
      if !(v127 != 0) {
        break;
      }
    }
  }
  if v197 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v197 * 0x78,8);
  }
  if v202 != 0 {
    v132 = (v201 + 0x18) as *mut u64;
    v127 = v202;
    loop {
      v128 = v132[-3] as *mut i64;
      v123 = *v128;
      *v128 = v123 + -1;
      LORelease();
      if v123 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v132[-3]);
      }
      if *(&mut v132[-1] as *mut u8) != b'\0' {
        v123 = *(*v132 as *mut i64);
        *(*v132 as *mut i64) = v123 + -1;
        LORelease();
        if v123 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v132);
        }
      }
      v132 = &mut v132[5];
      v127 -= 1;
      if !(v127 != 0) {
        break;
      }
    }
  }
  if v200 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v201,v200 * 0x28,8);
  }
  if v112 != -2 {
    if (v187 != -1 && (v187 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v188,v187,1);
    }
    if v110 != core::ptr::null_mut__ {
      v127 = *v110;
      *v110 = v127 + -1;
      LORelease();
      if v127 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v110);
      }
      v127 = *v111;
      *v111 = v127 + -1;
      LORelease();
      if v127 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v111);
      }
    }
    if v112 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread7harness13AgentIdentityEBF_(&mut v112);
    }
  }
  if 2 <= (v7._0_8_ as u64) {
    (**((v7._8_8_ + 0x20) as *mut *mut *const ()))(CONCAT17(v178,v177),v174,CONCAT17(v176,v175));
  }
  v127 = v192 - 4;
  if v192 <= 3 {
    v127 = 1;
  }
  if (v127 != 0 && ((v127 != 1 || (v192 == 3)))) {
    (**((v193 + 0x20) as *mut *mut *const ()))(v196,v194,v195);
  }
  if v203._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v203._8_8_,v203._0_8_,1);
  }
  if (v205._0_8_ != -1 && (v205._0_8_ != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v205._8_8_,v205._0_8_,1);
  }
// label_105233518:
  if v101[0] != 0xff { // branch-flip
    *a0 = 0;
  }
  else {
    *(&mut a0[4] as *mut u64) = v101._8_8_;
    *(a0 as *mut u8) = 1;
  }
  if v127 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,v127,1);
  }
  if v105._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105._8_8_,v105._0_8_,1);
  }
  if v104 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,v104,1);
  }
  if v140 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v140,1);
  }
  if v149 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v149,1);
  }
  if v145 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v146,v145,1);
  }
  if *(a6 as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a6[2] as *mut u64),*(a6 as *mut i64),1);
    return;
  }
  return;
}
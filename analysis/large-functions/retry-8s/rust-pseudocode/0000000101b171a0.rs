// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101b171a0; symbol: __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace25stored_thread_from_thread

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace25stored_thread_from_thread(mut a0: *mut (), mut a1: *mut (), mut a2: i64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: *mut ())
{
  let mut v1: i64; // x0 | x21
  let mut v2: *mut u8; // x0 | x22
  let mut v3: u32; // stack - 0x214 | stack - 0xe84 | w10 | w8
  let mut v4: u8; // stack - 0x202 | w12 | w28
  let mut v5: u8; // stack - 0x1fa | stack - 0xe80 | w8
  let mut v6: u8; // stack - 0x206 | stack - 0xeb4 | w21 | w26
  let mut v7: u8; // stack - 0x204 | stack - 0xeb0 | w14 | w26
  let mut v8: u8; // stack - 0x340 | stack - 0xebc | w10 | w25 | w9
  let mut v9: u8; // stack - 0x203 | w21
  let mut v10: u8; // stack - 0xef0 | w26
  let mut v11: u8; // stack - 0x208 | w25
  let mut v12: u8; // stack - 0x207 | stack - 0xed0 | w11 | w9
  let mut v13: u8; // stack - 0x1f9 | stack - 0xed4 | w8 | w9
  let mut v14: u8; // stack - 0x1ff | stack - 0xed8 | w11 | w9
  let mut v15: u8; // stack - 0x1f8 | stack - 0xedc | w10 | w8
  let mut v16: u8; // w21
  let mut v17: u8; // w23
  let mut v18: u8; // w24
  let mut v19: u64; // tmp
  let mut v20: [u8; 16]; // q0 | stack - 0x8d8 | stack - 0x8df | stack - 0x8e0 | stack - 0xa50 | x8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x8d8 | stack - 0x8df | stack - 0x8e0 | stack - 0xa0 | x19
  let mut v22: [u8; 16]; // d0 | q0 | q1 | stack - 0x178 | stack - 0x8d8 | stack - 0x8df | stack - 0x8e0
  let mut v23: [u8; 16]; // q0 | stack - 0x640 | x1:x0
  let mut v24: [u8; 16]; // q0 | stack - 0x3c8 | stack - 0x3d0
  let mut v25: [u8; 16]; // stack - 0xe8
  let mut v26: [u8; 16]; // stack - 0xc8
  let mut v27: [u8; 416]; // stack - 0xe60
  let mut v28: u8; // stack - 0x8e0 | w19
  let mut v29: *mut u8; // d1 | stack - 0x638 | stack - 0x648 | x27 | x28
  let mut v30: i64; // d1 | q0 | q1 | stack - 0x3c0 | stack - 0x8c8 | x1 | x23
  let mut v31: [u8; 24]; // stack - 0x830
  let mut v32: [u8; 24]; // stack - 0x780
  let mut v33: [u8; 32]; // stack - 0x768
  let mut v34: [u8; 63]; // stack - 0x748
  let mut v35: i64; // stack - 0x700 | x8
  let mut v36: [u64; 2]; // stack - 0x6a0
  let mut v37: [u64; 2]; // stack - 0x688
  let mut v38: u8; // stack - 0x660
  let mut v39: i64; // d0 | stack - 0x158
  let mut v40: [u8; 16]; // d0 | q0 | stack - 0x140 | stack - 0x8d0 | stack - 0x8d8
  let mut v41: i64; // d1 | stack - 0x8b0 | x8
  let mut v42: u64; // q0 | stack - 0x630
  let mut v43: i64; // d0 | stack - 0x158 | stack - 0x3d0 | stack - 0x8d8 | x15 | x8
  let mut v44: [u8; 16]; // d0 | q0 | stack - 0x8d0 | stack - 0x8d8 | stack - 0xf0
  let mut v45: [u8; 16]; // d0 | q0 | stack - 0x8d0 | stack - 0x8d8 | stack - 0xd0
  let mut v46: u64; // d0 | d1 | stack - 0x1e0
  let mut v47: [u64; 2]; // stack - 0x238
  let mut v48: [u8; 16]; // d0 | q0 | q1 | stack - 0x1f0 | stack - 0x3c0 | stack - 0x3c8
  let mut v49: i64; // x1 | x21 | x26
  let mut v50: u64; // stack - 0x348 | stack - 0x358 | x11 | x23 | x27 | x8
  let mut v51: i64; // stack - 0x350 | stack - 0x8d8 | x0 | x10 | x19 | x8
  let mut v52: u64; // x9
  let mut v53: i64; // stack - 0x8c8 | stack - 0xa78 | stack - 0xed0 | x0 | x13 | x21 | x23 | x25 | x8
  let mut v54: i64; // stack - 0x290 | stack - 0x3d0 | stack - 0x640 | stack - 0x838 | stack - 0x858 | stack - 0x870 | stack - 0x888 | stack - 0x8a0 | stack - 0xba8 | stack - 0xcc0 | stack - 0xee8 | tmp_ldxn | x0 | x15 | x19 | x20 | x24 | x25 | x8
  let mut v55: u64; // x19
  let mut v56: *mut u64; // x22
  let mut v57: *mut u8; // x0 | x22
  let mut v58: u64; // stack - 0x348 | stack - 0x358 | x1 | x12 | x23 | x27
  let mut v59: u8; // stack - 0x278 | stack - 0xeec | w24
  let mut v60: u8; // stack - 0x1f7 | stack - 0xeb8 | w10 | w25
  let mut v61: u64; // d9 | stack - 0x240 | stack - 0xe90 | x26 | x8
  let mut v62: *mut u8; // stack - 0x638 | stack - 0x648 | x0 | x27 | x28
  let mut v63: *mut u8; // stack - 0x638 | stack - 0x648 | x0 | x27 | x28
  let mut v64: *mut u8; // x28
  let mut v65: u32; // s0 | stack - 0xe80
  let mut v66: u64; // d2 | d8 | stack - 0x210 | stack - 0x8d0 | x22 | x25
  let mut v67: u64; // stack - 0xef0
  let mut v68: i64; // stack - 0x3d0 | stack - 0xee8 | x11 | x8
  let mut v69: *mut (); // stack - 0xec8 | x0 | x20
  let mut v70: i64; // stack - 0xea8 | x2 | x21
  let mut v71: i64; // stack - 0xea0 | x10 | x8
  let mut v72: i64; // stack - 0xe98 | x10 | x8
  let mut v73: u64; // stack - 0xe90 | x11 | x8
  let mut v74: i64; // stack - 0xcc0 | x1 | x19
  let mut v75: [u8; 16]; // stack - 0xcb8
  let mut v76: [u8; 16]; // stack - 0xca8 | x1
  let mut v77: u64; // stack - 0x3b0 | stack - 0x8b8 | stack - 0xc98 | x8
  let mut v78: u64; // stack - 0xba8 | x19 | x8
  let mut v79: i64; // d0 | stack - 0xa0 | stack - 0xba0 | x8
  let mut v80: u64; // q0 | stack - 0x98 | stack - 0xb98
  let mut v81: u64; // d1 | stack - 0x8d0 | stack - 0x90 | stack - 0xb90 | x22
  let mut v82: i64; // q1 | stack - 0x88 | stack - 0x8c8 | stack - 0xb88 | x23
  let mut v83: u64; // stack - 0xb30 | x19 | x8
  let mut v84: i64; // stack - 0xb28 | x8
  let mut v85: u64; // stack - 0xb20
  let mut v86: u64; // stack - 0xb18
  let mut v87: u64; // stack - 0xb10
  let mut v88: i64; // stack - 0xa78 | x23
  let mut v89: i64; // stack - 0xa70 | x9
  let mut v90: u64; // stack - 0x8d0 | stack - 0xa40 | x8
  let mut v91: u8; // stack - 0x8f2 | w8
  let mut v92: [u8; 7]; // stack - 0x8df
  let mut v93: i64; // q0 | q1 | stack - 0x3d0 | stack - 0x8d8 | x19 | x9
  let mut v94: u64; // d0 | d1 | stack - 0x3c8 | stack - 0x8d0 | x22 | x8 | x9
  let mut v95: u64; // d0 | q1 | stack - 0x3b8 | stack - 0x8c0 | x24
  let mut v96: u64; // q0 | stack - 0x3b0 | stack - 0x8b8 | x8
  let mut v97: i64; // q1 | stack - 0x8a8 | x8
  let mut v98: i64; // stack - 0x8a0 | x10 | x19
  let mut v99: i64; // stack - 0x898 | x8
  let mut v100: i64; // stack - 0x890 | x8
  let mut v101: i64; // stack - 0x888 | x19
  let mut v102: i64; // stack - 0x880 | x8
  let mut v103: i64; // stack - 0x878 | x8
  let mut v104: i64; // stack - 0x870 | x19
  let mut v105: i64; // stack - 0x868 | x8
  let mut v106: i64; // stack - 0x860 | x8
  let mut v107: i64; // stack - 0x858 | x19
  let mut v108: i64; // stack - 0x848 | x8
  let mut v109: i64; // stack - 0x840 | x8
  let mut v110: i64; // stack - 0x838 | x19
  let mut v111: i64; // stack - 0x818 | x1
  let mut v112: u64; // stack - 0x810
  let mut v113: i64; // stack - 0x800 | x1
  let mut v114: u64; // stack - 0x7f8
  let mut v115: i64; // stack - 0x7e8 | x1
  let mut v116: u64; // stack - 0x7e0
  let mut v117: i64; // stack - 0x7d0 | x1
  let mut v118: u64; // stack - 0x7c8
  let mut v119: i64; // stack - 0x7b8 | x1
  let mut v120: u64; // stack - 0x7b0
  let mut v121: i64; // stack - 0x7a0 | x1
  let mut v122: u64; // stack - 0x798
  let mut v123: u8; // stack - 0x709 | w19
  let mut v124: u64; // stack - 0x6f8
  let mut v125: u64; // d0 | ram 0x106fe71c0 | stack - 0x6f0
  let mut v126: i64; // q0 | ram 0x106fe71c8 | stack - 0x6e8 | x1
  let mut v127: u64; // stack - 0x6e0
  let mut v128: i64; // stack - 0x6d0 | x1
  let mut v129: u64; // stack - 0x6c8
  let mut v130: i64; // stack - 0x6b8 | x1
  let mut v131: u64; // stack - 0x6b0
  let mut v132: u64; // stack - 0x690
  let mut v133: u64; // stack - 0x678
  let mut v134: u32; // s0 | stack - 0x670
  let mut v135: u16; // stack - 0x66c
  let mut v136: u8; // stack - 0x66a
  let mut v137: u8; // stack - 0x668 | stack - 0x8e0 | w19 | w8
  let mut v138: [u8; 7]; // stack - 0x667
  let mut v139: [u8; 7]; // stack - 0x65f
  let mut v140: u8; // stack - 0x658
  let mut v141: [u8; 7]; // stack - 0x657
  let mut v142: i64; // q1 | stack - 0x640 | x0 | x25
  let mut v143: *mut u8; // d0 | stack - 0x638 | stack - 0x648 | x27 | x28 | x8
  let mut v144: u64; // d1 | stack - 0x628
  let mut v145: u64; // q1 | stack - 0x620
  let mut v146: u64; // d0 | stack - 0x1f0 | stack - 0x468
  let mut v147: u64; // q0 | stack - 0x1e8 | stack - 0x460
  let mut v148: u64; // d1 | stack - 0x1e0 | stack - 0x458
  let mut v149: u64; // q1 | stack - 0x1d8 | stack - 0x450
  let mut v150: u64; // d0 | stack - 0x1d0 | stack - 0x448
  let mut v151: u64; // q0 | stack - 0x1c8 | stack - 0x440
  let mut v152: u64; // d1 | stack - 0x1c0 | stack - 0x438
  let mut v153: u64; // q1 | stack - 0x1b8 | stack - 0x430
  let mut v154: u64; // d0 | stack - 0x1b0 | stack - 0x428
  let mut v155: u64; // q0 | stack - 0x1a8 | stack - 0x420
  let mut v156: u64; // d1 | stack - 0x1a0 | stack - 0x418
  let mut v157: u64; // q1 | stack - 0x198 | stack - 0x410
  let mut v158: *mut u8; // d0 | stack - 0x190 | stack - 0x408
  let mut v159: i64; // q0 | stack - 0x188 | stack - 0x400
  let mut v160: *mut u8; // d1 | stack - 0x180 | stack - 0x3f8
  let mut v161: u64; // q1 | stack - 0x178 | stack - 0x3f0
  let mut v162: u64; // d0 | stack - 0x170 | stack - 0x3e8
  let mut v163: u64; // q0 | stack - 0x168 | stack - 0x3e0
  let mut v164: u64; // stack - 0x3d8 | x8
  let mut v165: u64; // q0 | stack - 0x150 | stack - 0x3c8 | stack - 0x8d0
  let mut v166: i64; // d1 | stack - 0x148 | stack - 0x3c0 | stack - 0x8c8 | x10 | x8
  let mut v167: u64; // d0 | q1 | stack - 0x140 | stack - 0x3b8 | stack - 0x8c0
  let mut v168: u64; // q0 | stack - 0x138 | stack - 0x3b0 | stack - 0x8b8 | x8
  let mut v169: u64; // stack - 0x130 | stack - 0x3a8 | x11
  let mut v170: i64; // q1 | stack - 0x398 | stack - 0x8d8
  let mut v171: u64; // d0 | stack - 0x390 | stack - 0x8d0
  let mut v172: i64; // q0 | stack - 0x388 | stack - 0x8c8
  let mut v173: u64; // d0 | stack - 0x380 | stack - 0x8c0
  let mut v174: u64; // q0 | stack - 0x378 | stack - 0x8b8
  let mut v175: i64; // d1 | stack - 0x370 | stack - 0x8b0
  let mut v176: i64; // q1 | stack - 0x368 | stack - 0x8a8
  let mut v177: i64; // stack - 0x360 | stack - 0x8a0 | x10
  let mut v178: u64; // stack - 0x348 | stack - 0x358 | x23 | x27
  let mut v179: i64; // stack - 0x350 | x0 | x19
  let mut v180: u64; // stack - 0x348 | stack - 0x358 | x23 | x27
  let mut v181: u8; // stack - 0x340 | stack - 0xebc | w10 | w9
  let mut v182: *mut u8; // d1 | stack - 0x338 | stack - 0x638 | stack - 0x648 | x27 | x28
  let mut v183: i64; // q1 | stack - 0x330 | stack - 0x640 | x0 | x25
  let mut v184: *mut u8; // d0 | stack - 0x328 | stack - 0x638 | stack - 0x648 | x27 | x28
  let mut v185: u64; // q0 | stack - 0x320 | stack - 0x630
  let mut v186: u64; // d1 | stack - 0x318 | stack - 0x628
  let mut v187: u64; // q1 | stack - 0x310 | stack - 0x620
  let mut v188: u64; // stack - 0x308 | stack - 0xe90 | x11 | x8
  let mut v189: u64; // d0 | stack - 0x120 | stack - 0x300
  let mut v190: u64; // q0 | stack - 0x118 | stack - 0x2f8
  let mut v191: i64; // stack - 0x2f0 | stack - 0xe98 | x10 | x8
  let mut v192: u64; // d1 | stack - 0x110 | stack - 0x2e8
  let mut v193: u64; // q1 | stack - 0x108 | stack - 0x2e0
  let mut v194: i64; // stack - 0x2d8 | stack - 0xea0 | x10 | x8
  let mut v195: u64; // d0 | stack - 0x100 | stack - 0x2d0
  let mut v196: u64; // q0 | stack - 0x2c8 | stack - 0xf8
  let mut v197: i64; // stack - 0x2c0 | stack - 0x3d0 | stack - 0xee8 | x11 | x8
  let mut v198: [u8; 16]; // q0 | q1 | stack - 0x1f0 | stack - 0x2b8
  let mut v199: u64; // d0 | stack - 0x1e0 | stack - 0x2a8
  let mut v200: u64; // q0 | stack - 0x1d8 | stack - 0x2a0
  let mut v201: u64; // stack - 0x1d0 | stack - 0x298 | x10
  let mut v202: i64; // stack - 0x290 | stack - 0x3d0 | x15 | x20
  let mut v203: u64; // d0 | stack - 0x288 | stack - 0xb0
  let mut v204: u64; // q0 | stack - 0x280 | stack - 0xa8
  let mut v205: u8; // stack - 0x278 | w24
  let mut v206: u64; // d0 | stack - 0x270 | stack - 0xf0
  let mut v207: u64; // q0 | stack - 0x268 | stack - 0xe8
  let mut v208: u64; // stack - 0x260 | stack - 0xe0 | x10
  let mut v209: u64; // d0 | stack - 0x258 | stack - 0xd0
  let mut v210: u64; // q0 | stack - 0x250 | stack - 0xc8
  let mut v211: u64; // stack - 0x248 | stack - 0xc0 | x11
  let mut v212: u64; // d9 | stack - 0x240
  let mut v213: u64; // stack - 0x228
  let mut v214: u64; // stack - 0x220 | x9
  let mut v215: u32; // stack - 0x218 | w11
  let mut v216: u32; // stack - 0x214 | stack - 0xe84 | w10 | w8
  let mut v217: u64; // d8 | stack - 0x210
  let mut v218: u8; // stack - 0x208 | w25
  let mut v219: u8; // stack - 0x207 | stack - 0xed0 | w11 | w9
  let mut v220: u8; // stack - 0x206 | stack - 0xeb4 | w21 | w26
  let mut v221: u8; // stack - 0x205
  let mut v222: u8; // stack - 0x204 | stack - 0xeb0 | w14 | w26
  let mut v223: u8; // stack - 0x203 | w21
  let mut v224: u8; // stack - 0x202 | w28
  let mut v225: u8; // stack - 0x201
  let mut v226: u8; // stack - 0x200
  let mut v227: u8; // stack - 0x1ff | stack - 0xed8 | w11 | w9
  let mut v228: u32; // stack - 0x1fe | w8
  let mut v229: u8; // stack - 0x1fa | stack - 0xe80 | w8
  let mut v230: u8; // stack - 0x1f9 | stack - 0xed4 | w8 | w9
  let mut v231: u8; // stack - 0x1f8 | stack - 0xedc | w10 | w8
  let mut v232: u8; // stack - 0x1f7 | stack - 0xeb8 | w10 | w25
  let mut v233: u64; // q0 | q1 | stack - 0x1d8 | x25
  let mut v234: u64; // d0 | stack - 0x140 | stack - 0x1d0 | x10
  let mut v235: u64; // q0 | stack - 0x138 | stack - 0x1c8
  let mut v236: u64; // d1 | stack - 0x1c0 | x26
  let mut v237: u64; // d0 | q1 | stack - 0x1b8 | stack - 0xf0
  let mut v238: u64; // d0 | q0 | stack - 0x1b0 | stack - 0xe8
  let mut v239: u64; // q0 | stack - 0x1a8 | x19
  let mut v240: u64; // d0 | d1 | stack - 0x1a0 | stack - 0xd0
  let mut v241: u64; // q0 | q1 | stack - 0x198 | stack - 0xc8
  let mut v242: *mut u8; // d0 | d1 | stack - 0x190 | stack - 0x648
  let mut v243: i64; // q0 | q1 | stack - 0x188 | stack - 0x640
  let mut v244: *mut u8; // d1 | stack - 0x180 | stack - 0x638 | x8
  let mut v245: u64; // q0 | stack - 0x168 | stack - 0x8d0 | x9
  let mut v246: u32; // s0 | stack - 0x160 | stack - 0xe80
  let mut v247: u8; // stack - 0x15c | w21
  let mut v248: u8; // stack - 0x15b | w23
  let mut v249: u8; // stack - 0x15a | w24
  let mut v250: u8; // stack - 0x159
  let mut v251: u64; // q0 | stack - 0x150
  let mut v252: i64; // stack - 0x148 | x10
  let mut v253: u64; // stack - 0x130 | x11
  let mut v254: [u8; 16]; // d0 | q0 | stack - 0x120 | stack - 0x8d0 | stack - 0x8d8
  let mut v255: [u8; 16]; // d1 | q0 | q1 | stack - 0x110 | stack - 0x8d0 | stack - 0x8d8
  let mut v256: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x8d0 | stack - 0x8d8
  let mut v257: u64; // stack - 0xe0 | x10
  let mut v258: u64; // stack - 0xc0 | x11
  let mut v259: [u8; 16]; // d0 | q0 | stack - 0x3c0 | stack - 0x3c8 | stack - 0xb0
  let mut v260: u64; // d1 | stack - 0x8d0 | stack - 0x90 | x22
  let mut v261: i64; // q1 | stack - 0x88 | stack - 0x8c8 | x23
  
  __RNvMst_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_12StoredThread16from_thread_data(v27,a2 + 0x10,a3,a4,a5,a6);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v28,a2);
  v23._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a1 as i64 + 0x1a8,&mut v28);
  v58 = SUB168(v23._0_16_,8);
  if SUB168(v23._0_16_,0) == 1 {
    v50 = *((a1 as i64 + 0x1b8) as *mut u64);
    if v50 <= v58 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v58,v50,0x1095fa4f0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v54 = *((a1 as i64 + 0x1b0) as *mut i64) + v58 * 0x5c0;
    v91 = *((v54 + 0x56e) as *mut u8);
    if (v89 != 0 && (v51 = *((v54 + 0x3f0) as *mut i64), v51 != 0)) {
      v53 = v88;
// label_101b17254:
      if v51 != 0 {
        v49 = *((v54 + 1000) as *mut i64);
        v51 *= 0x178;
        v4 = *((v53 + 0x78) as *mut u8);
        if v4 & 1 != 0 { // branch-flip
          loop {
            if ((*((v49 + 0x98) as *mut i64) == *((v53 + 0x98) as *mut i64) && *((v49 + 0x90) as *mut i64) == *((v53 + 0x90) as *mut i64) && (*((v49 + 0x70) as *mut i64) == *((v53 + 0x70) as *mut i64))) && ((*((v49 + 0x78) as *mut u8) == v4 && (*((v49 + 0x81) as *mut i64) == *((v53 + 0x81) as *mut i64) && *((v49 + 0x79) as *mut i64) == *((v53 + 0x79) as *mut i64))))) {
              /* kuna: unstructured goto to label_101b17324 */ panic!("kuna: unstructured goto to label_101b17324");
            }
            v49 += 0x178;
            v51 -= 0x178;
            if !(v51 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            if (((*((v49 + 0x98) as *mut i64) == *((v53 + 0x98) as *mut i64) && *((v49 + 0x90) as *mut i64) == *((v53 + 0x90) as *mut i64) && (*((v49 + 0x70) as *mut i64) == *((v53 + 0x70) as *mut i64))) && (*((v49 + 0x78) as *mut u8) == v4)) && ((*((v49 + 0x79) as *mut i64) == *((v53 + 0x79) as *mut i64) && *((v49 + 0x81) as *mut i64) == *((v53 + 0x81) as *mut i64)) && *((v49 + 0x89) as *mut i32) == *((v53 + 0x89) as *mut i32))) {
              /* kuna: unstructured goto to label_101b17324 */ panic!("kuna: unstructured goto to label_101b17324");
            }
            v49 += 0x178;
            v51 -= 0x178;
            if !(v51 != 0) {
              break;
            }
          }
        }
      }
      /* kuna: unstructured goto to label_101b1732c */ panic!("kuna: unstructured goto to label_101b1732c");
    }
  }
// label_101b17344:
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v29,a2);
  v23._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a1 as i64 + 0x1a8,&mut v29);
  v58 = SUB168(v23._0_16_,8);
  if SUB168(v23._0_16_,0) != 1 { // branch-flip
// label_101b173d4:
    v54 = -1;
  }
  else {
    v50 = *((a1 as i64 + 0x1b8) as *mut u64);
    if v50 <= v58 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v58,v50,0x1095fa4f0);
    }
    v54 = *((a1 as i64 + 0x1b0) as *mut i64) + v58 * 0x5c0;
    if *((v54 + 0x1a0) as *mut i64) == -1 {
      /* kuna: unstructured goto to label_101b173d4 */ panic!("kuna: unstructured goto to label_101b173d4");
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,v54 + 0x1a0);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v30,v54 + 0x1b8);
    v54 = CONCAT71(v92,v28);
    v43 = v93;
    v165 = v94;
    v166 = v30;
    v167 = v95;
    v168 = v96;
  }
  if v74 != -1 {
    if v74 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75._0_8_,v74,1);
    }
    if v76._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76._8_8_,v76._0_8_,1);
    }
  }
  v77 = v168;
  v74 = v54;
  if *((a7 as i64 + 0x408) as *mut i64) != 0 {
    v54 = 0;
    v52 = *((a7 as i64 + 0x3f8) as *mut u64);
    v51 = *((a7 as i64 + 0x3f0) as *mut i64);
    v23._0_16_ = ZEXT816(0x6363636363636363);
    v50 = v52 & 0xc71ac4e68ddd59f2;
    v66 = *((v51 + v50) as *mut u64);
    v58 = CONCAT17(-(((v66 as u64) >> 0x38) as u8 == SUB161(v23._0_16_,7)),CONCAT16(-(((v66 as u64) >> 0x30) as u8 == SUB161(v23._0_16_,6)),CONCAT15(-(((v66 as u64) >> 0x28) as u8 == SUB161(v23._0_16_,5)),CONCAT14(-(((v66 as u64) >> 0x20) as u8 == SUB161(v23._0_16_,4)),CONCAT13(-(((v66 as u64) >> 0x18) as u8 == SUB161(v23._0_16_,3)),CONCAT12(-(((v66 as u64) >> 0x10) as u8 == SUB161(v23._0_16_,2)),CONCAT11(-(((v66 as u64) >> 8) as u8 == SUB161(v23._0_16_,1)),-(v66 as u8 == SUB161(v23._0_16_,0))))))))) & 0x8080808080808080;
// label_101b17478:
    if v58 == 0 {
      if NEON_umaxv(CONCAT17(-(((v66 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v66 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v66 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v66 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v66 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v66 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v66 as u64) >> 8) as u8 == 0xff),-(v66 as u8 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_101b174e0 */ panic!("kuna: unstructured goto to label_101b174e0");
      }
      v54 += 8;
      v50 = v50 + v54 & v52;
      v66 = *((v51 + v50) as *mut u64);
      v58 = CONCAT17(-(((v66 as u64) >> 0x38) as u8 == SUB161(v23._0_16_,7)),CONCAT16(-(((v66 as u64) >> 0x30) as u8 == SUB161(v23._0_16_,6)),CONCAT15(-(((v66 as u64) >> 0x28) as u8 == SUB161(v23._0_16_,5)),CONCAT14(-(((v66 as u64) >> 0x20) as u8 == SUB161(v23._0_16_,4)),CONCAT13(-(((v66 as u64) >> 0x18) as u8 == SUB161(v23._0_16_,3)),CONCAT12(-(((v66 as u64) >> 0x10) as u8 == SUB161(v23._0_16_,2)),CONCAT11(-(((v66 as u64) >> 8) as u8 == SUB161(v23._0_16_,1)),-(v66 as u8 == SUB161(v23._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_101b17478 */ panic!("kuna: unstructured goto to label_101b17478");
    }
    v19 = (v58 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v58 >> 7 & 0xff00ff00ff00ff) << 8;
    v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
    v53 = v51 + (v50 + ((LZCOUNT(v19 >> 0x20 | v19 << 0x20) as u64) >> 3) & v52) * -0x20;
    if !(*((v53 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v53 + -0x20) as *mut i64) == -0x2d620ed814110a65) {
      v58 = v58 - 1 & v58;
      /* kuna: unstructured goto to label_101b17478 */ panic!("kuna: unstructured goto to label_101b17478");
    }
    v2 = *((v53 + -0x10) as *mut *mut u8);
    (**((*((v53 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v28,v2);
    if v93 != -0x38e53b197222a60e || CONCAT71(v92,v28) != -0x2d620ed814110a65 {
      /* kuna: unstructured goto to label_101b18318 */ panic!("kuna: unstructured goto to label_101b18318");
    }
    v5 = v2[0x1d6];
    v60 = v2[0x1d9];
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,v2);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v40,&mut v2[0x18]);
    v3 = *(&mut v2[0x1bc] as *mut u32);
    v66 = *(&mut v2[0x1c0] as *mut u64);
    if *(&mut v2[200] as *mut i64) != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v2[200]);
      v73 = CONCAT71(v92,v28);
      v254._8_8_ = v94;
      v254._0_8_ = v93;
      v72 = *(&mut v2[0xe0] as *mut i64);
      v61 = v73;
      if v72 != -1 {
        /* kuna: unstructured goto to label_101b17a54 */ panic!("kuna: unstructured goto to label_101b17a54");
      }
// label_101b17ba8:
      v71 = *(&mut v2[0xf8] as *mut i64);
      if v71 != -1 {
        /* kuna: unstructured goto to label_101b17a84 */ panic!("kuna: unstructured goto to label_101b17a84");
      }
    }
    else {
      v72 = *(&mut v2[0xe0] as *mut i64);
      v73 = 0xffffffffffffffff;
      v61 = 0xffffffffffffffff;
      if v72 == -1 {
        /* kuna: unstructured goto to label_101b17ba8 */ panic!("kuna: unstructured goto to label_101b17ba8");
      }
// label_101b17a54:
      v73 = v61;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v2[0xe0]);
      v72 = CONCAT71(v92,v28);
      v255._8_8_ = v94;
      v255._0_8_ = v93;
      v71 = *(&mut v2[0xf8] as *mut i64);
      if v71 != -1 {
// label_101b17a84:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v2[0xf8]);
        v71 = CONCAT71(v92,v28);
        v256._8_8_ = v94;
        v256._0_8_ = v93;
      }
    }
    v6 = v2[0x1ca];
    v63 = ((v2[0x1cb] as u8) as u64) as *mut u8;
    v7 = v2[0x1cc];
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsf6Ugp14WWaS_9delta_app(&mut v28,&mut v2[0x30]);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsf6Ugp14WWaS_9delta_app(&mut v30,&mut v2[0x48]);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsf6Ugp14WWaS_9delta_app(&mut v41,&mut v2[0x60]);
    v58 = *(&mut v2[0x88] as *mut u64);
    v54 = v58 * 0x18;
    v64 = v63;
    if v58 <= 0x555555555555555 {
      /* kuna: unstructured goto to label_101b17c28 */ panic!("kuna: unstructured goto to label_101b17c28");
    }
    v8 = 0;
    loop {
      v60 = v8;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,v54);
      v64 = v63;
// label_101b17c28:
      if v54 == 0 {
        v51 = 8;
        v63 = v64;
        /* kuna: unstructured goto to label_101b17cb4 */ panic!("kuna: unstructured goto to label_101b17cb4");
      }
      v63 = *(&mut v2[0x80] as *mut *mut u8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v54,8);
      v8 = 8;
      if !(v51 == 0) {
        break;
      }
    }
    if v58 != 0 {
      v53 = 0;
      v50 = v58;
      v62 = v63;
      loop {
        v63 = v62;
        if v54 - v53 == 0 {
          break;
        }
        v50 -= 1;
        v63 = &mut v62[0x18];
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,v62);
        v23._8_8_ = v142;
        v23._0_8_ = v29 as u64;
        *((v51 + v53) as *mut [u8; 16]) = v23._0_16_;
        *(((v51 + v53) as *mut [u8; 16])[1] as *mut *mut u8) = v143;
        v53 += 0x18;
        v62 = v63;
        if !(v50 != 0) {
          break;
        }
      }
    }
// label_101b17cb4:
    v8 = v2[0x90];
    if *(&mut v2[0xc0] as *mut i64) == 0 {
      /* kuna: unstructured goto to label_101b17d08 */ panic!("kuna: unstructured goto to label_101b17d08");
    }
    if *(&mut v2[0xb0] as *mut i64) != 0 {
      __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringIBW_B28_NtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleSettingsENtNtBe_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v42,*(&mut v2[0xb0] as *mut i64),*(&mut v2[0xb8] as *mut u64));
      v63 = *(&mut v2[0xa8] as *mut *mut u8);
      v54 = v63 as i64 * 0x18;
      if v63 <= (0x555555555555555 as *mut u8) {
        /* kuna: unstructured goto to label_101b17d24 */ panic!("kuna: unstructured goto to label_101b17d24");
      }
      loop {
        v61 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v61,v54);
// label_101b17d08:
          v42 = 0;
          v145 = 0;
          v63 = *(&mut v2[0xa8] as *mut *mut u8);
          v54 = v63 as i64 * 0x18;
          if (0x555555555555555 as *mut u8) < v63 {
            break;
          }
// label_101b17d24:
          if v54 == 0 {
            v142 = 8;
            v9 = v2[0x1cd];
            v53 = *(&mut v2[0x170] as *mut i64);
            v54 = v142;
            /* kuna: unstructured goto to label_101b17de4 */ panic!("kuna: unstructured goto to label_101b17de4");
          }
          v53 = *(&mut v2[0xa0] as *mut i64);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v61 = 8;
          v142 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v54,8);
          if v142 != 0 {
            if v63 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_101b17d98 */ panic!("kuna: unstructured goto to label_101b17d98");
            }
            v49 = 0;
            v62 = v63;
            /* kuna: unstructured goto to label_101b17d5c */ panic!("kuna: unstructured goto to label_101b17d5c");
          }
        }
      }
    }
    /* kuna: unstructured goto to label_101b1830c */ panic!("kuna: unstructured goto to label_101b1830c");
  }
// label_101b174e0:
  __RNvXsj_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettingsNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v29);
  memcpy(&mut v28,&mut v29,0x1e0);
  v35 = 0;
  v124 = 8;
  v128 = -1;
  v130 = -1;
  v36[0] = 0;
  v133 = 0;
  v132 = 0;
  v37[0] = 0;
  v134 = dat_107397d18 as u32;
  v135 = 0x101;
  v136 = 0;
  v137 = 0xff;
  v69 = a0;
  v70 = a2;
  v125 = dat_106fe71c0;
  v126 = dat_106fe71c8;
  /* kuna: unstructured goto to label_101b18304 */ panic!("kuna: unstructured goto to label_101b18304");
// label_101b17324:
  __RNvMs8_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_21StoredThreadReference21retain_local_metadata(v53);
// label_101b1732c:
  v53 += 0x178;
  if v53 == v88 + v89 * 0x178 {
    /* kuna: unstructured goto to label_101b17344 */ panic!("kuna: unstructured goto to label_101b17344");
  }
  v51 = *((v54 + 0x3f0) as *mut i64);
  /* kuna: unstructured goto to label_101b17254 */ panic!("kuna: unstructured goto to label_101b17254");
  loop {
    v62 = &mut v62[-1];
    v1 = v53 + 0x18;
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v43,v53);
    v24._8_8_ = v165;
    v24._0_8_ = v43;
    *((v142 + v49) as *mut [u8; 16]) = v24._0_16_;
    *(((v142 + v49) as *mut [u8; 16])[1] as *mut i64) = v166;
    v49 += 0x18;
    v53 = v1;
    if v62 == core::ptr::null_mut__ {
      break;
    }
// label_101b17d5c:
    if v54 == v49 {
      break;
    }
  }
// label_101b17d98:
  v9 = v2[0x1cd];
  v53 = *(&mut v2[0x170] as *mut i64);
  v54 = v142;
// label_101b17de4:
  v29 = v63; // branch-flip
  v143 = v63;
  if v53 != 0 {
    if *(&mut v2[0x160] as *mut i64) != 0 {
      __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(v44,*(&mut v2[0x160] as *mut i64),*(&mut v2[0x168] as *mut u64));
      /* kuna: unstructured goto to label_101b17df4 */ panic!("kuna: unstructured goto to label_101b17df4");
    }
// label_101b1830c:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095df338);
    v69 = a0;
    v70 = a2;
// label_101b18318:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095f6c60);
    v57 = v2;
// label_101b18324:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v28);
// label_101b1825c:
    v45._0_16_ = *(&mut v63[1] as *mut [u8; 16]);
    *(&mut v57[0xf] as *mut u64) = v94;
    v137 = v28;
  }
  else {
    v25._8_8_ = 0;
    v25._0_8_ = v44._8_8_;
    v44._0_16_ = v25._0_16_ << 0x40;
    v257 = 0;
    v142 = v54;
// label_101b17df4:
    v4 = v2[0x1ce];
    v63 = (v4 as u64) as *mut u8;
    v10 = v2[0x1cf];
    v59 = v2[0x1d0];
    v11 = v2[0x1c8];
    v12 = v2[0x1c9];
    v13 = v2[0x1d7];
    if *(&mut v2[0x188] as *mut i64) != 0 { // branch-flip
      if *(&mut v2[0x178] as *mut i64) == 0 {
        /* kuna: unstructured goto to label_101b1830c */ panic!("kuna: unstructured goto to label_101b1830c");
      }
      __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsNtNtBe_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(v45,*(&mut v2[0x178] as *mut i64),*(&mut v2[0x180] as *mut u64));
    }
    else {
      v26._8_8_ = 0;
      v26._0_8_ = v45._8_8_;
      v45._0_16_ = v26._0_16_ << 0x40;
      v258 = 0;
    }
    v14 = v2[0x1d1];
    v15 = v2[0x1d8];
    v61 = *(&mut v2[400] as *mut u64);
    if *(&mut v2[0x110] as *mut i64) != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v43,&mut v2[0x110]);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v46,&mut v2[0x128]);
      v68 = v43;
      v48._8_8_ = v166;
      v48._0_8_ = v165;
      v67 = CONCAT14(v59,v10 as u32) as u64;
      v54 = v68;
      if *(&mut v2[0x140] as *mut i64) != -1 {
        /* kuna: unstructured goto to label_101b17e90 */ panic!("kuna: unstructured goto to label_101b17e90");
      }
// label_101b17ef8:
      v54 = -1;
      v59 = v2[0x158];
      if *(&mut v2[0x1a8] as *mut i64) == 0 {
        /* kuna: unstructured goto to label_101b17f10 */ panic!("kuna: unstructured goto to label_101b17f10");
      }
// label_101b17ebc:
      if *(&mut v2[0x198] as *mut i64) == 0 {
        /* kuna: unstructured goto to label_101b1830c */ panic!("kuna: unstructured goto to label_101b1830c");
      }
      __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsNtNtBe_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(v47,*(&mut v2[0x198] as *mut i64),*(&mut v2[0x1a0] as *mut u64));
    }
    else {
      v67 = CONCAT14(v59,v10 as u32) as u64;
      v68 = -1;
      v54 = -1;
      if *(&mut v2[0x140] as *mut i64) == -1 {
        /* kuna: unstructured goto to label_101b17ef8 */ panic!("kuna: unstructured goto to label_101b17ef8");
      }
// label_101b17e90:
      v68 = v54;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v43,&mut v2[0x140]);
      v259._8_8_ = v166;
      v259._0_8_ = v165;
      v59 = v2[0x158];
      v54 = v43;
      if *(&mut v2[0x1a8] as *mut i64) != 0 {
        /* kuna: unstructured goto to label_101b17ebc */ panic!("kuna: unstructured goto to label_101b17ebc");
      }
// label_101b17f10:
      v47[0] = 0;
      v213 = 0;
    }
    v43 = v39;
    v165 = v251;
    v167 = v40._0_8_;
    v168 = v40._8_8_;
    v166 = v252;
    v169 = v253;
    v188 = v73;
    v189 = v254._0_8_;
    v190 = v254._8_8_;
    v192 = v255._0_8_;
    v193 = v255._8_8_;
    v191 = v72;
    v194 = v71;
    v195 = v256._0_8_;
    v196 = v256._8_8_;
    v221 = SUB81(v64,0);
    v173 = v95;
    v174 = v96;
    v175 = v41;
    v176 = v97;
    v171 = v94;
    v172 = v30;
    v170 = v93;
    v177 = v98;
    v186 = v144;
    v187 = v145;
    v184 = v143;
    v185 = v42;
    v182 = v29;
    v183 = v142;
    v206 = v44._0_8_;
    v207 = v44._8_8_;
    v215 = *(&mut v2[0x1b8] as *mut u32);
    v214 = *(&mut v2[0x1b0] as *mut u64);
    v225 = v67 as u8;
    v226 = (v67 >> 0x20) as u8;
    v209 = v45._0_8_;
    v210 = v45._8_8_;
    v208 = v257;
    v211 = v258;
    v198._0_16_ = v48._0_16_;
    v199 = v46;
    v200 = v233;
    v197 = v68;
    v201 = v234;
    v203 = v259._0_8_;
    v204 = v259._8_8_;
    v228 = *(&mut v2[0x1d2] as *mut u32);
    v65 = *(&mut v2[0x270] as *mut u32);
    v16 = v2[0x274];
    v17 = v2[0x275];
    v18 = v2[0x276];
    v178 = v58;
    v179 = v51;
    v180 = v58;
    v181 = v8;
    v202 = v54;
    v205 = v59;
    v212 = v61;
    v216 = v3;
    v217 = v66;
    v218 = v11;
    v219 = v12;
    v220 = v6;
    v222 = v7;
    v223 = v9;
    v224 = v4;
    v227 = v14;
    v229 = v5;
    v230 = v13;
    v231 = v15;
    v232 = v60;
    if *(&mut v2[0x1f8] as *mut i64) == -1 {
      v66 = 0xffffffffffffffff;
      if *(&mut v2[0x210] as *mut i64) == -1 {
        /* kuna: unstructured goto to label_101b1817c */ panic!("kuna: unstructured goto to label_101b1817c");
      }
// label_101b180e4:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v2[0x210]);
      v61 = CONCAT71(v92,v28);
      v44._8_8_ = v94;
      v44._0_8_ = v93;
      if *(&mut v2[0x228] as *mut i64) != -1 {
        /* kuna: unstructured goto to label_101b18108 */ panic!("kuna: unstructured goto to label_101b18108");
      }
// label_101b1818c:
      v55 = 0xffffffffffffffff;
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsf6Ugp14WWaS_9delta_app(v48,&mut v2[0x1e0]);
      if *(&mut v2[0x250] as *mut i64) == 0 {
        /* kuna: unstructured goto to label_101b181a4 */ panic!("kuna: unstructured goto to label_101b181a4");
      }
// label_101b18134:
      v63 = &mut v28;
      if *(&mut v2[0x240] as *mut i64) != 0 {
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsNtNtBe_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v29,*(&mut v2[0x240] as *mut i64),*(&mut v2[0x248] as *mut u64));
        if *(&mut v2[0x268] as *mut i64) != 0 {
          /* kuna: unstructured goto to label_101b18150 */ panic!("kuna: unstructured goto to label_101b18150");
        }
// label_101b181b4:
        v92 = 0;
        v28 = 0;
        v94 = 0;
        /* kuna: unstructured goto to label_101b181bc */ panic!("kuna: unstructured goto to label_101b181bc");
      }
      /* kuna: unstructured goto to label_101b1830c */ panic!("kuna: unstructured goto to label_101b1830c");
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v2[0x1f8]);
    v66 = CONCAT71(v92,v28);
    v40._8_8_ = v94;
    v40._0_8_ = v93;
    if *(&mut v2[0x210] as *mut i64) != -1 {
      /* kuna: unstructured goto to label_101b180e4 */ panic!("kuna: unstructured goto to label_101b180e4");
    }
// label_101b1817c:
    v61 = 0xffffffffffffffff;
    if *(&mut v2[0x228] as *mut i64) == -1 {
      /* kuna: unstructured goto to label_101b1818c */ panic!("kuna: unstructured goto to label_101b1818c");
    }
// label_101b18108:
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,&mut v2[0x228]);
    v55 = CONCAT71(v92,v28);
    v45._8_8_ = v94;
    v45._0_8_ = v93;
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsf6Ugp14WWaS_9delta_app(v48,&mut v2[0x1e0]);
    if *(&mut v2[0x250] as *mut i64) != 0 {
      /* kuna: unstructured goto to label_101b18134 */ panic!("kuna: unstructured goto to label_101b18134");
    }
// label_101b181a4:
    v29 = core::ptr::null_mut__;
    v143 = core::ptr::null_mut__;
    if *(&mut v2[0x268] as *mut i64) == 0 {
      /* kuna: unstructured goto to label_101b181b4 */ panic!("kuna: unstructured goto to label_101b181b4");
    }
// label_101b18150:
    v63 = &mut v28;
    if *(&mut v2[600] as *mut i64) == 0 {
      /* kuna: unstructured goto to label_101b1830c */ panic!("kuna: unstructured goto to label_101b1830c");
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v28,*(&mut v2[600] as *mut i64),*(&mut v2[0x260] as *mut u64));
// label_101b181bc:
    v246 = v65;
    v247 = v16;
    v248 = v17;
    v249 = v18;
    v233 = v66;
    v234 = v40._0_8_;
    v235 = v40._8_8_;
    v237 = v44._0_8_;
    v238 = v44._8_8_;
    v236 = v61;
    v239 = v55;
    v240 = v45._0_8_;
    v241 = v45._8_8_;
    v242 = v29;
    v243 = v142;
    v63 = &mut v28;
    v22._1_7_ = v92;
    v22[0] = v28;
    v22._8_8_ = v93;
    v244 = v143;
    v245 = v94;
    if v2[0x278] != 0xff {
      v57 = v45;
      v69 = a0;
      v70 = a2;
      if v2[0x278] == 0x19 {
        /* kuna: unstructured goto to label_101b18324 */ panic!("kuna: unstructured goto to label_101b18324");
      }
      v92 = ((*(&mut v2[0x278] as *mut u64) as u64) >> 8) as [u8; 7];
      v28 = *(&mut v2[0x278] as *mut u64) as u8;
      v93 = *(&mut v2[0x280] as *mut i64);
      v94 = *(&mut v2[0x288] as *mut u64);
      /* kuna: unstructured goto to label_101b1825c */ panic!("kuna: unstructured goto to label_101b1825c");
    }
    v57 = v45;
    v137 = 0xff;
    v69 = a0;
    v70 = a2;
  }
  memcpy(&mut v29,&mut v43,0x1e0);
  v158 = v242;
  v159 = v243;
  v160 = v244;
  v161 = v22._0_8_;
  v162 = v22._8_8_;
  v163 = v245;
  v164 = CONCAT17(v250,CONCAT16(v249,CONCAT15(v248,CONCAT14(v247,v246))));
  v150 = v234;
  v151 = v235;
  v152 = v236;
  v153 = v237;
  v154 = v238;
  v155 = v239;
  v156 = v240;
  v157 = v241;
  v146 = v48._0_8_;
  v147 = v48._8_8_;
  v148 = v46;
  v149 = v233;
  v38 = SUB161(v45._0_16_,7);
  v138 = SUB167(v45._0_16_,0);
  v140 = SUB161(v45._0_16_,0xf);
  v139 = SUB167(v45._0_16_,8);
  v141 = ((*(&mut v57[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
  v140 = *(&mut v57[0xf] as *mut u64) as u8;
  memcpy(&mut v28,&mut v29,0x278);
// label_101b18304:
  if (v83 != 0xffffffffffffffff && (v83 == 3)) {
    (**((v84 + 0x20) as *mut *mut *const ()))(v87,v85,v86);
  }
  v83 = v123 as u64;
  if CONCAT71(v92,v28) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v93,CONCAT71(v92,v28),1);
  }
  if v30 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v30,1);
  }
  if (v111 != -1 && (v111 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v112,v111,1);
  }
  if (v113 != -1 && (v113 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v113,1);
  }
  if (v115 != -1 && (v115 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,v115,1);
  }
  if v98 != 0 {
    v56 = (v97 + 0x20) as *mut u64;
    v54 = v98;
    loop {
      if v56[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56[-3],v56[-4],1);
      }
      if v56[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v56[-1],1);
      }
      v56 = &mut v56[6];
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v41 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v41 * 0x30,8);
  }
  if v101 != 0 {
    v56 = (v100 + 0x20) as *mut u64;
    v54 = v101;
    loop {
      if v56[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56[-3],v56[-4],1);
      }
      if v56[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v56[-1],1);
      }
      v56 = &mut v56[6];
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v99 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,v99 * 0x30,8);
  }
  if v104 != 0 {
    v56 = (v103 + 0x20) as *mut u64;
    v54 = v104;
    loop {
      if v56[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56[-3],v56[-4],1);
      }
      if v56[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v56[-1],1);
      }
      v56 = &mut v56[6];
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v102 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v103,v102 * 0x30,8);
  }
  if v107 != 0 {
    v56 = (v106 + 8) as *mut u64;
    v54 = v107;
    loop {
      if v56[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v56[-1],1);
      }
      v56 = &mut v56[3];
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v105 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v106,v105 * 0x18,8);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringIBQ_B14_NtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleSettingsEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v31);
  if v110 != 0 {
    v56 = (v109 + 8) as *mut u64;
    v54 = v110;
    loop {
      if v56[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v56[-1],1);
      }
      v56 = &mut v56[3];
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v108 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v108 * 0x18,8);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v32);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v33);
  if v117 != -1 {
    if v117 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v118,v117,1);
    }
    if v119 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v119,1);
    }
  }
  if (v121 != -1 && (v121 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122,v121,1);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v34);
  if (v126 != -1 && (v126 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v126,1);
  }
  if (v128 != -1 && (v128 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,v128,1);
  }
  if (v130 != -1 && (v130 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,v130,1);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v35);
  if v35 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124,v35 << 7,8);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v36);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtCse8sEpx4w0MC_14delta_settings12SecretStringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v37);
  if (v137 != 0xff && (0x19 <= v137)) {
    v54 = *(CONCAT71(v139,v38) as *mut i64);
    *(CONCAT71(v139,v38) as *mut i64) = v54 + -1;
    LORelease();
    if v54 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v38);
    }
  }
  __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(&mut v28,v70);
  if (v20._0_8_ != -1 && (v20._0_8_ != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20._8_8_,v20._0_8_ << 4,1);
  }
  v20._1_7_ = v92;
  v20[0] = v28;
  v20._8_8_ = v93;
  v90 = v94;
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v28,v70);
  v66 = v94;
  v51 = v93;
  v54 = CONCAT71(v92,v28);
  if v54 != -1 {
    v53 = v30;
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread7root_id(&mut v29,v70);
    v23._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(a1 as i64 + 0x1a8,&mut v29);
    v58 = SUB168(v23._0_16_,8);
    if SUB168(v23._0_16_,0) != 1 { // branch-flip
      v49 = 0;
    }
    else {
      v50 = *((a1 as i64 + 0x1b8) as *mut u64);
      if v50 <= v58 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v58,v50,0x1095fa4f0);
      }
      v49 = *((a1 as i64 + 0x1b0) as *mut i64) + v58 * 0x5c0;
    }
    if v54 == 3 {
      (**((v51 + 0x20) as *mut *mut *const ()))(v95,v66,v53);
    }
    if v49 != 0 {
      v54 = *((v49 + 0x2b8) as *mut i64);
      if v54 == 2 {
        (*(**((v49 + 0x2c0) as *mut *mut u64) as *mut *const ()))(v21,v49 + 0x2d8,*((v49 + 0x2c8) as *mut u64),*((v49 + 0x2d0) as *mut u64));
      }
      /* kuna: unstructured goto to label_101b17b28 */ panic!("kuna: unstructured goto to label_101b17b28");
    }
  }
  v54 = *((a1 as i64 + 0x160) as *mut i64);
  if v54 != -1 {
    if v54 == 2 {
      (*(**((a1 as i64 + 0x168) as *mut *mut u64) as *mut *const ()))(&mut v28,a1 as i64 + 0x180,*((a1 as i64 + 0x170) as *mut u64),*((a1 as i64 + 0x178) as *mut u64));
    }
    v21._1_7_ = v92;
    v21[0] = v28;
    v21._8_8_ = v93;
    v260 = v94;
    v261 = v30;
  }
// label_101b17b28:
  if (v78 != 0xffffffffffffffff && (2 <= v78)) {
    (**((v79 + 0x20) as *mut *mut *const ()))(v82,v80,v81);
  }
  v79 = v21._0_8_;
  v80 = v21._8_8_;
  v81 = v260;
  v82 = v261;
  v78 = v54;
  memcpy(v69,v27,0x580);
  return;
}
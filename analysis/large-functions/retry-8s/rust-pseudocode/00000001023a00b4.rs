// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1023a00b4; symbol: __RNvMs_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB4_14ResponseWriter25apply_ready_change_guides

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB4_14ResponseWriter25apply_ready_change_guides(mut a0: *mut ()) // return-dupe
{
  let mut v1: i64; // stack - 0x6c0 | x21 | x8
  let mut v2: i64; // stack - 0x1138 | stack - 0x6c0 | x15 | x20 | x8
  let mut v3: i64; // stack - 0x1130 | x8
  let mut v4: *mut i64; // x24
  let mut v5: *mut *const (); // stack - 0x10f0 | stack - 0x6e0 | stack - 0xae0 | x0 | x24 | x9
  let mut v6: u32; // stack - 0x10c | stack - 0x6d0 | stack - 0xd28 | w9
  let mut v7: u64; // tmp
  let mut v8: *const (); // stack - 0x1130 | stack - 0x190 | stack - 0x8e8 | stack - 0x9e8 | w8
  let mut v9: [u8; 16]; // d0 | q0 | ram 0x107e0f670 | ram 0x107e0f678 | stack - 0x10a8 | stack - 0x10b0 | stack - 0x788 | stack - 0x7a8 | stack - 0xb00
  let mut v10: [u8; 16]; // d0 | q0 | q1 | ram 0x106fed460 | ram 0x106fed468 | stack - 0x1098 | stack - 0x10a0 | stack - 0x788 | stack - 0xb18
  let mut v11: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x260 | stack - 0x290 | stack - 0xf80 | stack - 0xf88
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x190 | stack - 0xf18 | stack - 0xf1f | stack - 0xf20 | stack - 0xfa0 | stack - 0xfb0
  let mut v13: [u8; 16]; // q0 | q4 | stack - 0x1050 | stack - 0x180 | stack - 0xf08 | stack - 0xf10 | stack - 0xf60 | stack - 0xfa0 | stack - 0xfc0
  let mut v14: [u8; 16]; // d0 | q0 | q4 | stack - 0x190 | stack - 0x1a0 | stack - 0x5c8 | stack - 0x5d0 | stack - 0x9f8 | stack - 0xb38 | stack - 0xb40
  let mut v15: [u8; 16]; // q0 | stack - 0x190 | stack - 0x6c8 | stack - 0x6cc | stack - 0x6d0 | stack - 0x9f8 | stack - 0xb00
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0x1a0 | stack - 0x260 | stack - 0x478 | stack - 0x480 | stack - 0xde8 | stack - 0xdf0
  let mut v17: [u8; 16]; // q2 | stack - 0x180 | stack - 0x190 | stack - 0x398 | stack - 0x7c8
  let mut v18: [u8; 16]; // q1 | stack - 0x180 | stack - 0x388 | stack - 0x390 | stack - 0x7b8 | stack - 0x7c8
  let mut v19: [u8; 16]; // q0 | stack - 0x378 | stack - 0x380 | stack - 0x7a8 | stack - 0x7b8 | stack - 0x7c8
  let mut v20: [u8; 16]; // q3 | stack - 0x358 | stack - 0x360 | stack - 0x788 | stack - 0x7a8 | stack - 0x7b8
  let mut v21: [u8; 16]; // q2 | stack - 0x168 | stack - 0x2a0 | stack - 0x690 | stack - 0x9f8
  let mut v22: [u8; 16]; // q2 | stack - 0x168 | stack - 0x590 | stack - 0x5a0
  let mut v23: [u8; 16]; // q2 | stack - 0x168 | stack - 0x4a0 | stack - 0x4b0
  let mut v24: [u8; 16]; // q0 | q2 | stack - 0x168 | stack - 0x298 | stack - 0x2a0 | stack - 0x2b0 | stack - 0x460
  let mut v25: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160 | stack - 0xe70 | stack - 0xee0 | stack - 0xef0
  let mut v26: [u8; 16]; // q0 | q1 | q5 | stack - 0x158 | stack - 0x160 | stack - 0x180 | stack - 0x190 | stack - 0x2b0 | stack - 0xef0 | stack - 0xfb0 | stack - 0xfc0 | x1:x0
  let mut v27: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160 | stack - 0x290 | stack - 0x680 | stack - 0x690
  let mut v28: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160 | stack - 0x5b0 | stack - 0x680 | stack - 0x690
  let mut v29: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160 | stack - 0x560 | stack - 0x590
  let mut v30: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160 | stack - 0x490 | stack - 0x4a0
  let mut v31: [u8; 16]; // d0 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x288 | stack - 0x290 | stack - 0x2a0 | stack - 0x2b0
  let mut v32: [u8; 16]; // q0 | stack - 0x148 | stack - 0x150 | stack - 0xe60 | stack - 0xe70 | stack - 0xee0
  let mut v33: [u8; 16]; // q0 | q2 | stack - 0x148 | stack - 0x150 | stack - 0x190 | stack - 0xee0 | stack - 0xf60 | stack - 0xfb0 | stack - 0xfc0
  let mut v34: [u8; 16]; // q0 | stack - 0x148 | stack - 0x150 | stack - 0x5a0 | stack - 0x5b0 | stack - 0x680
  let mut v35: [u8; 16]; // q3 | stack - 0x128 | stack - 0x130 | stack - 0x4b0 | stack - 0x560
  let mut v36: [u8; 16]; // q3 | stack - 0x128 | stack - 0x130 | stack - 0x460 | stack - 0x490
  let mut v37: [u8; 16]; // d0 | q0 | q3 | stack - 0x128 | stack - 0x130 | stack - 0x258 | stack - 0x260 | stack - 0x290 | stack - 0x2a0
  let mut v38: [u8; 16]; // stack - 0x2a8
  let mut v39: [u8; 16]; // stack - 0x298 | stack - 0xb00 | stack - 0xb18
  let mut v40: [u8; 16]; // stack - 0x298 | stack - 0xb18 | stack - 0xdf0
  let mut v41: u32; // stack - 0x110 | stack - 0x6cc | stack - 0xc28
  let mut v42: u64; // d0 | stack - 0x10f8 | stack - 0x188 | stack - 0xf50 | stack - 0xf80 | stack - 0xf88 | stack - 0xfe0 | x20 | x23 | x8
  let mut v43: u64; // d1 | stack - 0x1010 | stack - 0x1140 | stack - 0x188 | stack - 0xf78 | stack - 0xf80 | x8
  let mut v44: u64; // q1 | stack - 0x1008 | stack - 0xf70 | stack - 0xf78
  let mut v45: u64; // stack - 0xf68 | stack - 0xf70 | stack - 0xf90
  let mut v46: u64; // stack - 0xf50 | stack - 0xf68 | stack - 0xf88
  let mut v47: u64; // stack - 0xf28 | stack - 0xf50
  let mut v48: *const (); // stack - 0x190 | stack - 0xae8 | stack - 0xf20 | w20 | w24
  let mut v49: [u8; 7]; // stack - 0xf1f
  let mut v50: u64; // stack - 0xf18 | stack - 0xf28
  let mut v51: u64; // stack - 0xf10 | stack - 0xf18
  let mut v52: u64; // stack - 0xf08 | stack - 0xf10
  let mut v53: u64; // stack - 0xef8 | stack - 0xf08
  let mut v54: u64; // stack - 0xed0 | stack - 0xef8
  let mut v55: u64; // stack - 0xec8 | stack - 0xed0
  let mut v56: u64; // stack - 0xec0 | stack - 0xec8
  let mut v57: u64; // stack - 0xeb8 | stack - 0xec0
  let mut v58: u64; // stack - 0xeb0 | stack - 0xeb8
  let mut v59: u64; // stack - 0xea8 | stack - 0xeb0
  let mut v60: *const (); // stack - 0x190 | stack - 0xea0 | w27
  let mut v61: u64; // stack - 0xe98 | stack - 0xea8
  let mut v62: u64; // stack - 0xe90 | stack - 0xe98
  let mut v63: u64; // stack - 0xe88 | stack - 0xe90
  let mut v64: u64; // stack - 0xe78 | stack - 0xe88
  let mut v65: u64; // stack - 0xe50 | stack - 0xe78
  let mut v66: u64; // stack - 0xe48 | stack - 0xe50
  let mut v67: u64; // stack - 0xe40 | stack - 0xe48
  let mut v68: u64; // stack - 0xe38 | stack - 0xe40
  let mut v69: u64; // stack - 0xe30 | stack - 0xe38
  let mut v70: u64; // stack - 0xe28 | stack - 0xe30
  let mut v71: u64; // stack - 0xe20 | stack - 0xe28
  let mut v72: u64; // stack - 0xe18 | stack - 0xe20
  let mut v73: u64; // stack - 0xe10 | stack - 0xe18
  let mut v74: u64; // stack - 0xe08 | stack - 0xe10
  let mut v75: u64; // stack - 0xe00 | stack - 0xe08
  let mut v76: u64; // stack - 0xdf8 | stack - 0xe00
  let mut v77: u64; // stack - 0xde0 | stack - 0xdf8
  let mut v78: u64; // stack - 0xdd8 | stack - 0xde0
  let mut v79: u64; // stack - 0xdd0 | stack - 0xdd8
  let mut v80: u64; // stack - 0xdc8 | stack - 0xdd0
  let mut v81: u64; // stack - 0xdc0 | stack - 0xdc8
  let mut v82: u64; // stack - 0xdb8 | stack - 0xdc0
  let mut v83: u64; // stack - 0xdb0 | stack - 0xdb8
  let mut v84: u64; // stack - 0xda8 | stack - 0xdb0
  let mut v85: u64; // stack - 0xda0 | stack - 0xda8
  let mut v86: u64; // stack - 0xd98 | stack - 0xda0
  let mut v87: u64; // stack - 0xd90 | stack - 0xd98
  let mut v88: u64; // stack - 0xd88 | stack - 0xd90
  let mut v89: u64; // stack - 0xd80 | stack - 0xd88
  let mut v90: u64; // stack - 0xd78 | stack - 0xd80
  let mut v91: u64; // stack - 0xd70 | stack - 0xd78
  let mut v92: u64; // stack - 0xd68 | stack - 0xd70
  let mut v93: u64; // stack - 0xd60 | stack - 0xd68
  let mut v94: u64; // stack - 0xd58 | stack - 0xd60
  let mut v95: u64; // stack - 0xd50 | stack - 0xd58
  let mut v96: u64; // stack - 0xd48 | stack - 0xd50
  let mut v97: u64; // stack - 0xd40 | stack - 0xd48
  let mut v98: u64; // stack - 0xd38 | stack - 0xd40
  let mut v99: [u8; 3]; // stack - 0xd24
  let mut v100: u64; // stack - 0xd20 | stack - 0xd38
  let mut v101: u64; // stack - 0xd18 | stack - 0xd20
  let mut v102: u64; // stack - 0xd10 | stack - 0xd18
  let mut v103: u64; // stack - 0xd08 | stack - 0xd10
  let mut v104: u64; // stack - 0xd00 | stack - 0xd08
  let mut v105: u64; // stack - 0xcf8 | stack - 0xd00
  let mut v106: u64; // stack - 0xcf0 | stack - 0xcf8
  let mut v107: u64; // stack - 0xce8 | stack - 0xcf0
  let mut v108: u64; // stack - 0xce0 | stack - 0xce8
  let mut v109: u64; // stack - 0xcd8 | stack - 0xce0
  let mut v110: u64; // stack - 0xcd0 | stack - 0xcd8
  let mut v111: u64; // stack - 0xcc8 | stack - 0xcd0
  let mut v112: u64; // stack - 0xcc0 | stack - 0xcc8
  let mut v113: u64; // stack - 0xcb8 | stack - 0xcc0
  let mut v114: u64; // stack - 0xcb0 | stack - 0xcb8
  let mut v115: u64; // stack - 0xca8 | stack - 0xcb0
  let mut v116: u64; // stack - 0xca0 | stack - 0xca8
  let mut v117: u64; // stack - 0xc98 | stack - 0xca0
  let mut v118: u64; // stack - 0xc90 | stack - 0xc98
  let mut v119: u64; // stack - 0xc88 | stack - 0xc90
  let mut v120: u64; // stack - 0xc80 | stack - 0xc88
  let mut v121: u64; // stack - 0xc78 | stack - 0xc80
  let mut v122: u64; // stack - 0xc70 | stack - 0xc78
  let mut v123: u64; // stack - 0xc68 | stack - 0xc70
  let mut v124: u64; // stack - 0xc60 | stack - 0xc68
  let mut v125: u64; // stack - 0xc58 | stack - 0xc60
  let mut v126: u64; // stack - 0xc50 | stack - 0xc58
  let mut v127: u64; // stack - 0xc48 | stack - 0xc50
  let mut v128: u64; // stack - 0xc40 | stack - 0xc48
  let mut v129: u64; // stack - 0xc38 | stack - 0xc40
  let mut v130: [u8; 3]; // stack - 0xc24
  let mut v131: u64; // stack - 0xc20 | stack - 0xc38
  let mut v132: *mut *mut u8; // stack - 0xad0 | stack - 0xc18 | x9
  let mut v133: *mut u8; // stack - 0xc10 | stack - 0xf00
  let mut v134: u64; // stack - 0xc08 | stack - 0xc20
  let mut v135: u64; // stack - 0xc00 | stack - 0xc08
  let mut v136: u64; // stack - 0xbf8 | stack - 0xc00
  let mut v137: u64; // stack - 0xbf0 | stack - 0xbf8
  let mut v138: u64; // stack - 0xbe8 | stack - 0xbf0
  let mut v139: u64; // stack - 0xbe0 | stack - 0xbe8
  let mut v140: u64; // stack - 0xbd8 | stack - 0xbe0
  let mut v141: u64; // stack - 0xbd0 | stack - 0xbd8
  let mut v142: u64; // stack - 0xbc8 | stack - 0xbd0
  let mut v143: u64; // stack - 0xbc0 | stack - 0xbc8
  let mut v144: u64; // stack - 0xbb8 | stack - 0xbc0
  let mut v145: u64; // stack - 0xbb0 | stack - 0xbb8
  let mut v146: u64; // stack - 0xba8 | stack - 0xbb0
  let mut v147: u64; // stack - 0xba0 | stack - 0xba8
  let mut v148: u64; // stack - 0xb98 | stack - 0xba0
  let mut v149: u64; // stack - 0xb90 | stack - 0xb98
  let mut v150: u64; // stack - 0xb88 | stack - 0xb90
  let mut v151: u64; // stack - 0xb80 | stack - 0xb88
  let mut v152: u64; // stack - 0xb78 | stack - 0xb80
  let mut v153: u64; // stack - 0xb70 | stack - 0xb78
  let mut v154: u64; // stack - 0xb68 | stack - 0xb70
  let mut v155: u64; // stack - 0xb60 | stack - 0xb68
  let mut v156: u64; // stack - 0xb58 | stack - 0xb60
  let mut v157: u64; // stack - 0xb50 | stack - 0xb58
  let mut v158: u64; // stack - 0xb48 | stack - 0xb50
  let mut v159: u64; // stack - 0xb40 | stack - 0xb48
  let mut v160: u64; // stack - 0xb38 | stack - 0xb40
  let mut v161: [u8; 3]; // stack - 0xb2c
  let mut v162: *mut u8; // stack - 0xb08
  let mut v163: u64; // stack - 0xaf0 | stack - 0xb38
  let mut v164: u64; // stack - 0xae8 | stack - 0xaf0
  let mut v165: u64; // stack - 0xad8 | stack - 0xae8
  let mut v166: *mut *mut u8; // stack - 0xad0
  let mut v167: *mut u8; // stack - 0xac8 | stack - 0xe80 | stack - 0xf00
  let mut v168: u64; // stack - 0xac0 | stack - 0xad8
  let mut v169: u64; // stack - 0xab8 | stack - 0xac0
  let mut v170: u64; // stack - 0xab0 | stack - 0xab8
  let mut v171: u64; // stack - 0xaa8 | stack - 0xab0
  let mut v172: u64; // stack - 0xaa0 | stack - 0xaa8
  let mut v173: u64; // stack - 0xa98 | stack - 0xaa0
  let mut v174: u64; // stack - 0xa90 | stack - 0xa98
  let mut v175: u64; // stack - 0xa88 | stack - 0xa90
  let mut v176: u64; // stack - 0xa80 | stack - 0xa88
  let mut v177: u64; // stack - 0xa78 | stack - 0xa80
  let mut v178: u64; // stack - 0xa70 | stack - 0xa78
  let mut v179: u64; // stack - 0xa68 | stack - 0xa70
  let mut v180: u64; // stack - 0xa60 | stack - 0xa68
  let mut v181: u64; // stack - 0xa58 | stack - 0xa60
  let mut v182: u64; // stack - 0xa50 | stack - 0xa58
  let mut v183: u64; // stack - 0xa48 | stack - 0xa50
  let mut v184: u64; // stack - 0xa40 | stack - 0xa48
  let mut v185: u64; // stack - 0xa38 | stack - 0xa40
  let mut v186: u64; // stack - 0xa30 | stack - 0xa38
  let mut v187: u64; // stack - 0xa28 | stack - 0xa30
  let mut v188: u64; // stack - 0xa20 | stack - 0xa28
  let mut v189: u64; // stack - 0xa18 | stack - 0xa20
  let mut v190: u64; // stack - 0xa10 | stack - 0xa18
  let mut v191: u64; // stack - 0xa08 | stack - 0xa10
  let mut v192: u64; // stack - 0xa00 | stack - 0xa08
  let mut v193: u64; // stack - 0x9e0 | stack - 0xa00
  let mut v194: u64; // stack - 0x9d8 | stack - 0x9e0
  let mut v195: u64; // stack - 0x9d0 | stack - 0x9d8
  let mut v196: u64; // stack - 0x9c8 | stack - 0x9d0
  let mut v197: u64; // stack - 0x9c0 | stack - 0x9c8
  let mut v198: u64; // stack - 0x9b8 | stack - 0x9c0
  let mut v199: u64; // stack - 0x9b0 | stack - 0x9b8
  let mut v200: u64; // stack - 0x9a8 | stack - 0x9b0
  let mut v201: u64; // stack - 0x9a0 | stack - 0x9a8
  let mut v202: u64; // stack - 0x998 | stack - 0x9a0
  let mut v203: u64; // stack - 0x990 | stack - 0x998
  let mut v204: u64; // stack - 0x988 | stack - 0x990
  let mut v205: u64; // stack - 0x980 | stack - 0x988
  let mut v206: u64; // stack - 0x978 | stack - 0x980
  let mut v207: u64; // stack - 0x970 | stack - 0x978
  let mut v208: u64; // stack - 0x968 | stack - 0x970
  let mut v209: u64; // stack - 0x960 | stack - 0x968
  let mut v210: u64; // stack - 0x958 | stack - 0x960
  let mut v211: u64; // stack - 0x950 | stack - 0x958
  let mut v212: u64; // stack - 0x948 | stack - 0x950
  let mut v213: u64; // stack - 0x940 | stack - 0x948
  let mut v214: u64; // stack - 0x938 | stack - 0x940
  let mut v215: u64; // stack - 0x930 | stack - 0x938
  let mut v216: u64; // stack - 0x928 | stack - 0x930
  let mut v217: u64; // stack - 0x920 | stack - 0x928
  let mut v218: u64; // stack - 0x918 | stack - 0x920
  let mut v219: u64; // stack - 0x910 | stack - 0x918
  let mut v220: u64; // stack - 0x908 | stack - 0x910
  let mut v221: u64; // stack - 0x900 | stack - 0x908
  let mut v222: u64; // stack - 0x8f8 | stack - 0x900
  let mut v223: u64; // stack - 0x8f0 | stack - 0x8f8
  let mut v224: u64; // stack - 0x8e0 | stack - 0x8f0
  let mut v225: u64; // stack - 0x8d8 | stack - 0x8e0
  let mut v226: u64; // stack - 0x8d0 | stack - 0x8d8
  let mut v227: u64; // stack - 0x8c8 | stack - 0x8d0
  let mut v228: u64; // stack - 0x8c0 | stack - 0x8c8
  let mut v229: u64; // stack - 0x8b8 | stack - 0x8c0
  let mut v230: u64; // stack - 0x8b0 | stack - 0x8b8
  let mut v231: u64; // stack - 0x8a8 | stack - 0x8b0
  let mut v232: u64; // stack - 0x8a0 | stack - 0x8a8
  let mut v233: u64; // stack - 0x898 | stack - 0x8a0
  let mut v234: u64; // stack - 0x890 | stack - 0x898
  let mut v235: u64; // stack - 0x888 | stack - 0x890
  let mut v236: u64; // stack - 0x880 | stack - 0x888
  let mut v237: u64; // stack - 0x878 | stack - 0x880
  let mut v238: u64; // stack - 0x870 | stack - 0x878
  let mut v239: u64; // stack - 0x868 | stack - 0x870
  let mut v240: u64; // stack - 0x860 | stack - 0x868
  let mut v241: u64; // stack - 0x858 | stack - 0x860
  let mut v242: u64; // stack - 0x850 | stack - 0x858
  let mut v243: u64; // stack - 0x848 | stack - 0x850
  let mut v244: u64; // stack - 0x840 | stack - 0x848
  let mut v245: u64; // stack - 0x838 | stack - 0x840
  let mut v246: u64; // stack - 0x830 | stack - 0x838
  let mut v247: u64; // stack - 0x828 | stack - 0x830
  let mut v248: u64; // stack - 0x820 | stack - 0x828
  let mut v249: u64; // stack - 0x818 | stack - 0x820
  let mut v250: u64; // stack - 0x810 | stack - 0x818
  let mut v251: u64; // stack - 0x808 | stack - 0x810
  let mut v252: u64; // stack - 0x800 | stack - 0x808
  let mut v253: u64; // stack - 0x7f8 | stack - 0x800
  let mut v254: u64; // stack - 0x7f0 | stack - 0x7f8
  let mut v255: *const (); // stack - 0x7e8
  let mut v256: *mut *const (); // stack - 0x7e0 | stack - 0xb20
  let mut v257: *mut u8; // stack - 0x6e8 | stack - 0xc10 | stack - 0xe80
  let mut v258: *mut *const (); // stack - 0x6e0 | stack - 0xae0
  let mut v259: *mut u8; // stack - 0x6d8 | stack - 0xac8 | stack - 0xc10
  let mut v260: u32; // stack - 0x6d0
  let mut v261: u32; // stack - 0x6cc
  let mut v262: u32; // stack - 0x6b8
  let mut v263: [u8; 3]; // stack - 0x6b4
  let mut v264: u64; // stack - 0x6b0 | stack - 0x7f0
  let mut v265: *mut *mut u8; // stack - 0x6a8
  let mut v266: *mut u8; // stack - 0x6a0 | stack - 0x6e8 | stack - 0xac8
  let mut v267: u64; // stack - 0x698 | stack - 0x6b0
  let mut v268: u64; // stack - 0x670 | stack - 0x698
  let mut v269: u64; // stack - 0x668 | stack - 0x670
  let mut v270: u64; // stack - 0x660 | stack - 0x668
  let mut v271: u64; // stack - 0x658 | stack - 0x660
  let mut v272: u64; // stack - 0x650 | stack - 0x658
  let mut v273: u64; // stack - 0x648 | stack - 0x650
  let mut v274: u64; // stack - 0x640 | stack - 0x648
  let mut v275: u64; // stack - 0x638 | stack - 0x640
  let mut v276: u64; // stack - 0x630 | stack - 0x638
  let mut v277: u64; // stack - 0x628 | stack - 0x630
  let mut v278: u64; // stack - 0x620 | stack - 0x628
  let mut v279: u64; // stack - 0x618 | stack - 0x620
  let mut v280: u64; // stack - 0x610 | stack - 0x618
  let mut v281: u64; // stack - 0x608 | stack - 0x610
  let mut v282: u64; // stack - 0x600 | stack - 0x608
  let mut v283: u64; // stack - 0x5f8 | stack - 0x600
  let mut v284: u64; // stack - 0x5f0 | stack - 0x5f8
  let mut v285: u64; // stack - 0x5e8 | stack - 0x5f0
  let mut v286: u64; // stack - 0x5e0 | stack - 0x5e8
  let mut v287: u64; // stack - 0x5d8 | stack - 0x5e0
  let mut v288: u64; // stack - 0x5d0 | stack - 0x5d8
  let mut v289: u64; // stack - 0x5c8 | stack - 0x5d0
  let mut v290: i32; // stack - 0x5b8
  let mut v291: [u8; 3]; // stack - 0x5b4
  let mut v292: u64; // stack - 0x580 | stack - 0x5c8
  let mut v293: u64; // stack - 0x578 | stack - 0x580
  let mut v294: u64; // stack - 0x570 | stack - 0x578
  let mut v295: u64; // stack - 0x568 | stack - 0x570
  let mut v296: u64; // stack - 0x550 | stack - 0x568
  let mut v297: u64; // stack - 0x548 | stack - 0x550
  let mut v298: u64; // stack - 0x540 | stack - 0x548
  let mut v299: u64; // stack - 0x538 | stack - 0x540
  let mut v300: u64; // stack - 0x530 | stack - 0x538
  let mut v301: u64; // stack - 0x528 | stack - 0x530
  let mut v302: u64; // stack - 0x520 | stack - 0x528
  let mut v303: u64; // stack - 0x518 | stack - 0x520
  let mut v304: u64; // stack - 0x510 | stack - 0x518
  let mut v305: u64; // stack - 0x508 | stack - 0x510
  let mut v306: u64; // stack - 0x500 | stack - 0x508
  let mut v307: u64; // stack - 0x4f8 | stack - 0x500
  let mut v308: u64; // stack - 0x4f0 | stack - 0x4f8
  let mut v309: u64; // stack - 0x4e8 | stack - 0x4f0
  let mut v310: u64; // stack - 0x4e0 | stack - 0x4e8
  let mut v311: u64; // stack - 0x4d8 | stack - 0x4e0
  let mut v312: u64; // stack - 0x4d0 | stack - 0x4d8
  let mut v313: u64; // stack - 0x4c8 | stack - 0x4d0
  let mut v314: u32; // stack - 0x4b8
  let mut v315: [u8; 3]; // stack - 0x4b4
  let mut v316: u64; // stack - 0x480 | stack - 0x4c8
  let mut v317: u64; // stack - 0x478 | stack - 0x480
  let mut v318: u64; // stack - 0x470 | stack - 0x478
  let mut v319: u64; // stack - 0x468 | stack - 0x470
  let mut v320: u64; // stack - 0x450 | stack - 0x468
  let mut v321: u64; // stack - 0x448 | stack - 0x450
  let mut v322: u64; // stack - 0x440 | stack - 0x448
  let mut v323: u64; // stack - 0x438 | stack - 0x440
  let mut v324: u64; // stack - 0x430 | stack - 0x438
  let mut v325: u64; // stack - 0x428 | stack - 0x430
  let mut v326: u64; // stack - 0x420 | stack - 0x428
  let mut v327: u64; // stack - 0x418 | stack - 0x420
  let mut v328: u64; // stack - 0x410 | stack - 0x418
  let mut v329: u64; // stack - 0x408 | stack - 0x410
  let mut v330: u64; // stack - 0x400 | stack - 0x408
  let mut v331: u64; // stack - 0x3f8 | stack - 0x400
  let mut v332: u64; // stack - 0x3f0 | stack - 0x3f8
  let mut v333: u64; // stack - 0x3e8 | stack - 0x3f0
  let mut v334: u64; // stack - 0x3e0 | stack - 0x3e8
  let mut v335: u64; // stack - 0x3d8 | stack - 0x3e0
  let mut v336: u64; // stack - 0x3d0 | stack - 0x3d8
  let mut v337: u64; // stack - 0x3c8 | stack - 0x3d0
  let mut v338: u32; // stack - 0x3b8
  let mut v339: [u8; 3]; // stack - 0x3b4
  let mut v340: *mut u8; // stack - 0x3b0 | stack - 0x6a0 | stack - 0x6d8
  let mut v341: *mut *const (); // stack - 0x3a8 | stack - 0x7e0
  let mut v342: *mut u8; // stack - 0x3a0 | stack - 0x3b0 | stack - 0x6a0
  let mut v343: u64; // stack - 0x398 | stack - 0x3c8
  let mut v344: u64; // stack - 0x390 | stack - 0x398
  let mut v345: u64; // stack - 0x388 | stack - 0x390
  let mut v346: u64; // stack - 0x380 | stack - 0x388
  let mut v347: u64; // stack - 0x378 | stack - 0x380
  let mut v348: u64; // stack - 0x370 | stack - 0x378
  let mut v349: u64; // stack - 0x368 | stack - 0x370
  let mut v350: u64; // stack - 0x360 | stack - 0x368
  let mut v351: u64; // stack - 0x358 | stack - 0x360
  let mut v352: u64; // stack - 0x350 | stack - 0x358
  let mut v353: u64; // stack - 0x348 | stack - 0x350
  let mut v354: u64; // stack - 0x340 | stack - 0x348
  let mut v355: u64; // stack - 0x338 | stack - 0x340
  let mut v356: u64; // stack - 0x330 | stack - 0x338
  let mut v357: u64; // stack - 0x328 | stack - 0x330
  let mut v358: u64; // stack - 0x320 | stack - 0x328
  let mut v359: u64; // stack - 0x318 | stack - 0x320
  let mut v360: u64; // stack - 0x310 | stack - 0x318
  let mut v361: u64; // stack - 0x308 | stack - 0x310
  let mut v362: u64; // stack - 0x300 | stack - 0x308
  let mut v363: u64; // stack - 0x2f8 | stack - 0x300
  let mut v364: u64; // stack - 0x2f0 | stack - 0x2f8
  let mut v365: u64; // stack - 0x2e8 | stack - 0x2f0
  let mut v366: u64; // stack - 0x2e0 | stack - 0x2e8
  let mut v367: u64; // stack - 0x2d8 | stack - 0x2e0
  let mut v368: u64; // stack - 0x2d0 | stack - 0x2d8
  let mut v369: u64; // stack - 0x2c8 | stack - 0x2d0
  let mut v370: u32; // stack - 0x2b8
  let mut v371: [u8; 3]; // stack - 0x2b4
  let mut v372: u64; // stack - 0x280 | stack - 0x2c8
  let mut v373: u64; // stack - 0x278 | stack - 0x280
  let mut v374: u64; // stack - 0x270 | stack - 0x278
  let mut v375: u64; // stack - 0x268 | stack - 0x270
  let mut v376: u64; // stack - 0x250 | stack - 0x268
  let mut v377: u64; // stack - 0x248 | stack - 0x250
  let mut v378: u64; // stack - 0x240 | stack - 0x248
  let mut v379: u64; // stack - 0x238 | stack - 0x240
  let mut v380: u64; // stack - 0x230 | stack - 0x238
  let mut v381: u64; // stack - 0x228 | stack - 0x230
  let mut v382: u64; // stack - 0x220 | stack - 0x228
  let mut v383: u64; // stack - 0x218 | stack - 0x220
  let mut v384: u64; // stack - 0x210 | stack - 0x218
  let mut v385: u64; // stack - 0x208 | stack - 0x210
  let mut v386: u64; // stack - 0x200 | stack - 0x208
  let mut v387: u64; // stack - 0x1f8 | stack - 0x200
  let mut v388: u64; // stack - 0x1f0 | stack - 0x1f8
  let mut v389: u64; // stack - 0x1e8 | stack - 0x1f0
  let mut v390: u64; // stack - 0x1e0 | stack - 0x1e8
  let mut v391: u64; // stack - 0x1d8 | stack - 0x1e0
  let mut v392: u64; // stack - 0x1d0 | stack - 0x1d8
  let mut v393: u64; // stack - 0x1c8 | stack - 0x1d0
  let mut v394: u64; // stack - 0x1b8 | stack - 0x1c8
  let mut v395: *mut u8; // stack - 0x1b0
  let mut v396: u64; // stack - 0x1a8 | stack - 0x1b8
  let mut v397: *mut u8; // stack - 0x170 | stack - 0x3a0 | stack - 0x3b0
  let mut v398: u64; // stack - 0x168 | stack - 0x1a8
  let mut v399: u64; // stack - 0x160 | stack - 0x168
  let mut v400: u64; // stack - 0x158 | stack - 0x160
  let mut v401: u64; // stack - 0x150 | stack - 0x158
  let mut v402: u64; // stack - 0x148 | stack - 0x150
  let mut v403: u64; // stack - 0x140 | stack - 0x148
  let mut v404: u64; // stack - 0x138 | stack - 0x140
  let mut v405: u64; // stack - 0x130 | stack - 0x138
  let mut v406: u64; // stack - 0x128 | stack - 0x130
  let mut v407: u64; // stack - 0x120 | stack - 0x128
  let mut v408: u64; // stack - 0x118 | stack - 0x120
  let mut v409: u32; // stack - 0x110
  let mut v410: u32; // stack - 0x10c
  let mut v411: u64; // stack - 0x108 | stack - 0x118
  let mut v412: u64; // stack - 0x100 | stack - 0x108
  let mut v413: u64; // stack - 0x100 | stack - 0xf8
  let mut v414: u64; // stack - 0xf0 | stack - 0xf8
  let mut v415: u64; // stack - 0xe8 | stack - 0xf0
  let mut v416: u64; // stack - 0xe0 | stack - 0xe8
  let mut v417: u64; // stack - 0xd8 | stack - 0xe0
  let mut v418: u64; // stack - 0xd0 | stack - 0xd8
  let mut v419: u64; // stack - 0xc8 | stack - 0xd0
  let mut v420: u64; // stack - 0xc0 | stack - 0xc8
  let mut v421: u64; // stack - 0xb8 | stack - 0xc0
  let mut v422: u64; // stack - 0xb0 | stack - 0xb8
  let mut v423: u64; // stack - 0xa8 | stack - 0xb0
  let mut v424: u64; // stack - 0xa0 | stack - 0xa8
  let mut v425: u64; // stack - 0x98 | stack - 0xa0
  let mut v426: u32; // stack - 0x9e7
  let mut v427: [u8; 3]; // stack - 0x9e3
  let mut v428: u32; // stack - 0x8e7
  let mut v429: [u8; 3]; // stack - 0x8e3
  let mut v430: u32; // stack - 0x7e7
  let mut v431: [u8; 3]; // stack - 0x7e3
  let mut v432: *mut u8; // stack - 0x170 | stack - 0x3a0 | stack - 0x7d8
  let mut v433: *mut *const (); // stack - 0x3a8 | stack - 0x7d0
  let mut v434: u64; // stack - 0x798 | stack - 0x98
  let mut v435: u64; // stack - 0x790 | stack - 0x798
  let mut v436: u64; // stack - 0x778 | stack - 0x790
  let mut v437: u64; // stack - 0x770 | stack - 0x778
  let mut v438: u64; // stack - 0x768 | stack - 0x770
  let mut v439: u64; // stack - 0x760 | stack - 0x768
  let mut v440: u64; // stack - 0x758 | stack - 0x760
  let mut v441: u64; // stack - 0x750 | stack - 0x758
  let mut v442: u64; // stack - 0x748 | stack - 0x750
  let mut v443: u64; // stack - 0x740 | stack - 0x748
  let mut v444: u64; // stack - 0x738 | stack - 0x740
  let mut v445: u64; // stack - 0x730 | stack - 0x738
  let mut v446: u64; // stack - 0x728 | stack - 0x730
  let mut v447: u64; // stack - 0x720 | stack - 0x728
  let mut v448: u64; // stack - 0x718 | stack - 0x720
  let mut v449: u64; // stack - 0x710 | stack - 0x718
  let mut v450: u64; // stack - 0x708 | stack - 0x710
  let mut v451: u64; // stack - 0x700 | stack - 0x708
  let mut v452: u64; // stack - 0x6f8 | stack - 0x700
  let mut v453: u64; // stack - 0x6f0 | stack - 0x6f8
  let mut v454: *mut u8; // stack - 0x170 | stack - 0x7d8
  let mut v455: *mut *const (); // stack - 0x7d0
  let mut v456: i64; // stack - 0xf48
  let mut v457: *mut u8; // stack - 0x7d8
  let mut v458: u64; // stack - 0x6f0
  let mut v459: u64; // d0 | ram 0x106fed460 | stack - 0x10a0
  let mut v460: u64; // q0 | ram 0x106fed468 | stack - 0x1098
  let mut v461: *mut *const (); // d8 | ram 0x107e0f648
  let mut v462: u64; // d0 | ram 0x107e0f670 | stack - 0x10b0
  let mut v463: u64; // q0 | ram 0x107e0f678 | stack - 0x10a8
  let mut v464: [u8; 17]; // stack - 0x81
  let mut v465: [u8; 16]; // d0 | q0 | stack - 0x10d0 | stack - 0x10f8 | stack - 0x1130 | stack - 0x1140 | stack - 0x188 | stack - 0x190 | stack - 0x2b0 | stack - 0xae8 | stack - 0xf38 | w10 | w20 | w24 | w26 | w27 | w8 | x20 | x21 | x22 | x23 | x8 | x9
  let mut v466: [u8; 8]; // stack - 0x190 | stack - 0xea0 | w8
  let mut v467: *const (); // stack - 0x190 | stack - 0xf20 | w8
  let mut v468: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0x180 | stack - 0x190 | stack - 0x2a8 | stack - 0x2b0 | w8 | x0 | x10 | x21 | x8 | x9
  let mut v469: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x180 | stack - 0x4b0 | stack - 0xe18 | stack - 0xe20
  let mut v470: [u8; 16]; // q0 | stack - 0xf38
  let mut v471: *mut u8; // stack - 0x6e8 | stack - 0xb28 | x28 | x8
  let mut v472: *mut u8; // d1 | stack - 0x3b0
  let mut v473: [u8; 16]; // q4 | stack - 0x1050 | stack - 0xfc0 | x5 | x8
  let mut v474: u32; // stack - 0x2b5 | stack - 0x2b8 | stack - 0x6cd | stack - 0x6d0 | w8
  let mut v475: *mut u8; // q6 | stack - 0x1038 | stack - 0x6e8 | stack - 0xfa8 | x20 | x28 | x8
  let mut v476: u64; // d0 | stack - 0x1b8 | stack - 0xb10
  let mut v477: [u8; 16]; // q0 | stack - 0xfa0 | x1
  let mut v478: *mut [u8; 16]; // stack - 0x1088 | stack - 0x10c8 | x20 | x27 | x9
  let mut v479: *mut *const (); // stack - 0x10f0 | stack - 0x6e0 | stack - 0x7e0 | stack - 0xb20 | x0 | x1 | x23 | x9
  let mut v480: *mut *const (); // stack - 0x10f0 | stack - 0x1100 | stack - 0x188 | stack - 0x4b0 | stack - 0x6e0 | stack - 0xb20 | x0 | x22 | x23 | x8 | x9
  let mut v481: u64; // d0 | stack - 0x1000 | stack - 0x10d0 | stack - 0x10f8 | stack - 0x188 | stack - 0xf70 | stack - 0xf90 | x0 | x20 | x22 | x23 | x8 | x9
  let mut v482: u64; // d0 | q0 | stack - 0x190 | stack - 0x240 | stack - 0x2a0 | stack - 0x340 | stack - 0x440 | stack - 0x540 | stack - 0x640 | stack - 0xf68 | stack - 0xf88 | stack - 0xf90 | stack - 0xff8 | x0 | x21 | x28
  let mut v483: u64; // d5 | stack - 0x1060 | stack - 0x1070 | stack - 0x1128 | stack - 0xfd0 | x1 | x13 | x16 | x8
  let mut v484: *mut u32; // stack - 0x10c0 | x10 | x26 | x8 | x9
  let mut v485: i64; // q0 | stack - 0x1090 | stack - 0x2a0 | stack - 0xf48 | stack - 0xfd8 | x20 | x22 | x26 | x27 | x8 | x9
  let mut v486: u64; // x10 | x12
  let mut v487: u64; // x10
  let mut v488: i64; // stack - 0x2b0 | stack - 0x6c8 | x0 | x11 | x21 | x22 | x26
  let mut v489: u64; // x12 | x13
  let mut v490: u8; // b0 | d0 | h0 | s0 | w13
  let mut v491: *mut u8; // q6 | stack - 0x1038 | stack - 0x1100 | stack - 0x1128 | stack - 0x6d8 | stack - 0x6e8 | stack - 0xac8 | stack - 0xb18 | stack - 0xe80 | stack - 0xfa8 | x19 | x20 | x25 | x8
  let mut v492: *mut u8; // stack - 0x1100 | x19 | x25
  let mut v493: *mut [u8; 16]; // stack - 0x1088 | stack - 0x10c8 | x10 | x20 | x27 | x9
  let mut v494: *mut [u8; 16]; // stack - 0x1088 | stack - 0x10c8 | x20 | x27
  let mut v495: *mut u8; // q6 | stack - 0x1038 | stack - 0x1078 | stack - 0x3b0 | stack - 0x6d0 | stack - 0x6d8 | stack - 0x6e8 | stack - 0xf00 | stack - 0xfa8 | x20 | x21 | x26 | x28 | x8
  let mut v496: *mut u64; // x21 | x27
  let mut v497: i64; // stack - 0x2a8 | stack - 0x6c0 | stack - 0x6c8 | x0 | x21 | x8
  let mut v498: i64; // stack - 0x1090 | x22
  let mut v499: i32; // stack - 0xb30 | w23
  let mut v500: i64; // stack - 0x10d0 | stack - 0xfb0 | x23 | x24
  let mut v501: *const (); // stack - 0x190 | stack - 0x7e8 | stack - 0x8e8 | w10 | w26
  let mut v502: u64; // stack - 0x10b8 | x28
  let mut v503: [u8; 16]; // d1 | q1 | stack - 0xf38 | stack - 0xf60
  let mut v504: [u8; 16]; // d1 | q1 | stack - 0xef0 | stack - 0xf38
  let mut v505: [u8; 16]; // d1 | q1 | stack - 0xe60 | stack - 0xe70
  let mut v506: [u8; 16]; // d1 | q1 | stack - 0xdf0 | stack - 0xe60
  let mut v507: *mut *const (); // stack - 0x10f0 | stack - 0x6e0 | x0 | x22 | x9
  let mut v508: *mut [u8; 16]; // stack - 0x1080 | x8
  let mut v509: *mut u8; // q6 | stack - 0x1038 | stack - 0x1078 | stack - 0x6d0 | stack - 0x6e8 | stack - 0xfa8 | x20
  let mut v510: u64; // stack - 0x1070 | x1
  let mut v511: u64; // stack - 0x1068
  let mut v512: u64; // d5 | stack - 0x1060 | stack - 0x1128 | stack - 0xfd0 | x16 | x8
  let mut v513: i64; // q5 | stack - 0x1058 | stack - 0xfc8 | x9
  let mut v514: [u8; 16]; // q4 | stack - 0x1050 | stack - 0xfc0
  let mut v515: u64; // d6 | stack - 0x1040
  let mut v516: *mut u8; // q6 | stack - 0x1038 | stack - 0x6e8 | stack - 0xfa8 | x20
  let mut v517: u64; // d2 | stack - 0x1030
  let mut v518: u64; // q2 | stack - 0x1028
  let mut v519: [u8; 16]; // q1 | q3 | stack - 0x1020 | stack - 0xf90
  let mut v520: u64; // d1 | stack - 0x1010 | stack - 0xf80
  let mut v521: u64; // q1 | stack - 0x1008 | stack - 0xf78
  let mut v522: u64; // d0 | stack - 0x1000 | stack - 0xf70
  let mut v523: u64; // q0 | stack - 0xf68 | stack - 0xff8
  let mut v524: u64; // d1 | stack - 0xff0
  let mut v525: u64; // q1 | stack - 0xfe8
  let mut v526: u64; // d0 | stack - 0xf50 | stack - 0xfe0
  let mut v527: i64; // q0 | stack - 0xf48 | stack - 0xfd8 | x9
  let mut v528: [u8; 16]; // q6 | stack - 0xfd0 | x4 | x8
  let mut v529: [u8; 16]; // q5 | stack - 0xfb0 | x23
  let mut v530: u64; // stack - 0xf90
  let mut v531: u64; // stack - 0xf88
  let mut v532: u64; // d1 | stack - 0x1010 | stack - 0xf80
  let mut v533: u64; // q1 | stack - 0x1008 | stack - 0xf78 | x4
  let mut v534: u64; // d0 | stack - 0x1000 | stack - 0xf70 | x5
  let mut v535: u64; // q0 | stack - 0xf68 | stack - 0xff8 | x4
  let mut v536: [u8; 16]; // q2 | stack - 0xf60 | x4 | x5
  let mut v537: u64; // d0 | stack - 0xf50 | stack - 0xfe0 | x5
  let mut v538: i64; // q0 | stack - 0xf48 | stack - 0xfd8 | x9
  let mut v539: u64; // stack - 0x180 | stack - 0xf28 | x8
  let mut v540: [u8; 7]; // stack - 0xf1f
  let mut v541: u64; // stack - 0x188 | stack - 0xf18 | x9
  let mut v542: u64; // d0 | stack - 0x180 | stack - 0xf10
  let mut v543: u64; // q0 | stack - 0x178 | stack - 0xf08
  let mut v544: *mut u8; // d1 | stack - 0x170 | stack - 0xf00
  let mut v545: u64; // q1 | stack - 0x168 | stack - 0xef8
  let mut v546: [u8; 16]; // d0 | q0 | stack - 0xef0
  let mut v547: [u8; 16]; // d1 | q1 | stack - 0xee0
  let mut v548: u64; // d0 | stack - 0x140 | stack - 0xed0
  let mut v549: u64; // q0 | stack - 0x138 | stack - 0xec8
  let mut v550: u64; // d1 | stack - 0x130 | stack - 0xec0
  let mut v551: u64; // q1 | stack - 0x128 | stack - 0xeb8
  let mut v552: u64; // d0 | stack - 0x120 | stack - 0xeb0
  let mut v553: u64; // q0 | stack - 0x118 | stack - 0xea8
  let mut v554: u64; // stack - 0x188 | stack - 0xe98 | x9
  let mut v555: u64; // d0 | stack - 0x180 | stack - 0xe90
  let mut v556: u64; // q0 | stack - 0x178 | stack - 0xe88
  let mut v557: *mut u8; // d1 | stack - 0x170 | stack - 0xe80
  let mut v558: u64; // q1 | stack - 0x168 | stack - 0xe78
  let mut v559: [u8; 16]; // stack - 0xe70
  let mut v560: [u8; 16]; // stack - 0xe60
  let mut v561: u64; // d0 | stack - 0x140 | stack - 0xe50
  let mut v562: u64; // q0 | stack - 0x138 | stack - 0xe48
  let mut v563: u64; // d1 | stack - 0x130 | stack - 0xe40
  let mut v564: u64; // q1 | stack - 0x128 | stack - 0xe38
  let mut v565: u64; // d0 | stack - 0x120 | stack - 0xe30
  let mut v566: u64; // q0 | stack - 0x118 | stack - 0xe28
  let mut v567: u64; // d0 | d1 | stack - 0x4b0 | stack - 0xe20
  let mut v568: u64; // q0 | q1 | stack - 0x4a8 | stack - 0xe18
  let mut v569: u64; // d1 | d2 | stack - 0x4a0 | stack - 0xe10
  let mut v570: u64; // q1 | q2 | stack - 0x498 | stack - 0xe08
  let mut v571: u64; // d1 | stack - 0x490 | stack - 0xe00
  let mut v572: u64; // q1 | stack - 0x488 | stack - 0xdf8
  let mut v573: [u8; 16]; // q0 | stack - 0xdf0
  let mut v574: u64; // d0 | d2 | stack - 0x470 | stack - 0xde0
  let mut v575: u64; // q0 | q2 | stack - 0x468 | stack - 0xdd8
  let mut v576: u64; // d1 | d3 | stack - 0x460 | stack - 0xdd0
  let mut v577: u64; // q1 | q3 | stack - 0x458 | stack - 0xdc8
  let mut v578: u64; // d1 | d2 | stack - 0x450 | stack - 0xdc0
  let mut v579: u64; // q1 | q2 | stack - 0x448 | stack - 0xdb8
  let mut v580: u64; // d0 | d1 | stack - 0x440 | stack - 0xdb0
  let mut v581: u64; // q0 | q1 | stack - 0x438 | stack - 0xda8
  let mut v582: u64; // d0 | d2 | stack - 0x430 | stack - 0xda0
  let mut v583: u64; // q0 | q2 | stack - 0x428 | stack - 0xd98
  let mut v584: u64; // d1 | d3 | stack - 0x420 | stack - 0xd90
  let mut v585: u64; // q1 | q3 | stack - 0x418 | stack - 0xd88
  let mut v586: u64; // d1 | d2 | stack - 0x410 | stack - 0xd80
  let mut v587: u64; // q1 | q2 | stack - 0x408 | stack - 0xd78
  let mut v588: u64; // d0 | stack - 0x400 | stack - 0xd70
  let mut v589: u64; // q0 | stack - 0x3f8 | stack - 0xd68
  let mut v590: u64; // d0 | d1 | stack - 0x3f0 | stack - 0xd60
  let mut v591: u64; // q0 | q1 | stack - 0x3e8 | stack - 0xd58
  let mut v592: u64; // d1 | d2 | stack - 0x3e0 | stack - 0xd50
  let mut v593: u64; // q1 | q2 | stack - 0x3d8 | stack - 0xd48
  let mut v594: u64; // d0 | d1 | stack - 0x3d0 | stack - 0xd40
  let mut v595: u64; // q0 | q1 | stack - 0x3c8 | stack - 0xd38
  let mut v596: u32; // stack - 0x3b8 | stack - 0x8e7 | stack - 0xd28 | w8
  let mut v597: [u8; 3]; // stack - 0x3b4 | stack - 0xd24
  let mut v598: u64; // d0 | d1 | stack - 0x5b0 | stack - 0xd20
  let mut v599: u64; // q0 | q1 | stack - 0x5a8 | stack - 0xd18
  let mut v600: u64; // d0 | d2 | stack - 0x5a0 | stack - 0xd10
  let mut v601: u64; // q0 | q2 | stack - 0x598 | stack - 0xd08
  let mut v602: u64; // d0 | d1 | stack - 0x590 | stack - 0xd00
  let mut v603: u64; // q0 | q1 | stack - 0x588 | stack - 0xcf8
  let mut v604: u64; // d0 | stack - 0x580 | stack - 0xcf0
  let mut v605: u64; // q0 | stack - 0x578 | stack - 0xce8
  let mut v606: u64; // d0 | d2 | stack - 0x570 | stack - 0xce0
  let mut v607: u64; // q0 | q2 | stack - 0x568 | stack - 0xcd8
  let mut v608: u64; // d0 | d3 | stack - 0x560 | stack - 0xcd0
  let mut v609: u64; // q0 | q3 | stack - 0x558 | stack - 0xcc8
  let mut v610: u64; // d0 | d2 | stack - 0x550 | stack - 0xcc0
  let mut v611: u64; // q0 | q2 | stack - 0x548 | stack - 0xcb8
  let mut v612: u64; // d0 | d1 | stack - 0x540 | stack - 0xcb0
  let mut v613: u64; // q0 | q1 | stack - 0x538 | stack - 0xca8
  let mut v614: u64; // d0 | d2 | stack - 0x530 | stack - 0xca0
  let mut v615: u64; // q0 | q2 | stack - 0x528 | stack - 0xc98
  let mut v616: u64; // d0 | d3 | stack - 0x520 | stack - 0xc90
  let mut v617: u64; // q0 | q3 | stack - 0x518 | stack - 0xc88
  let mut v618: u64; // d0 | d2 | stack - 0x510 | stack - 0xc80
  let mut v619: u64; // q0 | q2 | stack - 0x508 | stack - 0xc78
  let mut v620: u64; // d0 | stack - 0x500 | stack - 0xc70
  let mut v621: u64; // q0 | stack - 0x4f8 | stack - 0xc68
  let mut v622: u64; // d0 | d1 | stack - 0x4f0 | stack - 0xc60
  let mut v623: u64; // q0 | q1 | stack - 0x4e8 | stack - 0xc58
  let mut v624: u64; // d0 | d2 | stack - 0x4e0 | stack - 0xc50
  let mut v625: u64; // q0 | q2 | stack - 0x4d8 | stack - 0xc48
  let mut v626: u64; // d0 | d1 | stack - 0x4d0 | stack - 0xc40
  let mut v627: u64; // q0 | q1 | stack - 0x4c8 | stack - 0xc38
  let mut v628: u32; // stack - 0x4b8 | stack - 0x9e7 | stack - 0xc28 | w8
  let mut v629: [u8; 3]; // stack - 0x4b4 | stack - 0xc24
  let mut v630: u64; // d0 | stack - 0x6b0 | stack - 0xc20
  let mut v631: *mut *mut u8; // q0 | stack - 0x6a8 | stack - 0xc18
  let mut v632: *mut u8; // d2 | stack - 0x6a0 | stack - 0xc10
  let mut v633: u64; // q2 | stack - 0x698 | stack - 0xc08
  let mut v634: u64; // d0 | d1 | stack - 0x690 | stack - 0xc00
  let mut v635: u64; // q0 | q1 | stack - 0x688 | stack - 0xbf8
  let mut v636: u64; // d0 | d1 | stack - 0x680 | stack - 0xbf0
  let mut v637: u64; // q0 | q1 | stack - 0x678 | stack - 0xbe8
  let mut v638: u64; // d0 | d2 | stack - 0x670 | stack - 0xbe0
  let mut v639: u64; // q0 | q2 | stack - 0x668 | stack - 0xbd8
  let mut v640: u64; // d1 | d3 | stack - 0x660 | stack - 0xbd0
  let mut v641: u64; // q1 | q3 | stack - 0x658 | stack - 0xbc8
  let mut v642: u64; // d0 | d2 | stack - 0x650 | stack - 0xbc0
  let mut v643: u64; // q0 | q2 | stack - 0x648 | stack - 0xbb8
  let mut v644: u64; // d0 | d3 | stack - 0x640 | stack - 0xbb0
  let mut v645: u64; // q0 | q3 | stack - 0x638 | stack - 0xba8
  let mut v646: u64; // d0 | d4 | stack - 0x630 | stack - 0xba0
  let mut v647: u64; // q0 | q4 | stack - 0x628 | stack - 0xb98
  let mut v648: u64; // d3 | stack - 0x620 | stack - 0xb90
  let mut v649: u64; // q3 | stack - 0x618 | stack - 0xb88
  let mut v650: u64; // d1 | d2 | stack - 0x610 | stack - 0xb80
  let mut v651: u64; // q1 | q2 | stack - 0x608 | stack - 0xb78
  let mut v652: u64; // d0 | stack - 0x600 | stack - 0xb70
  let mut v653: u64; // q0 | stack - 0x5f8 | stack - 0xb68
  let mut v654: u64; // d0 | d3 | stack - 0x5f0 | stack - 0xb60
  let mut v655: u64; // q0 | q3 | stack - 0x5e8 | stack - 0xb58
  let mut v656: u64; // d0 | d2 | stack - 0x5e0 | stack - 0xb50
  let mut v657: u64; // q0 | q2 | stack - 0x5d8 | stack - 0xb48
  let mut v658: u64; // d0 | stack - 0x5d0 | stack - 0xb40
  let mut v659: u64; // q0 | stack - 0x5c8 | stack - 0xb38
  let mut v660: i32; // stack - 0x5b8 | stack - 0xae7 | stack - 0xb30 | w8
  let mut v661: [u8; 3]; // stack - 0x5b4 | stack - 0xb2c
  let mut v662: *mut *const (); // stack - 0x1100 | stack - 0x6e0 | stack - 0xb20 | x23 | x8
  let mut v663: [u8; 16]; // d0 | stack - 0x1b8 | stack - 0xb10 | stack - 0xb18
  let mut v664: *mut u8; // q0 | stack - 0x1b0 | stack - 0xb08
  let mut v665: [u8; 16]; // d1 | q1 | stack - 0x1a0 | stack - 0x1a8 | stack - 0xaf8 | stack - 0xb00
  let mut v666: u64; // stack - 0x198 | stack - 0xaf0 | x8
  let mut v667: u64; // stack - 0xae8
  let mut v668: *mut *const (); // d8 | ram 0x107e0f648 | stack - 0xae0
  let mut v669: u64; // d0 | stack - 0x6b0 | stack - 0xad8 | stack - 0xc20
  let mut v670: *mut *mut u8; // q0 | stack - 0x6a8 | stack - 0xad0 | stack - 0xc18
  let mut v671: *mut u8; // d2 | stack - 0x6a0 | stack - 0xac8 | stack - 0xc10
  let mut v672: u64; // q2 | stack - 0x698 | stack - 0xac0 | stack - 0xc08
  let mut v673: u64; // d0 | d1 | stack - 0x690 | stack - 0xab8 | stack - 0xc00
  let mut v674: u64; // q0 | q1 | stack - 0x688 | stack - 0xab0 | stack - 0xbf8
  let mut v675: u64; // d0 | d1 | stack - 0x680 | stack - 0xaa8 | stack - 0xbf0
  let mut v676: u64; // q0 | q1 | stack - 0x678 | stack - 0xaa0 | stack - 0xbe8
  let mut v677: u64; // d0 | d2 | stack - 0x670 | stack - 0xa98 | stack - 0xbe0
  let mut v678: u64; // q0 | q2 | stack - 0x668 | stack - 0xa90 | stack - 0xbd8
  let mut v679: u64; // d1 | d3 | stack - 0x660 | stack - 0xa88 | stack - 0xbd0
  let mut v680: u64; // q1 | q3 | stack - 0x658 | stack - 0xa80 | stack - 0xbc8
  let mut v681: u64; // d0 | d2 | stack - 0x650 | stack - 0xa78 | stack - 0xbc0
  let mut v682: u64; // q0 | q2 | stack - 0x648 | stack - 0xa70 | stack - 0xbb8
  let mut v683: u64; // d0 | d3 | stack - 0x640 | stack - 0xa68 | stack - 0xbb0
  let mut v684: u64; // q0 | q3 | stack - 0x638 | stack - 0xa60 | stack - 0xba8
  let mut v685: u64; // d0 | d4 | stack - 0x630 | stack - 0xa58 | stack - 0xba0
  let mut v686: u64; // q0 | q4 | stack - 0x628 | stack - 0xa50 | stack - 0xb98
  let mut v687: u64; // d3 | stack - 0x620 | stack - 0xa48 | stack - 0xb90
  let mut v688: u64; // q3 | stack - 0x618 | stack - 0xa40 | stack - 0xb88
  let mut v689: u64; // d1 | d2 | stack - 0x610 | stack - 0xa38 | stack - 0xb80
  let mut v690: u64; // q1 | q2 | stack - 0x608 | stack - 0xa30 | stack - 0xb78
  let mut v691: u64; // d0 | stack - 0x600 | stack - 0xa28 | stack - 0xb70
  let mut v692: u64; // q0 | stack - 0x5f8 | stack - 0xa20 | stack - 0xb68
  let mut v693: u64; // d0 | d3 | stack - 0x5f0 | stack - 0xa18 | stack - 0xb60
  let mut v694: u64; // q0 | q3 | stack - 0x5e8 | stack - 0xa10 | stack - 0xb58
  let mut v695: u64; // d0 | d2 | stack - 0x5e0 | stack - 0xa08 | stack - 0xb50
  let mut v696: u64; // q0 | q2 | stack - 0x5d8 | stack - 0xa00 | stack - 0xb48
  let mut v697: [u8; 16]; // stack - 0x9f8
  let mut v698: *const (); // stack - 0x190 | stack - 0x9e8 | w27
  let mut v699: u32; // stack - 0x4b8 | stack - 0x9e7 | stack - 0xc28 | w8
  let mut v700: [u8; 3]; // stack - 0x4b4 | stack - 0x9e3 | stack - 0xc24
  let mut v701: u64; // stack - 0x10f8 | stack - 0x188 | stack - 0x9e0 | x8
  let mut v702: u64; // d0 | d1 | stack - 0x5b0 | stack - 0x9d8 | stack - 0xd20
  let mut v703: u64; // q0 | q1 | stack - 0x5a8 | stack - 0x9d0 | stack - 0xd18
  let mut v704: u64; // d0 | d2 | stack - 0x5a0 | stack - 0x9c8 | stack - 0xd10
  let mut v705: u64; // q0 | q2 | stack - 0x598 | stack - 0x9c0 | stack - 0xd08
  let mut v706: u64; // d0 | d1 | stack - 0x590 | stack - 0x9b8 | stack - 0xd00
  let mut v707: u64; // q0 | q1 | stack - 0x588 | stack - 0x9b0 | stack - 0xcf8
  let mut v708: u64; // d0 | stack - 0x580 | stack - 0x9a8 | stack - 0xcf0
  let mut v709: u64; // q0 | stack - 0x578 | stack - 0x9a0 | stack - 0xce8
  let mut v710: u64; // d0 | d2 | stack - 0x570 | stack - 0x998 | stack - 0xce0
  let mut v711: u64; // q0 | q2 | stack - 0x568 | stack - 0x990 | stack - 0xcd8
  let mut v712: u64; // d0 | d3 | stack - 0x560 | stack - 0x988 | stack - 0xcd0
  let mut v713: u64; // q0 | q3 | stack - 0x558 | stack - 0x980 | stack - 0xcc8
  let mut v714: u64; // d0 | d2 | stack - 0x550 | stack - 0x978 | stack - 0xcc0
  let mut v715: u64; // q0 | q2 | stack - 0x548 | stack - 0x970 | stack - 0xcb8
  let mut v716: u64; // d0 | d1 | stack - 0x540 | stack - 0x968 | stack - 0xcb0
  let mut v717: u64; // q0 | q1 | stack - 0x538 | stack - 0x960 | stack - 0xca8
  let mut v718: u64; // d0 | d2 | stack - 0x530 | stack - 0x958 | stack - 0xca0
  let mut v719: u64; // q0 | q2 | stack - 0x528 | stack - 0x950 | stack - 0xc98
  let mut v720: u64; // d0 | d3 | stack - 0x520 | stack - 0x948 | stack - 0xc90
  let mut v721: u64; // q0 | q3 | stack - 0x518 | stack - 0x940 | stack - 0xc88
  let mut v722: u64; // d0 | d2 | stack - 0x510 | stack - 0x938 | stack - 0xc80
  let mut v723: u64; // q0 | q2 | stack - 0x508 | stack - 0x930 | stack - 0xc78
  let mut v724: u64; // d0 | stack - 0x500 | stack - 0x928 | stack - 0xc70
  let mut v725: u64; // q0 | stack - 0x4f8 | stack - 0x920 | stack - 0xc68
  let mut v726: u64; // d0 | d1 | stack - 0x4f0 | stack - 0x918 | stack - 0xc60
  let mut v727: u64; // q0 | q1 | stack - 0x4e8 | stack - 0x910 | stack - 0xc58
  let mut v728: u64; // d0 | d2 | stack - 0x4e0 | stack - 0x908 | stack - 0xc50
  let mut v729: u64; // q0 | q2 | stack - 0x4d8 | stack - 0x900 | stack - 0xc48
  let mut v730: u64; // d0 | d1 | stack - 0x4d0 | stack - 0x8f8 | stack - 0xc40
  let mut v731: u64; // q0 | q1 | stack - 0x4c8 | stack - 0x8f0 | stack - 0xc38
  let mut v732: *const (); // stack - 0x8e8
  let mut v733: u32; // stack - 0x3b8 | stack - 0x8e7 | stack - 0xd28 | w8
  let mut v734: [u8; 3]; // stack - 0x3b4 | stack - 0x8e3 | stack - 0xd24
  let mut v735: u64; // stack - 0x1140 | stack - 0x188 | stack - 0x8e0 | x8
  let mut v736: u64; // d0 | d1 | stack - 0x4b0 | stack - 0x8d8 | stack - 0xe20
  let mut v737: u64; // q0 | q1 | stack - 0x4a8 | stack - 0x8d0 | stack - 0xe18
  let mut v738: u64; // d1 | d2 | stack - 0x4a0 | stack - 0x8c8 | stack - 0xe10
  let mut v739: u64; // q1 | q2 | stack - 0x498 | stack - 0x8c0 | stack - 0xe08
  let mut v740: u64; // d1 | stack - 0x490 | stack - 0x8b8 | stack - 0xe00
  let mut v741: u64; // q1 | stack - 0x488 | stack - 0x8b0 | stack - 0xdf8
  let mut v742: u64; // d0 | stack - 0x480 | stack - 0x8a8 | stack - 0xdf0
  let mut v743: u64; // q0 | stack - 0x478 | stack - 0x8a0 | stack - 0xde8
  let mut v744: u64; // d0 | d2 | stack - 0x470 | stack - 0x898 | stack - 0xde0
  let mut v745: u64; // q0 | q2 | stack - 0x468 | stack - 0x890 | stack - 0xdd8
  let mut v746: u64; // d1 | d3 | stack - 0x460 | stack - 0x888 | stack - 0xdd0
  let mut v747: u64; // q1 | q3 | stack - 0x458 | stack - 0x880 | stack - 0xdc8
  let mut v748: u64; // d1 | d2 | stack - 0x450 | stack - 0x878 | stack - 0xdc0
  let mut v749: u64; // q1 | q2 | stack - 0x448 | stack - 0x870 | stack - 0xdb8
  let mut v750: u64; // d0 | d1 | stack - 0x440 | stack - 0x868 | stack - 0xdb0
  let mut v751: u64; // q0 | q1 | stack - 0x438 | stack - 0x860 | stack - 0xda8
  let mut v752: u64; // d0 | d2 | stack - 0x430 | stack - 0x858 | stack - 0xda0
  let mut v753: u64; // q0 | q2 | stack - 0x428 | stack - 0x850 | stack - 0xd98
  let mut v754: u64; // d1 | d3 | stack - 0x420 | stack - 0x848 | stack - 0xd90
  let mut v755: u64; // q1 | q3 | stack - 0x418 | stack - 0x840 | stack - 0xd88
  let mut v756: u64; // d1 | d2 | stack - 0x410 | stack - 0x838 | stack - 0xd80
  let mut v757: u64; // q1 | q2 | stack - 0x408 | stack - 0x830 | stack - 0xd78
  let mut v758: u64; // d0 | stack - 0x400 | stack - 0x828 | stack - 0xd70
  let mut v759: u64; // q0 | stack - 0x3f8 | stack - 0x820 | stack - 0xd68
  let mut v760: u64; // d0 | d1 | stack - 0x3f0 | stack - 0x818 | stack - 0xd60
  let mut v761: u64; // q0 | q1 | stack - 0x3e8 | stack - 0x810 | stack - 0xd58
  let mut v762: u64; // d1 | d2 | stack - 0x3e0 | stack - 0x808 | stack - 0xd50
  let mut v763: u64; // q1 | q2 | stack - 0x3d8 | stack - 0x800 | stack - 0xd48
  let mut v764: u64; // d0 | d1 | stack - 0x3d0 | stack - 0x7f8 | stack - 0xd40
  let mut v765: u64; // q0 | q1 | stack - 0x3c8 | stack - 0x7f0 | stack - 0xd38
  let mut v766: *const (); // stack - 0x7e8
  let mut v767: u32; // stack - 0x2b8 | stack - 0x7e7 | w8
  let mut v768: [u8; 3]; // stack - 0x2b4 | stack - 0x7e3
  let mut v769: *mut *const (); // stack - 0x7e0
  let mut v770: *mut u8; // d1 | stack - 0x3b0 | stack - 0x7d8
  let mut v771: *mut *const (); // q1 | stack - 0x3a8 | stack - 0x7d0
  let mut v772: [u8; 16]; // stack - 0x7c8
  let mut v773: [u8; 16]; // stack - 0x7b8
  let mut v774: [u8; 16]; // stack - 0x7a8
  let mut v775: u64; // d2 | stack - 0x370 | stack - 0x798
  let mut v776: u64; // q2 | stack - 0x368 | stack - 0x790
  let mut v777: [u8; 16]; // stack - 0x788
  let mut v778: u64; // d2 | stack - 0x350 | stack - 0x778
  let mut v779: u64; // q2 | stack - 0x348 | stack - 0x770
  let mut v780: u64; // d1 | stack - 0x340 | stack - 0x768
  let mut v781: u64; // q1 | stack - 0x338 | stack - 0x760
  let mut v782: u64; // d2 | stack - 0x330 | stack - 0x758
  let mut v783: u64; // q2 | stack - 0x328 | stack - 0x750
  let mut v784: u64; // d3 | stack - 0x320 | stack - 0x748
  let mut v785: u64; // q3 | stack - 0x318 | stack - 0x740
  let mut v786: u64; // d2 | stack - 0x310 | stack - 0x738
  let mut v787: u64; // q2 | stack - 0x308 | stack - 0x730
  let mut v788: u64; // d0 | stack - 0x300 | stack - 0x728
  let mut v789: u64; // q0 | stack - 0x2f8 | stack - 0x720
  let mut v790: u64; // d1 | stack - 0x2f0 | stack - 0x718
  let mut v791: u64; // q1 | stack - 0x2e8 | stack - 0x710
  let mut v792: u64; // d2 | stack - 0x2e0 | stack - 0x708
  let mut v793: u64; // q2 | stack - 0x2d8 | stack - 0x700
  let mut v794: u64; // d1 | stack - 0x2d0 | stack - 0x6f8
  let mut v795: u64; // q1 | stack - 0x2c8 | stack - 0x6f0
  let mut v796: *mut *const (); // stack - 0x10f0 | stack - 0x1100 | stack - 0x6e0 | x0 | x23 | x8 | x9
  let mut v797: *mut u8; // stack - 0x1128 | stack - 0x6d8 | stack - 0xb18 | x21 | x8
  let mut v798: u32; // stack - 0x6cc
  let mut v799: i64; // stack - 0x6c8 | x0 | x22 | x9
  let mut v800: i64; // stack - 0x180 | stack - 0x6c0 | x20 | x21 | x8
  let mut v801: u32; // stack - 0x6b8 | w9
  let mut v802: [u8; 3]; // stack - 0x6b4
  let mut v803: u64; // d0 | stack - 0x180 | stack - 0x6b0 | stack - 0xc20
  let mut v804: *mut *mut u8; // q0 | stack - 0x6a8 | stack - 0xc18
  let mut v805: *mut u8; // d1 | d2 | stack - 0x170 | stack - 0x6a0 | stack - 0xc10
  let mut v806: u64; // q1 | q2 | stack - 0x168 | stack - 0x698 | stack - 0xc08
  let mut v807: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x690 | stack - 0xbf8 | stack - 0xc00
  let mut v808: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x680 | stack - 0xbe8 | stack - 0xbf0
  let mut v809: u64; // d0 | d2 | stack - 0x140 | stack - 0x670 | stack - 0xbe0
  let mut v810: u64; // q0 | q2 | stack - 0x138 | stack - 0x668 | stack - 0xbd8
  let mut v811: u64; // d1 | d3 | stack - 0x130 | stack - 0x660 | stack - 0xbd0
  let mut v812: u64; // q1 | q3 | stack - 0x128 | stack - 0x658 | stack - 0xbc8
  let mut v813: u64; // d0 | d1 | d2 | stack - 0x120 | stack - 0x650 | stack - 0xbc0
  let mut v814: u64; // q0 | q1 | q2 | stack - 0x118 | stack - 0x648 | stack - 0xbb8
  let mut v815: u64; // d0 | d3 | stack - 0x640 | stack - 0xbb0
  let mut v816: u64; // q0 | q3 | stack - 0x108 | stack - 0x638 | stack - 0xba8
  let mut v817: u64; // d0 | d4 | stack - 0x100 | stack - 0x630 | stack - 0xba0
  let mut v818: u64; // q0 | q4 | stack - 0x628 | stack - 0xb98 | stack - 0xf8
  let mut v819: u64; // d1 | d3 | stack - 0x620 | stack - 0xb90 | stack - 0xf0
  let mut v820: u64; // q1 | q3 | stack - 0x618 | stack - 0xb88 | stack - 0xe8
  let mut v821: u64; // d1 | d2 | stack - 0x610 | stack - 0xb80 | stack - 0xe0
  let mut v822: u64; // q1 | q2 | stack - 0x608 | stack - 0xb78 | stack - 0xd8
  let mut v823: u64; // d0 | stack - 0x600 | stack - 0xb70 | stack - 0xd0
  let mut v824: u64; // q0 | stack - 0x5f8 | stack - 0xb68 | stack - 0xc8
  let mut v825: u64; // d0 | d3 | stack - 0x5f0 | stack - 0xb60 | stack - 0xc0
  let mut v826: u64; // q0 | q3 | stack - 0x5e8 | stack - 0xb58 | stack - 0xb8
  let mut v827: u64; // d0 | d1 | d2 | stack - 0x5e0 | stack - 0xb0 | stack - 0xb50
  let mut v828: u64; // q0 | q1 | q2 | stack - 0x5d8 | stack - 0xa8 | stack - 0xb48
  let mut v829: u64; // d0 | stack - 0x5d0 | stack - 0xa0 | stack - 0xb40
  let mut v830: u64; // q0 | stack - 0x5c8 | stack - 0x98 | stack - 0xb38
  let mut v831: i32; // stack - 0x5b8 | stack - 0xae7 | stack - 0xb2d | stack - 0xb30 | w8
  let mut v832: [u8; 3]; // stack - 0x5b4 | stack - 0xb2c
  let mut v833: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x180 | stack - 0x5b0 | stack - 0xd18 | stack - 0xd20
  let mut v834: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x5a0 | stack - 0xd08 | stack - 0xd10
  let mut v835: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x590 | stack - 0xcf8 | stack - 0xd00
  let mut v836: u64; // d0 | stack - 0x150 | stack - 0x580 | stack - 0xcf0
  let mut v837: u64; // q0 | stack - 0x148 | stack - 0x578 | stack - 0xce8
  let mut v838: u64; // d0 | d2 | stack - 0x140 | stack - 0x570 | stack - 0xce0
  let mut v839: u64; // q0 | q2 | stack - 0x138 | stack - 0x568 | stack - 0xcd8
  let mut v840: [u8; 16]; // d0 | d3 | q0 | q3 | stack - 0x560 | stack - 0xcc8 | stack - 0xcd0
  let mut v841: u64; // d0 | d2 | stack - 0x120 | stack - 0x550 | stack - 0xcc0
  let mut v842: u64; // q0 | q2 | stack - 0x118 | stack - 0x548 | stack - 0xcb8
  let mut v843: u64; // d0 | d1 | stack - 0x540 | stack - 0xcb0
  let mut v844: u64; // q0 | q1 | stack - 0x108 | stack - 0x538 | stack - 0xca8
  let mut v845: u64; // d0 | d2 | stack - 0x100 | stack - 0x530 | stack - 0xca0
  let mut v846: u64; // q0 | q2 | stack - 0x528 | stack - 0xc98 | stack - 0xf8
  let mut v847: u64; // d0 | d3 | stack - 0x520 | stack - 0xc90 | stack - 0xf0
  let mut v848: u64; // q0 | q3 | stack - 0x518 | stack - 0xc88 | stack - 0xe8
  let mut v849: u64; // d0 | d1 | d2 | stack - 0x510 | stack - 0xc80 | stack - 0xe0
  let mut v850: u64; // q0 | q1 | q2 | stack - 0x508 | stack - 0xc78 | stack - 0xd8
  let mut v851: u64; // d0 | stack - 0x500 | stack - 0xc70 | stack - 0xd0
  let mut v852: u64; // q0 | stack - 0x4f8 | stack - 0xc68 | stack - 0xc8
  let mut v853: u64; // d0 | d1 | stack - 0x4f0 | stack - 0xc0 | stack - 0xc60
  let mut v854: u64; // q0 | q1 | stack - 0x4e8 | stack - 0xb8 | stack - 0xc58
  let mut v855: u64; // d0 | d2 | stack - 0x4e0 | stack - 0xb0 | stack - 0xc50
  let mut v856: u64; // q0 | q2 | stack - 0x4d8 | stack - 0xa8 | stack - 0xc48
  let mut v857: u64; // d0 | d1 | stack - 0x4d0 | stack - 0xa0 | stack - 0xc40
  let mut v858: u64; // q0 | q1 | stack - 0x4c8 | stack - 0x98 | stack - 0xc38
  let mut v859: u32; // stack - 0x4b8 | stack - 0x9e7 | stack - 0xc28 | w8
  let mut v860: [u8; 3]; // stack - 0x4b4 | stack - 0xc24
  let mut v861: [u8; 16]; // d1 | d2 | q1 | q2 | stack - 0x4a0 | stack - 0xe08 | stack - 0xe10
  let mut v862: [u8; 16]; // d1 | q1 | stack - 0x490 | stack - 0xdf8 | stack - 0xe00
  let mut v863: u64; // d0 | stack - 0x150 | stack - 0x480 | stack - 0xdf0
  let mut v864: u64; // q0 | stack - 0x148 | stack - 0x478 | stack - 0xde8
  let mut v865: u64; // d0 | d2 | stack - 0x140 | stack - 0x470 | stack - 0xde0
  let mut v866: u64; // q0 | q2 | stack - 0x138 | stack - 0x468 | stack - 0xdd8
  let mut v867: [u8; 16]; // d1 | d3 | q1 | q3 | stack - 0x460 | stack - 0xdc8 | stack - 0xdd0
  let mut v868: u64; // d1 | d2 | stack - 0x120 | stack - 0x450 | stack - 0xdc0
  let mut v869: u64; // q1 | q2 | stack - 0x118 | stack - 0x448 | stack - 0xdb8
  let mut v870: u64; // d0 | d1 | stack - 0x440 | stack - 0xdb0
  let mut v871: u64; // q0 | q1 | stack - 0x108 | stack - 0x438 | stack - 0xda8
  let mut v872: u64; // d0 | d2 | stack - 0x100 | stack - 0x430 | stack - 0xda0
  let mut v873: u64; // q0 | q2 | stack - 0x428 | stack - 0xd98 | stack - 0xf8
  let mut v874: u64; // d1 | d3 | stack - 0x420 | stack - 0xd90 | stack - 0xf0
  let mut v875: u64; // q1 | q3 | stack - 0x418 | stack - 0xd88 | stack - 0xe8
  let mut v876: u64; // d1 | d2 | stack - 0x410 | stack - 0xd80 | stack - 0xe0
  let mut v877: u64; // q1 | q2 | stack - 0x408 | stack - 0xd78 | stack - 0xd8
  let mut v878: u64; // d0 | stack - 0x400 | stack - 0xd0 | stack - 0xd70
  let mut v879: u64; // q0 | stack - 0x3f8 | stack - 0xc8 | stack - 0xd68
  let mut v880: u64; // d0 | d1 | stack - 0x3f0 | stack - 0xc0 | stack - 0xd60
  let mut v881: u64; // q0 | q1 | stack - 0x3e8 | stack - 0xb8 | stack - 0xd58
  let mut v882: u64; // d1 | d2 | stack - 0x3e0 | stack - 0xb0 | stack - 0xd50
  let mut v883: u64; // q1 | q2 | stack - 0x3d8 | stack - 0xa8 | stack - 0xd48
  let mut v884: u64; // d0 | d1 | stack - 0x3d0 | stack - 0xa0 | stack - 0xd40
  let mut v885: u64; // q0 | q1 | stack - 0x3c8 | stack - 0x98 | stack - 0xd38
  let mut v886: u32; // stack - 0x3b8 | stack - 0x8e7 | stack - 0xd28 | w8
  let mut v887: [u8; 3]; // stack - 0x3b4 | stack - 0xd24
  let mut v888: *mut *const (); // q1 | stack - 0x3a8
  let mut v889: *mut u8; // d0 | stack - 0x170 | stack - 0x2a0 | stack - 0x3a0
  let mut v890: u64; // q0 | stack - 0x168 | stack - 0x298 | stack - 0x398
  let mut v891: u64; // d0 | stack - 0x160 | stack - 0x290 | stack - 0x390
  let mut v892: u64; // q0 | stack - 0x158 | stack - 0x288 | stack - 0x388
  let mut v893: u64; // d0 | stack - 0x150 | stack - 0x280 | stack - 0x380
  let mut v894: u64; // q0 | stack - 0x148 | stack - 0x278 | stack - 0x378
  let mut v895: u64; // d0 | d2 | stack - 0x140 | stack - 0x270 | stack - 0x370
  let mut v896: u64; // q0 | q2 | stack - 0x138 | stack - 0x268 | stack - 0x368
  let mut v897: u64; // d0 | stack - 0x130 | stack - 0x260 | stack - 0x360
  let mut v898: u64; // q0 | stack - 0x128 | stack - 0x258 | stack - 0x358
  let mut v899: u64; // d0 | d2 | stack - 0x120 | stack - 0x250 | stack - 0x350
  let mut v900: u64; // q0 | q2 | stack - 0x118 | stack - 0x248 | stack - 0x348
  let mut v901: u64; // d0 | d1 | stack - 0x240 | stack - 0x340
  let mut v902: u64; // q0 | q1 | stack - 0x108 | stack - 0x238 | stack - 0x338
  let mut v903: u64; // d0 | d2 | stack - 0x100 | stack - 0x230 | stack - 0x330
  let mut v904: u64; // q0 | q2 | stack - 0x228 | stack - 0x328 | stack - 0xf8
  let mut v905: u64; // d0 | d3 | stack - 0x220 | stack - 0x320 | stack - 0xf0
  let mut v906: u64; // q0 | q3 | stack - 0x218 | stack - 0x318 | stack - 0xe8
  let mut v907: u64; // d0 | d1 | d2 | stack - 0x210 | stack - 0x310 | stack - 0xe0
  let mut v908: u64; // q0 | q1 | q2 | stack - 0x208 | stack - 0x308 | stack - 0xd8
  let mut v909: u64; // d0 | stack - 0x200 | stack - 0x300 | stack - 0xd0
  let mut v910: u64; // q0 | stack - 0x1f8 | stack - 0x2f8 | stack - 0xc8
  let mut v911: u64; // d0 | d1 | stack - 0x1f0 | stack - 0x2f0 | stack - 0xc0
  let mut v912: u64; // q0 | q1 | stack - 0x1e8 | stack - 0x2e8 | stack - 0xb8
  let mut v913: u64; // d0 | d2 | stack - 0x1e0 | stack - 0x2e0 | stack - 0xb0
  let mut v914: u64; // q0 | q2 | stack - 0x1d8 | stack - 0x2d8 | stack - 0xa8
  let mut v915: u64; // d0 | d1 | stack - 0x1d0 | stack - 0x2d0 | stack - 0xa0
  let mut v916: u64; // q0 | q1 | stack - 0x1c8 | stack - 0x2c8 | stack - 0x98
  let mut v917: u32; // stack - 0x2b8 | stack - 0x7e7 | w8
  let mut v918: [u8; 3]; // stack - 0x2b4 | stack - 0x6cc
  let mut v919: [u8; 16]; // d0 | q0 | q2 | stack - 0x180 | stack - 0x2a0 | x20 | x28 | x8
  let mut v920: [u8; 16]; // d1 | q0 | q1 | stack - 0x290
  let mut v921: u64; // d0 | d1 | stack - 0x150 | stack - 0x280
  let mut v922: u64; // q0 | q1 | stack - 0x148 | stack - 0x278
  let mut v923: u64; // d0 | stack - 0x140 | stack - 0x270
  let mut v924: u64; // q0 | stack - 0x138 | stack - 0x268
  let mut v925: [u8; 16]; // d0 | d2 | q0 | q2 | q3 | stack - 0x128 | stack - 0x130 | stack - 0x258 | stack - 0x260
  let mut v926: u64; // d0 | d1 | d2 | stack - 0x120 | stack - 0x250
  let mut v927: u64; // q0 | q1 | q2 | stack - 0x118 | stack - 0x248
  let mut v928: u64; // d0 | stack - 0x240 | stack - 0x340
  let mut v929: u64; // q0 | stack - 0x108 | stack - 0x238
  let mut v930: u64; // d0 | stack - 0x100 | stack - 0x230
  let mut v931: u64; // q0 | stack - 0x228 | stack - 0xf8
  let mut v932: u64; // d0 | d3 | stack - 0x220 | stack - 0xf0
  let mut v933: u64; // q0 | q3 | stack - 0x218 | stack - 0xe8
  let mut v934: u64; // d0 | d1 | stack - 0x210 | stack - 0xe0
  let mut v935: u64; // q0 | q1 | stack - 0x208 | stack - 0xd8
  let mut v936: u64; // d0 | stack - 0x200 | stack - 0xd0
  let mut v937: u64; // q0 | stack - 0x1f8 | stack - 0xc8
  let mut v938: u64; // d0 | stack - 0x1f0 | stack - 0xc0
  let mut v939: u64; // q0 | stack - 0x1e8 | stack - 0xb8
  let mut v940: u64; // d0 | d2 | stack - 0x1e0 | stack - 0xb0
  let mut v941: u64; // q0 | q2 | stack - 0x1d8 | stack - 0xa8
  let mut v942: u64; // d0 | stack - 0x1d0 | stack - 0xa0
  let mut v943: u64; // q0 | stack - 0x1c8 | stack - 0x98
  let mut v944: *mut u8; // q0 | stack - 0x1b0
  let mut v945: u64; // d1 | stack - 0x1a8 | stack - 0xb00
  let mut v946: [u8; 16]; // q1 | stack - 0x1a0 | stack - 0xaf8 | x8
  let mut v947: [u8; 16]; // d0 | q0 | stack - 0x178 | stack - 0x180 | stack - 0x2a0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x6c0 | stack - 0xf28 | x10 | x11 | x22 | x8 | x9
  let mut v948: *mut u8; // d0 | d1 | stack - 0x170 | stack - 0x2a0 | stack - 0xf00
  let mut v949: u64; // q0 | q1 | stack - 0x168 | stack - 0x298 | stack - 0xef8
  let mut v950: u64; // d0 | stack - 0x160 | stack - 0x290 | stack - 0xef0
  let mut v951: u64; // q0 | stack - 0x158 | stack - 0x288 | stack - 0xee8
  let mut v952: u64; // d0 | d1 | stack - 0x150 | stack - 0x280 | stack - 0xee0
  let mut v953: u64; // q0 | q1 | stack - 0x148 | stack - 0x278 | stack - 0xed8
  let mut v954: u64; // d0 | stack - 0x140 | stack - 0x270 | stack - 0xed0
  let mut v955: u64; // q0 | stack - 0x138 | stack - 0x268 | stack - 0xec8
  let mut v956: u64; // d0 | d1 | d2 | stack - 0x130 | stack - 0x260 | stack - 0xec0
  let mut v957: u64; // q0 | q1 | q2 | stack - 0x128 | stack - 0x258 | stack - 0xeb8
  let mut v958: u64; // d0 | d1 | d2 | stack - 0x120 | stack - 0x250 | stack - 0xeb0
  let mut v959: u64; // q0 | q1 | q2 | stack - 0x118 | stack - 0x248 | stack - 0xea8
  let mut v960: u32; // stack - 0x110
  let mut v961: u32; // stack - 0x10c
  let mut v962: u64; // q0 | stack - 0x108 | stack - 0x238 | stack - 0x2a8 | x9
  let mut v963: u64; // d0 | stack - 0x100 | stack - 0x230 | stack - 0x2a0
  let mut v964: u64; // q0 | stack - 0x228 | stack - 0x298 | stack - 0xf8
  let mut v965: u64; // d0 | d1 | d3 | stack - 0x220 | stack - 0x290 | stack - 0xf0
  let mut v966: u64; // q0 | q1 | q3 | stack - 0x218 | stack - 0x288 | stack - 0xe8
  let mut v967: u64; // d0 | d1 | stack - 0x210 | stack - 0x280 | stack - 0xe0
  let mut v968: u64; // q0 | q1 | stack - 0x208 | stack - 0x278 | stack - 0xd8
  let mut v969: u64; // d0 | stack - 0x200 | stack - 0x270 | stack - 0xd0
  let mut v970: u64; // q0 | stack - 0x1f8 | stack - 0x268 | stack - 0xc8
  let mut v971: u64; // d0 | stack - 0x1f0 | stack - 0x260 | stack - 0xc0
  let mut v972: u64; // q0 | stack - 0x1e8 | stack - 0x258 | stack - 0xb8
  let mut v973: u64; // d0 | d1 | d2 | stack - 0x1e0 | stack - 0x250 | stack - 0xb0
  let mut v974: u64; // q0 | q1 | q2 | stack - 0x1d8 | stack - 0x248 | stack - 0xa8
  let mut v975: u64; // d0 | stack - 0x1d0 | stack - 0x240 | stack - 0xa0
  let mut v976: u64; // q0 | stack - 0x1c8 | stack - 0x238 | stack - 0x98
  
  v510 = 0;
  if *((a0 as i64 + 0x10) as *mut i64) != 0 {
    return;
  }
  v491 = *((a0 as i64 + 0x1f8) as *mut *mut u8);
  v495 = &mut v491[0x16c0];
  v479 = *(&mut v491[0x16c8] as *mut *mut *const ());
  v483 = *(&mut v491[0x16d0] as *mut u64);
  v471 = v464;
  v492 = v491;
  if 2 <= v483 {
    /* kuna: unstructured goto to label_1023a1574 */ panic!("kuna: unstructured goto to label_1023a1574");
  }
// label_1023a0108:
  v463 = dat_107e0f678;
  v462 = dat_107e0f670;
  v461 = dat_107e0f648;
  v460 = dat_106fed468;
  v459 = dat_106fed460;
  *(&mut v492[0x16d0] as *mut u64) = 0;
  v478 = *(&mut v492[0x16c8] as *mut *mut [u8; 16]);
  v508 = &mut v478[v483 * 9];
  v511 = 0;
  v509 = v495;
  v510 = v483;
  if v483 == 0 {
    __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainNtNtCs9gzNNEMJy83_12delta_runner12change_guide24DecodedChangeGuideUpdateENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&mut v478); // return-dupe
    return;
  }
  v502 = *(&mut v492[0x16a8] as *mut u64);
  v498 = *(&mut v492[0x16b0] as *mut i64);
  v484 = (v465 as u64 | 1) as *mut u32;
  v493 = v478;
// label_1023a01d0:
  v522 = *(v493[6] as *mut u64);
  v523 = *(&mut v493[6][8] as *mut u64);
  v524 = *(v493[7] as *mut u64);
  v525 = *(&mut v493[7][8] as *mut u64);
  v33._0_16_ = v493[7];
  v526 = *(v493[8] as *mut u64);
  v527 = *(&mut v493[8][8] as *mut i64);
  v515 = *(v493[2] as *mut u64);
  v495 = *(&mut v493[2][8] as *mut *mut u8);
  v26._0_16_ = v493[2];
  v517 = *(v493[3] as *mut u64);
  v518 = *(&mut v493[3][8] as *mut u64);
  v12._0_16_ = v493[3];
  v519._0_16_ = v493[4];
  v520 = *(v493[5] as *mut u64);
  v521 = *(&mut v493[5][8] as *mut u64);
  v494 = &mut v493[9];
  v483 = *(*v493 as *mut u64);
  v513 = *(&mut (*v493)[8] as *mut i64);
  v528._0_16_ = *v493;
  v514._0_16_ = v493[1];
  v485 = 2;
  if 2 <= v483 {
    v485 = v483 - 2;
  }
  v531 = SUB168(v519._0_16_,8);
  v530 = SUB168(v519._0_16_,0);
  v478 = v494;
  v512 = v483;
  v516 = v495;
  v473._0_16_ = v514._0_16_;
  if v485 != 0 {
    if v485 != 1 { // branch-flip
      if *(&mut v492[0x16f0] as *mut i64) != 0 {
        v485 = 0;
        v487 = *(&mut v492[0x16e0] as *mut u64);
        v488 = *(&mut v492[0x16d8] as *mut i64);
        v490 = (((v527 * 0x517cc1b727220a95) as u64) >> 0x39) as u8;
        v486 = v527 * 0x517cc1b727220a95 & v487;
        v505._0_8_ = *((v488 + v486) as *mut u64);
        v505._8_8_ = 0;
        v489 = CONCAT17(-((v505._0_8_ >> 0x38) as u8 == v490),CONCAT16(-((v505._0_8_ >> 0x30) as u8 == v490),CONCAT15(-((v505._0_8_ >> 0x28) as u8 == v490),CONCAT14(-((v505._0_8_ >> 0x20) as u8 == v490),CONCAT13(-((v505._0_8_ >> 0x18) as u8 == v490),CONCAT12(-((v505._0_8_ >> 0x10) as u8 == v490),CONCAT11(-((v505._0_8_ >> 8) as u8 == v490),-(v505._0_8_ as u8 == v490)))))))) & 0x8080808080808080;
// label_1023a0390:
        loop {
          if v489 == 0 {
            /* kuna: unstructured goto to label_1023a03c8 */ panic!("kuna: unstructured goto to label_1023a03c8");
          }
          v7 = (v489 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v489 >> 7 & 0xff00ff00ff00ff) << 8;
          v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
          v2 = v488 + (v486 + ((LZCOUNT(v7 >> 0x20 | v7 << 0x20) as u64) >> 3) & v487) * -0x88;
          if v527 == *((v2 + -0x88) as *mut i64) {
            if (0xd79435e50d7944 as *mut u8) <= v495 {
              v481 = 0;
              v480 = v507;
// label_1023a156c:
              v26._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v481,v480);
              v483 = SUB168(v26._0_16_,8);
              v479 = SUB168(v26._0_16_,0);
              v491 = v492;
// label_1023a1574:
              if 0x15 <= v483 {
                /* kuna: unstructured goto to label_1023a15a8 */ panic!("kuna: unstructured goto to label_1023a15a8");
              }
              v479 = __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs9gzNNEMJy83_12delta_runner12change_guide24DecodedChangeGuideUpdateNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keybNCNvNtB1q_17transcript_writer34apply_pending_change_guide_updates0E0EB1q_(v479,v483,1,&mut v471) as *mut *const ();
              /* kuna: unstructured goto to label_1023a1588 */ panic!("kuna: unstructured goto to label_1023a1588");
            }
            v480 = (v495 as i64 * 0x98) as *mut *const ();
            if v480 != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v479);
              v479 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v480,8) as *mut *const ();
              v481 = 8;
              if v479 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1023a156c */ panic!("kuna: unstructured goto to label_1023a156c");
              }
              v507 = v479;
              v796 = v479;
            }
            else {
              v475 = core::ptr::null_mut__;
              v507 = 0x8 as *mut *const ();
              v796 = 0x8 as *mut *const ();
            }
            v133 = core::ptr::null_mut__;
            if v495 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1023a0bd8 */ panic!("kuna: unstructured goto to label_1023a0bd8");
            }
            v797 = core::ptr::null_mut__;
            v529._0_8_ = SUB168(v26._0_16_,0);
            v3 = v529._0_8_ + v495 as i64 * 0x20;
            v500 = v529._0_8_;
            /* kuna: unstructured goto to label_1023a07c0 */ panic!("kuna: unstructured goto to label_1023a07c0");
          }
          v489 = v489 - 1 & v489;
        }
      }
    }
    else if *(&mut v492[0x16f0] as *mut i64) != 0 {
      v485 = 0;
      v486 = *(&mut v492[0x16e0] as *mut u64);
      v488 = *(&mut v492[0x16d8] as *mut i64);
      v490 = (((v513 * 0x517cc1b727220a95) as u64) >> 0x39) as u8;
      v489 = v513 * 0x517cc1b727220a95 & v486;
      v503._0_8_ = *((v488 + v489) as *mut u64);
      v503._8_8_ = 0;
      v483 = CONCAT17(-((v503._0_8_ >> 0x38) as u8 == v490),CONCAT16(-((v503._0_8_ >> 0x30) as u8 == v490),CONCAT15(-((v503._0_8_ >> 0x28) as u8 == v490),CONCAT14(-((v503._0_8_ >> 0x20) as u8 == v490),CONCAT13(-((v503._0_8_ >> 0x18) as u8 == v490),CONCAT12(-((v503._0_8_ >> 0x10) as u8 == v490),CONCAT11(-((v503._0_8_ >> 8) as u8 == v490),-(v503._0_8_ as u8 == v490)))))))) & 0x8080808080808080;
      loop {
        if v483 != 0 {
          v487 = (v483 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v483 >> 7 & 0xff00ff00ff00ff) << 8;
          v487 = (v487 & 0xffff0000ffff0000) >> 0x10 | (v487 & 0xffff0000ffff) << 0x10;
          v2 = v488 + (v489 + ((LZCOUNT(v487 >> 0x20 | v487 << 0x20) as u64) >> 3) & v486) * -0x88;
          if v513 != *((v2 + -0x88) as *mut i64) {
            v483 = v483 - 1 & v483;
            continue;
          }
          v473._0_8_ = SUB168(v514._0_16_,0);
          v479 = __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,v473._0_8_,1) as *mut *const ();
          v480 = v465._8_8_ as *mut *const ();
          if v465._0_8_ == 2 {
            /* kuna: unstructured goto to label_1023a04c8 */ panic!("kuna: unstructured goto to label_1023a04c8");
          }
          v479 = v947._0_8_ as *mut *const ();
          if v465._0_8_ & 1 == 0 {
            v479 = v465._8_8_ as *mut *const ();
          }
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(v465,v492,v479,0);
          if v465[0] != 0xff {
            *((v466 as u64 | 1) as *mut u32) = *v484;
            *((((v466 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32) = *((v484 as i64 + 3) as *mut u32);
            v561 = v954;
            v562 = v955;
            v563 = v956;
            v564 = v957;
            v565 = v958;
            v566 = v959;
            v555 = v947._0_8_;
            v556 = v947._8_8_;
            v557 = v948;
            v558 = v949;
            v25._8_8_ = v951;
            v25._0_8_ = v950;
            v32._8_8_ = v953;
            v32._0_8_ = v952;
            v466[0] = v465[0];
            v554 = v465._8_8_;
            v479 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29extend_streaming_change_guide(v492,v2 + -0x80,v466) as *mut *const ();
            v480 = v479;
            /* kuna: unstructured goto to label_1023a04c8 */ panic!("kuna: unstructured goto to label_1023a04c8");
          }
          v480 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs9gzNNEMJy83_12delta_runner(_could_not_anchor_change_guide_endstreaming_change_guide_was_not_started_,0x21) as *mut *const ();
          /* kuna: unstructured goto to label_1023a04d4 */ panic!("kuna: unstructured goto to label_1023a04d4");
        }
        if NEON_umaxv(CONCAT17(-(SUB161(v504._0_16_,7) == 0xff),CONCAT16(-(SUB161(v504._0_16_,6) == 0xff),CONCAT15(-(SUB161(v504._0_16_,5) == 0xff),CONCAT14(-(SUB161(v504._0_16_,4) == 0xff),CONCAT13(-(SUB161(v504._0_16_,3) == 0xff),CONCAT12(-(SUB161(v504._0_16_,2) == 0xff),CONCAT11(-(SUB161(v504._0_16_,1) == 0xff),-(SUB161(v504._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v485 += 8;
        v489 = v489 + v485 & v486;
        v504._0_8_ = *((v488 + v489) as *mut u64);
        v504._8_8_ = 0;
        v483 = CONCAT17(-((v504._0_8_ >> 0x38) as u8 == v490),CONCAT16(-((v504._0_8_ >> 0x30) as u8 == v490),CONCAT15(-((v504._0_8_ >> 0x28) as u8 == v490),CONCAT14(-((v504._0_8_ >> 0x20) as u8 == v490),CONCAT13(-((v504._0_8_ >> 0x18) as u8 == v490),CONCAT12(-((v504._0_8_ >> 0x10) as u8 == v490),CONCAT11(-((v504._0_8_ >> 8) as u8 == v490),-(v504._0_8_ as u8 == v490)))))))) & 0x8080808080808080;
      }
    }
// label_1023a0400:
    v480 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs9gzNNEMJy83_12delta_runner(_streaming_change_guide_was_not_started_,0x26) as *mut *const ();
    /* kuna: unstructured goto to label_1023a04d4 */ panic!("kuna: unstructured goto to label_1023a04d4");
  }
  v479 = __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,v513,0) as *mut *const ();
  v481 = v465._8_8_;
  v480 = v465._8_8_ as *mut *const ();
  if v465._0_8_ == 2 {
    /* kuna: unstructured goto to label_1023a04d0 */ panic!("kuna: unstructured goto to label_1023a04d0");
  }
  v479 = __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,v473._0_8_,1) as *mut *const ();
  v482 = v465._0_8_;
  v42 = v465._8_8_;
  if v465._0_8_ == 2 {
    v480 = v465._8_8_ as *mut *const ();
// label_1023a04c8:
    /* kuna: unstructured goto to label_1023a04d0 */ panic!("kuna: unstructured goto to label_1023a04d0");
  }
  v479 = v947._0_8_ as *mut *const ();
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(v465,v492,v481,1);
  if v465[0] == 0xff {
    v480 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs9gzNNEMJy83_12delta_runner(_could_not_anchor_change_guide_startcould_not_anchor_change_guide_endstreaming_change_guide_was_not_started_,0x23) as *mut *const ();
    /* kuna: unstructured goto to label_1023a04d4 */ panic!("kuna: unstructured goto to label_1023a04d4");
  }
  if v482 & 1 == 0 {
    v479 = v42 as *mut *const ();
  }
  *((&mut v467 as u64 | 1) as *mut u32) = *v484;
  *((((&mut v467 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32) = *((v484 as i64 + 3) as *mut u32);
  v548 = v954;
  v549 = v955;
  v550 = v956;
  v551 = v957;
  v552 = v958;
  v553 = v959;
  v542 = v947._0_8_;
  v543 = v947._8_8_;
  v544 = v948;
  v545 = v949;
  v26._8_8_ = v951;
  v26._0_8_ = v950;
  v33._8_8_ = v953;
  v33._0_8_ = v952;
  v467 = v465[0];
  v541 = v465._8_8_;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(v468,v492,v479,1);
  if v468[0] == 0xff {
    v480 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs9gzNNEMJy83_12delta_runner(_could_not_anchor_change_guide_endstreaming_change_guide_was_not_started_,0x21) as *mut *const ();
    /* kuna: unstructured goto to label_1023a04d4 */ panic!("kuna: unstructured goto to label_1023a04d4");
  }
  v6 = *((((v468 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32);
  v971 = v925._0_8_;
  v972 = v925._8_8_;
  v973 = v926;
  v974 = v927;
  v975 = v928;
  v976 = v929;
  v963 = v919._0_8_;
  v964 = v919._8_8_;
  v965 = v920._0_8_;
  v966 = v920._8_8_;
  v967 = v921;
  v968 = v922;
  v969 = v923;
  v970 = v924;
  v956 = v550;
  v957 = v551;
  v958 = v552;
  v959 = v553;
  v952 = v547._0_8_;
  v953 = v547._8_8_;
  v954 = v548;
  v955 = v549;
  v948 = v544;
  v949 = v545;
  v950 = v546._0_8_;
  v951 = v546._8_8_;
  v12._1_7_ = v540;
  v12[0] = v467;
  v12._8_8_ = v541;
  v13._8_8_ = v543;
  v13._0_8_ = v542;
  v41 = CONCAT31(*((v468 as u64 | 1) as *mut u32) as [u8; 3],v468[0]);
  v962 = v468._8_8_;
  v480 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29insert_streaming_change_guide(v492,v465) as *mut *const ();
  if v480 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1023a04d4 */ panic!("kuna: unstructured goto to label_1023a04d4");
  }
  v479 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapjNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs9gzNNEMJy83_12delta_runner(v465,&mut v492[0x16d8],v528._8_8_,&mut v467) as *mut *const ();
  /* kuna: unstructured goto to label_1023a0f04 */ panic!("kuna: unstructured goto to label_1023a0f04");
// label_1023a03c8:
  if NEON_umaxv(CONCAT17(-(SUB161(v506._0_16_,7) == 0xff),CONCAT16(-(SUB161(v506._0_16_,6) == 0xff),CONCAT15(-(SUB161(v506._0_16_,5) == 0xff),CONCAT14(-(SUB161(v506._0_16_,4) == 0xff),CONCAT13(-(SUB161(v506._0_16_,3) == 0xff),CONCAT12(-(SUB161(v506._0_16_,2) == 0xff),CONCAT11(-(SUB161(v506._0_16_,1) == 0xff),-(SUB161(v506._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
    v485 += 8;
    v486 = v486 + v485 & v487;
    v506._0_8_ = *((v488 + v486) as *mut u64);
    v506._8_8_ = 0;
    v489 = CONCAT17(-((v506._0_8_ >> 0x38) as u8 == v490),CONCAT16(-((v506._0_8_ >> 0x30) as u8 == v490),CONCAT15(-((v506._0_8_ >> 0x28) as u8 == v490),CONCAT14(-((v506._0_8_ >> 0x20) as u8 == v490),CONCAT13(-((v506._0_8_ >> 0x18) as u8 == v490),CONCAT12(-((v506._0_8_ >> 0x10) as u8 == v490),CONCAT11(-((v506._0_8_ >> 8) as u8 == v490),-(v506._0_8_ as u8 == v490)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_1023a0390 */ panic!("kuna: unstructured goto to label_1023a0390");
  }
  /* kuna: unstructured goto to label_1023a0400 */ panic!("kuna: unstructured goto to label_1023a0400");
// label_1023a07c0:
  v482 = __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,*((v500 + 0x18) as *mut u64),0);
  v26._0_16_ = v465._0_16_;
  v41 = v798;
  v6 = v474;
  v481 = v465._8_8_;
  v480 = v465._8_8_ as *mut *const ();
  v507 = v479;
  if v465._0_8_ == 2 {
    /* kuna: unstructured goto to label_1023a150c */ panic!("kuna: unstructured goto to label_1023a150c");
  }
  v495 = *((v500 + 0x10) as *mut *mut u8);
  v474 = SUB84(v495,0); // branch-flip
  v260 = v474;
  v798 = ((v495 as u64) >> 0x20) as u32;
  v261 = v798;
  if v495 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v482);
    v488 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc((v495 as i64) << 5,8);
    v491 = v492;
    v485 = (v495 as i64) << 5;
    if v488 == 0 {
// label_1023a159c:
      v26._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v485);
      v483 = SUB168(v26._0_16_,8);
      v479 = SUB168(v26._0_16_,0);
// label_1023a15a8:
      v479 = __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs9gzNNEMJy83_12delta_runner12change_guide24DecodedChangeGuideUpdateNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keybNCNvNtB13_17transcript_writer34apply_pending_change_guide_updates0E0INtNtB2h_3vec3VecBZ_EEB13_(v479,v483,&mut v471) as *mut *const ();
// label_1023a1588:
      v483 = *(&mut v491[0x16d0] as *mut u64);
      v492 = v491;
      /* kuna: unstructured goto to label_1023a0108 */ panic!("kuna: unstructured goto to label_1023a0108");
    }
    v799 = v488;
    v485 = *((v500 + 0x10) as *mut i64);
  }
  else {
    v799 = 8;
    v485 = *((v500 + 0x10) as *mut i64);
  }
  v1 = 0;
  if v485 != 0 {
    v800 = 0;
    v495 = *((v500 + 8) as *mut *mut u8);
    v491 = &mut v495[v485 * 0x20];
    loop {
      v485 = *((v500 + 0x18) as *mut i64) + *(&mut v495[0x18] as *mut u32) as u64;
      v482 = __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,v485,0);
      v33._0_16_ = v465._0_16_;
      if v465._0_8_ == 2 {
        /* kuna: unstructured goto to label_1023a0f70 */ panic!("kuna: unstructured goto to label_1023a0f70");
      }
      if v465._0_8_ & 1 == 0 {
        v488 = *(&mut v495[0x10] as *mut i64);
        if v488 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v482);
          v497 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v488 << 5,8);
          if v497 == 0 {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v488 << 5);
            v485 = v498;
            /* kuna: unstructured goto to label_1023a159c */ panic!("kuna: unstructured goto to label_1023a159c");
          }
          v468._8_8_ = v497;
          v468._0_8_ = v488;
          v39._8_8_ = 0;
          v39._0_8_ = v919._8_8_;
          v919._0_16_ = v39._0_16_ << 0x40;
          v497 = *(&mut v495[0x10] as *mut i64);
          if v497 == 0 {
            /* kuna: unstructured goto to label_1023a0a24 */ panic!("kuna: unstructured goto to label_1023a0a24");
          }
// label_1023a0918:
          v488 = *(&mut v495[8] as *mut i64);
          v497 <<= 5;
          loop {
            __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,v485 + *((v488 + 0x18) as *mut u32) as u64,0);
            v480 = v465._8_8_ as *mut *const ();
            if v465._0_8_ == 2 {
// label_1023a0f10:
              if v919._0_8_ != 0 {
                v496 = (v468._8_8_ + 8) as *mut u64;
                v485 = v919._0_8_;
                loop {
                  if v496[-1] != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v496,v496[-1],1);
                  }
                  v496 = &mut v496[4];
                  v485 -= 1;
                  if !(v485 != 0) {
                    break;
                  }
                }
              }
              if v468._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v468._8_8_,v468._0_8_ << 5,8);
              }
              /* kuna: unstructured goto to label_1023a0f70 */ panic!("kuna: unstructured goto to label_1023a0f70");
            }
            v5 = v947._0_8_ as *mut *const ();
            if v465._0_8_ & 1 == 0 {
              v5 = v465._8_8_ as *mut *const ();
            }
            __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap13buffer_offset(v465,v502,v498,v492,v485 + *((v488 + 0x1c) as *mut u32) as u64,1);
            v12._0_16_ = v465._0_16_;
            v480 = v465._8_8_ as *mut *const ();
            if v465._0_8_ == 2 {
              /* kuna: unstructured goto to label_1023a0f10 */ panic!("kuna: unstructured goto to label_1023a0f10");
            }
            v499 = SUB164(v33._0_16_,8);
            if v5 < (v465._8_8_ as u64) {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v465,v488);
              v482 = v919._0_8_;
              if v919._0_8_ == v468._0_8_ {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneCsd3o7nXBhynO_6thread(v468);
              }
              v493 = (v468._8_8_ + v482 * 0x20) as *mut [u8; 16];
              *v493 = v465._0_16_;
              *(v493[1] as *mut u64) = v947._0_8_;
              *(&mut v493[1][8] as *mut i32) = v5 as i32 - v499;
              *(&mut v493[1][0xc] as *mut i32) = SUB164(v12._0_16_,8) - v499;
              v919._0_8_ = v482 + 1;
            }
            v1 = v800;
            v488 += 0x20;
            v497 -= 0x20;
            if !(v497 != 0) {
              break;
            }
          }
          if v919._0_8_ != 0 { // branch-flip
            v465._0_16_ = v468._0_16_;
            v947._0_8_ = v919._0_8_;
            if v800 == CONCAT44(v798,v474) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneCsd3o7nXBhynO_6thread(&mut v474);
            }
            v493 = (v799 + v1 * 0x20) as *mut [u8; 16];
            *v493 = v465._0_16_;
            *(v493[1] as *mut u64) = v947._0_8_;
            *(&mut v493[1][8] as *mut i32) = v499 - SUB164(v26._0_16_,8);
            v1 += 1;
          }
          else {
            v488 = v468._0_8_;
            if v468._0_8_ != 0 {
              /* kuna: unstructured goto to label_1023a0a28 */ panic!("kuna: unstructured goto to label_1023a0a28");
            }
          }
        }
        else {
          v468._0_16_ = ZEXT816(8) << 0x40;
          v40._8_8_ = 0;
          v40._0_8_ = v919._8_8_;
          v919._0_16_ = v40._0_16_ << 0x40;
          v497 = *(&mut v495[0x10] as *mut i64);
          if v497 != 0 {
            /* kuna: unstructured goto to label_1023a0918 */ panic!("kuna: unstructured goto to label_1023a0918");
          }
// label_1023a0a24:
          if v488 == 0 {
            /* kuna: unstructured goto to label_1023a0894 */ panic!("kuna: unstructured goto to label_1023a0894");
          }
// label_1023a0a28:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v468._8_8_,v488 << 5,8);
        }
      }
// label_1023a0894:
      v495 = &mut v495[0x20];
      if !(v495 != v491) {
        break;
      }
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(v465,v492,v481,1);
  v48 = v465[0];
  if v465[0] == 0xff {
    /* kuna: unstructured goto to label_1023a14ac */ panic!("kuna: unstructured goto to label_1023a14ac");
  }
  v495 = v797;
  v27._8_8_ = v951;
  v27._0_8_ = v950;
  v921 = v952;
  v922 = v953;
  v923 = v954;
  v924 = v955;
  v925._8_8_ = v957;
  v925._0_8_ = v956;
  v926 = v958;
  v927 = v959;
  v21._8_8_ = v949;
  v21._0_8_ = v948 as u64;
  v468._0_16_ = v947._0_16_;
  v802 = ((*((v484 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
  v801._0_3_ = *v484 as [u8; 3];
  v801._3_1_ = *((v484 as i64 + 3) as *mut u32) as u8;
  v481 = v465._8_8_;
  v15._4_4_ = v798;
  v15._0_4_ = v474;
  v15._8_8_ = v799;
  v947._0_8_ = v800;
  if v797 == v475 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCsdUSM20XaA0S_8indexmap6BucketNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees15PendingWorktreeEE8grow_oneB2b_(&mut v475);
  }
  v500 += 0x20;
  v480 = &mut v796[v495 as i64 * 0x98];
  *(v480 as *mut u64) = v465._0_8_;
  *(&mut v480[8] as *mut u64) = v465._8_8_;
  *(&mut v480[0x10] as *mut u64) = v947._0_8_;
  v480[0x18] = v48;
  *(&mut v480[0x19] as *mut u32) = v801;
  *(&mut v480[0x1c] as *mut u32) = CONCAT31(v802,v801._3_1_);
  *(&mut v480[0x20] as *mut u64) = v481;
  *(&mut v480[0x28] as *mut u64) = v468._0_8_;
  *(&mut v480[0x30] as *mut u64) = v468._8_8_;
  *(&mut v480[0x88] as *mut u64) = v926;
  *(&mut v480[0x90] as *mut u64) = v927;
  *(&mut v480[0x78] as *mut u64) = v925._0_8_;
  *(&mut v480[0x80] as *mut u64) = v925._8_8_;
  *(&mut v480[0x68] as *mut u64) = v923;
  *(&mut v480[0x70] as *mut u64) = v924;
  *(&mut v480[0x58] as *mut u64) = v921;
  *(&mut v480[0x60] as *mut u64) = v922;
  *(&mut v480[0x38] as *mut u64) = v919._0_8_;
  *(&mut v480[0x40] as *mut u64) = v919._8_8_;
  *(&mut v480[0x48] as *mut [u8; 16]) = v920._0_16_;
  v495 = &mut v495[1];
  if v500 == v3 {
    /* kuna: unstructured goto to label_1023a0bd8 */ panic!("kuna: unstructured goto to label_1023a0bd8");
  }
  /* kuna: unstructured goto to label_1023a07c0 */ panic!("kuna: unstructured goto to label_1023a07c0");
// label_1023a14ac:
  v480 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs9gzNNEMJy83_12delta_runner(_could_not_anchor_a_change_guide_boundarychange_guide_boundary_was_not_emittedchange_guide_insertion_was_removed_,0x28) as *mut *const ();
// label_1023a0f70:
  if v2 != 0 {
    v497 = 0;
    loop {
      v4 = (v488 + v497 * 0x20) as *mut i64;
      v485 = v4[2];
      if v485 != 0 {
        v496 = (v4[1] + 8) as *mut u64;
        loop {
          if v496[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v496,v496[-1],1);
          }
          v496 = &mut v496[4];
          v485 -= 1;
          if !(v485 != 0) {
            break;
          }
        }
      }
      if *v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[1],*v4 << 5,8);
      }
      v497 += 1;
      if !(v497 != v2) {
        break;
      }
    }
  }
  if CONCAT44(v798,v474) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v799,CONCAT44(v798,v474) << 5,8);
  }
// label_1023a150c:
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment25ChangeGuideHighlightBlockENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v475);
  if v475 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v796,v475 as i64 * 0x98,8);
  }
// label_1023a04d4:
  v495 = v465;
  v469._0_8_ = v480 as u64;
  v471 = v469;
  v662 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v470,0x107e1040b,&mut v471);
  v465._0_16_ = v470._0_16_;
  v947._0_8_ = v539;
  if dat_109a3e0f8 != 0 {
    v888 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v38._8_8_ = 0;
    v38._0_8_ = v468._8_8_;
    v468._0_16_ = v38._0_16_ << 0x40;
    v666 = 0x107e0f791;
    v667 = 0x1f;
    v669 = 0x10939198e;
    v132 = &mut v472;
    v471 = core::ptr::null_mut__;
    v662 = 0x107e0f791 as *mut *const ();
    v9._8_8_ = v463;
    v9._0_8_ = v462;
    v10._8_8_ = v460;
    v10._0_8_ = v459;
    v664 = _crates_delta_runner_src_transcript_writer_rs_;
    v668 = v461;
    v491 = v468;
    v672 = 0x10961fd98;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v464,&mut v471);
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17set_error_message(v492,v470);
  v479 = __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v469) as *mut *const ();
// label_1023a05c0:
// label_1023a0f04:
  if v483 < 2 {
    v479 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs9gzNNEMJy83_12delta_runner12change_guide32ChangeGuideHighlightBlockOffsetsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v473[8]) as *mut *const ();
    if v473._8_8_ != 0 {
      v479 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v529._0_8_,v473._8_8_ << 5,8) as *mut *const ();
    }
    if v477._0_8_ != 0 {
      v479 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v477._8_8_,v477._0_8_,1) as *mut *const ();
    }
  }
  v493 = v494;
  if v494 == v508 {
    __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainNtNtCs9gzNNEMJy83_12delta_runner12change_guide24DecodedChangeGuideUpdateENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&mut v478);
    return;
  }
  /* kuna: unstructured goto to label_1023a01d0 */ panic!("kuna: unstructured goto to label_1023a01d0");
// label_1023a0bd8:
  __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap12anchor_range(v465,v502,v498,v492,v533,v534);
  v48 = v465[0];
  v481 = v465._8_8_;
  v480 = v465._8_8_ as *mut *const ();
  if v465[0] == 0xff {
    /* kuna: unstructured goto to label_1023a150c */ panic!("kuna: unstructured goto to label_1023a150c");
  }
  v479 = v465 as *mut *const ();
  v832 = ((*((v484 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
  v831._0_3_ = *v484 as [u8; 3];
  v831._3_1_ = *((v484 as i64 + 3) as *mut u32) as u8;
  v825 = v971;
  v826 = v972;
  v827 = v973;
  v828 = v974;
  v829 = v975;
  v830 = v976;
  v817 = v963;
  v818 = v964;
  v819 = v965;
  v820 = v966;
  v821 = v967;
  v822 = v968;
  v823 = v969;
  v824 = v970;
  v809 = v954;
  v810 = v955;
  v811 = v956;
  v812 = v957;
  v482 = CONCAT44(v961,v960);
  v813 = v958;
  v814 = v959;
  v816 = v962;
  v803 = v947._0_8_;
  v804 = v947._8_8_ as *mut *mut u8;
  v805 = v948;
  v806 = v949;
  v28._8_8_ = v951;
  v28._0_8_ = v950;
  v34._8_8_ = v953;
  v34._0_8_ = v952;
  __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap12anchor_range(v465,v502,v498,v492,v535,v536._0_8_);
  v60 = v465[0];
  if v465[0] == 0xff {
// label_1023a0fe4:
    v480 = v465._8_8_ as *mut *const ();
    /* kuna: unstructured goto to label_1023a150c */ panic!("kuna: unstructured goto to label_1023a150c");
  }
  v851 = v969;
  v852 = v970;
  v853 = v971;
  v854 = v972;
  v855 = v973;
  v856 = v974;
  v857 = v975;
  v858 = v976;
  v482 = CONCAT44(v961,v960);
  v844 = v962;
  v845 = v963;
  v846 = v964;
  v847 = v965;
  v848 = v966;
  v849 = v967;
  v850 = v968;
  v29._8_8_ = v951;
  v29._0_8_ = v950;
  v836 = v952;
  v837 = v953;
  v35._8_8_ = v957;
  v35._0_8_ = v956;
  v838 = v954;
  v839 = v955;
  v841 = v958;
  v842 = v959;
  v22._8_8_ = v949;
  v22._0_8_ = v948 as u64;
  v833._0_16_ = v947._0_16_;
  v860 = ((*((v484 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
  v859._0_3_ = *v484 as [u8; 3];
  v859._3_1_ = *((v484 as i64 + 3) as *mut u32) as u8;
  v42 = v465._8_8_;
  __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap12anchor_range(v465,v502,v498,v492,v536._8_8_,v537);
  v8 = v465[0];
  if v465[0] == 0xff {
    /* kuna: unstructured goto to label_1023a0fe4 */ panic!("kuna: unstructured goto to label_1023a0fe4");
  }
  v878 = v969;
  v879 = v970;
  v880 = v971;
  v881 = v972;
  v882 = v973;
  v883 = v974;
  v884 = v975;
  v885 = v976;
  v482 = CONCAT44(v961,v960);
  v871 = v962;
  v872 = v963;
  v873 = v964;
  v874 = v965;
  v875 = v966;
  v876 = v967;
  v877 = v968;
  v30._8_8_ = v951;
  v30._0_8_ = v950;
  v863 = v952;
  v864 = v953;
  v36._8_8_ = v957;
  v36._0_8_ = v956;
  v865 = v954;
  v866 = v955;
  v868 = v958;
  v869 = v959;
  v23._8_8_ = v949;
  v23._0_8_ = v948 as u64;
  v469._0_16_ = v947._0_16_;
  v887 = ((*((v484 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
  v886._0_3_ = *v484 as [u8; 3];
  v886._3_1_ = *((v484 as i64 + 3) as *mut u32) as u8;
  v43 = v465._8_8_;
  if v483 != 1 { // branch-flip
    v501 = 0xff;
  }
  else {
    __RNvMs5_NtCs9gzNNEMJy83_12delta_runner17transcript_writerNtB5_20ChangeGuideOutputMap12anchor_range(v465,v502,v498,v492,v528._8_8_,v473._0_8_);
    v936 = v969;
    v937 = v970;
    v938 = v971;
    v939 = v972;
    v940 = v973;
    v941 = v974;
    v942 = v975;
    v943 = v976;
    v482 = CONCAT44(v961,v960);
    v929 = v962;
    v930 = v963;
    v931 = v964;
    v932 = v965;
    v933 = v966;
    v934 = v967;
    v935 = v968;
    v31._8_8_ = v951;
    v31._0_8_ = v950;
    v921 = v952;
    v922 = v953;
    v37._8_8_ = v957;
    v37._0_8_ = v956;
    v923 = v954;
    v924 = v955;
    v926 = v958;
    v927 = v959;
    v24._8_8_ = v949;
    v24._0_8_ = v948 as u64;
    v468._0_16_ = v947._0_16_;
    v26._0_16_ = v468._0_16_;
    v798._0_3_ = ((*((v484 as i64 + 3) as *mut u32) as u32) >> 8) as [u8; 3];
    v474._0_3_ = *v484 as [u8; 3];
    v474._3_1_ = *((v484 as i64 + 3) as *mut u32) as u8;
    v480 = v465._8_8_ as *mut *const ();
    if v465[0] == 0xff {
      /* kuna: unstructured goto to label_1023a150c */ panic!("kuna: unstructured goto to label_1023a150c");
    }
    v918 = v798 as [u8; 3];
    v917 = CONCAT13(v474._3_1_,v474 as [u8; 3]);
    v909 = v969;
    v910 = v970;
    v911 = v971;
    v912 = v972;
    v913 = v973;
    v914 = v974;
    v915 = v975;
    v916 = v976;
    v902 = v962;
    v903 = v963;
    v904 = v964;
    v905 = v965;
    v906 = v966;
    v907 = v967;
    v908 = v968;
    v893 = v952;
    v894 = v953;
    v895 = v954;
    v896 = v955;
    v897 = v956;
    v898 = v957;
    v899 = v958;
    v900 = v959;
    v468._0_8_ = SUB168(v947._0_16_,0);
    v468._8_8_ = SUB168(v947._0_16_,8);
    v472 = v468._0_8_ as *mut u8;
    v888 = v468._8_8_ as *mut *const ();
    v889 = v948;
    v890 = v949;
    v891 = v950;
    v892 = v951;
    v479 = v465._8_8_ as *mut *const ();
  }
  v491 = v797;
  v480 = v796;
  v495 = v475;
  v11._8_8_ = v532;
  v11._0_8_ = v531;
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v476,v477);
  v661 = v832;
  v660 = v831;
  v652 = v823;
  v653 = v824;
  v654 = v825;
  v655 = v826;
  v656 = v827;
  v657 = v828;
  v658 = v829;
  v659 = v830;
  v644 = v815;
  v645 = v816;
  v646 = v817;
  v647 = v818;
  v648 = v819;
  v649 = v820;
  v650 = v821;
  v651 = v822;
  v636 = v808._0_8_;
  v637 = v808._8_8_;
  v638 = v809;
  v639 = v810;
  v640 = v811;
  v641 = v812;
  v642 = v813;
  v643 = v814;
  v630 = v803;
  v631 = v804;
  v632 = v805;
  v633 = v806;
  v634 = v807._0_8_;
  v635 = v807._8_8_;
  v629 = v860;
  v628 = v859;
  v620 = v851;
  v621 = v852;
  v622 = v853;
  v623 = v854;
  v624 = v855;
  v625 = v856;
  v626 = v857;
  v627 = v858;
  v612 = v843;
  v613 = v844;
  v614 = v845;
  v615 = v846;
  v616 = v847;
  v617 = v848;
  v618 = v849;
  v619 = v850;
  v604 = v836;
  v605 = v837;
  v606 = v838;
  v607 = v839;
  v608 = v840._0_8_;
  v609 = v840._8_8_;
  v610 = v841;
  v611 = v842;
  v598 = v833._0_8_;
  v599 = v833._8_8_;
  v600 = v834._0_8_;
  v601 = v834._8_8_;
  v602 = v835._0_8_;
  v603 = v835._8_8_;
  v597 = v887;
  v596 = v886;
  v590 = v880;
  v591 = v881;
  v592 = v882;
  v593 = v883;
  v594 = v884;
  v595 = v885;
  v582 = v872;
  v583 = v873;
  v584 = v874;
  v585 = v875;
  v586 = v876;
  v587 = v877;
  v588 = v878;
  v589 = v879;
  v16._8_8_ = v864;
  v16._0_8_ = v863;
  v574 = v865;
  v575 = v866;
  v576 = v867._0_8_;
  v577 = v867._8_8_;
  v578 = v868;
  v579 = v869;
  v580 = v870;
  v581 = v871;
  v567 = v469._0_8_;
  v568 = v469._8_8_;
  v569 = v861._0_8_;
  v570 = v861._8_8_;
  v571 = v862._0_8_;
  v572 = v862._8_8_;
  if v495 != 0xffffffffffffffff as *mut u8 {
    v664 = v944;
    v665._8_8_ = v946._0_8_;
    v665._0_8_ = v945;
    v666 = v946._8_8_;
    v667._0_4_ = v831 << 8;
    v667 = CONCAT44(CONCAT31(v832,v831._3_1_),v667 as i32);
    v677 = v809;
    v678 = v810;
    v679 = v811;
    v680 = v812;
    v685 = v817;
    v686 = v818;
    v687 = v819;
    v688 = v820;
    v681 = v813;
    v682 = v814;
    v683 = v815;
    v684 = v816;
    v14._8_8_ = v830;
    v14._0_8_ = v829;
    v695 = v827;
    v696 = v828;
    v689 = v821;
    v690 = v822;
    v691 = v823;
    v692 = v824;
    v693 = v825;
    v694 = v826;
    v669 = v803;
    v670 = v804;
    v671 = v805;
    v672 = v806;
    v673 = v807._0_8_;
    v674 = v807._8_8_;
    v675 = v808._0_8_;
    v676 = v808._8_8_;
    v700 = v860;
    v699 = v859;
    v726 = v853;
    v727 = v854;
    v728 = v855;
    v729 = v856;
    v730 = v857;
    v731 = v858;
    v718 = v845;
    v719 = v846;
    v720 = v847;
    v721 = v848;
    v722 = v849;
    v723 = v850;
    v724 = v851;
    v725 = v852;
    v710 = v838;
    v711 = v839;
    v712 = v840._0_8_;
    v713 = v840._8_8_;
    v714 = v841;
    v715 = v842;
    v716 = v843;
    v717 = v844;
    v702 = v833._0_8_;
    v703 = v833._8_8_;
    v704 = v834._0_8_;
    v705 = v834._8_8_;
    v706 = v835._0_8_;
    v707 = v835._8_8_;
    v708 = v836;
    v709 = v837;
    v734 = v887;
    v733 = v886;
    v760 = v880;
    v761 = v881;
    v762 = v882;
    v763 = v883;
    v764 = v884;
    v765 = v885;
    v752 = v872;
    v753 = v873;
    v754 = v874;
    v755 = v875;
    v756 = v876;
    v757 = v877;
    v758 = v878;
    v759 = v879;
    v744 = v865;
    v745 = v866;
    v746 = v867._0_8_;
    v747 = v867._8_8_;
    v748 = v868;
    v749 = v869;
    v750 = v870;
    v751 = v871;
    v736 = v469._0_8_;
    v737 = v469._8_8_;
    v738 = v861._0_8_;
    v739 = v861._8_8_;
    v740 = v862._0_8_;
    v741 = v862._8_8_;
    v742 = v863;
    v743 = v864;
    v768 = v918;
    v767 = v917;
    v790 = v911;
    v791 = v912;
    v792 = v913;
    v793 = v914;
    v794 = v915;
    v795 = v916;
    v782 = v903;
    v783 = v904;
    v784 = v905;
    v785 = v906;
    v786 = v907;
    v787 = v908;
    v788 = v909;
    v789 = v910;
    v19._8_8_ = v894;
    v19._0_8_ = v893;
    v20._8_8_ = v898;
    v20._0_8_ = v897;
    v775 = v895;
    v776 = v896;
    v778 = v899;
    v779 = v900;
    v780 = v901;
    v781 = v902;
    v17._8_8_ = v890;
    v17._0_8_ = v889 as u64;
    v770 = v472;
    v771 = v888;
    v18._8_8_ = v892;
    v18._0_8_ = v891;
    v471 = v495;
    v662 = v480;
    v663._8_8_ = v476;
    v663._0_8_ = v491 as u64;
    v667 = CONCAT71(v667._1_7_,v48);
    v668 = v481 as *mut *const ();
    v698 = v60;
    v701 = v42;
    v735 = v43;
    v479 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread36append_anchored_change_guide_excerpt(v492,v2 + -0x80,&mut v471) as *mut *const ();
    v480 = v479;
// label_1023a04d0:
    if v480 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1023a05c0 */ panic!("kuna: unstructured goto to label_1023a05c0");
    }
  }
  /* kuna: unstructured goto to label_1023a04d4 */ panic!("kuna: unstructured goto to label_1023a04d4");
}
// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100ab6658
// Symbol: __RNvMs0_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB5_15CustomModelForm6render
// Demangled: <delta_app::custom_provider_settings::CustomModelForm>::render

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB5_15CustomModelForm6render(mut a0: u64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u8, mut a5: u8, mut a6: *mut u64, mut a7: u32, mut a8: *mut u64)
{
  let mut v1: *mut i64; // x8
  let mut v2: u32; // stack - 0x114c | stack - 0x19a0 | stack - 0x19c0 | stack - 0x20a0 | stack - 0x3078 | w20 | w26 | w28 | w8
  let mut v3: u32; // stack - 0x1150 | stack - 0x199c | stack - 0x19bc | stack - 0x209c | w21 | w23 | w24 | w28
  let mut v4: u8; // w8
  let mut v5: [u8; 16]; // q3 | stack - 0x1f78 | stack - 0x1f80 | stack - 0x2040
  let mut v6: [u8; 16]; // q2 | stack - 0x1f58 | stack - 0x2020 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x1f19 | stack - 0x1f20 | stack - 0x1f21
  let mut v8: [u8; 16]; // q0 | stack - 0x114c | stack - 0x1150 | stack - 0x1ee9
  let mut v9: [u8; 16]; // q0 | stack - 0x114c | stack - 0x1150 | stack - 0x19b9
  let mut v10: [u8; 16]; // q0 | stack - 0x114c | stack - 0x1150 | stack - 0x1f30
  let mut v11: [u8; 16]; // q0 | stack - 0x114c | stack - 0x1150 | stack - 0x1154 | stack - 0x1158
  let mut v12: [u8; 16]; // q1 | stack - 0x1139 | stack - 0x1140 | stack - 0x1144 | stack - 0x1148
  let mut v13: [u8; 16]; // q0 | stack - 0x1fe9 | stack - 0x8e4 | stack - 0x8e8
  let mut v14: [u8; 16]; // q0 | stack - 0x1ee9 | stack - 0x8e4 | stack - 0x8e8
  let mut v15: [u8; 16]; // q0 | stack - 0x1117 | stack - 0x8e4 | stack - 0x8e8 | stack - 0x8ec | stack - 0x8f0
  let mut v16: [u8; 16]; // q1 | stack - 0x8e4 | stack - 0x8e8 | stack - 0x8ec | stack - 0x8f0
  let mut v17: [u8; 16]; // q1 | stack - 0x8e4 | stack - 0x8e8 | stack - 0x8ec | stack - 0x8f0
  let mut v18: [u8; 16]; // q0 | stack - 0x25cc | stack - 0x25d0 | stack - 0x8d1 | stack - 0x8d8 | stack - 0x8dc | stack - 0x8e0
  let mut v19: [u8; 16]; // q2 | stack - 0x8d1 | stack - 0x8d8 | stack - 0x8dc | stack - 0x8e0
  let mut v20: [u8; 16]; // q0 | stack - 0x25cc | stack - 0x25d0 | stack - 0x8d1 | stack - 0x8d8 | stack - 0x8dc | stack - 0x8e0
  let mut v21: [u8; 16]; // q2 | stack - 0x8d1 | stack - 0x8d8 | stack - 0x8dc | stack - 0x8e0
  let mut v22: [u8; 16]; // q0 | q1 | stack - 0x1fd0 | stack - 0x8d0
  let mut v23: [u8; 15]; // stack - 0x1107 | stack - 0x8d8 | stack - 0x8dc | stack - 0x8e0
  let mut v24: u32; // stack - 0x25d0
  let mut v25: u32; // stack - 0x25cc
  let mut v26: [u8; 7]; // stack - 0x19b8
  let mut v27: u8; // stack - 0x19b1
  let mut v28: i32; // stack - 0x8f0 | w8
  let mut v29: [u8; 1016]; // stack - 0x2b10
  let mut v30: i32; // stack - 0x1158 | w8
  let mut v31: u32; // stack - 0x19c0 | w20 | w8
  let mut v32: [u8; 544]; // stack - 0xc90
  let mut v33: [u8; 144]; // stack - 0x14f8
  let mut v34: u64; // stack - 0x350
  let mut v35: [u8; 1328]; // stack - 0x3040
  let mut v36: i32; // stack - 0x25e0 | stack - 0x8f0 | w8
  let mut v37: i32; // stack - 0x1158 | stack - 0x20b0 | w8
  let mut v38: [u8; 7]; // stack - 0x1ff0
  let mut v39: [u8; 7]; // stack - 0x1ef0
  let mut v40: [u8; 8]; // stack - 0x578 | w8
  let mut v41: i64; // stack - 0xe88 | x8
  let mut v42: [u8; 104]; // stack - 0x428
  let mut v43: [u8; 104]; // stack - 0x1a28
  let mut v44: *mut i64; // d1 | q0 | stack - 0x1f60 | stack - 0x860 | x8
  let mut v45: [u8; 1176]; // stack - 0x1990
  let mut v46: [u8; 104]; // stack - 0x2118
  let mut v47: [u8; 24]; // stack - 0xe8
  let mut v48: *mut i64; // q0 | stack - 0xa68 | w8 | x8
  let mut v49: *mut i64; // d1 | stack - 0xa60 | x8
  let mut v50: u8; // stack - 0x1128 | stack - 0x1ee1
  let mut v51: i64; // tmp_ldxn | x0 | x8
  let mut v52: i64; // tmp_ldxn | x8
  let mut v53: *mut u8; // stack - 0x8c0 | x0 | x26
  let mut v54: *mut [u8; 16]; // stack - 0x1390 | x0 | x23 | x26 | x28
  let mut v55: i64; // stack - 0x19b8 | stack - 0x1fe8 | stack - 0x8b8 | stack - 0xe78 | tmp_ldxn | x0 | x19 | x23 | x26 | x27 | x8
  let mut v56: u64; // x8
  let mut v57: *mut u64; // stack - 0x1130 | stack - 0x1998 | stack - 0x3070 | x21
  let mut v58: *mut u64; // x27
  let mut v59: u64; // d0 | d8 | stack - 0x19c0 | stack - 0x1ff0 | stack - 0x3088 | x28
  let mut v60: [u8; 16]; // d0 | q0 | q1 | stack - 0x19b0 | stack - 0x1fe0
  let mut v61: u64; // d0 | stack - 0x19a0 | stack - 0x8f0
  let mut v62: [u8; 16]; // d0 | q0
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: u64; // q0 | stack - 0x8e8
  let mut v65: i64; // stack - 0x2718 | x19
  let mut v66: u32; // stack - 0x25dc | stack - 0x8ec
  let mut v67: u32; // stack - 0x25d8 | stack - 0x8e8
  let mut v68: u32; // stack - 0x25d4 | stack - 0x8e4
  let mut v69: u32; // stack - 0x25d0 | stack - 0x8e0
  let mut v70: u32; // stack - 0x25cc | stack - 0x8dc
  let mut v71: u8; // stack - 0x25c8
  let mut v72: [u8; 7]; // stack - 0x25c7
  let mut v73: u64; // d0 | stack - 0x25c0
  let mut v74: u64; // q0 | stack - 0x25b8
  let mut v75: u8; // stack - 0x19c0 | stack - 0x25b0 | w8
  let mut v76: [u8; 7]; // stack - 0x25af
  let mut v77: u64; // q1 | stack - 0x25a8
  let mut v78: u8; // stack - 0x19b0 | stack - 0x25a0
  let mut v79: [u8; 7]; // stack - 0x259f
  let mut v80: u64; // q0 | stack - 0x2598
  let mut v81: u64; // d1 | stack - 0x2590
  let mut v82: u64; // q1 | stack - 0x2588
  let mut v83: u32; // stack - 0x2578
  let mut v84: u8; // stack - 0x2564
  let mut v85: u8; // stack - 0x2000 | stack - 0x214 | stack - 0x2550 | stack - 0x3044 | w4 | w8
  let mut v86: u16; // stack - 0x254f
  let mut v87: u8; // stack - 0x254d
  let mut v88: u8; // stack - 0x254c
  let mut v89: u32; // stack - 0x1154 | stack - 0x20ac
  let mut v90: u32; // stack - 0x1150 | stack - 0x20a8
  let mut v91: u32; // stack - 0x114c | stack - 0x20a4
  let mut v92: u32; // stack - 0x1148 | stack - 0x19a0 | stack - 0x20a0 | stack - 0x3078 | w28 | w8
  let mut v93: u32; // stack - 0x1144 | stack - 0x199c | stack - 0x209c | w21 | w28
  let mut v94: [u8; 7]; // stack - 0x1140 | stack - 0x1fd8 | stack - 0x2098
  let mut v95: u8; // stack - 0x1139 | stack - 0x1fd1 | stack - 0x2091
  let mut v96: [u8; 16]; // q1 | stack - 0x1fd0 | stack - 0x2090
  let mut v97: u64; // d2 | stack - 0x1fc0 | stack - 0x2080
  let mut v98: u64; // q2 | stack - 0x1fb8 | stack - 0x2078
  let mut v99: u64; // stack - 0x2070
  let mut v100: u64; // q0 | stack - 0x1fa8 | stack - 0x2068
  let mut v101: u64; // d1 | stack - 0x1fa0 | stack - 0x2060
  let mut v102: u64; // q1 | stack - 0x1f98 | stack - 0x2058
  let mut v103: u64; // d2 | stack - 0x1f90 | stack - 0x2050
  let mut v104: u64; // q2 | stack - 0x1f88 | stack - 0x2048
  let mut v105: u64; // d0 | stack - 0x1f70 | stack - 0x2030
  let mut v106: u64; // d0 | q0 | stack - 0x1f68 | stack - 0x2028
  let mut v107: u64; // d0 | stack - 0x1f50 | stack - 0x2010
  let mut v108: u64; // q0 | stack - 0x1f48 | stack - 0x2008
  let mut v109: u64; // stack - 0x2000
  let mut v110: u8; // stack - 0x1150 | stack - 0x1fe9
  let mut v111: [u8; 7]; // stack - 0x1fe8
  let mut v112: u8; // stack - 0x1fe1
  let mut v113: [u8; 7]; // stack - 0x1fe0
  let mut v114: u8; // stack - 0x1fd9
  let mut v115: [u8; 7]; // stack - 0x1fd8 | stack - 0x8d8
  let mut v116: u8; // stack - 0x1fd1 | stack - 0x8d1
  let mut v117: [u8; 16]; // d2 | q1 | q2 | stack - 0x1fc0
  let mut v118: u64; // d0 | stack - 0x1fb0 | stack - 0x8b0
  let mut v119: u64; // q0 | stack - 0x1fa8 | stack - 0x8a8
  let mut v120: u64; // d1 | stack - 0x1fa0 | stack - 0x8a0
  let mut v121: u64; // q1 | stack - 0x1f98 | stack - 0x898
  let mut v122: u64; // d0 | d2 | stack - 0x1f90 | stack - 0x890
  let mut v123: u64; // q0 | q2 | stack - 0x1f88 | stack - 0x888
  let mut v124: u64; // d1 | stack - 0x1f80 | stack - 0x880
  let mut v125: u64; // q1 | stack - 0x1f78 | stack - 0x878
  let mut v126: u64; // d0 | stack - 0x1f70 | stack - 0x870
  let mut v127: u64; // d0 | q0 | stack - 0x1f68 | stack - 0x2028 | stack - 0x868 | w8
  let mut v128: u64; // q1 | stack - 0x1f58 | stack - 0x858 | x8
  let mut v129: u64; // d0 | stack - 0x1f50 | stack - 0x850
  let mut v130: u64; // q0 | stack - 0x1f48 | stack - 0x848
  let mut v131: u64; // stack - 0x1f40 | stack - 0x2000 | x8
  let mut v132: u64; // d0 | stack - 0x1f30
  let mut v133: [u8; 7]; // stack - 0x1f28
  let mut v134: u8; // stack - 0x1149 | stack - 0x1f21
  let mut v135: [u8; 7]; // stack - 0x1f20
  let mut v136: u64; // q0 | stack - 0x1f19
  let mut v137: u64; // d0 | stack - 0x1f10
  let mut v138: [u8; 7]; // stack - 0x19b8 | stack - 0x1f08
  let mut v139: u8; // stack - 0x19b1 | stack - 0x1f01
  let mut v140: [u8; 7]; // stack - 0x1f00
  let mut v141: u64; // q0 | stack - 0x1ef9
  let mut v142: u8; // stack - 0x1ee9
  let mut v143: [u8; 7]; // stack - 0x1ee8
  let mut v144: u8; // stack - 0x1ee1 | stack - 0x20a1
  let mut v145: [u8; 7]; // stack - 0x1ee0
  let mut v146: u64; // q0 | stack - 0x1ed9 | stack - 0x2099 | x8
  let mut v147: u32; // stack - 0x19bc | w23
  let mut v148: [u8; 7]; // stack - 0x19b8
  let mut v149: u8; // stack - 0x19b1
  let mut v150: u8; // stack - 0x19b0
  let mut v151: [u8; 6]; // stack - 0x19af
  let mut v152: u8; // stack - 0x19a9
  let mut v153: [u8; 7]; // stack - 0x19a8
  let mut v154: u8; // stack - 0x19a1
  let mut v155: u64; // stack - 0x19a0
  let mut v156: *mut u64; // stack - 0x1130 | stack - 0x1998 | stack - 0x3070 | x21
  let mut v157: u64; // stack - 0x1468
  let mut v158: *mut [u8; 16]; // stack - 0x1390 | x0 | x22 | x23
  let mut v159: *mut u64; // stack - 0x1388 | x19
  let mut v160: u8; // stack - 0x130c
  let mut v161: u32; // stack - 0x11c0
  let mut v162: u32; // stack - 0x1154
  let mut v163: u32; // stack - 0x1150 | w24
  let mut v164: u32; // stack - 0x114c | w26
  let mut v165: u32; // stack - 0x1148 | stack - 0x20a0
  let mut v166: u32; // stack - 0x1141 | stack - 0x1144 | stack - 0x209c
  let mut v167: [u8; 7]; // stack - 0x1140
  let mut v168: u8; // stack - 0x1139
  let mut v169: u8; // stack - 0x1138
  let mut v170: [u8; 7]; // stack - 0x1137 | stack - 0x1ef0
  let mut v171: u8; // stack - 0x1130 | stack - 0x1ee9
  let mut v172: [u8; 7]; // stack - 0x112f | stack - 0x1ee8
  let mut v173: [u8; 7]; // stack - 0x1127 | stack - 0x1ee0
  let mut v174: u64; // q0 | stack - 0x1120 | stack - 0x1ed9
  let mut v175: u8; // stack - 0x1118
  let mut v176: [u8; 15]; // stack - 0x1117
  let mut v177: u8; // stack - 0x1108 | stack - 0x8e1
  let mut v178: u64; // stack - 0x1070
  let mut v179: i64; // stack - 0xe80 | x8
  let mut v180: i64; // stack - 0xe78 | x19 | x8
  let mut v181: i64; // stack - 0xd60 | x8
  let mut v182: i64; // d0 | stack - 0xa70 | x8
  let mut v183: u64; // q1 | stack - 0xa58
  let mut v184: u64; // d0 | stack - 0x25c0 | stack - 0xa50
  let mut v185: u64; // q0 | stack - 0x25b8 | stack - 0xa48
  let mut v186: u64; // d1 | stack - 0xa40
  let mut v187: u64; // q1 | stack - 0x25a8 | stack - 0xa38
  let mut v188: u64; // d0 | stack - 0xa30
  let mut v189: u64; // q0 | stack - 0x2598 | stack - 0xa28
  let mut v190: u64; // d1 | stack - 0x2590 | stack - 0xa20
  let mut v191: u64; // q1 | stack - 0x2588 | stack - 0xa18
  let mut v192: u32; // stack - 0x8ec
  let mut v193: u32; // stack - 0x8e8
  let mut v194: u32; // stack - 0x8e4
  let mut v195: u32; // stack - 0x25d0 | stack - 0x8e0
  let mut v196: u32; // stack - 0x25cc | stack - 0x8dc
  let mut v197: [u8; 7]; // stack - 0x8d8
  let mut v198: u8; // stack - 0x8d1
  let mut v199: u64; // stack - 0x8d0
  let mut v200: i64; // stack - 0x8c8 | x8
  let mut v201: *mut u8; // stack - 0x8c0 | x0 | x26 | x8
  let mut v202: i64; // stack - 0x8b8 | x19
  let mut v203: u64; // d0 | stack - 0x8b0
  let mut v204: u64; // q0 | stack - 0x8a8
  let mut v205: u64; // d1 | stack - 0x8a0
  let mut v206: u64; // q1 | stack - 0x898
  let mut v207: u64; // d0 | stack - 0x890
  let mut v208: u64; // q0 | stack - 0x888
  let mut v209: u64; // d1 | stack - 0x880
  let mut v210: u64; // q1 | stack - 0x878
  let mut v211: u64; // d0 | stack - 0x870
  let mut v212: u64; // q0 | stack - 0x868
  let mut v213: *mut i64; // d1 | stack - 0x860
  let mut v214: u64; // q1 | stack - 0x858
  let mut v215: u64; // d0 | stack - 0x850
  let mut v216: u64; // q0 | stack - 0x848
  let mut v217: u64; // stack - 0x1f40 | stack - 0x840 | x8
  let mut v218: u64; // stack - 0x25d0 | stack - 0x3050 | stack - 0x360 | stack - 0x570 | x1 | x20 | x26 | x28 | x8
  let mut v219: u8; // stack - 0x568
  let mut v220: u64; // stack - 0x560
  let mut v221: u64; // stack - 0x558
  let mut v222: u64; // d0 | ram 0x106fe71f0 | stack - 0x3c0
  let mut v223: u64; // q0 | ram 0x106fe71f8 | stack - 0x3b8
  let mut v224: u64; // stack - 0x3ac | stack - 0x3b0
  let mut v225: u64; // stack - 0x3a8
  let mut v226: u64; // stack - 0x3a0
  let mut v227: u32; // stack - 0x398
  let mut v228: u32; // stack - 0x390
  let mut v229: u8; // stack - 0x370
  let mut v230: u8; // stack - 0x368
  let mut v231: u64; // stack - 0x25d0 | stack - 0x3050 | stack - 0x360 | stack - 0x570 | x1 | x20 | x26 | x28 | x8
  let mut v232: u8; // stack - 0x358
  let mut v233: u64; // stack - 0x348
  let mut v234: u8; // stack - 0x340
  let mut v235: u8; // stack - 0x338
  let mut v236: u8; // stack - 0x328
  let mut v237: u8; // stack - 0x310
  let mut v238: u8; // stack - 0x2f8
  let mut v239: u64; // stack - 0x2e0
  let mut v240: u64; // stack - 0x2d0
  let mut v241: u64; // stack - 0x2c0
  let mut v242: u64; // stack - 0x2b0
  let mut v243: [u8; 16]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x2a0
  let mut v244: [u8; 16]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x2a0
  let mut v245: [u8; 16]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x2a0
  let mut v246: u64; // stack - 0x270
  let mut v247: u32; // stack - 0x268
  let mut v248: u32; // stack - 0x254
  let mut v249: u32; // stack - 0x240
  let mut v250: u8; // stack - 0x23c
  let mut v251: u8; // stack - 0x228
  let mut v252: u64; // d0 | ram 0x106fee0c0 | stack - 0x214
  let mut v253: u64; // stack - 0x208
  let mut v254: u64; // stack - 0x1a8
  let mut v255: u32; // stack - 0x148
  let mut v256: u32; // stack - 0x140
  let mut v257: u32; // stack - 0xf0
  let mut v258: u8; // stack - 0xd0
  let mut v259: u32; // stack - 0xb8
  let mut v260: u32; // stack - 0xa4
  let mut v261: u8; // stack - 0x90
  let mut v262: u16; // stack - 0x8f
  
  v178 = 0;
  v99 = 0;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v29,0x109543768);
  *((v65 + 0x198) as *mut u64) = 0x3f40000000000001;
  v60._8_8_ = 0x3f40000000000001;
  v60._0_8_ = 0x3f40000000000001;
  *((v65 + 0x1a0) as *mut [u8; 16]) = v60._0_16_;
  *((v65 + 0x1b0) as *mut [u8; 16]) = dat_106fed550;
  *((v65 + 0x1c0) as *mut u64) = 0x3f00000000000001;
  *((v65 + 0x130) as *mut u64) = 0x3ec0000000000001;
  *((v65 + 0x138) as *mut u64) = 0x3ec0000000000001;
  *((v65 + 0x140) as *mut u64) = 0x3ec0000000000001;
  *((v65 + 0x148) as *mut u64) = 0x3ec0000000000001;
  *((v65 + 0x110) as *mut u64) = 0x3f80000000000000;
  *((v65 + 0x118) as *mut u64) = 0x3f80000000000000;
  *((v65 + 0x120) as *mut u64) = 0x3f80000000000000;
  *((v65 + 0x128) as *mut u64) = 0x3f80000000000000;
  *((v65 + 0x264) as *mut u32) = 1;
  v59 = *a8;
  v55 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v59) as *mut i64);
  v61 = *((v55 + 0x34c) as *mut u64);
  v64 = *((v55 + 0x354) as *mut u64);
  v192 = ((v61 as u64) >> 0x20) as u32;
  v28 = v61 as i32;
  v194 = ((v64 as u64) >> 0x20) as u32;
  v193 = v64 as u32;
  *((v65 + 0x250) as *mut u32) = 1;
  *((v65 + 0x254) as *mut u64) = v61;
  *((v65 + 0x25c) as *mut u64) = v64;
  memcpy(&mut v30,v29,0x530);
  v57 = *a6 as *mut u64;
  v192 = 0;
  v28 = 2;
  __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings25field_view_with_accessory(&mut v31,0x1078044d4,2,0x1078044d6,0x1d,a1 as i64 + 0x60,v57,a7 & 1,&mut v28,v59);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v32,&mut v31);
  memcpy(&mut v31,&mut v30,0x530);
  v192 = 0;
  v28 = 2;
  __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings25field_view_with_accessory(&mut v30,0x1078044f3,0xe,0x107804501,0x1e,a1 as i64 + 0x80,v57,a7 >> 8 & 1,&mut v28,v59);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v33,&mut v30);
  memcpy(&mut v30,&mut v31,0x530);
  v192 = 0;
  v28 = 2;
  __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings25field_view_with_accessory(&mut v31,0x10780451f,0x15,0x107804534,0x32,a1 as i64 + 0xa0,v57,a7 >> 0x10 & 1,&mut v28,v59);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v32,&mut v31);
  memcpy(&mut v31,&mut v30,0x530);
  v192 = 0;
  v28 = 2;
  __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings25field_view_with_accessory(&mut v30,0x1078019b0,0x10,0x107804566,0x8b,a1 as i64 + 0xc0,v57,a7 >> 0x18 & 1,&mut v28,v59);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v33,&mut v30);
  memcpy(&mut v30,&mut v31,0x530);
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v28);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v34,0x1078045f1,7);
  v235 = 0;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v31,&mut v28,0x1095112a8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v32,&mut v31);
  memcpy(v35,&mut v30,0x530);
  if a4 != 0x2 { // branch-flip
    memcpy(&mut v39,v35,0x530);
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v28,0x109542de8);
    if v40[0] != 0xff {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8hsSsqM5tuH_9delta_app(v40);
    }
    v40[0] = 0x5;
    v219 = 0x18;
    v220 = 0x107803b08;
    v221 = 0x20;
    v218 = a2;
    memcpy(&mut v30,&mut v28,0x530);
    *((v181 + 0x27d) as *mut u8) = 5;
    v2 = *(&mut a8[1] as *mut u32);
    v3 = *((a8 as i64 + 0xc) as *mut u32);
    v55 = a8[2];
    if (v55 != -1 && (v51 = *((v55 + 8) as *mut i64), *((v55 + 8) as *mut i64) = v51 + 1, v51 < 0)) {
      (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v60._0_16_ = *(&mut a8[3] as *mut [u8; 16]);
    v154 = SUB161(v60._0_16_,0xf);
    v153 = SUB167(v60._0_16_,8);
    v152 = SUB161(v60._0_16_,7);
    v151 = SUB166(v60._0_16_,1);
    v150 = SUB161(v60._0_16_,0);
    v149 = ((v55 as u64) >> 0x38) as u8;
    v27 = v149;
    v148 = v55 as [u8; 7];
    v26 = v148;
    v31 = v2;
    v147 = v3;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v28,&mut v31);
    if v28 != 0 {
      v67 = v193;
      v66 = v192;
      v68 = v194;
      v18._4_4_ = v196;
      v18._0_4_ = v195;
      v18._8_7_ = v197;
      v18[0xf] = v198;
      v72 = SUB167(v18._0_16_,9);
      v71 = v197 as u8;
      v70 = v196;
      v69 = v195;
      v36 = v28;
      if v55 != -1 {
        v51 = *((v55 + 8) as *mut i64);
        *((v55 + 8) as *mut i64) = v51 + -1;
        LORelease();
        if v51 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v28,&mut v36);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v36);
      v51 = CONCAT44(v68,v67);
      if v51 != -1 {
        v52 = *((v51 + 8) as *mut i64);
        *((v51 + 8) as *mut i64) = v52 + -1;
        LORelease();
        if v52 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x50,8);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
      if v54 == core::ptr::null_mut__ {
// label_100ab7a30:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
        (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))();
        return;
      }
      v62._8_8_ = 1;
      v62._0_8_ = 1;
      v16._4_4_ = v192;
      v16._0_4_ = v28;
      v16._8_4_ = v193;
      v16._12_4_ = v194;
      v19._4_4_ = v196;
      v19._0_4_ = v195;
      v19._8_7_ = v197;
      v19[0xf] = v198;
      *v54 = v62._0_16_;
      v54[1] = v16._0_16_;
      v54[2] = v19._0_16_;
      *(v54[3] as *mut u64) = a2;
      if v180 == v41 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v41);
      }
      v1 = (v179 + v180 * 0x10) as *mut i64;
      *v1 = v54 as i64;
      v1[1] = 0x109542008;
      v180 += 1;
      memcpy(&mut v28,&mut v30,0x530);
      v4 = *((a1 as i64 + 0xf0) as *mut u8);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v31,0x107803b51,0x13);
      v76 = CONCAT43(v147,v31._1_3_);
      v77 = CONCAT17(v149,v148);
      v67 = CONCAT31(v67._1_3_,5);
      v71 = 0x18;
      v73 = 0x107803b28;
      v74 = 0x29;
      v70 = ((a2 as u64) >> 0x20) as u32;
      v25 = v70;
      v69 = a2 as u32;
      v24 = v69;
      v75 = v31 as u8;
      v79 = (CONCAT17(v152,CONCAT61(v151,v150)) >> 8) as [u8; 7];
      v78 = v150;
      v80 = 0;
      v82 = 0;
      v83 = 0xe;
      v84 = 0;
      v86 = 0x100;
      v87 = 0;
      v36 = 2;
      v85 = a5;
      v88 = v4 << 1;
      __RNvXsg_NtNtCsEUXNfmgVVH_2ui10components6toggleNtB5_8CheckboxNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v31,&mut v36,0x1095112a8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v42,&mut v31);
      memcpy(&mut v31,&mut v28,0x530);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs8hsSsqM5tuH_9delta_app(&mut v28,&mut v31);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v43,&mut v28);
      memcpy(v35,&mut v39,0x530);
      if a4 == b'\0' {
        memcpy(&mut v39,v35,0x530);
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v28,0x109542da0);
        if v40[0] != 0xff {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8hsSsqM5tuH_9delta_app(v40);
        }
        v40[0] = 0x5;
        v219 = 0x18;
        v220 = 0x107803a5c;
        v221 = 0x22;
        v218 = a2;
        memcpy(&mut v30,&mut v28,0x530);
        *((v181 + 0x27d) as *mut u8) = 5;
        if (v55 != -1 && (v51 = *((v55 + 8) as *mut i64), *((v55 + 8) as *mut i64) = v51 + 1, v51 < 0)) {
          (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))();
          return;
        }
        v60._0_16_ = *(&mut a8[3] as *mut [u8; 16]);
        v154 = SUB161(v60._0_16_,0xf);
        v153 = SUB167(v60._0_16_,8);
        v152 = SUB161(v60._0_16_,7);
        v151 = SUB166(v60._0_16_,1);
        v150 = SUB161(v60._0_16_,0);
        v31 = v2;
        v147 = v3;
        v148 = v26;
        v149 = v27;
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v28,&mut v31);
        if v28 == 0 {
          /* kuna: unstructured goto to label_100ab7a4c */ panic!("kuna: unstructured goto to label_100ab7a4c");
        }
        v67 = v193;
        v66 = v192;
        v68 = v194;
        v20._4_4_ = v196;
        v20._0_4_ = v195;
        v20._8_7_ = v197;
        v20[0xf] = v198;
        v72 = SUB167(v20._0_16_,9);
        v71 = v197 as u8;
        v70 = v196;
        v69 = v195;
        v36 = v28;
        if v55 != -1 {
          v51 = *((v55 + 8) as *mut i64);
          *((v55 + 8) as *mut i64) = v51 + -1;
          LORelease();
          if v51 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
          }
        }
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v28,&mut v36);
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v36);
        v55 = CONCAT44(v68,v67);
        if v55 != -1 {
          v51 = *((v55 + 8) as *mut i64);
          *((v55 + 8) as *mut i64) = v51 + -1;
          LORelease();
          if v51 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
        if v54 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100ab7a30 */ panic!("kuna: unstructured goto to label_100ab7a30");
        }
        v55 = v180;
        v63._8_8_ = 1;
        v63._0_8_ = 1;
        v17._4_4_ = v192;
        v17._0_4_ = v28;
        v17._8_4_ = v193;
        v17._12_4_ = v194;
        v21._4_4_ = v196;
        v21._0_4_ = v195;
        v21._8_7_ = v197;
        v21[0xf] = v198;
        *v54 = v63._0_16_;
        v54[1] = v17._0_16_;
        v54[2] = v21._0_16_;
        *(v54[3] as *mut u64) = a2;
        if v180 == v41 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v41);
        }
        v1 = (v179 + v55 * 0x10) as *mut i64;
        *v1 = v54 as i64;
        v1[1] = 0x109541fd8;
        v180 = v55 + 1;
        memcpy(&mut v28,&mut v30,0x530);
        v4 = *((a1 as i64 + 0xf1) as *mut u8);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v31,0x107803aa9,0x15);
        v76 = CONCAT43(v147,v31._1_3_);
        v77 = CONCAT17(v149,v148);
        v67 = CONCAT31(v67._1_3_,5);
        v71 = 0x18;
        v73 = 0x107803a7e;
        v74 = 0x2b;
        v75 = v31 as u8;
        v79 = (CONCAT17(v152,CONCAT61(v151,v150)) >> 8) as [u8; 7];
        v78 = v150;
        v80 = 0;
        v82 = 0;
        v83 = 0xe;
        v84 = 0;
        v86 = 0x100;
        v87 = 0;
        v36 = 2;
        v69 = v24;
        v70 = v25;
        v85 = a5;
        v88 = v4 << 1;
        __RNvXsg_NtNtCsEUXNfmgVVH_2ui10components6toggleNtB5_8CheckboxNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v31,&mut v36,0x1095112a8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v42,&mut v31);
        memcpy(&mut v31,&mut v28,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs8hsSsqM5tuH_9delta_app(&mut v28,&mut v31);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v43,&mut v28);
        memcpy(v35,&mut v39,0x530);
      }
      /* kuna: unstructured goto to label_100ab6f90 */ panic!("kuna: unstructured goto to label_100ab6f90");
    }
  }
  else {
    memcpy(&mut v36,v35,0x530);
    v59 = a8[1];
    v55 = a8[2];
    if (v55 != -1 && (v51 = *((v55 + 8) as *mut i64), *((v55 + 8) as *mut i64) = v51 + 1, v51 < 0)) {
      (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))();
      return;
    }
    v60._0_16_ = *(&mut a8[3] as *mut [u8; 16]);
    v154 = SUB161(v60._0_16_,0xf);
    v153 = SUB167(v60._0_16_,8);
    v152 = SUB161(v60._0_16_,7);
    v151 = SUB166(v60._0_16_,1);
    v150 = SUB161(v60._0_16_,0);
    v2 = *(((a1 as i64 + 0x60) as *mut u64) as *mut u32);
    v3 = *((a1 as i64 + 100) as *mut u32);
    v61 = *((a1 as i64 + 0x60) as *mut u64);
    v89 = 1;
    v37 = 0x78038ec;
    v91 = 0;
    v90 = 0x19;
    v92 = v2;
    v93 = v3;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v28,_DisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8);
    v13._8_4_ = v193;
    v13._0_8_ = CONCAT44(v192,v28);
    v13._12_4_ = v194;
    v113 = SUB167(v13._0_16_,9);
    v112 = v193 as u8;
    v111 = (CONCAT44(v192,v28) >> 8) as [u8; 7];
    v110 = v28 as u8;
    v115 = (CONCAT44(v196,v195) >> 8) as [u8; 7];
    v114 = v195 as u8;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v28,_ExplicitDeepSeekthe_fileapi_z_aihas_moregrok_4_5grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8);
    v14._8_4_ = v193;
    v14._0_8_ = CONCAT44(v192,v28);
    v14._12_4_ = v194;
    v145 = SUB167(v14._0_16_,9);
    v144 = v193 as u8;
    v143 = (CONCAT44(v192,v28) >> 8) as [u8; 7];
    v142 = v28 as u8;
    v146 = CONCAT44(v196,v195);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x107803905,9);
    v197 = (CONCAT44(v166,v165) >> 8) as [u8; 7];
    v193 = (CONCAT44(v162,v30) >> 8) as u32;
    v192._3_1_ = v30 as u8;
    v196._0_3_ = ((v164 as u32) >> 8) as [u8; 3];
    v196 = CONCAT13(v165 as u8,v196 as [u8; 3]);
    v195 = (CONCAT44(v164,v163) >> 8) as u32;
    v194._3_1_ = v163 as u8;
    v194 = CONCAT13(v194._3_1_,((v162 as u32) >> 8) as [u8; 3]);
    v162 = ((v38 as [u8; 7]) >> 0x18) as u32;
    v30._1_3_ = v38 as [u8; 3];
    v30 = (v30._1_3_ as u32) << 8;
    v164 = ((v111 as [u8; 7]) >> 0x18) as u32;
    v163._1_3_ = v111 as [u8; 3];
    v163 = CONCAT31(v163._1_3_,v110);
    v166 = ((v113 as [u8; 7]) >> 0x18) as u32;
    v165 = CONCAT71(v113,v112) as u32;
    v168 = ((v115 as [u8; 7]) >> 0x30) as u8;
    v167 = CONCAT71(v115,v114) as [u8; 7];
    v169 = 1;
    v171 = v142;
    v170 = v39;
    v172 = v143;
    v173 = v145;
    v50 = v144;
    v174 = v146;
    v175 = 2;
    v15._4_4_ = v192;
    v15._0_4_ = v28;
    v15._8_4_ = v193;
    v15._12_4_ = v194;
    v23._4_4_ = v196;
    v23._0_4_ = v195;
    v23._8_7_ = v197;
    v177 = v194._3_1_;
    v176._0_15_ = SUB1615(v15._0_16_,0);
    v147 = ((v59 as u64) >> 0x20) as u32;
    v31 = v59 as u32;
    v149 = ((v55 as u64) >> 0x38) as u8;
    v148 = v55 as [u8; 7];
    v155 = v61;
    __RINvMse_NtCs4qR0SnkIB5l_17delta_settings_ui10componentsINtB6_16SettingsDropdownNtCse8sEpx4w0MC_14delta_settings24AnthropicPromptCacheModeE3newTReNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdEATB1f_NtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEj3_NCNCNvMs0_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB4g_15CustomModelForm6render00EB4i_(&mut v28,&mut v37,&mut v30,&mut v31);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x10780390e,0x24);
    v8._8_4_ = v163;
    v8._0_8_ = CONCAT44(v162,v30);
    v8._12_4_ = v164;
    v145 = SUB167(v8._0_16_,9);
    v144 = v163 as u8;
    v143 = (CONCAT44(v162,v30) >> 8) as [u8; 7];
    v142 = v30 as u8;
    v146 = CONCAT44(v166,v165);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x107803932,0x80);
    v9._8_4_ = v163;
    v9._0_8_ = CONCAT44(v162,v30);
    v9._12_4_ = v164;
    v151 = SUB166(v9._0_16_,10);
    v150 = ((v163 as u32) >> 8) as u8;
    v149 = v163 as u8;
    v148 = (CONCAT44(v162,v30) >> 8) as [u8; 7];
    v147 = CONCAT13(v30 as u8,v147 as [u8; 3]);
    v153 = (CONCAT44(v166,v165) >> 8) as [u8; 7];
    v152 = v165 as u8;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v38,0x1078039b2,0x7d);
    v167 = (CONCAT17(v114,v113) >> 8) as [u8; 7];
    v166._3_1_ = v113 as u8;
    v164._0_3_ = (CONCAT17(v110,v38) >> 0x28) as [u8; 3];
    v163 = ((v38 as [u8; 7]) >> 8) as u32;
    v162._3_1_ = v38 as u8;
    v166._0_3_ = (CONCAT17(v112,v111) >> 0x28) as [u8; 3];
    v165 = ((v111 as [u8; 7]) >> 8) as u32;
    v164._3_1_ = v111 as u8;
    v89 = (CONCAT17(v142,v39) >> 0x20) as u32;
    v37 = v39 as i32;
    v90 = v143 as u32;
    v93._0_3_ = ((v145 as [u8; 7]) >> 0x20) as [u8; 3];
    v92 = v145 as u32;
    v91._0_3_ = ((v143 as [u8; 7]) >> 0x20) as [u8; 3];
    v91 = CONCAT13(v144,v91 as [u8; 3]);
    v94 = ((v146 as u64) >> 8) as [u8; 7];
    v93._3_1_ = v146 as u8;
    v137 = CONCAT44(v147,v31);
    v138 = v148;
    v141 = CONCAT71(v153,v152);
    v140 = (CONCAT62(v151,CONCAT11(v150,v149)) >> 8) as [u8; 7];
    v139 = v149;
    v135 = CONCAT34(v166 as [u8; 3],v165);
    v136 = CONCAT71(v167,v166._3_1_);
    v132 = CONCAT44(v162,v30);
    v10._8_4_ = v163;
    v10._0_8_ = v132;
    v10._12_4_ = v164;
    v134 = v164._3_1_;
    v133 = SUB167(v10._0_16_,8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut u8;
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x60); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v53 = 0;
    *(&mut v53[1] as *mut u64) = CONCAT44(v89,v37);
    *(&mut v53[9] as *mut u64) = CONCAT44(v91,v90);
    *(&mut v53[0x10] as *mut u64) = CONCAT35(v93 as [u8; 3],CONCAT41(v92,v91._3_1_));
    *(&mut v53[0x18] as *mut u64) = CONCAT71(v94,v93._3_1_);
    v53[0x20] = 1;
    *(&mut v53[0x21] as *mut u64) = v137;
    *(&mut v53[0x29] as *mut u64) = CONCAT17(v139,v138);
    *(&mut v53[0x30] as *mut u64) = CONCAT71(v140,v139);
    *(&mut v53[0x38] as *mut u64) = v141;
    v53[0x40] = 2;
    *(&mut v53[0x41] as *mut u64) = v132;
    *(&mut v53[0x49] as *mut u64) = CONCAT17(v134,v133);
    v7._1_7_ = v135;
    v7[0] = v134;
    v7._8_8_ = v136;
    *(&mut v53[0x50] as *mut [u8; 16]) = v7._0_16_;
    if v202 != 0 {
      v58 = &mut v201[0x10] as *mut u64;
      v55 = v202;
      loop {
        if 0x19 <= *(&mut v58[-1] as *mut u8) {
          v51 = *(*v58 as *mut i64);
          *(*v58 as *mut i64) = v51 + -1;
          LORelease();
          if v51 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v58);
          }
        }
        v58 = &mut v58[4];
        v55 -= 1;
        if !(v55 != 0) {
          break;
        }
      }
    }
    if v200 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v201,v200 << 5,8);
    }
    v200 = 3;
    v202 = 3;
    v126 = v211;
    v127 = v212;
    v44 = v213;
    v128 = v214;
    v129 = v215;
    v130 = v216;
    v118 = v203;
    v119 = v204;
    v120 = v205;
    v121 = v206;
    v122 = v207;
    v123 = v208;
    v124 = v209;
    v125 = v210;
    v110 = ((v192 as u32) >> 0x18) as u8;
    v38 = CONCAT44(v192,v28) as [u8; 7];
    v112 = ((v194 as u32) >> 0x18) as u8;
    v111 = CONCAT44(v194,v193) as [u8; 7];
    v114 = ((v196 as u32) >> 0x18) as u8;
    v113 = CONCAT44(v196,v195) as [u8; 7];
    v116 = v198;
    v115 = v197;
    v22._8_8_ = 3;
    v22._0_8_ = v199;
    v117._8_8_ = 3;
    v117._0_8_ = v53 as u64;
    v131._2_6_ = ((v217 as u64) >> 0x10) as [u8; 6];
    v131._0_1_ = v217 as u8;
    v131._0_2_ = CONCAT11(*((a1 as i64 + 0xf2) as *mut u8),v131 as u8);
    v201 = v53;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v28,0x107803a2f,0xe);
    if (v127 as u8 != 0xff && (0x19 <= (v127 as u8))) {
      v55 = *v44;
      *v44 = v55 + -1;
      LORelease();
      if v55 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v44);
      }
    }
    v106 = CONCAT44(v192,v28);
    v44 = CONCAT44(v194,v193) as *mut i64;
    v128 = CONCAT44(v196,v195);
    v5._8_8_ = v125;
    v5._0_8_ = v124;
    v101 = v120;
    v102 = v121;
    v103 = v122;
    v104 = v123;
    v93 = (CONCAT17(v114,v113) >> 0x20) as u32;
    v92 = v113 as u32;
    v95 = v116;
    v94 = v115;
    v100 = v119;
    v97 = v117._0_8_;
    v98 = v117._8_8_;
    v6._8_8_ = v128;
    v6._0_8_ = v44 as u64;
    v105 = v126;
    v107 = v129;
    v108 = v130;
    v99 = 0x430c000000000001;
    v96._0_16_ = v22._0_16_;
    v91 = ((dat_106fe71f8 as u64) >> 0x20) as u32;
    v90 = dat_106fe71f8 as u32;
    v89 = ((dat_106fe71f0 as u64) >> 0x20) as u32;
    v37 = dat_106fe71f0 as i32;
    v109._1_7_ = ((v131 as u64) >> 8) as [u8; 7];
    v109 = CONCAT71(v109._1_7_,a5);
    v127 = v106;
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v30,0x109542d88);
    *((v181 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    *((v181 + 0x27c) as *mut u8) = 6;
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v28);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v34,0x107803a2f,0xe);
    v235 = 0;
    v224 = CONCAT44(v224._4_4_,2);
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v31,&mut v28,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v32,&mut v31);
    memcpy(&mut v31,&mut v30,0x530);
    __RNvXsq_NtCs4qR0SnkIB5l_17delta_settings_ui10componentsINtB5_16SettingsDropdownNtCse8sEpx4w0MC_14delta_settings24AnthropicPromptCacheModeENtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_elementCs8hsSsqM5tuH_9delta_app(&mut v39,&mut v37);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v33,&mut v39);
    memcpy(&mut v39,&mut v31,0x530);
    v56 = *v57;
    *v57 = v56 + 1;
    if 0xffffffffffffffff <= v56 {
      (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))();
      return;
    }
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v45,&mut v39);
    v31 = CONCAT31(v31._1_3_,5);
    v150 = 0x18;
    v149 = ((v2 as u32) >> 0x18) as u8;
    v148 = CONCAT44(v2,v3) as [u8; 7];
    v154 = 0;
    v153 = 0x107803a3d;
    v155 = 0x1f;
    v156 = v57;
    __RNvXsc_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB5_13ScrollOnFocusNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v39,&mut v31);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v46,&mut v39);
    memcpy(v35,&mut v36,0x530);
// label_100ab6f90:
    if a3 <= 1 {
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,v35); // return-dupe
      return;
    }
    memcpy(&mut v39,v35,0x530);
    v2 = *((a1 as i64 + 0x60) as *mut u32);
    v3 = *((a1 as i64 + 100) as *mut u32);
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v28,0x109536c60);
    v230 = 5;
    v232 = 0x18;
    v34 = 0x107803ae0;
    v233 = 0x1c;
    v250 = 5;
    v251 = 0xff;
    v247 = 0;
    v248 = 0;
    v227 = 0xffffffff;
    v228 = 0xffffffff;
    v222 = 0;
    v249 = 0x1010101;
    v234 = 0xff;
    v236 = 0xff;
    v237 = 0xff;
    v238 = 0xff;
    v239 = 0;
    v240 = 0;
    v252 = dat_106fee0c0;
    v241 = 0;
    v242 = 0;
    v224 = 0;
    v225 = 8;
    v226 = 0;
    v243._0_16_ = ZEXT816(0);
    v246 = 0;
    v229 = 2;
    v231 = a2;
    v244._0_16_ = v243._0_16_;
    v245._0_16_ = v243._0_16_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v47,0x107803afc,0xc);
    v259 = 0xffffffff;
    v257 = 0xffffffff;
    v258 = 0xff;
    v260 = 0xffffffff;
    v253 = 0xffffffffffffffff;
    v254 = 0xffffffffffffffff;
    v256 = 0xffffffff;
    v261 = 1;
    v255 = 0;
    v262 = 0;
    v222 = dat_106fe71f0;
    v223 = dat_106fe71f8;
    v252 = CONCAT71(v252._1_7_,a5);
    memcpy(&mut v30,&mut v28,0x868);
    __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v36,0x113);
    v80 = CONCAT44(v80._4_4_,0x3f400000);
    v73 = CONCAT44(v73._4_4_,0xe);
    if v182 != -1 {
      if (v182 != 0 && (v182 == 1)) {
        v55 = *v48;
        *v48 = v55 + -1;
        LORelease();
        if v55 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs82bWklYMk3w_3std4path4PathE9drop_slowCs4Xl2xw3ZkfK_11zeta_prompt(&mut v48);
        }
      }
      else if 0x19 <= (v48 as u8) {
        v55 = *v49;
        *v49 = v55 + -1;
        LORelease();
        if v55 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v49);
        }
      }
    }
    v186 = CONCAT71(v76,v75);
    v184 = v73;
    v185 = v74;
    v187 = v77;
    v188 = CONCAT71(v79,v78);
    v189 = v80;
    v190 = v81;
    v191 = v82;
    v182 = CONCAT44(v66,v36);
    v48 = CONCAT44(v68,v67) as *mut i64;
    v49 = CONCAT44(v70,v69) as *mut i64;
    v183 = CONCAT71(v72,v71);
    memcpy(&mut v31,&mut v30,0x868);
    v161 = 2;
    v160 = 2;
    v157 = 0x3f80000000000002;
    v59 = a8[1];
    v55 = a8[2];
    if (v55 != -1 && (v51 = *((v55 + 8) as *mut i64), *((v55 + 8) as *mut i64) = v51 + 1, v51 < 0)) {
      (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))();
      return;
    }
    v60._0_16_ = *(&mut a8[3] as *mut [u8; 16]);
    v116 = SUB161(v60._0_16_,0xf);
    v115 = SUB167(v60._0_16_,8);
    v114 = SUB161(v60._0_16_,7);
    v113 = SUB167(v60._0_16_,0);
    v110 = ((v59 as u64) >> 0x38) as u8;
    v38 = v59 as [u8; 7];
    v112 = ((v55 as u64) >> 0x38) as u8;
    v111 = v55 as [u8; 7];
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v30,&mut v38);
    if v30 != 0 {
      v90 = v163;
      v89 = v162;
      v91 = v164;
      v95 = v168;
      v94 = v167;
      v93 = v166;
      v92 = v165;
      v37 = v30;
      if v55 != -1 {
        v51 = *((v55 + 8) as *mut i64);
        *((v55 + 8) as *mut i64) = v51 + -1;
        LORelease();
        if v51 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v30,&mut v37);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v37);
      v55 = CONCAT44(v91,v90);
      if v55 != -1 {
        v51 = *((v55 + 8) as *mut i64);
        *((v55 + 8) as *mut i64) = v51 + -1;
        LORelease();
        if v51 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v54 != core::ptr::null_mut__ {
        v11._4_4_ = v162;
        v11._0_4_ = v30;
        v11._8_4_ = v163;
        v11._12_4_ = v164;
        v12._4_4_ = v166;
        v12._0_4_ = v165;
        v12._8_7_ = v167;
        v12[0xf] = v168;
        *v54 = v11._0_16_;
        v54[1] = v12._0_16_;
        *(v54[2] as *mut u64) = a2;
        if v158 != core::ptr::null_mut__ {
          if *v159 as *mut *const () != core::ptr::null_mut__ {
            (*(*v159 as *mut *const ()))(v158);
          }
          if v159[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v158,v159[1],v159[2]);
          }
        }
        v158 = v54;
        v159 = 0x109542db8 as *mut u64;
        v56 = *v57;
        *v57 = v56 + 1;
        if v56 != 0xffffffffffffffff {
          __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v50,&mut v31,0x10953dbb0);
          v30 = CONCAT31(v30._1_3_,5);
          v165 = CONCAT31(v165._1_3_,0x18);
          v168 = 0;
          v167 = 0x107803abe;
          v170 = 0;
          v169 = 0x22;
          v172 = ((v57 as u64) >> 8) as [u8; 7];
          v171 = SUB81(v57,0);
          v163 = v3;
          v164 = v2;
          __RNvXsc_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB5_13ScrollOnFocusNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v38,&mut v30);
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v43,&mut v38);
          memcpy(v35,&mut v39,0x530);
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,v35);
          return;
        }
        (*(SoftwareBreakpoint(1,0x100ab7a40) as *mut *const ()))();
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
    }
  }
// label_100ab7a4c:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x60);
}
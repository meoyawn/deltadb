// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1026085e4
// Symbol: __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView32render_bottom_bar_context_window
// Demangled: <thread_view::ThreadView>::render_bottom_bar_context_window

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView32render_bottom_bar_context_window(mut a0: u64, mut a1: i64, mut a2: *mut u64, mut a3: *mut (), mut a4: u64) // return-dupe x2
{
  let mut v1: u64; // x10 | x27 | x9
  let mut v2: u64; // x28
  let mut v3: u32; // stack - 0x71a4 | w9
  let mut v4: u32; // stack - 0x71a8 | w8
  let mut v5: [u8; 16]; // q0 | stack - 0x5c60 | stack - 0x5c68 | stack - 0x6350
  let mut v6: [u8; 16]; // q1 | stack - 0x5c50 | stack - 0x5c58 | stack - 0x6340
  let mut v7: [u8; 16]; // q2 | stack - 0x5c40 | stack - 0x5c48 | stack - 0x6330
  let mut v8: [u8; 16]; // q3 | stack - 0x5c0c | stack - 0x5c18 | stack - 0x6300
  let mut v9: [u8; 16]; // q0 | stack - 0x3258 | stack - 0x3260 | stack - 0x4a90
  let mut v10: [u8; 16]; // q0 | stack - 0x3258 | stack - 0x3260 | stack - 0x43a8
  let mut v11: [u8; 16]; // q1 | stack - 0x3248 | stack - 0x3250 | stack - 0x4a80
  let mut v12: [u8; 16]; // q2 | stack - 0x3238 | stack - 0x3240 | stack - 0x4a70
  let mut v13: [u8; 16]; // q3 | stack - 0x3204 | stack - 0x3208 | stack - 0x3210 | stack - 0x4a40
  let mut v14: [[u8; 16]; 2]; // q1 | stack - 0x1100 | stack - 0x697 | stack - 0x698
  let mut v15: i32; // w0 | w27
  let mut v16: u64; // d0 | ram 0x10776b620 | stack - 0x3350 | stack - 0x3890 | stack - 0x71e0 | x24
  let mut v17: *mut u64; // stack - 0x3268 | stack - 0x3888 | x25 | x27
  let mut v18: [u8; 304]; // stack - 0x71a0
  let mut v19: i64; // stack - 0x1650 | stack - 0x38a0 | stack - 0x71c8 | x19 | x21 | x8
  let mut v20: [u8; 1584]; // stack - 0x6990
  let mut v21: i64; // stack - 0x6c70 | x8
  let mut v22: [u8; 295]; // stack - 0x6c68
  let mut v23: [*mut i64; 121]; // stack - 0x3738 | x8
  let mut v24: [u8; 296]; // stack - 0x6ac8
  let mut v25: [*mut i64; 2]; // stack - 0x3768 | x8
  let mut v26: [*mut i64; 2]; // stack - 0x3758 | x8
  let mut v27: [*mut i64; 2]; // stack - 0x3748 | x8
  let mut v28: *mut i64; // stack - 0x6af8 | stack - 0x6b18 | x8
  let mut v29: u64; // stack - 0x1648 | stack - 0x3898 | stack - 0x7220 | x11 | x9
  let mut v30: i64; // stack - 0x6a0 | stack - 0x6b41 | x8
  let mut v31: [u8; 16]; // q0 | stack - 0xd8 | stack - 0xe0 | x10 | x11
  let mut v32: [u32; 2]; // stack - 0x1638
  let mut v33: i64; // stack - 0x1650 | stack - 0x71c8 | x8
  let mut v34: u64; // q1 | stack - 0x10d8 | stack - 0x670
  let mut v35: [u8; 1328]; // stack - 0x62a8
  let mut v36: [i64; 127]; // stack - 0x5bc0
  let mut v37: [u8; 1344]; // stack - 0x5690
  let mut v38: [u8; 24]; // stack - 0x50f0
  let mut v39: u64; // stack - 0x5c58
  let mut v40: [u8; 1016]; // stack - 0x1630
  let mut v41: [u8; 24]; // stack - 0x100
  let mut v42: u64; // d1 | stack - 0x3250
  let mut v43: [u64; 198]; // stack - 0x50d0
  let mut v44: [u8; 1016]; // stack - 0xbd0
  let mut v45: [u64; 198]; // stack - 0x49e8
  let mut v46: [u8; 1016]; // stack - 0x3dd0
  let mut v47: [u8; 1328]; // stack - 0x4300
  let mut v48: [u8; 1016]; // stack - 0x25e0
  let mut v49: [u64; 127]; // stack - 0x1b80
  let mut v50: [u8; 1328]; // stack - 0x2b10
  let mut v51: [u8; 1328]; // stack - 0x3040
  let mut v52: [u8; 1016]; // stack - 0x20b0
  let mut v53: *mut i64; // stack - 0x6ae8 | stack - 0x6b08 | x10 | x8
  let mut v54: bool; // tmpzr | w25 | zr
  let mut v55: i64; // tmp_ldxn | x8
  let mut v56: i64; // tmp_ldxn | x21 | x8
  let mut v57: u32; // w0 | w21
  let mut v58: i32; // w0 | w27
  let mut v59: u64; // x0
  let mut v60: *mut u32; // stack - 0x6360 | x0 | x27
  let mut v61: i64; // stack - 0x3270 | stack - 0x38a0 | stack - 0x5c78 | tmp_ldxn | x0 | x1 | x11 | x19 | x25 | x28 | x8 | x9
  let mut v62: *mut i64; // x1
  let mut v63: *mut (); // stack - 0x71c0 | x19 | x2
  let mut v64: u8; // w26
  let mut v65: u32; // s0 | stack - 0x31c0 | stack - 0x5bc8
  let mut v66: u64; // d8 | q0 | ram 0x10776b628 | stack - 0x3348 | stack - 0x71d8 | stack - 0xe0 | x11
  let mut v67: [u8; 16]; // x1:x0
  let mut v68: *mut u64; // stack - 0x7228 | x0 | x8
  let mut v69: u64; // stack - 0x1648 | stack - 0x7220 | x11 | x9
  let mut v70: u64; // stack - 0x1640 | stack - 0x7218 | x8
  let mut v71: u64; // stack - 0x7210 | x0 | x11
  let mut v72: u64; // stack - 0x7208 | x0 | x1 | x8
  let mut v73: u8; // stack - 0x71fc
  let mut v74: *mut u64; // stack - 0x3788 | stack - 0x71f8 | x10 | x19 | x9
  let mut v75: i64; // stack - 0x1650 | stack - 0x71c8 | x21 | x8
  let mut v76: u64; // stack - 0x7070
  let mut v77: i64; // stack - 0x6da8 | x8
  let mut v78: i64; // stack - 0x6b41 | x8
  let mut v79: u8; // stack - 0x6b39 | w8
  let mut v80: *mut i64; // stack - 0x6b18 | x8
  let mut v81: u64; // stack - 0x6b10 | x9
  let mut v82: *mut i64; // stack - 0x6b08 | x10
  let mut v83: u64; // stack - 0x6b00 | x11
  let mut v84: u64; // stack - 0x6af0 | stack - 0x6b10 | x9
  let mut v85: u64; // stack - 0x6ae0 | stack - 0x6b00 | x11
  let mut v86: i64; // stack - 0x69a0 | stack - 0x6a0 | stack - 0x6ad8 | x8
  let mut v87: u8; // stack - 0x698 | stack - 0x6998 | stack - 0x6ad0 | w8
  let mut v88: i64; // stack - 0x69a0 | stack - 0x6ad8 | x8 | x9
  let mut v89: u8; // stack - 0x6998 | stack - 0x6ad0 | w8
  let mut v90: *mut u32; // stack - 0x6360 | x0 | x27
  let mut v91: u64; // stack - 0x6358
  let mut v92: u64; // d0 | stack - 0x5c38 | stack - 0x6320
  let mut v93: u64; // q0 | stack - 0x5c30 | stack - 0x6318
  let mut v94: u64; // d0 | stack - 0x5c28 | stack - 0x6310
  let mut v95: u64; // q0 | stack - 0x6308
  let mut v96: u64; // d1 | stack - 0x5c08 | stack - 0x62f0
  let mut v97: u64; // q1 | stack - 0x5c00 | stack - 0x62e8
  let mut v98: u64; // d0 | stack - 0x62e0
  let mut v99: u64; // q0 | stack - 0x5bf0 | stack - 0x62d8
  let mut v100: u64; // d0 | stack - 0x5be8 | stack - 0x62d0
  let mut v101: u64; // q0 | stack - 0x62c8
  let mut v102: u64; // d2 | stack - 0x5bd8 | stack - 0x62c0
  let mut v103: u64; // q2 | stack - 0x62b8
  let mut v104: u64; // stack - 0x62b0 | x8
  let mut v105: u64; // stack - 0x5d78
  let mut v106: u64; // stack - 0x5d68
  let mut v107: u64; // stack - 0x5d60
  let mut v108: u64; // d0 | ram 0x10776b620 | stack - 0x3350 | stack - 0x5d58 | stack - 0x71e0
  let mut v109: u64; // q0 | ram 0x10776b628 | stack - 0x3348 | stack - 0x5d50 | stack - 0x71d8
  let mut v110: u64; // stack - 0x5d48
  let mut v111: u8; // stack - 0x5d28
  let mut v112: u8; // stack - 0x5d20
  let mut v113: u8; // stack - 0x5d18
  let mut v114: *mut u8; // stack - 0x5d10
  let mut v115: u64; // stack - 0x5d08
  let mut v116: u8; // stack - 0x5cf8
  let mut v117: u8; // stack - 0x5ce0
  let mut v118: u8; // stack - 0x5cc8
  let mut v119: u8; // stack - 0x5cb0
  let mut v120: u64; // stack - 0x5c98
  let mut v121: u64; // stack - 0x5c88
  let mut v122: i64; // stack - 0x5c78 | x28
  let mut v123: *mut u64; // stack - 0x5c70 | x24
  let mut v124: u64; // stack - 0x5c68
  let mut v125: u64; // stack - 0x5c60
  let mut v126: u64; // stack - 0x5c50
  let mut v127: u64; // stack - 0x5c48
  let mut v128: u64; // stack - 0x5c40
  let mut v129: u64; // d0 | stack - 0x5c38 | stack - 0x6320
  let mut v130: u64; // q0 | stack - 0x5c30 | stack - 0x6318
  let mut v131: u64; // d0 | stack - 0x5c28 | stack - 0x6310
  let mut v132: u32; // stack - 0x5c20
  let mut v133: u32; // stack - 0x5c1c
  let mut v134: [u8; 12]; // stack - 0x5c18
  let mut v135: u32; // stack - 0x5c0c
  let mut v136: u64; // d1 | stack - 0x5c08 | stack - 0x62f0
  let mut v137: u64; // q1 | stack - 0x5c00 | stack - 0x62e8
  let mut v138: u32; // stack - 0x5bf8
  let mut v139: u32; // stack - 0x5bf4
  let mut v140: u64; // q0 | stack - 0x5bf0 | stack - 0x62d8
  let mut v141: u64; // d0 | stack - 0x5be8 | stack - 0x62d0
  let mut v142: u16; // stack - 0x5be0
  let mut v143: [u8; 6]; // stack - 0x5bde
  let mut v144: u64; // d2 | stack - 0x5bd8 | stack - 0x62c0
  let mut v145: u32; // stack - 0x5bd0
  let mut v146: u8; // stack - 0x5bcc
  let mut v147: u8; // stack - 0x5bc9 | stack - 0x5bcb
  let mut v148: u8; // stack - 0x5bca
  let mut v149: u8; // stack - 0x5bc9 | stack - 0x5bcb
  let mut v150: u32; // s0 | stack - 0x31c0 | stack - 0x5bc8
  let mut v151: u32; // stack - 0x5bc4
  let mut v152: i64; // stack - 0x57c8 | x8
  let mut v153: u32; // stack - 0x5150
  let mut v154: u8; // stack - 0x50d8
  let mut v155: *mut u32; // stack - 0x4aa0 | x0 | x27
  let mut v156: u64; // stack - 0x4a98
  let mut v157: u64; // d0 | stack - 0x3230 | stack - 0x4a60
  let mut v158: u64; // q0 | stack - 0x3228 | stack - 0x4a58
  let mut v159: u64; // d0 | stack - 0x3220 | stack - 0x4a50
  let mut v160: u64; // q0 | stack - 0x4a48
  let mut v161: u64; // d1 | stack - 0x3200 | stack - 0x4a30
  let mut v162: u64; // q1 | stack - 0x31f8 | stack - 0x4a28
  let mut v163: u64; // d0 | stack - 0x4a20
  let mut v164: u64; // q0 | stack - 0x31e8 | stack - 0x4a18
  let mut v165: u64; // d0 | stack - 0x31e0 | stack - 0x4a10
  let mut v166: u64; // q0 | stack - 0x4a08
  let mut v167: u64; // d2 | stack - 0x31d0 | stack - 0x4a00
  let mut v168: u64; // q2 | stack - 0x49f8
  let mut v169: u64; // stack - 0x49f0 | x8
  let mut v170: *mut u32; // stack - 0x43b8 | x0 | x27
  let mut v171: u64; // stack - 0x43b0
  let mut v172: u64; // d1 | stack - 0x3250 | stack - 0x4398
  let mut v173: u64; // q1 | stack - 0x3248 | stack - 0x4390
  let mut v174: u64; // d2 | stack - 0x3240 | stack - 0x4388
  let mut v175: u64; // q2 | stack - 0x3238 | stack - 0x4380
  let mut v176: u64; // d0 | stack - 0x3230 | stack - 0x4378
  let mut v177: u64; // q0 | stack - 0x3228 | stack - 0x4370
  let mut v178: u64; // d0 | stack - 0x3220 | stack - 0x4368
  let mut v179: u64; // q0 | stack - 0x4360
  let mut v180: u64; // d3 | stack - 0x3210 | stack - 0x4358
  let mut v181: u64; // q3 | stack - 0x4350
  let mut v182: u64; // d1 | stack - 0x3200 | stack - 0x4348
  let mut v183: u64; // q1 | stack - 0x31f8 | stack - 0x4340
  let mut v184: u64; // d0 | stack - 0x4338
  let mut v185: u64; // q0 | stack - 0x31e8 | stack - 0x4330
  let mut v186: u64; // d0 | stack - 0x31e0 | stack - 0x4328
  let mut v187: u64; // q0 | stack - 0x4320
  let mut v188: u64; // d2 | stack - 0x31d0 | stack - 0x4318
  let mut v189: u64; // q2 | stack - 0x4310
  let mut v190: u64; // stack - 0x4308 | x8
  let mut v191: i64; // stack - 0x39d8 | x8
  let mut v192: u64; // stack - 0x1640 | stack - 0x3890 | stack - 0x7218 | x24 | x8
  let mut v193: *mut u64; // stack - 0x3888 | stack - 0x7228 | x0 | x27 | x8
  let mut v194: u64; // stack - 0x3880
  let mut v195: u64; // stack - 0x3878 | stack - 0x7210 | x0 | x11
  let mut v196: u64; // stack - 0x3870 | stack - 0x7208 | x0 | x1 | x8
  let mut v197: *mut u64; // stack - 0x3788 | stack - 0x3868 | stack - 0x71f8 | x10 | x19 | x9
  let mut v198: u8; // stack - 0x3860 | stack - 0x71fc
  let mut v199: u16; // stack - 0x385f
  let mut v200: *mut u64; // stack - 0x3788 | x19
  let mut v201: u8; // stack - 0x3776 | w19
  let mut v202: u8; // stack - 0x3773 | w24
  let mut v203: u8; // stack - 0x3772 | w27
  let mut v204: i64; // stack - 0x3771 | stack - 0x69a0 | x9
  let mut v205: u8; // stack - 0x3769 | stack - 0x6998 | w8
  let mut v206: u64; // stack - 0x3370
  let mut v207: u64; // stack - 0x3360
  let mut v208: u64; // stack - 0x3358
  let mut v209: [u8; 16]; // d0 | q0 | q1 | ram 0x10776b620 | ram 0x10776b628 | stack - 0x3348 | stack - 0x3350 | stack - 0x71d8 | stack - 0x71e0
  let mut v210: u64; // stack - 0x3340
  let mut v211: u8; // stack - 0x3320
  let mut v212: u8; // stack - 0x3318
  let mut v213: u8; // stack - 0x3310
  let mut v214: u64; // stack - 0x3308
  let mut v215: u64; // stack - 0x3300
  let mut v216: u8; // stack - 0x32f0
  let mut v217: u8; // stack - 0x32d8
  let mut v218: u8; // stack - 0x32c0
  let mut v219: u8; // stack - 0x32a8
  let mut v220: u64; // stack - 0x3290
  let mut v221: u64; // stack - 0x3280
  let mut v222: i64; // stack - 0x3270 | x28
  let mut v223: *mut u64; // stack - 0x3268 | x25
  let mut v224: u64; // stack - 0x3260
  let mut v225: u64; // stack - 0x3258
  let mut v226: u64; // q1 | stack - 0x3248
  let mut v227: u64; // d2 | stack - 0x3240
  let mut v228: u64; // q2 | stack - 0x3238
  let mut v229: u64; // d0 | stack - 0x3230
  let mut v230: u64; // q0 | stack - 0x3228
  let mut v231: u64; // d0 | stack - 0x3220
  let mut v232: u32; // stack - 0x3218
  let mut v233: u32; // stack - 0x3214
  let mut v234: u64; // d3 | stack - 0x3210
  let mut v235: u32; // stack - 0x3208
  let mut v236: u32; // stack - 0x3204
  let mut v237: u64; // d1 | stack - 0x3200
  let mut v238: u64; // q1 | stack - 0x31f8
  let mut v239: u32; // stack - 0x31f0
  let mut v240: u32; // stack - 0x31ec
  let mut v241: u64; // q0 | stack - 0x31e8
  let mut v242: u64; // d0 | stack - 0x31e0
  let mut v243: u8; // stack - 0x31d8
  let mut v244: [u8; 7]; // stack - 0x31d7
  let mut v245: u64; // d2 | stack - 0x31d0
  let mut v246: u32; // stack - 0x31c8
  let mut v247: u8; // stack - 0x31c4 | tmpzr | w8 | zr
  let mut v248: u8; // stack - 0x31c3 | w0
  let mut v249: u8; // stack - 0x31c2
  let mut v250: u8; // stack - 0x31c1 | stack - 0x31c3 | w0
  let mut v251: u32; // s0 | stack - 0x31c0 | stack - 0x5bc8
  let mut v252: u32; // stack - 0x31bc
  let mut v253: i64; // stack - 0x21e8 | x8
  let mut v254: i64; // stack - 0x1cb8 | x8
  let mut v255: i64; // stack - 0x1788 | x8
  let mut v256: u64; // stack - 0x1648 | stack - 0x7220 | x9
  let mut v257: u64; // stack - 0x1640 | stack - 0x7218 | x8
  let mut v258: i64; // stack - 0x1238 | x8
  let mut v259: u64; // d1 | stack - 0x10e0 | stack - 0x678
  let mut v260: [u8; 16]; // q2 | stack - 0x10d0 | stack - 0x668
  let mut v261: u64; // q1 | stack - 0x10b8 | stack - 0x650
  let mut v262: i64; // stack - 0x7d8 | x8
  let mut v263: u8; // stack - 0x698 | stack - 0x6b39 | w8
  let mut v264: [u8; 15]; // stack - 0x697
  let mut v265: u32; // stack - 0x680
  let mut v266: u64; // d1 | stack - 0x678
  let mut v267: u64; // q1 | stack - 0x670
  let mut v268: [u8; 16]; // q2 | stack - 0x668
  let mut v269: u32; // stack - 0x658
  let mut v270: u64; // q1 | stack - 0x650
  let mut v271: u32; // stack - 0x160
  let mut v272: u8; // stack - 0xe8
  let mut v273: i64; // stack - 0xd0 | stack - 0xe0 | x11 | x8
  let mut v274: i64; // stack - 0xc8 | x8
  let mut v275: *mut u32; // stack - 0xc0 | x8
  let mut v276: u64; // stack - 0xb8 | x22 | x3
  let mut v277: u32; // stack - 0x98
  
  v76 = 0;
  if *((a1 + 0x2300) as *mut i64) != 0 { // branch-flip
    v61 = *((a1 + 0x2300) as *mut i64) + (*((*((a1 + 0x2308) as *mut *mut ()) as i64 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10;
    v63 = *((a1 + 0x2308) as *mut *mut ());
  }
  else {
    v61 = 0;
    v63 = a3;
  }
  v57 = __RNvNtCs8IpwkmZUuEM_11thread_view7harness29selected_harness_capabilities(a1 + 0x290,v61,v63,a4);
  if v57 & 0xff == 2 || v57 & 0x10000 == 0 {
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v18,0x109636d88);
    *((v77 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    *((v77 + 0x27c) as *mut u8) = 1;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,a1 + 0x2080);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view14model_selector13ModelSelectorENtNtB7_7element11IntoElement16into_any_elementB16_(v20,&mut v19);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v18,v20);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(a0,v18);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtNtNtCsEUXNfmgVVH_2ui10components6button11icon_button10IconButtonEECs8IpwkmZUuEM_11thread_view(a3);
    /* kuna: unstructured goto to label_1026098d8 */ panic!("kuna: unstructured goto to label_1026098d8");
  }
  __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView25selected_model_resolution(&mut v21,a1,a4);
  if v21 != 2 { // branch-flip
    v61 = *v80;
    *v80 = v61 + 1;
    if (v61 < 0 || (v61 = *v82, *v82 = v61 + 1, v61 < 0)) {
      (*(SoftwareBreakpoint(1,0x102609940) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v28 = v80;
    v84 = v81;
    v53 = v82;
    v85 = v83;
    memcpy(&mut v19,&mut v21,0x178);
    v61 = v19;
    memcpy(v20,v22,0x125);
    v30 = v78;
    v263 = v79;
    v56 = *v25[0];
    *v25[0] = v56 + -1;
    LORelease();
    if v56 != 1 { // branch-flip
      v56 = *v26[0];
      *v26[0] = v56 + -1;
      LORelease();
      if v56 != 1 {
        /* kuna: unstructured goto to label_1026087d8 */ panic!("kuna: unstructured goto to label_1026087d8");
      }
// label_102608860:
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v26);
      v56 = *v27[0];
      *v27[0] = v56 + -1;
      LORelease();
      if v56 == 1 {
        /* kuna: unstructured goto to label_102608884 */ panic!("kuna: unstructured goto to label_102608884");
      }
// label_1026087f0:
      v56 = *v23[0];
      *v23[0] = v56 + -1;
      LORelease();
    }
    else {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v25);
      v56 = *v26[0];
      *v26[0] = v56 + -1;
      LORelease();
      if v56 == 1 {
        /* kuna: unstructured goto to label_102608860 */ panic!("kuna: unstructured goto to label_102608860");
      }
// label_1026087d8:
      v56 = *v27[0];
      *v27[0] = v56 + -1;
      LORelease();
      if v56 != 1 {
        /* kuna: unstructured goto to label_1026087f0 */ panic!("kuna: unstructured goto to label_1026087f0");
      }
// label_102608884:
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v27);
      v56 = *v23[0];
      *v23[0] = v56 + -1;
      LORelease();
    }
    if v56 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v23);
    }
    memcpy(v24,v20,0x125);
    v86 = v30;
    v87 = v263;
    if v61 == 2 {
      if v28 != core::ptr::null_mut__ {
        v64 = 0;
        /* kuna: unstructured goto to label_1026088bc */ panic!("kuna: unstructured goto to label_1026088bc");
      }
      v57 = 0;
      v64 = 0;
      /* kuna: unstructured goto to label_102608940 */ panic!("kuna: unstructured goto to label_102608940");
    }
    v64 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23soft_compaction_enabled(a1 + 0x290) | v202 | v203;
    if v28 != core::ptr::null_mut__ { // branch-flip
// label_1026088bc:
      v57 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23auto_compaction_enabled(a1 + 0x290) & 0xff;
      if v57 == 2 {
        v57 = (**((*((a1 + 0x2138) as *mut i64) + 0xe8) as *mut *mut *const ()))(*((a1 + 0x2130) as *mut i64) + (*((*((a1 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v28,a4);
      }
      v57 &= 1;
      memcpy(v20,v24,0x125);
      v88 = v86;
      v89 = v87;
      if v61 == 2 {
        /* kuna: unstructured goto to label_102608940 */ panic!("kuna: unstructured goto to label_102608940");
      }
      v54 = v28 == core::ptr::null_mut__;
    }
    else {
      memcpy(v20,v24,0x125);
      v57 = 0;
      v54 = 1;
    }
    v88 = v86;
    v89 = v87;
    memcpy(&mut v29,v20,0x125);
    v17 = v193;
    v16 = v192;
    v204 = v88;
    v205 = v89;
    v19 = v61;
    if v54 {
// label_102608a48:
      v72 = __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view13context_meter25default_compact_at_tokens(&mut v19);
      v71 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView26context_meter_token_counts(a1,a4);
      v61 = *((a1 + 0x2300) as *mut i64);
      if v61 == 0 {
        /* kuna: unstructured goto to label_102608a28 */ panic!("kuna: unstructured goto to label_102608a28");
      }
// label_102608a70:
      (**((*((a1 + 0x2308) as *mut i64) + 0x80) as *mut *mut *const ()))(&mut v30,v61 + (*((*((a1 + 0x2308) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a4);
      if v30 != 1 { // branch-flip
        v75 = 0;
        v69 = 8;
        v70 = 0;
        v66 = *a2;
        v61 = a2[1];
      }
      else {
        v259 = v266;
        v34 = v267;
        v260._0_16_ = v268._0_16_;
        v261 = v270;
        v14[0]._1_15_ = v264._0_15_;
        v14[0][0] = v263;
        v32[0] = 2;
        __RNvCs8IpwkmZUuEM_11thread_view27prompt_structure_components(v31,v14);
        v66 = v31._0_8_;
        v274 = v31._8_8_ + v273 * 0x28;
        v31._0_8_ = v31._8_8_;
        v273 = v66;
        v275 = v32;
        v276 = a4;
        __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowENCNvB2n_31prompt_structure_meter_segments0ENtNtNtCs5yj3heXl1W2_12delta_common11thread_view13context_meter19ContextMeterSegmentEB2n_(&mut v33,v31);
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringyENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v34);
        v66 = *a2;
        v61 = a2[1];
        v75 = v33;
        v69 = v256;
        v70 = v257;
      }
    }
    else {
      v67 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17compact_at_tokens(a1 + 0x290);
      v72 = SUB168(v67,8);
      v59 = 1;
      if SUB168(v67,0) != 1 {
        v67 = (**((*((a1 + 0x2138) as *mut i64) + 0xf8) as *mut *mut *const ()))(*((a1 + 0x2130) as *mut i64) + (*((*((a1 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v28,a4);
        v72 = SUB168(v67,8);
        v59 = SUB168(v67,0);
      }
      if v59 & 1 == 0 {
        /* kuna: unstructured goto to label_102608a48 */ panic!("kuna: unstructured goto to label_102608a48");
      }
      v71 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView26context_meter_token_counts(a1,a4);
      v61 = *((a1 + 0x2300) as *mut i64);
      if v61 != 0 {
        /* kuna: unstructured goto to label_102608a70 */ panic!("kuna: unstructured goto to label_102608a70");
      }
// label_102608a28:
      v70 = 0;
      v75 = 0;
      v69 = 8;
      v66 = *a2;
      v61 = a2[1];
    }
    if (v61 != -1 && (v56 = *((v61 + 8) as *mut i64), *((v61 + 8) as *mut i64) = v56 + 1, v56 < 0)) {
      (*(SoftwareBreakpoint(1,0x102609940) as *mut *const ()))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v68 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
    if v68 != core::ptr::null_mut__ {
      v73 = v64 & v57 as u8;
      v74 = core::ptr::null_mut__;
      if v17 <= v200 {
        v74 = (v200 as i64 - v17 as i64) as *mut u64;
      }
      if v16 as u32 & (v17 != core::ptr::null_mut__ && v17 < v200) as u32 == 0 {
        v74 = v200;
      }
      *v68 = v66;
      v68[1] = v61;
      *(&mut v68[2] as *mut [u8; 16]) = *(&mut a2[2] as *mut [u8; 16]);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECs8IpwkmZUuEM_11thread_view(&mut v19);
      v54 = 0;
      /* kuna: unstructured goto to label_102608bf8 */ panic!("kuna: unstructured goto to label_102608bf8");
    }
  }
  else {
    v57 = 0;
    v64 = 0;
    v28 = core::ptr::null_mut__;
// label_102608940:
    v75 = -1;
    v54 = 1;
// label_102608bf8:
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v35,s_10963c700);
    v66 = dat_10776b628;
    v16 = dat_10776b620;
    v112 = 2;
    v113 = 0x18;
    v114 = _bottom_bar_auto_compactionAutomatic_Compaction_;
    v115 = 0x1a;
    v139 = CONCAT31(v139._1_3_,5);
    v132 = 0;
    v135 = 0;
    v105 = 0;
    v138 = 0x1010101;
    v116 = 0xff;
    v117 = 0xff;
    v118 = 0xff;
    v119 = 0xff;
    v148 = 2;
    v120 = 0;
    v121 = 0;
    v122 = 0;
    v124 = 0;
    v106 = 0;
    v107 = 8;
    v131 = 0;
    v129 = 0;
    v130 = 0;
    v127 = 0;
    v128 = 0;
    v39 = 0;
    v126 = 0;
    v111 = 2;
    v108 = dat_10776b620;
    v109 = dat_10776b628;
    v65 = dat_107e309a0 as u32;
    v110 = 0x4214000000000000;
    v146 = (v64 ^ 0xff) & 1;
    v147 = v57 as u8;
    v142 = 1;
    v149 = v147;
    v150 = v65;
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v36,0x109636da0);
    *((v152 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    *((v152 + 0x27c) as *mut u8) = 6;
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v37);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v38,_Automatic_Compaction_,0x14);
    v154 = 0;
    v153 = 1;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v19,v37,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v36,&mut v19);
    memcpy(&mut v19,v36,0x530);
    if v57 != 0 { // branch-flip
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v30,0x34);
      v269 = 0x3f600000;
      v265 = 1;
      __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v20,&mut v30,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v19,v20);
      v62 = &mut v19;
    }
    else {
      v62 = v36;
    }
    memcpy(v20,v62,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v19,v20);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(&mut v39,&mut v19);
    v61 = v122;
    v3 = *(a2 as *mut u32);
    v4 = *((a2 as i64 + 4) as *mut u32);
    v56 = a2[1];
    if (v56 != -1 && (v55 = *((v56 + 8) as *mut i64), *((v56 + 8) as *mut i64) = v55 + 1, v55 < 0)) {
      (*(SoftwareBreakpoint(1,0x102609940) as *mut *const ()))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u32;
    if v60 != core::ptr::null_mut__ {
      *v60 = v3;
      v60[1] = v4;
      *(&mut v60[2] as *mut i64) = v56;
      *(&mut v60[4] as *mut [u8; 16]) = *(&mut a2[2] as *mut [u8; 16]);
      if v61 != 0 {
        if *v123 as *mut *const () != core::ptr::null_mut__ {
          (*(*v123 as *mut *const ()))(v61);
        }
        if v123[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v123[1],v123[2]);
        }
      }
      memcpy(v20,v35,0x630);
      v98 = CONCAT44(v139,v138);
      v99 = v140;
      v101 = CONCAT62(v143,v142);
      v103 = CONCAT17(v149,CONCAT16(v148,CONCAT15(v147,CONCAT14(v146,v145))));
      v100 = v141;
      v102 = v144;
      v7._8_8_ = v128;
      v7._0_8_ = v127;
      v92 = v129;
      v93 = v130;
      v95 = CONCAT44(v133,v132);
      v8._12_4_ = v135;
      v8._0_12_ = v134._0_12_;
      v94 = v131;
      v96 = v136;
      v97 = v137;
      v5._8_8_ = v125;
      v5._0_8_ = v124;
      v6._8_8_ = v126;
      v6._0_8_ = v39;
      v90 = v60;
      v91 = 0x109636db8;
      v104 = CONCAT44(v151,v150);
      if v54 {
        v43[0] = 2;
// label_102609518:
        v45[0] = 2;
      }
      else {
        if *((a1 + 0x2300) as *mut i64) != 0 { // branch-flip
          v58 = (**((*((a1 + 0x2308) as *mut i64) + 0x98) as *mut *mut *const ()))(*((a1 + 0x2300) as *mut i64) + (*((*((a1 + 0x2308) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a4);
          v15 = v58;
        }
        else {
          v58 = 0;
          v15 = 0;
        }
        if (v56 != -1 && (v61 = *((v56 + 8) as *mut i64), *((v56 + 8) as *mut i64) = v61 + 1, v58 = v15, v61 < 0)) {
          (*(SoftwareBreakpoint(1,0x102609940) as *mut *const ()))();
          return;
        }
        v31._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v19,s_10963c700);
        v212 = 2;
        v213 = 0x18;
        v214 = 0x107e33b42;
        v215 = 0x16;
        v240 = CONCAT31(v240._1_3_,5);
        v243 = 0xff;
        v232 = 0;
        v236 = 0;
        v206 = 0;
        v239 = 0x1010101;
        v216 = 0xff;
        v217 = 0xff;
        v218 = 0xff;
        v219 = 0xff;
        v220 = 0;
        v221 = 0;
        v222 = 0;
        v224 = 0;
        v207 = 0;
        v208 = 8;
        v231 = 0;
        v229 = 0;
        v230 = 0;
        v227 = 0;
        v228 = 0;
        v42 = 0;
        v226 = 0;
        v211 = 2;
        v209._8_8_ = v66;
        v209._0_8_ = v16;
        v251 = ((dat_107db6af0 as u64) >> 0x20) as u32;
        v250 = ((dat_107db6af0 as u64) >> 0x18) as u8;
        v249 = ((dat_107db6af0 as u64) >> 0x10) as u8;
        v248 = ((dat_107db6af0 as u64) >> 8) as u8;
        v247 = dat_107db6af0 as u8;
        v210 = 0x4214000000000000;
        if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23soft_compaction_enabled(a1 + 0x290) & 1 != 0 { // branch-flip
          v61 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView34soft_compaction_unavailable_reason(a1,a4);
        }
        else {
          v61 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView30compact_now_unavailable_reason(a1,a4);
        }
        v247 = v61 != -1;
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v40,0x109634f60);
        *((v258 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        v1 = 0x107e33b63;
        if v58 == 0 {
          v1 = 0x107e33b58;
        }
        v2 = 0xd;
        if v58 == 0 {
          v2 = 0xb;
        }
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v30);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v41,v1,v2);
        v272 = 0;
        v271 = 1;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v14,&mut v30,0x10963d438);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v40,v14);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(v14,v40);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(&mut v42,v14);
        v17 = v223;
        v61 = v222;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u32;
        if v60 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102609930 */ panic!("kuna: unstructured goto to label_102609930");
        }
        *v60 = v3;
        v60[1] = v4;
        *(&mut v60[2] as *mut i64) = v56;
        *(&mut v60[4] as *mut [u8; 16]) = v31._0_16_;
        if v61 != 0 {
          if *v17 as *mut *const () != core::ptr::null_mut__ {
            (*(*v17 as *mut *const ()))(v61);
          }
          if v17[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v17[1],v17[2]);
          }
        }
        memcpy(v43,&mut v19,0x630);
        v163 = CONCAT44(v240,v239);
        v164 = v241;
        v166 = CONCAT71(v244,v243);
        v168 = CONCAT17(v250,CONCAT16(v249,CONCAT15(v248,CONCAT14(v247,v246))));
        v165 = v242;
        v167 = v245;
        v12._8_8_ = v228;
        v12._0_8_ = v227;
        v157 = v229;
        v158 = v230;
        v160 = CONCAT44(v233,v232);
        v13._8_4_ = v235;
        v13._0_8_ = v234;
        v13._12_4_ = v236;
        v159 = v231;
        v161 = v237;
        v162 = v238;
        v9._8_8_ = v225;
        v9._0_8_ = v224;
        v11._8_8_ = v226;
        v11._0_8_ = v42;
        v155 = v60;
        v156 = 0x109634f78;
        v169 = CONCAT44(v252,v251);
        if *(__RNvNtCs5yj3heXl1W2_12delta_common13feature_flags6global(a4) as *mut u8) & 1 == 0 {
          /* kuna: unstructured goto to label_102609518 */ panic!("kuna: unstructured goto to label_102609518");
        }
        if (v56 != -1 && (v61 = *((v56 + 8) as *mut i64), *((v56 + 8) as *mut i64) = v61 + 1, v61 < 0)) {
          (*(SoftwareBreakpoint(1,0x102609940) as *mut *const ()))();
          return;
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v19,s_10963c700);
        v212 = 2;
        v213 = 0x18;
        v214 = 0x107e33b70;
        v215 = 0x1a;
        v240 = CONCAT31(v240._1_3_,5);
        v247 = 0;
        v243 = 0xff;
        v232 = 0;
        v236 = 0;
        v206 = 0;
        v239 = 0x1010101;
        v216 = 0xff;
        v217 = 0xff;
        v218 = 0xff;
        v219 = 0xff;
        v249 = 2;
        v220 = 0;
        v221 = 0;
        v222 = 0;
        v224 = 0;
        v207 = 0;
        v208 = 8;
        v42 = 0;
        v226 = 0;
        v227 = 0;
        v228 = 0;
        v229 = 0;
        v230 = 0;
        v231 = 0;
        v211 = 2;
        v210 = 0x4214000000000000;
        v251 = v65;
        v248 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23soft_compaction_enabled(a1 + 0x290);
        v250 = v248;
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v44,0x109634fa8);
        *((v262 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v262 + 0x27c) as *mut u8) = 6;
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v30);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v41,0x107e33b8a,0xf);
        v272 = 0;
        v271 = 1;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v14,&mut v30,0x10963d438);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v44,v14);
        if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23soft_compaction_enabled(a1 + 0x290) & 1 != 0 {
          __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v31,0x34);
          v277 = 0x3f600000;
          v275 = CONCAT44(v275._4_4_,1) as *mut u32;
          __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v14,v31,0x10963d438);
          __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v44,v14);
        }
        memcpy(v14,v44,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(v31,v14);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(&mut v42,v31);
        v61 = v222;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u32;
        if v60 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102609930 */ panic!("kuna: unstructured goto to label_102609930");
        }
        *v60 = v3;
        v60[1] = v4;
        *(&mut v60[2] as *mut i64) = v56;
        *(&mut v60[4] as *mut [u8; 16]) = *(&mut a2[2] as *mut [u8; 16]);
        if v61 != 0 {
          if *v223 as *mut *const () != core::ptr::null_mut__ {
            (*(*v223 as *mut *const ()))(v61);
          }
          if v223[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v223[1],v223[2]);
          }
        }
        memcpy(v45,&mut v19,0x630);
        v184 = CONCAT44(v240,v239);
        v185 = v241;
        v187 = CONCAT71(v244,v243);
        v189 = CONCAT17(v250,CONCAT16(v249,CONCAT15(v248,CONCAT14(v247,v246))));
        v186 = v242;
        v188 = v245;
        v176 = v229;
        v177 = v230;
        v179 = CONCAT44(v233,v232);
        v181 = CONCAT44(v236,v235);
        v178 = v231;
        v180 = v234;
        v182 = v237;
        v183 = v238;
        v10._8_8_ = v225;
        v10._0_8_ = v224;
        v172 = v42;
        v173 = v226;
        v170 = v60;
        v171 = 0x109634fc0;
        v190 = CONCAT44(v252,v251);
        v174 = v227;
        v175 = v228;
      }
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView14selected_model(&mut v30,a1,a4);
      if v30 != 2 { // branch-flip
        memcpy(&mut v19,&mut v30,0x138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECs8IpwkmZUuEM_11thread_view(&mut v19);
      }
      else {
        v201 = 0;
      }
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v46,0x109636de8);
      *((v191 + 0x1e8) as *mut u64) = 0x3f80000000000002;
      *((v191 + 0x27c) as *mut u8) = 1;
      *((v191 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
      *((v191 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
      memcpy(&mut v19,a3,0x860);
      __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtNtNtNtCsEUXNfmgVVH_2ui10components6button11icon_button10IconButtonINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(&mut v30,v46,&mut v19);
      if v201 & 1 != 0 {
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,a1 + 0x20a0);
        __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector16ThinkingSelectorENtNtB7_7element11IntoElement16into_any_elementCs8IpwkmZUuEM_11thread_view(v14,&mut v19);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v30,v14);
      }
      memcpy(v47,&mut v30,0x530);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,a1 + 0x2080);
      __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view14model_selector13ModelSelectorENtNtB7_7element11IntoElement16into_any_elementB16_(&mut v30,&mut v19);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v47,&mut v30);
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v48,0x109636e00);
      *((v253 + 0x1e8) as *mut u64) = 0x3f80000000000002;
      *((v253 + 0x1b8) as *mut u64) = 0x3e80000000000001;
      *((v253 + 0x1c0) as *mut u64) = 0x3e80000000000001;
      if v75 != -1 { // branch-flip
        v19 = v75;
        v29 = v69;
        v192 = v70;
        v193 = v68;
        v194 = 0x109634f30;
        v195 = v71;
        v196 = v72;
        v197 = v74;
        v198 = v73;
        v199 = 0x101;
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v49,0x109636e18);
        *((v255 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v255 + 0x1b0) as *mut u64) = 0x3f00000000000001;
        *((v255 + 0x1a0) as *mut u64) = 0x3f00000000000001;
        __RNvXs3_NtNtCs5yj3heXl1W2_12delta_common11thread_view13context_meterNtB5_12ContextMeterNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v30,&mut v19,0x10963d438);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v49,&mut v30);
      }
      else {
        v49[0] = 2;
      }
      __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenB3_INtNtCs8Mbv00yxnRz_4core6option6OptionB3_EECs8IpwkmZUuEM_11thread_view(v50,v48,v49);
      __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v19,v20,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v50,&mut v19);
      __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtNtNtNtCsEUXNfmgVVH_2ui10components6button11button_like10ButtonLikeINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(&mut v19,v50,v43);
      __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtNtNtNtCsEUXNfmgVVH_2ui10components6button11button_like10ButtonLikeINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(v51,&mut v19,v45);
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v52,0x109636e30);
      *((v254 + 0x198) as *mut u64) = 0x3e00000000000001;
      *((v254 + 0x1a8) as *mut u64) = 0x3e00000000000001;
      __RNvMs_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB4_7Divider10horizontal(&mut v19);
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB5_7DividerNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v30,&mut v19,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v52,&mut v30);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v19,v52);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v51,&mut v19);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v19,v47);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v51,&mut v19);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(a0,v51);
      if v28 != core::ptr::null_mut__ {
        v61 = *v28;
        *v28 = v61 + -1;
        LORelease();
        if v61 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v28);
        }
        v61 = *v53;
        *v53 = v61 + -1;
        LORelease();
        if v61 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v53);
        }
      }
// label_1026098d8:
      v61 = a2[1];
      if v61 == -1 {
        return;
      }
      v56 = *((v61 + 8) as *mut i64);
      *((v61 + 8) as *mut i64) = v56 + -1;
      LORelease();
      if v56 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,0x50,8);
      return;
    }
  }
// label_102609930:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
  (*(SoftwareBreakpoint(1,0x102609940) as *mut *const ()))();
  return;
}
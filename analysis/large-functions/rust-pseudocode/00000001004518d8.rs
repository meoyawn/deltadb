// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1004518d8
// Symbol: __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView9open_link
// Demangled: <delta_app::native_thread_view::NativeThreadView>::open_link

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView9open_link(mut a0: i64, mut a1: *mut u8, mut a2: u64, mut a3: *mut i64) // return-dupe x2
{
  let mut v1: u32; // w14
  let mut v2: [u8; 16]; // q0 | stack - 0x2008 | stack - 0x200f | stack - 0x2010 | stack - 0x9b0 | stack - 0xb48
  let mut v3: [u8; 16]; // q0 | stack - 0x2188 | stack - 0x2190 | stack - 0x9c7 | stack - 0x9c8 | x0 | x1
  let mut v4: [u8; 16]; // q1 | q2 | stack - 0x2f0 | stack - 0x320 | stack - 0x358 | x9
  let mut v5: [u8; 16]; // stack - 0x9b8 | x1:x0
  let mut v6: [u8; 16]; // stack - 0x202f
  let mut v7: u16; // stack - 0x310
  let mut v8: u64; // stack - 0x21a0 | stack - 0x388 | x28
  let mut v9: *mut *mut *mut *mut u64; // tmp
  let mut v10: u32; // stack - 0xe0 | w1
  let mut v11: u32; // stack - 0xdc | w2
  let mut v12: *mut *mut *mut *mut *mut u64; // d0 | stack - 0x2028 | stack - 0x9d0 | stack - 0xb68 | x1 | x8 | x9
  let mut v13: [u8; 8]; // d0 | q0 | stack - 0x2030 | stack - 0x298 | stack - 0x2d0 | x8 | x9
  let mut v14: *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x250 | stack - 0x338 | x1 | x25 | x9
  let mut v15: *mut *mut *mut *mut *mut u64; // d0 | stack - 0xb68 | x20 | x8
  let mut v16: u8; // stack - 0x4f8 | w8
  let mut v17: u8; // stack - 0x3c0 | stack - 0x4f8 | w8
  let mut v18: [u8; 256]; // stack - 0x2160
  let mut v19: u8; // stack - 0x9c8 | w8
  let mut v20: [i64; 3]; // stack - 0xb90 | x8
  let mut v21: [u8; 16]; // d1 | q1 | stack - 0x21a0 | stack - 0x21c0 | stack - 0x4f0 | stack - 0x9b8 | stack - 0x9c0 | stack - 0xb50 | x1 | x2 | x24 | x27 | x8
  let mut v22: [u8; 24]; // stack - 0x2178
  let mut v23: [u64; 22]; // q1 | stack - 0x1f78
  let mut v24: *mut *mut *mut u64; // stack - 0xb78 | x0 | x23
  let mut v25: [u8; 280]; // stack - 0xb20
  let mut v26: [u8; 56]; // stack - 0xa08
  let mut v27: [u8; 16]; // d0 | d4 | q0 | q3 | stack - 0x1ec8 | stack - 0x390 | stack - 0x398 | stack - 0xe0 | w1 | w2 | x0
  let mut v28: [u8; 8]; // stack - 0xb8 | w8
  let mut v29: *mut *mut *mut *mut u64; // d1 | q0 | stack - 0x248 | stack - 0x330 | x21 | x26
  let mut v30: [u8; 16]; // d0 | d2 | q0 | q1 | stack - 0x300 | stack - 0x360 | stack - 0x368 | x1
  let mut v31: u64; // d1 | d3 | stack - 0x350 | stack - 0x408
  let mut v32: *mut *mut *mut *mut u64; // q1 | stack - 0x2018 | stack - 0x9b8 | w20 | w8
  let mut v33: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x580
  let mut v34: [u8; 16]; // q0 | stack - 0x2b0 | stack - 0x350 | x1 | x10
  let mut v35: [u8; 16]; // d0 | q0 | stack - 0x298 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x360 | stack - 0x368 | x1
  let mut v36: [u8; 16]; // q0 | stack - 0x298
  let mut v37: [u8; 24]; // stack - 0x280
  let mut v38: [u8; 24]; // stack - 0x268
  let mut v39: u8; // stack - 0x91 | w8
  let mut v40: *mut u8; // stack - 0x90 | x21
  let mut v41: *mut i64; // q0 | stack - 0x378 | stack - 0xb0 | x8
  let mut v42: [u8; 17]; // stack - 0x71
  let mut v43: *mut u8; // d1 | q0 | stack - 0x2020 | stack - 0x240 | stack - 0x288 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x348 | stack - 0x358 | stack - 0x9c0 | x10 | x11 | x20 | x8 | x9
  let mut v44: bool; // tmpzr | zr
  let mut v45: i64; // stack - 0x2028 | stack - 0x88 | tmp_ldxn | x26 | x28 | x8
  let mut v46: i32; // w0
  let mut v47: u64; // q1 | stack - 0x1c8 | stack - 0x2030 | stack - 0x238 | stack - 0x398 | stack - 0x3b8 | x0 | x20 | x21 | x28 | x8
  let mut v48: *mut *mut *mut *mut *mut u64; // stack - 0x9d0 | x1
  let mut v49: *mut *mut *mut *mut u64; // stack - 0x2000 | stack - 0x2028 | stack - 0x2030 | stack - 0x250 | stack - 0x340 | x1 | x13 | x25 | x8
  let mut v50: u64; // stack - 0x2f8 | stack - 0x300 | x0 | x1 | x20 | x8 | x9
  let mut v51: *mut u8; // stack - 0x2010 | stack - 0x240 | stack - 0x2a8 | stack - 0x348 | x10 | x11 | x20 | x8
  let mut v52: i64; // stack - 0x4f0 | x21 | x8
  let mut v53: *mut i64; // x8
  let mut v54: u64; // stack - 0x4f8 | x8
  let mut v55: *mut u8; // x8
  let mut v56: *mut *mut *mut u64; // stack - 0xb78 | x0 | x23 | x9
  let mut v57: *mut u8; // stack - 0x2010 | x10 | x11
  let mut v58: *mut u8; // stack - 0x2010 | stack - 0x2a8 | stack - 0x348 | x10 | x11
  let mut v59: u32; // w12 | w14
  let mut v60: i64; // tmp_ldxn | x20 | x23 | x8
  let mut v61: *mut u8; // x20
  let mut v62: *mut u64; // x21
  let mut v63: u64; // d1 | stack - 0x1d0 | stack - 0x390 | stack - 0x3c0 | x21 | x25
  let mut v64: u64; // stack - 0x2180 | stack - 0x9c0 | x1 | x2
  let mut v65: u64; // stack - 0x2060
  let mut v66: u8; // stack - 0x2038
  let mut v67: u64; // d0 | stack - 0x2028 | stack - 0x9d0 | x8 | x9
  let mut v68: u8; // stack - 0x2010 | w0
  let mut v69: [u8; 7]; // stack - 0x200f
  let mut v70: *mut *const (); // stack - 0x2008 | stack - 0x2010 | x9
  let mut v71: *mut *mut *mut *mut u64; // stack - 0x2000 | stack - 0x2030 | x1 | x13 | x9
  let mut v72: u8; // stack - 0x1ff8
  let mut v73: u8; // stack - 0x1ff7
  let mut v74: [u8; 6]; // stack - 0x1ff6
  let mut v75: u64; // d0 | stack - 0x1ff0
  let mut v76: u64; // q0 | stack - 0x1fe8
  let mut v77: u64; // d1 | stack - 0x1fe0
  let mut v78: u64; // q1 | stack - 0x1fd8
  let mut v79: u64; // d0 | stack - 0x1fd0
  let mut v80: u64; // q0 | stack - 0x1fc8
  let mut v81: u64; // d1 | stack - 0x1fc0
  let mut v82: u64; // q1 | stack - 0x1fb8
  let mut v83: u64; // d0 | stack - 0x1fb0
  let mut v84: u64; // q0 | stack - 0x1fa8
  let mut v85: u64; // d1 | stack - 0x1fa0
  let mut v86: u64; // q1 | stack - 0x1f98
  let mut v87: u64; // d0 | stack - 0x1f90
  let mut v88: u64; // q0 | stack - 0x1f88
  let mut v89: u64; // d1 | stack - 0x1f80
  let mut v90: [u8; 16]; // q0 | stack - 0x1ec8 | stack - 0xe0
  let mut v91: [u8; 16]; // q1 | stack - 0x1eb8
  let mut v92: u64; // stack - 0x1510
  let mut v93: u64; // stack - 0x1508 | x8
  let mut v94: u64; // stack - 0x1500 | x8
  let mut v95: u8; // stack - 0x14f8 | w8
  let mut v96: u64; // stack - 0x14f0
  let mut v97: u64; // stack - 0x1060
  let mut v98: u8; // stack - 0xb70
  let mut v99: i64; // q0 | stack - 0x9c8 | stack - 0xb60 | x1
  let mut v100: *mut *mut *mut *mut u64; // stack - 0xb58 | x8
  let mut v101: u64; // stack - 0xb50
  let mut v102: [u8; 16]; // q0 | stack - 0xb48
  let mut v103: [u8; 7]; // stack - 0x9c7
  let mut v104: u64; // d0 | stack - 0x1ff0 | stack - 0x990
  let mut v105: u64; // q0 | stack - 0x1fe8 | stack - 0x988
  let mut v106: u64; // d1 | stack - 0x1fe0 | stack - 0x980
  let mut v107: u64; // q1 | stack - 0x1fd8 | stack - 0x978
  let mut v108: u64; // d0 | stack - 0x1fd0 | stack - 0x970
  let mut v109: u64; // q0 | stack - 0x1fc8 | stack - 0x968
  let mut v110: u64; // d1 | stack - 0x1fc0 | stack - 0x960
  let mut v111: u64; // q1 | stack - 0x1fb8 | stack - 0x958
  let mut v112: u64; // d0 | stack - 0x1fb0 | stack - 0x950
  let mut v113: u64; // q0 | stack - 0x1fa8 | stack - 0x948
  let mut v114: u64; // d1 | stack - 0x1fa0 | stack - 0x940
  let mut v115: u64; // q1 | stack - 0x1f98 | stack - 0x938
  let mut v116: u64; // d0 | stack - 0x1f90 | stack - 0x930
  let mut v117: u64; // q0 | stack - 0x1f88 | stack - 0x928
  let mut v118: u64; // d1 | stack - 0x1f80 | stack - 0x920
  let mut v119: u64; // q1 | stack - 0x1f78 | stack - 0x918
  let mut v120: *mut u8; // d1 | d3 | stack - 0x3a0 | stack - 0x3a8 | stack - 0x4e8 | stack - 0x570 | x8 | x9
  let mut v121: u64; // q1 | stack - 0x4e0 | stack - 0x568
  let mut v122: u64; // d0 | stack - 0x4d8 | stack - 0x560
  let mut v123: u64; // q0 | stack - 0x4d0 | stack - 0x558
  let mut v124: u64; // d1 | stack - 0x4c8 | stack - 0x550
  let mut v125: u64; // q1 | stack - 0x4c0 | stack - 0x548
  let mut v126: u64; // d0 | stack - 0x4b8 | stack - 0x540
  let mut v127: u64; // q0 | stack - 0x4b0 | stack - 0x538
  let mut v128: u64; // d1 | stack - 0x4a8 | stack - 0x530
  let mut v129: u64; // q1 | stack - 0x4a0 | stack - 0x528
  let mut v130: u64; // d0 | stack - 0x498 | stack - 0x520
  let mut v131: u64; // q0 | stack - 0x490 | stack - 0x518
  let mut v132: u64; // d1 | stack - 0x488 | stack - 0x510
  let mut v133: u64; // q1 | stack - 0x480 | stack - 0x508
  let mut v134: [u8; 7]; // stack - 0x4f7
  let mut v135: u64; // q0 | stack - 0x21a0 | stack - 0x21c0 | stack - 0x4f0 | stack - 0x578 | stack - 0x9b8 | x2 | x21 | x24 | x27
  let mut v136: *mut u8; // d1 | stack - 0x4e8 | x26 | x8
  let mut v137: u64; // q1 | stack - 0x4e0
  let mut v138: u64; // d0 | stack - 0x4d8
  let mut v139: u64; // q0 | stack - 0x4d0
  let mut v140: u64; // d1 | stack - 0x4c8
  let mut v141: u64; // q1 | stack - 0x4c0
  let mut v142: u64; // d0 | stack - 0x4b8
  let mut v143: u64; // q0 | stack - 0x4b0
  let mut v144: u64; // d1 | stack - 0x4a8
  let mut v145: u64; // q1 | stack - 0x4a0
  let mut v146: u64; // d0 | stack - 0x498
  let mut v147: u64; // q0 | stack - 0x490
  let mut v148: u64; // d1 | stack - 0x488
  let mut v149: u64; // q1 | stack - 0x480
  let mut v150: u64; // d0 | stack - 0x3c0 | stack - 0x478
  let mut v151: u64; // q0 | stack - 0x470
  let mut v152: *mut u8; // d1 | stack - 0x468
  let mut v153: *mut u8; // q1 | stack - 0x460
  let mut v154: [u8; 16]; // q0 | stack - 0x458
  let mut v155: [u8; 16]; // q1 | stack - 0x448
  let mut v156: i64; // d0 | stack - 0x438
  let mut v157: u64; // q0 | stack - 0x430
  let mut v158: u64; // d1 | stack - 0x428
  let mut v159: u64; // q1 | stack - 0x420
  let mut v160: u64; // d0 | stack - 0x418
  let mut v161: *mut u8; // q0 | stack - 0x410
  let mut v162: u64; // d1 | stack - 0x408
  let mut v163: *mut u8; // q1 | stack - 0x400
  let mut v164: *mut *mut *mut *mut u64; // d0 | stack - 0x3f8
  let mut v165: u64; // q0 | stack - 0x3f0
  let mut v166: u64; // d1 | stack - 0x3e8
  let mut v167: u64; // q1 | stack - 0x3e0
  let mut v168: u64; // d0 | stack - 0x3d8
  let mut v169: u64; // q0 | stack - 0x3d0
  let mut v170: u64; // stack - 0x3c8 | x8
  let mut v171: [u8; 7]; // stack - 0x3bf | stack - 0x4f7
  let mut v172: u64; // q0 | q1 | stack - 0x1c8 | stack - 0x3b8 | stack - 0x470 | stack - 0x4f0 | x20 | x8
  let mut v173: *mut u8; // d1 | stack - 0x3b0 | stack - 0x468 | stack - 0x4e8 | x8
  let mut v174: *mut u8; // q1 | stack - 0x3a8 | stack - 0x460 | x8
  let mut v175: [u8; 16]; // d0 | q0 | q3 | stack - 0x398 | stack - 0x3a0 | stack - 0x458 | stack - 0xe0 | x21 | x28
  let mut v176: [u8; 16]; // d4 | q0 | q1 | q4 | stack - 0x21a0 | stack - 0x388 | stack - 0x390 | stack - 0x448 | stack - 0xd0 | stack - 0xd8 | x25 | x28 | x8
  let mut v177: i64; // d0 | stack - 0x380 | stack - 0x438 | x1
  let mut v178: *mut i64; // q0 | stack - 0x378 | stack - 0xb0
  let mut v179: u64; // d1 | stack - 0x370 | stack - 0x428 | stack - 0xa8 | x8
  let mut v180: u64; // d0 | q1 | stack - 0x2d0 | stack - 0x300 | stack - 0x368 | stack - 0x420
  let mut v181: u64; // d0 | d2 | q0 | stack - 0x2c8 | stack - 0x2f8 | stack - 0x360 | stack - 0x418
  let mut v182: *mut u8; // q0 | stack - 0x358 | stack - 0x410 | x9
  let mut v183: *mut u8; // q1 | q3 | stack - 0x2a8 | stack - 0x348 | stack - 0x400 | x10 | x11
  let mut v184: *mut *mut *mut *mut u64; // d0 | stack - 0x2028 | stack - 0x340 | stack - 0x3f8 | x1 | x8
  let mut v185: *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x250 | stack - 0x300 | stack - 0x338
  let mut v186: *mut *mut *mut *mut u64; // q0 | stack - 0x2f8 | stack - 0x330
  let mut v187: *mut u8; // d1 | q1 | stack - 0x240 | stack - 0x328
  let mut v188: u64; // d0 | d2 | q1 | stack - 0x238 | stack - 0x320 | stack - 0x3d8
  let mut v189: u64; // q0 | q2 | stack - 0x230 | stack - 0x318 | stack - 0x3d0 | x9
  let mut v190: u64; // stack - 0x310 | stack - 0x3c8 | x8
  let mut v191: u64; // stack - 0x2e0 | stack - 0x318 | x9
  let mut v192: *mut u8; // stack - 0x288 | stack - 0x2c0 | stack - 0x358 | x8 | x9
  let mut v193: *mut *mut *mut *mut u64; // stack - 0x2028 | stack - 0x2a0 | stack - 0x340 | x1 | x8 | x9
  let mut v194: *mut u8; // stack - 0x288 | x8
  let mut v195: *mut u8; // d0 | d1 | q1 | stack - 0x240 | stack - 0x328 | x20
  let mut v196: [u8; 16]; // d2 | q0 | q1 | q2 | stack - 0x238 | stack - 0x318 | stack - 0x320 | x21 | x9
  let mut v197: u64; // q0 | stack - 0x228
  let mut v198: u64; // d0 | stack - 0x220
  let mut v199: u64; // q0 | stack - 0x218
  let mut v200: u64; // d0 | stack - 0x210
  let mut v201: u64; // q0 | stack - 0x208
  let mut v202: u64; // d0 | stack - 0x200
  let mut v203: u64; // q0 | stack - 0x1f8
  let mut v204: u64; // d0 | stack - 0x1f0
  let mut v205: u64; // q0 | stack - 0x1e8
  let mut v206: u64; // d0 | stack - 0x1e0
  let mut v207: u64; // q0 | stack - 0x1d8
  let mut v208: u64; // d1 | stack - 0x1d0 | stack - 0x3c0 | x21
  let mut v209: u64; // q1 | stack - 0x1c8 | stack - 0x3b8 | x20
  let mut v210: u64; // d0 | d2 | stack - 0x1c0 | stack - 0x3b0 | stack - 0x580
  let mut v211: u64; // q0 | q2 | stack - 0x1b8 | stack - 0x3a8 | stack - 0x578
  let mut v212: *mut u8; // d3 | stack - 0x1b0 | stack - 0x3a0 | stack - 0x570 | x9
  let mut v213: u64; // d0 | q3 | stack - 0x1a8 | stack - 0x398 | stack - 0xe0
  let mut v214: u64; // d4 | q0 | stack - 0x1a0 | stack - 0x390 | stack - 0xd8
  let mut v215: u64; // q4 | stack - 0x198 | stack - 0x388 | stack - 0xd0 | x8
  let mut v216: *mut i64; // q0 | stack - 0x188 | stack - 0x378 | stack - 0xb0
  let mut v217: u64; // d1 | stack - 0x180 | stack - 0x370 | stack - 0xa8 | x8
  let mut v218: u64; // d0 | q1 | stack - 0x178 | stack - 0x300 | stack - 0x368
  let mut v219: u64; // d2 | q0 | stack - 0x170 | stack - 0x2f8 | stack - 0x360
  let mut v220: u64; // q2 | stack - 0x168 | stack - 0x2f0 | stack - 0x358 | x9
  let mut v221: u64; // d3 | stack - 0x160 | stack - 0x350
  let mut v222: *mut u8; // q3 | stack - 0x158 | stack - 0x348
  let mut v223: *mut *mut *mut *mut u64; // d0 | stack - 0x150 | stack - 0x340
  let mut v224: *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x148 | stack - 0x250 | stack - 0x338
  let mut v225: *mut *mut *mut *mut u64; // stack - 0x140
  let mut v226: *mut u8; // d1 | q1 | stack - 0x138 | stack - 0x240 | stack - 0x328
  let mut v227: u64; // d2 | q1 | stack - 0x130 | stack - 0x238 | stack - 0x320
  let mut v228: u64; // q2 | stack - 0x128 | stack - 0x230 | stack - 0x318 | x9
  let mut v229: u64; // stack - 0x120 | stack - 0x310 | x8
  let mut v230: [u8; 16]; // q1 | q4 | stack - 0x1eb8 | stack - 0x388 | stack - 0xd0 | x8
  let mut v231: u64; // d1 | stack - 0x370 | stack - 0xa8 | x8
  let mut v232: i64; // stack - 0x2028 | stack - 0x88 | x26 | x28
  let mut v233: *mut u8; // stack - 0x80 | x8
  
  v97 = 0;
  v65 = 0;
  v12 = core::ptr::null_mut__;
  v103 = 0;
  v19 = 0x1;
  v5._8_8_ = 0;
  v5._0_8_ = v21._8_8_;
  v21._0_16_ = v5._0_16_ << 0x40;
  v67 = 0x109517808 as *mut *mut *mut *mut *mut u64;
  v13._0_8_ = &mut v12 as [u8; 8];
  v43 = 0x60000020 as *mut u8;
  if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,v13) != 0 {
// label_100452ae8:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10774d27d,0x37,v42,0x109516090,0x109517838);
    /* kuna: unstructured goto to label_100452b0c */ panic!("kuna: unstructured goto to label_100452b0c");
  }
  v3[8] = v19;
  v3._0_8_ = v12 as u64;
  v3._9_7_ = v103;
  v64 = v21._0_8_;
  if ((v21._0_8_ as u64) <= 0xc || (*(v3._8_8_ as *mut i64) != 0x656d686361747461 || *((v3._8_8_ + 5) as *mut i64) != 0x2f2f3a746e656d68)) {
    __RNvNtCsf6Ugp14WWaS_9delta_app3url14parse_join_url(&mut v14,v3._8_8_,v21._0_8_);
    if v14 as u64 & 1 != 0 { // branch-flip
      v51 = v195;
      v47 = v196._0_8_;
      __RNvNtCsf6Ugp14WWaS_9delta_app3url22tenant_join_link_error(&mut v15,v3._8_8_,v64);
      if v15 != 0xffffffffffffffff as *mut *mut *mut *mut *mut u64 {
        v21._8_8_ = v101;
        v21._0_8_ = v100 as u64;
        v12 = v15;
        v103 = ((v99 as u64) >> 8) as [u8; 7];
        v19 = v99 as u8;
        v2._0_16_ = v102._0_16_;
        v134 = 0;
        v16 = 0;
        v135 = 1;
        v136 = core::ptr::null_mut__;
        v43 = 0x60000020 as *mut u8;
        v67 = 0x109517808 as *mut *mut *mut *mut *mut u64;
        v13._0_8_ = &mut v16 as [u8; 8];
        if __RNvXs4_NtCsf6Ugp14WWaS_9delta_app3urlNtB5_19TenantJoinLinkErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v12,v13) == 0 {
          v172 = v135;
          v171 = v134;
          v17 = v16;
          v173 = v136;
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v18,&mut v17,0x109516950);
          v66 = 0;
          v60 = *a3;
          memcpy(v13,v18,0x130);
          v17 = 0;
          v134 = ((v13 as u64) >> 8) as [u8; 7];
          v16 = v13 as u8;
          v135 = a0 + 0x30d8;
          v136 = &mut v17;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v60,a0 + 0x30d8,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,&mut v16,0x10950c170);
          if v17 & 1 != 0 {
            v61 = &mut v19;
            if v13._0_8_ != 2 || v67 != core::ptr::null_mut__ {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8hsSsqM5tuH_9delta_app(v13);
            }
            v50 = v12 as u64 ^ 0x8000000000000000;
            if 0 <= (v12 as i64) {
              v50 = 1;
            }
            if v50 != 2 {
              if v50 != 1 { // branch-flip
                if v50 != 0 {
                  /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
                }
              }
              else {
                v61 = &mut v21[8];
                if v12 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v103,v19),v12,1);
                }
              }
            }
            if *(v61 as *mut *mut *mut *mut *mut *mut u64) == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
            }
            v47 = *(&mut v61[8] as *mut u64);
            v48 = *(v61 as *mut *mut *mut *mut *mut *mut u64);
// label_100452094:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v48,1);
            /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
          }
          /* kuna: unstructured goto to label_100452b0c */ panic!("kuna: unstructured goto to label_100452b0c");
        }
        /* kuna: unstructured goto to label_100452ae8 */ panic!("kuna: unstructured goto to label_100452ae8");
      }
      v68 = __RNvNtCsf6Ugp14WWaS_9delta_app3url25foreign_join_link_channel(v3._8_8_,v64);
      v43 = v51;
      v32 = v47 as *mut *const ();
      v47 = 4;
    }
    else {
      if (7 <= v64 && ((*(v3._8_8_ as *mut i32) == 0x70747468 && *((v3._8_8_ + 3) as *mut i32) == 0x2f2f3a70 || ((v64 != 7 && (*(v3._8_8_ as *mut i64) == 0x2f2f3a7370747468)))))) {
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8open_url(*a3);
        /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
      }
      v5._0_16_ = __RNvXs_NtCs5yj3heXl1W2_12delta_common11skill_linksNtB4_9SkillLinkNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v3._8_8_,v64);
      v56 = SUB168(v5._0_16_,0);
      if SUB164(v5._0_16_,8) & 0xff != 2 {
        v98 = SUB161(v5._0_16_,8) & 1;
        v24 = v56; // branch-flip
        if SUB168(v5._0_16_,8) & 1 != 0 {
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread11comment_set(v13,a0);
          __RNvXs3_NtCsjU9zNRQX3kr_7editor611comment_setINtNtCs3D23YHuNlAj_7deltadb6client7ReplicaINtCs4f27QHmVCtk_11comment_set10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorEENtB5_20CommentSetReplicaExt15buffer_snapshot(&mut v15,v13);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb6client7ReplicaINtCs4f27QHmVCtk_11comment_set10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorEEECs8hsSsqM5tuH_9delta_app(v13);
        }
        else {
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread15buffer_snapshot(&mut v15,a0);
        }
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(&mut v12,a0);
        __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot15skills_in_range(v13,&mut v12,&mut v15,v56,v56 as i64 + 1);
        if v95 & 1 != 0 {
// label_100451e70:
          v50 = v32 as u64 & 0xffffffff;
          if v32 as i32 != 0 {
            v62 = v23;
            loop {
              if *(&mut v62[-0x13] as *mut u8) != 0xff {
                (**((v62[-3] + 0x20) as *mut *mut *const ()))(*v62,v62[-2],v62[-1]);
              }
              v62 = &mut v62[0x16];
              v50 -= 1;
              if !(v50 != 0) {
                break;
              }
            }
          }
          if 2 <= dat_109a3e0f8 {
            v14 = &mut v24;
            v29 = __RNvXNtCs5yj3heXl1W2_12delta_common11skill_linksNtB2_9SkillLinkNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v67 = 0x23 as *mut *mut *mut *mut *mut u64;
            v13._0_8_ = 0x107398233;
            v43 = 0x107398233 as *mut u8;
            v32 = 0x23 as *mut *const ();
            v69 = 0x1095166;
            v68 = 0x88;
            __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs8hsSsqM5tuH_9delta_app(0x109350883,&mut v14,2,v13,0);
          }
// label_100451f1c:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8hsSsqM5tuH_9delta_app(&mut v12);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v25);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v26);
          /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
        }
        v47 = 0x15d8;
        loop {
          loop {
            if v32 as i32 == 0 {
              /* kuna: unstructured goto to label_100451e70 */ panic!("kuna: unstructured goto to label_100451e70");
            }
            v51 = (&mut v43)[(v32 as u64 & 0xffffffff) * 0x16];
            if (*(v51 as *mut i64) != 1 || (v56 = (&mut v32)[(v32 as u64 & 0xffffffff) * 0x16] as *mut *mut *mut u64, ((*(&mut v51[0x1518] as *mut u32) as u64) as *mut *mut *mut u64) <= v56)) {
              /* kuna: unstructured goto to label_100451e70 */ panic!("kuna: unstructured goto to label_100451e70");
            }
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillEINtB16_12LastEntryKeyB1Y_ENtNtB7_9allocator11RcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v13);
            v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v92,&mut v51[(v56 as i64 * 0x2f + 699) * 8]);
            v50 = SUB168(v5._0_16_,8);
            if !(SUB168(v5._0_16_,0) != 1 || v50 < v93) {
              break;
            }
          }
          if v94 <= v50 {
            v95 = 1;
            /* kuna: unstructured goto to label_100451e70 */ panic!("kuna: unstructured goto to label_100451e70");
          }
          v46 = __RNvCsd3o7nXBhynO_6thread21skill_command_matches(v96,v50,&mut v51[(v56 as i64 * 0x2f + 0x2a4) * 8]);
          if !(v46 == 0) {
            break;
          }
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v27,&mut v51[(v56 as i64 * 0x2f + 0x2a9) * 8]);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,&mut v51[(v56 as i64 * 0x2f + 0x2ac) * 8]);
        v52 = *(&mut v51[(v56 as i64 * 0x2f + 0x2b5) * 8] as *mut u64);
        v50 = v52 ^ 0x8000000000000000;
        if 0 <= v52 {
          v50 = 2;
        }
        if v50 != 0 { // branch-flip
          if v50 != 1 { // branch-flip
            v196._0_16_ = *(&mut v51[(v56 as i64 * 0x2f + 0x2b8) * 8] as *mut [u8; 16]);
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v51[(v56 as i64 * 0x2f + 0x2b5) * 8]);
          }
          else {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,&mut v51[(v56 as i64 * 0x2f + 0x2b6) * 8]);
            v14 = 0x8000000000000001 as *mut *mut *mut *mut u64;
          }
        }
        else {
          v14 = 0x8000000000000000 as *mut *mut *mut *mut u64;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v30,&mut v51[(v56 as i64 * 0x2f + 0x2af) * 8]);
        v7 = *(&mut v51[(v56 as i64 * 0x2f + 0x2ba) * 8] as *mut u16);
        if *(&mut v51[(v56 as i64 * 0x2f + 0x2a4) * 8] as *mut i64) != 1 { // branch-flip
          v63 = 0;
        }
        else {
          if *(&mut v51[(v56 as i64 * 0x2f + 0x2a5) * 8] as *mut *mut u64) != core::ptr::null_mut__ { // branch-flip
            (*(**(&mut v51[(v56 as i64 * 0x2f + 0x2a5) * 8] as *mut *mut u64) as *mut *const ()))(&mut v17,&mut v51[(v56 as i64 * 0x2f + 0x2a8) * 8],*(&mut v51[(v56 as i64 * 0x2f + 0x2a6) * 8] as *mut u64),*(&mut v51[(v56 as i64 * 0x2f + 0x2a7) * 8] as *mut u64));
            v33._8_8_ = v173 as u64;
            v33._0_8_ = v172;
            v47 = CONCAT71(v171,v17);
            v120 = v174;
          }
          else {
            v47 = 0;
          }
          v63 = 1;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v31,&mut v51[(v56 as i64 * 0x2f + 0x2b2) * 8]);
        v189 = v196._8_8_;
        v179 = v231;
        v182 = v4._0_8_ as *mut u8;
        v178 = v41;
        v185 = v14;
        v186 = v29 as *mut *mut *mut *mut u64;
        v187 = v195;
        v188 = v196._0_8_;
        v180 = v30._0_8_;
        v181 = v30._8_8_;
        v190 = CONCAT62(v190._2_6_,v7);
        v171 = 0;
        v17 = v63 as u8;
        v173 = v33._0_8_ as *mut u8;
        v174 = v33._8_8_ as *mut u8;
        v176._8_8_ = v230._0_8_;
        v176._0_8_ = v27._8_8_;
        v175._8_8_ = v27._0_8_;
        v175._0_8_ = v120 as u64;
        v206 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c9) * 8] as *mut u64);
        v207 = *(&mut v51[(v56 as i64 * 0x2f + 0x2ca) * 8] as *mut u64);
        v204 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c7) * 8] as *mut u64);
        v205 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c8) * 8] as *mut u64);
        v202 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c5) * 8] as *mut u64);
        v203 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c6) * 8] as *mut u64);
        v200 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c3) * 8] as *mut u64);
        v201 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c4) * 8] as *mut u64);
        v198 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c1) * 8] as *mut u64);
        v199 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c2) * 8] as *mut u64);
        v197 = *(&mut v51[(v56 as i64 * 0x2f + 0x2c0) * 8] as *mut u64);
        v212 = v120;
        v213 = v27._0_8_;
        v210 = v33._0_8_;
        v211 = v33._8_8_;
        v219 = v30._8_8_;
        v220 = v4._0_8_;
        v217 = v231;
        v218 = v30._0_8_;
        v214 = v27._8_8_;
        v215 = v230._0_8_;
        v216 = v41;
        v229 = v190;
        v227 = v196._0_8_;
        v228 = v196._8_8_;
        v225 = v29 as *mut *mut *mut *mut u64;
        v226 = v195;
        v221 = v31;
        v222 = v183;
        v223 = v184;
        v224 = v14;
        v172 = v47;
        v14 = *(&mut v51[(v56 as i64 * 0x2f + 699) * 8] as *mut *mut *mut *mut *mut u64);
        v29 = *(&mut v51[(v56 as i64 * 0x2f + 700) * 8] as *mut *mut *mut *mut *mut u64) as *mut *const ();
        v195 = *(&mut v51[(v56 as i64 * 0x2f + 0x2bd) * 8] as *mut *mut u8);
        v196._0_16_ = *(&mut v51[(v56 as i64 * 0x2f + 0x2be) * 8] as *mut [u8; 16]);
        v208 = v63;
        v209 = v47;
        memcpy(&mut v16,&mut v14,0x138);
        v126 = v142;
        v127 = v143;
        v128 = v144;
        v129 = v145;
        v130 = v146;
        v131 = v147;
        v132 = v148;
        v133 = v149;
        v120 = v136;
        v121 = v137;
        v122 = v138;
        v123 = v139;
        v124 = v140;
        v125 = v141;
        v184 = v164;
        v185 = v165 as *mut *mut *mut *mut u64;
        v186 = v166 as *mut *mut *mut *mut u64;
        v187 = v167 as *mut u8;
        v188 = v168;
        v189 = v169;
        v190 = v170;
        v177 = v156;
        v178 = v157 as *mut i64;
        v179 = v158;
        v180 = v159;
        v181 = v160;
        v182 = v161;
        v31 = v162;
        v183 = v163;
        v171 = ((v150 as u64) >> 8) as [u8; 7];
        v17 = v150 as u8;
        v172 = v151;
        v173 = v152;
        v174 = v153;
        v175._0_16_ = v154._0_16_;
        v176._0_16_ = v155._0_16_;
        __RNvXNtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB2_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1R_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillEINtB1N_12LastEntryKeyB2F_ENtNtBU_9allocator11RcAllocatorEKj10_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v32);
        v50 = __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView16reveal_file_pane(a0,a2,a3);
        v60 = *a3;
        if v50 & 1 != 0 {
          __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView20persist_panel_layout(a0,v60);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v60,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
        }
        v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v60 + 0x28,*((a0 + 0x31a0) as *mut u32),*((a0 + 0x31a4) as *mut u32));
        if SUB168(v5._0_16_,0) != 0 {
          (**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(v13);
          if v67 == 0x9ea52c65672c3a46 as *mut *mut *mut *mut *mut u64 && v13._0_8_ == 0x58e4a53c89d506e6 {
            v45 = a0 + 0x31a0;
            __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane12buffer_index(&mut v14,SUB168(v5._0_16_,0),v33);
            if v14 as u64 & 1 != 0 { // branch-flip
              v30._8_8_ = v195 as u64;
              v30._0_8_ = v29 as u64;
              v134 = ((v30 as u64) >> 8) as [u8; 7];
              v16 = 0;
              v28[0] = 0;
              v67 = v45 as *mut *mut *mut *mut *mut u64;
              v13._0_8_ = &mut v16 as [u8; 8];
              v43 = v28;
              v135 = a2;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v60,v45,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,v13,0x10950b1d0);
              if v28[0] & 1 != 0 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillECs8hsSsqM5tuH_9delta_app(&mut v17);
                /* kuna: unstructured goto to label_100451f1c */ panic!("kuna: unstructured goto to label_100451f1c");
              }
            }
            else {
              v47 = v175._8_8_;
              v63 = v176._0_8_;
              v4._8_8_ = v188;
              v4._0_8_ = v187 as u64;
              v30._8_8_ = v186 as u64;
              v30._0_8_ = v185 as u64;
              v191 = v189;
              v35._8_8_ = v181;
              v35._0_8_ = v180;
              v8 = v176._8_8_;
              v192 = v182;
              v34._8_8_ = v183 as u64;
              v34._0_8_ = v31;
              v193 = v184;
              if v184 != core::ptr::null_mut__ {
                v70 = &mut v183[v184 as i64] as *mut u8;
                v13._0_8_ = 0;
                v43 = v183;
                v32 = v184 as *mut *const ();
                v73 = 0;
                v72 = 1;
                v49 = core::ptr::null_mut__;
                v51 = v183;
                v58 = v183;
                loop {
                  v57 = &mut v58[1];
                  v59 = *v58 as u32;
                  if (*v58 as u8) <= 0xff {
                    if 0xe0 <= v59 { // branch-flip
                      v1 = v51[2] & 0x3f | (v51[1] & 0x3f) << 6;
                      if 0xf0 <= v59 { // branch-flip
                        v57 = &mut v51[4];
                        v59 = v51[3] & 0x3f | v1 << 6 | (v59 & 7) << 0x12;
                      }
                      else {
                        v57 = &mut v51[3];
                        v59 = v1 | (v59 & 0x1f) << 0xc;
                      }
                    }
                    else {
                      v57 = &mut v51[2];
                      v59 = v51[1] & 0x3f | (v59 & 0x1f) << 6;
                    }
                  }
                  v71 = &mut v57[v49 as i64 - v51 as i64] as *mut *mut *mut *mut u64;
                  if v59 != 0x60 {
                    v69 = ((v57 as u64) >> 8) as [u8; 7];
                    v68 = SUB81(v57,0);
                    v13._0_8_ = v71 as [u8; 8];
                    /* kuna: unstructured goto to label_1004526d8 */ panic!("kuna: unstructured goto to label_1004526d8");
                  }
                  v49 = v71;
                  v51 = v57;
                  v58 = v57;
                  if !(v57 as *mut *const () != v70) {
                    break;
                  }
                }
                v69 = ((v70 as u64) >> 8) as [u8; 7];
                v68 = SUB81(v70,0);
                v73 = 1;
                v49 = v184;
// label_1004526d8:
                v67 = v184 as *mut *mut *mut *mut *mut u64;
                v50 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_3str4iter5SplitNCNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB1w_16NativeThreadView10open_skills_0ENvMB12_e3lenENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB3c_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB1y_(v13,v49);
                if v50 <= 2 {
                  v50 = 2;
                }
                v52 = 1;
                __RNvMNtCshxvaOLs88l5_5alloc5sliceSh6repeatCs8hsSsqM5tuH_9delta_app(&mut v14,0x10774c9b4,1,v50 + 1);
                v54 = 0x10774c9b5;
                if v193 != core::ptr::null_mut__ {
                  v44 = *((v193 as i64 + v34._8_8_ + -1) as *mut u8) != 10;
                  v52 = v44 as u64;
                  if !v44 {
                    v54 = 1;
                  }
                }
                v134 = ((v54 as u64) >> 8) as [u8; 7];
                v16 = v54 as u8;
                v67 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut u64;
                v13._0_8_ = &mut v14 as [u8; 8];
                v43 = v34;
                v32 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                v69 = ((&mut v16 as u64) >> 8) as [u8; 7];
                v68 = SUB81(&mut v16,0);
                v70 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
                v71 = v35 as *mut u8;
                v74 = 0x10048;
                v73 = 0xad;
                v72 = 0x6c;
                v135 = v52;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v36,0x10774c9b6,v13);
                if v35._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35._8_8_,v35._0_8_,1);
                }
                v35._0_16_ = v36._0_16_;
                v192 = v194;
                if v14 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v14,1);
                }
              }
              v13._0_16_ = v35._0_16_;
              v43 = v192;
              __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient16create_ephemeralNtB7_6BufferNCNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB1y_16NativeThreadView10open_skills0_0EB1A_(&mut v16,*((a0 + 0x3100) as *mut i64) + 0x10,v13);
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v37,v63,v8);
              if v47 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v47,1);
              }
              v14 = core::ptr::null_mut__;
              v29 = 0x1 as *mut *const ();
              v195 = core::ptr::null_mut__;
              v43 = 0x60000020 as *mut u8;
              v67 = 0x109517808 as *mut *mut *mut *mut *mut u64;
              v13._0_8_ = &mut v14 as [u8; 8];
              if __RNvXs3_CswNYa5su7Pa_12agent_skillsNtB5_11SkillSourceNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v30,v13) != 0 {
                /* kuna: unstructured goto to label_100452ae8 */ panic!("kuna: unstructured goto to label_100452ae8");
              }
              v9 = v29 as *mut *mut *mut *mut u64;
              v49 = v14;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v38,v29,v195);
              if v49 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v49,1);
              }
              __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView28create_ephemeral_buffer_item(v13,*((a0 + 0x3178) as *mut u64),&mut v16,v33,v37,v38,a2,a3);
              memcpy(&mut v14,v13,0x168);
              v27._0_16_ = v90._0_16_;
              v230._0_16_ = v91._0_16_;
              v27._0_4_ = SUB164(v90._0_16_,0);
              v10 = v27._0_4_;
              v27._4_4_ = SUB164(v90._0_16_,4);
              v11 = v27._4_4_;
              v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v60 + 0x28,v10,v11);
              if SUB168(v5._0_16_,0) == 0 {
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,0x109507858); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              (**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(v13);
              if v67 != 0xf3efbf1d17c819b3 as *mut *mut *mut *mut *mut u64 || v13._0_8_ != 0x752fbe3d67108bf1 {
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,0x109507858);
              }
              __RNvXsg_CsjU9zNRQX3kr_7editor6NtB5_6EditorNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v28,SUB168(v5._0_16_,0),v60);
              memcpy(v13,&mut v14,0x168);
              v39 = 0;
              v233 = &mut v39;
              v40 = v13;
              v232 = v45;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v60,v45,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v40,0x10950b1f8);
              if v39 & 1 != 0 {
                if v13._0_8_ != 2 {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6GMvA002GQE_4pane10OpenBufferECs8hsSsqM5tuH_9delta_app(v13);
                }
                __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v28,a2,v60);
                __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28);
                v60 = *v41;
                *v41 = v60 + -1;
                LORelease();
                if v60 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v41);
                }
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v27);
                if v27._8_8_ != -1 {
                  v60 = *((v27._8_8_ + 8) as *mut i64);
                  *((v27._8_8_ + 8) as *mut i64) = v60 + -1;
                  LORelease();
                  if v60 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,0x50,8);
                  }
                }
                if v34._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._8_8_,v34._0_8_,1);
                }
                v50 = v30._0_8_ ^ 0x8000000000000000;
                if 0 <= (v30._0_8_ as i64) {
                  v50 = 2;
                }
                if v50 != 0 {
                  if v50 != 1 { // branch-flip
                    v55 = v30;
                    v50 = v30._0_8_;
                  }
                  else {
                    v55 = (v30 as u64 | 8) as *mut u8;
                    v50 = v30._8_8_;
                  }
                  if v50 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v55[8] as *mut u64),v50,1);
                  }
                }
                if v177 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v178,v177,1);
                }
                if (CONCAT71(v171,v17) != 0 && (v172 != 0)) {
                  (**((v172 + 0x20) as *mut *mut *const ()))(v175._0_8_,v173,v174);
                }
                /* kuna: unstructured goto to label_100451f1c */ panic!("kuna: unstructured goto to label_100451f1c");
              }
            }
            /* kuna: unstructured goto to label_100452b0c */ panic!("kuna: unstructured goto to label_100452b0c");
          }
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,0x109507858);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,0x109507858);
      }
      __RNvNtCs5yj3heXl1W2_12delta_common10thread_url16parse_thread_url(&mut v12,v3._8_8_,v64);
      if v19 == 0x2 {
        __RNvXs_NtCs5yj3heXl1W2_12delta_common12commit_linksNtB4_10CommitLinkNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v20,v3._8_8_,v64);
        if v20[0] != -1 {
          v6[0xf] = 0;
          v6._0_15_ = v13._1_15_;
          v13._0_16_ = v6._0_16_ << 8;
          __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView24open_commit_diff_in_pane(&mut v12,a0,v20,v13,0);
          __RNvXNtCsknDSj2gI8Pz_4gpui8executorINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEINtB2_7TaskExtuB1Q_E18detach_and_log_errCs8hsSsqM5tuH_9delta_app(&mut v12,*a3,0x109516968);
          /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
        }
        __RNvXs0_NtCs5yj3heXl1W2_12delta_common14worktree_linksNtB5_12WorktreeLinkNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v13,v3._8_8_,v64);
        if v13._0_8_ == 0xffffffffffffffff {
          if 2 <= dat_109a3e0f8 {
            v12 = v3 as *mut *mut *mut *mut *mut u64;
            v103 = 0x10048ad;
            v19 = b'l';
            v67 = 0x23 as *mut *mut *mut *mut *mut u64;
            v13._0_8_ = 0x107398233;
            v43 = 0x107398233 as *mut u8;
            v32 = 0x23 as *mut *const ();
            v69 = 0x1095169;
            v68 = 0x80;
            __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs8hsSsqM5tuH_9delta_app(0x1093508f5,&mut v12,2,v13,0);
          }
          /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
        }
        v112 = v83;
        v113 = v84;
        v114 = v85;
        v115 = v86;
        v116 = v87;
        v117 = v88;
        v118 = v89;
        v119 = v23[0];
        v104 = v75;
        v105 = v76;
        v106 = v77;
        v107 = v78;
        v108 = v79;
        v109 = v80;
        v110 = v81;
        v111 = v82;
        v12 = v13._0_8_ as *mut *mut *mut *mut *mut u64;
        v103 = SUB167(v13._0_16_,9);
        v19 = SUB161(v13._0_16_,8);
        v21._8_8_ = v32 as u64;
        v21._0_8_ = v43 as u64;
        v2._1_7_ = v69;
        v2[0] = v68;
        v2._8_8_ = v70 as u64;
        __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView18open_worktree_link(a0,&mut v12,0,a2,a3);
        if v12 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
        }
        v47 = CONCAT71(v103,v19);
        v48 = v12;
        /* kuna: unstructured goto to label_100452094 */ panic!("kuna: unstructured goto to label_100452094");
      }
      v43 = CONCAT71(v103,v19) as *mut u8;
      v67 = v12;
      v32 = v21._0_8_ as *mut *const ();
      v69 = SUB167(v21._0_16_,9);
      v68 = SUB161(v21._0_16_,8);
      v71 = SUB168(v2._0_16_,8);
      v70 = SUB168(v2._0_16_,0);
      v47 = 2;
    }
    v13._0_8_ = v47 as [u8; 8];
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewE4emitNtBV_21NativeThreadViewEventEBX_(a3,v13);
    /* kuna: unstructured goto to label_10045209c */ panic!("kuna: unstructured goto to label_10045209c");
  }
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v13,a0);
  v60 = **((a0 + 0x3178) as *mut *mut i64);
  **((a0 + 0x3178) as *mut *mut i64) = v60 + 1;
  if v60 < 0 {
    (*(SoftwareBreakpoint(1,0x100452b1c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v99 = a0 + 0x31a0;
  v60 = *a3;
  v103 = ((v3 as u64) >> 8) as [u8; 7];
  v19 = v3 as u8;
  v15 = &mut v12 as *mut *mut *mut *mut *mut u64;
  v21._8_8_ = a2;
  v21._0_8_ = *((a0 + 0x3178) as *mut u64);
  v14 = core::ptr::null_mut__;
  v100 = &mut v14 as *mut *mut *mut *mut u64;
  v12 = v13 as *mut *mut *mut *mut *mut u64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v60,v99,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v15,0x10950af50);
  if v14 as u64 & 1 != 0 {
    v49 = v29 as *mut *mut *mut *mut u64;
    if v12 != core::ptr::null_mut__ {
      v45 = *(v21._0_8_ as *mut i64);
      *(v21._0_8_ as *mut i64) = v45 + -1;
      LORelease();
      if v45 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCscs23McpvJh7_8language17language_registry16LanguageRegistryE9drop_slowBK_(v21);
      }
    }
    if v49 != core::ptr::null_mut__ { // branch-flip
      v14 = v49;
      v12 = &mut v14;
      v103 = 0x106ce48;
      v19 = 0xac;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v22,0x10774ca85,&mut v12);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v12,v22,0x109516998);
      v99 = a0 + 0x30d8;
      v16 = 0;
      v100 = &mut v16 as *mut *mut *mut *mut u64;
      v15 = &mut v12 as *mut *mut *mut *mut *mut u64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v60,v99,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,&mut v15,0x10950c198);
      if v16 & 1 == 0 {
        /* kuna: unstructured goto to label_100452b0c */ panic!("kuna: unstructured goto to label_100452b0c");
      }
      if v12 != 0x2 as *mut *mut *mut *mut *mut u64 || CONCAT71(v103,v19) != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8hsSsqM5tuH_9delta_app(&mut v12);
      }
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v14);
    }
    else {
      if __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView16reveal_file_pane(a0,a2,a3) & 1 != 0 {
        __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView20persist_panel_layout(a0,v60);
      }
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v60,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v13);
// label_10045209c:
    if v3._0_8_ as *mut *mut *mut *mut u64 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._8_8_,v3._0_8_,1);
    }
    if *a1 > 0x18 {
      v53 = *(&mut a1[8] as *mut *mut i64);
      v60 = *v53;
      *v53 = v60 + -1;
      LORelease();
      if v60 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut a1[8]);
        return;
      }
      return;
    }
    return;
  }
// label_100452b0c:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8);
  (*(SoftwareBreakpoint(1,0x100452b1c) as *mut *const ()))();
  return;
}
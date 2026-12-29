// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1051a9a08
// Symbol: __RINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB6_14ThreadSnapshot26resolve_trailing_draft_runuEB8_
// Demangled: <thread::transcript_index::ThreadSnapshot>::resolve_trailing_draft_run::<()>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB6_14ThreadSnapshot26resolve_trailing_draft_runuEB8_(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: *mut [u8; 16]; // x22
  let mut v2: *mut u64; // x21
  let mut v3: *mut i64; // stack - 0x170 | stack - 0x3978 | x26 | x8
  let mut v4: u32; // stack - 0x1a0 | w8
  let mut v5: u32; // s0 | w10
  let mut v6: [u8; 16]; // q1 | stack - 0x2d3 | stack - 0x2e0
  let mut v7: [u8; 16]; // q0 | stack - 0x168 | stack - 0x213 | stack - 0x218 | stack - 0x2c0 | stack - 0x2e0 | x1:x0
  let mut v8: [u8; 16]; // q0 | stack - 0x168 | stack - 0x213 | stack - 0x218
  let mut v9: [u8; 16]; // q0 | stack - 0x193 | stack - 0x198 | stack - 0x199 | stack - 0x19d | stack - 0x19f | stack - 0x1a0 | stack - 0x2b3 | stack - 0x2b8
  let mut v10: [u8; 16]; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x280
  let mut v11: [u8; 16]; // q1 | stack - 0x148 | stack - 0x150 | stack - 0x270
  let mut v12: *mut u32; // stack - 0x3970 | x24
  let mut v13: *mut i64; // stack - 0x180 | x25
  let mut v14: u8; // stack - 0x36d0 | w26 | w9
  let mut v15: *mut i64; // d0 | stack - 0x180 | stack - 0x3650 | stack - 0x3e0 | w10 | w8 | x25 | x8
  let mut v16: u64; // stack - 0x39d0
  let mut v17: u64; // d0 | stack - 0x3757 | stack - 0x3920 | w9
  let mut v18: i64; // stack - 0x4b0 | x8 | x9
  let mut v19: [u8; 16]; // q0 | ram 0x1098acaf0 | stack - 0x480 | x20 | x25 | x28 | x9
  let mut v20: *mut i64; // d0 | stack - 0x180 | stack - 0x2a0
  let mut v21: [u8; 16]; // d0 | d1 | q0 | q1 | q6 | stack - 0x100 | stack - 0x170 | stack - 0x3d8 | stack - 0x3e0 | stack - 0xf8 | w8 | x8
  let mut v22: *mut i64; // d1 | stack - 0x170 | stack - 0x3980 | stack - 0x39a0 | stack - 0x3d0 | x12 | x26 | x8 | x9
  let mut v23: u8; // stack - 0x1a0 | stack - 0x220 | w24 | w8
  let mut v24: i64; // d2 | q0 | stack - 0x158 | stack - 0x1f8 | stack - 0x210 | x8
  let mut v25: u8; // stack - 0x220 | w8
  let mut v26: i64; // stack - 0x498 | x8
  let mut v27: u64; // q0 | stack - 0x36a7 | stack - 0x38f8
  let mut v28: [i64; 7]; // d0 | d1 | q0 | q1 | stack - 0x3620
  let mut v29: [u64; 107]; // stack - 0x33b8
  let mut v30: bool; // tmpzr | w21 | w24 | zr
  let mut v31: u32; // w0 | w8
  let mut v32: *mut [u8; 16]; // stack - 0x3990 | x0 | x24
  let mut v33: u64; // x0 | x10 | x8 | x9
  let mut v34: *mut i64; // x25 | x8
  let mut v35: u64; // stack - 0x2b3 | stack - 0x2d3 | stack - 0x478 | x0 | x28 | x8
  let mut v36: *mut u64; // x8
  let mut v37: *mut i64; // stack - 0x178 | stack - 0x3978 | x0 | x1 | x11 | x24 | x25 | x8 | x9
  let mut v38: u64; // x23 | x9
  let mut v39: *mut u8; // stack - 0x3950 | x14 | x24 | x25 | x26 | x8 | x9
  let mut v40: *mut u8; // stack - 0x3950 | x14 | x24 | x25 | x26 | x8
  let mut v41: i64; // stack - 0x490 | x10 | x22 | x24
  let mut v42: *mut i64; // stack - 0x178 | stack - 0x3650 | stack - 0x3948 | x20 | x25 | x28
  let mut v43: *mut u8; // x14 | x25
  let mut v44: u8; // w26
  let mut v45: u32; // stack - 0x3950 | w26
  let mut v46: i64; // stack - 0x36c8 | stack - 0x488 | stack - 0x4a0 | stack - 0x4a8 | tmp_ldxn | x22 | x24 | x27 | x8
  let mut v47: [u8; 16]; // d0 | q0
  let mut v48: i64; // d0 | q1 | ram 0x1098acb08 | stack - 0x468 | x1 | x20 | x26
  let mut v49: i64; // d0 | tmp_ldxn | x8
  let mut v50: u8; // h0 | stack - 0x1a0 | stack - 0x220 | w22 | w24 | w8
  let mut v51: u8; // s0
  let mut v52: u8; // s0
  let mut v53: u32; // stack - 0x39c4 | w10 | w8
  let mut v54: i64; // stack - 0x39c0 | x8 | x9
  let mut v55: i64; // stack - 0x39b8 | x8
  let mut v56: i64; // stack - 0x39b0 | x10 | x9
  let mut v57: u32; // stack - 0x39a4 | w9
  let mut v58: *mut i64; // stack - 0x170 | stack - 0x39a0 | x10 | x12 | x8 | x9
  let mut v59: *mut i64; // stack - 0x178 | stack - 0x3994 | stack - 0x3998 | w9 | x0 | x11 | x9
  let mut v60: *mut [u8; 16]; // stack - 0x3990 | stack - 0xf8 | x0 | x24 | x8
  let mut v61: *mut i64; // stack - 0x170 | stack - 0x178 | stack - 0x3978 | stack - 0x3988 | x10 | x26 | x8 | x9
  let mut v62: *mut i64; // stack - 0x170 | stack - 0x3980 | x8 | x9
  let mut v63: *mut i64; // stack - 0x100 | stack - 0x3978 | x1 | x24 | x25 | x8 | x9
  let mut v64: *mut u32; // stack - 0x3970 | x24 | x9
  let mut v65: u32; // stack - 0x3964 | w9
  let mut v66: i64; // stack - 0x3960 | x9
  let mut v67: i64; // stack - 0x36f7 | stack - 0x3958 | x10 | x8
  let mut v68: *mut u8; // stack - 0x394c | stack - 0x3950 | w26 | x14 | x24 | x25 | x26 | x8 | x9
  let mut v69: *mut i64; // stack - 0x3650 | stack - 0x3948 | x25 | x28
  let mut v70: i64; // stack - 0x3940 | stack - 0x4b0 | x10 | x11 | x8 | x9
  let mut v71: i64; // stack - 0x3938 | stack - 0x488 | w9 | x10 | x8
  let mut v72: i64; // stack - 0x3930 | stack - 0x4a0 | x10 | x24 | x9
  let mut v73: i64; // stack - 0x3928 | stack - 0x498 | w9 | x8
  let mut v74: u64; // d0 | stack - 0x3757 | stack - 0x3920
  let mut v75: u64; // q0 | stack - 0x3918
  let mut v76: u64; // d1 | stack - 0x3747 | stack - 0x3910
  let mut v77: u64; // q1 | stack - 0x373f | stack - 0x3908
  let mut v78: u64; // d0 | stack - 0x36af | stack - 0x3900
  let mut v79: u64; // q0 | stack - 0x36a7 | stack - 0x38f8
  let mut v80: u64; // d1 | stack - 0x369f | stack - 0x38f0
  let mut v81: u64; // q1 | stack - 0x3697 | stack - 0x38e8
  let mut v82: u64; // d0 | stack - 0x368f | stack - 0x38e0
  let mut v83: u64; // q0 | stack - 0x3687 | stack - 0x370f | stack - 0x38d8
  let mut v84: u64; // d1 | stack - 0x367f | stack - 0x3707 | stack - 0x38d0
  let mut v85: u64; // q1 | stack - 0x3677 | stack - 0x36ff | stack - 0x38c8
  let mut v86: i64; // d0 | stack - 0x366f | stack - 0x38c0
  let mut v87: [u8; 7]; // stack - 0x3667 | stack - 0x38b8
  let mut v88: u8; // stack - 0x3660 | stack - 0x38b1
  let mut v89: [u8; 7]; // stack - 0x365f | stack - 0x38b0
  let mut v90: i64; // q0 | stack - 0x3658 | stack - 0x38a9
  let mut v91: i64; // d0 | d1 | stack - 0x3648 | stack - 0x38a0
  let mut v92: i64; // q0 | q1 | stack - 0x3640 | stack - 0x3898
  let mut v93: i64; // d0 | d1 | stack - 0x3638 | stack - 0x3890
  let mut v94: i64; // q0 | q1 | stack - 0x3630 | stack - 0x3888
  let mut v95: i64; // d0 | d1 | stack - 0x3628 | stack - 0x3880
  let mut v96: i64; // q0 | q1 | stack - 0x3620 | stack - 0x3878
  let mut v97: i64; // d0 | d1 | stack - 0x3618 | stack - 0x3870
  let mut v98: i64; // q0 | q1 | stack - 0x3610 | stack - 0x3868
  let mut v99: i64; // d0 | d1 | stack - 0x3608 | stack - 0x3860
  let mut v100: i64; // q0 | q1 | stack - 0x3600 | stack - 0x3858
  let mut v101: i64; // d0 | d1 | stack - 0x35f8 | stack - 0x3850
  let mut v102: i64; // q0 | q1 | stack - 0x35f0 | stack - 0x3848
  let mut v103: i64; // d0 | d1 | stack - 0x35e8 | stack - 0x3840
  let mut v104: i64; // q0 | q1 | stack - 0x35e0 | stack - 0x3838
  let mut v105: i64; // d0 | d1 | stack - 0x35d8 | stack - 0x3830
  let mut v106: i64; // q0 | q1 | stack - 0x35d0 | stack - 0x3828
  let mut v107: i64; // d0 | d1 | stack - 0x35c8 | stack - 0x3820
  let mut v108: i64; // q0 | q1 | stack - 0x35c0 | stack - 0x3818
  let mut v109: i64; // d0 | d1 | stack - 0x35b8 | stack - 0x3810
  let mut v110: i64; // q0 | q1 | stack - 0x35b0 | stack - 0x3808
  let mut v111: i64; // d0 | stack - 0x35a8 | stack - 0x3800
  let mut v112: i64; // q0 | stack - 0x35a0 | stack - 0x37f8
  let mut v113: i64; // d1 | stack - 0x3598 | stack - 0x37f0
  let mut v114: i64; // q1 | stack - 0x3590 | stack - 0x37e8
  let mut v115: i64; // d0 | stack - 0x3588 | stack - 0x37e0
  let mut v116: i64; // q0 | stack - 0x3580 | stack - 0x37d8
  let mut v117: i64; // d1 | stack - 0x3578 | stack - 0x37d0
  let mut v118: i64; // q1 | stack - 0x3570 | stack - 0x37c8
  let mut v119: i64; // d0 | stack - 0x3568 | stack - 0x37c0
  let mut v120: i64; // q0 | stack - 0x3560 | stack - 0x37b8
  let mut v121: i64; // d1 | stack - 0x3558 | stack - 0x37b0
  let mut v122: i64; // q1 | stack - 0x3550 | stack - 0x37a8
  let mut v123: i64; // d0 | stack - 0x3548 | stack - 0x37a0
  let mut v124: i64; // q0 | stack - 0x3540 | stack - 0x3798
  let mut v125: i64; // d1 | stack - 0x3538 | stack - 0x3790
  let mut v126: i64; // q1 | stack - 0x3530 | stack - 0x3788
  let mut v127: i64; // d0 | stack - 0x3528 | stack - 0x3780
  let mut v128: i64; // q0 | stack - 0x3520 | stack - 0x3778
  let mut v129: i64; // d1 | stack - 0x3518 | stack - 0x3770
  let mut v130: i64; // q1 | stack - 0x3510 | stack - 0x3768
  let mut v131: u8; // stack - 0x36d0 | stack - 0x3758 | w26
  let mut v132: u64; // d1 | stack - 0x3747 | stack - 0x3910
  let mut v133: u64; // q1 | stack - 0x373f | stack - 0x3908
  let mut v134: u64; // d0 | stack - 0x368f | stack - 0x3717 | stack - 0x38e0
  let mut v135: [u8; 7]; // stack - 0x370f
  let mut v136: u8; // stack - 0x3708
  let mut v137: [u8; 7]; // stack - 0x3707
  let mut v138: u8; // stack - 0x3700
  let mut v139: [u8; 7]; // stack - 0x36ff
  let mut v140: u8; // stack - 0x36f8 | w9
  let mut v141: i64; // d0 | stack - 0x366f | stack - 0x36f7 | stack - 0x38c0 | x10 | x9
  let mut v142: [u8; 7]; // stack - 0x3667 | stack - 0x36ef | stack - 0x38b8
  let mut v143: u8; // stack - 0x3660 | stack - 0x36e8 | stack - 0x38b1
  let mut v144: i32; // stack - 0x36e7 | w13
  let mut v145: [u8; 3]; // stack - 0x36e3
  let mut v146: i64; // q0 | stack - 0x3658 | stack - 0x36e0 | stack - 0x38a9 | w9
  let mut v147: *mut i64; // stack - 0x3650 | stack - 0x36d8 | x25
  let mut v148: [u8; 7]; // stack - 0x36cf
  let mut v149: u8; // stack - 0x36c8
  let mut v150: [u8; 7]; // stack - 0x36c7
  let mut v151: u8; // stack - 0x36c0
  let mut v152: [u8; 7]; // stack - 0x36bf
  let mut v153: u32; // stack - 0x36b8 | w8
  let mut v154: [u8; 5]; // stack - 0x36b4
  let mut v155: u64; // d0 | stack - 0x36af | stack - 0x3900
  let mut v156: u64; // d1 | stack - 0x369f | stack - 0x38f0
  let mut v157: u64; // q1 | stack - 0x3697 | stack - 0x38e8
  let mut v158: u64; // d0 | stack - 0x368f | stack - 0x38e0
  let mut v159: u64; // q0 | stack - 0x3687 | stack - 0x370f | stack - 0x38d8
  let mut v160: u64; // d1 | stack - 0x367f | stack - 0x3707 | stack - 0x38d0
  let mut v161: u64; // q1 | stack - 0x3677 | stack - 0x36ff | stack - 0x38c8
  let mut v162: i64; // d0 | stack - 0x366f | stack - 0x38c0
  let mut v163: [u8; 7]; // stack - 0x3667 | stack - 0x38b8
  let mut v164: u8; // stack - 0x3660 | stack - 0x38b1
  let mut v165: [u8; 7]; // stack - 0x365f | stack - 0x38b0
  let mut v166: i64; // q0 | stack - 0x3658 | stack - 0x38a9
  let mut v167: *mut i64; // stack - 0x3650 | x25
  let mut v168: i64; // d0 | stack - 0x3648
  let mut v169: i64; // q0 | stack - 0x3640
  let mut v170: i64; // d1 | stack - 0x3638
  let mut v171: i64; // q1 | stack - 0x3630
  let mut v172: i64; // d0 | stack - 0x3628
  let mut v173: i64; // d0 | stack - 0x35e8
  let mut v174: i64; // q0 | stack - 0x35e0
  let mut v175: i64; // d1 | stack - 0x35d8
  let mut v176: i64; // q1 | stack - 0x35d0
  let mut v177: i64; // d0 | stack - 0x35c8
  let mut v178: i64; // q0 | stack - 0x35c0
  let mut v179: i64; // d1 | stack - 0x35b8
  let mut v180: i64; // q1 | stack - 0x35b0
  let mut v181: i64; // d0 | stack - 0x35a8
  let mut v182: i64; // q0 | stack - 0x35a0
  let mut v183: i64; // d1 | stack - 0x3598
  let mut v184: i64; // q1 | stack - 0x3590
  let mut v185: i64; // d0 | stack - 0x3588
  let mut v186: i64; // q0 | stack - 0x3580
  let mut v187: i64; // d1 | stack - 0x3578
  let mut v188: i64; // q1 | stack - 0x3570
  let mut v189: i64; // d0 | stack - 0x3568
  let mut v190: i64; // q0 | stack - 0x3560
  let mut v191: i64; // d1 | stack - 0x3558
  let mut v192: i64; // q1 | stack - 0x3550
  let mut v193: i64; // d0 | stack - 0x3548
  let mut v194: i64; // q0 | stack - 0x3540
  let mut v195: i64; // d1 | stack - 0x3538
  let mut v196: i64; // q1 | stack - 0x3530
  let mut v197: i64; // d0 | stack - 0x3528
  let mut v198: i64; // q0 | stack - 0x3520
  let mut v199: i64; // d1 | stack - 0x3518
  let mut v200: i64; // q1 | stack - 0x3510
  let mut v201: u64; // stack - 0x3060
  let mut v202: u64; // stack - 0x2060
  let mut v203: u64; // stack - 0x1060
  let mut v204: i64; // stack - 0x4a8 | x27 | x8
  let mut v205: i64; // stack - 0x4a0 | x10 | x24 | x8
  let mut v206: i64; // stack - 0x490 | x24 | x8
  let mut v207: i64; // stack - 0x488 | x22 | x8
  let mut v208: u64; // d1 | ram 0x1098acb00 | stack - 0x470
  let mut v209: i64; // q1 | ram 0x1098acb08 | stack - 0x468 | x26
  let mut v210: i64; // d0 | stack - 0x460
  let mut v211: i64; // q0 | stack - 0x458
  let mut v212: i64; // d1 | stack - 0x450
  let mut v213: i64; // q1 | stack - 0x448
  let mut v214: [u8; 16]; // q0 | stack - 0x440
  let mut v215: [u8; 16]; // q1 | stack - 0x430
  let mut v216: i64; // d0 | stack - 0x420
  let mut v217: i64; // q0 | stack - 0x418
  let mut v218: i64; // d1 | stack - 0x410
  let mut v219: i64; // q1 | stack - 0x408
  let mut v220: i64; // d0 | stack - 0x400
  let mut v221: i64; // q0 | stack - 0x3f8
  let mut v222: i64; // d1 | stack - 0x3f0
  let mut v223: i64; // q1 | stack - 0x3e8
  let mut v224: [u8; 16]; // d0 | d1 | q0 | q1 | q4 | stack - 0x3c8 | stack - 0x3d0 | stack - 0xe8 | stack - 0xf0 | x8
  let mut v225: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x158 | stack - 0x160 | stack - 0x1f8 | stack - 0x200 | stack - 0x3c0 | stack - 0xd8 | stack - 0xe0
  let mut v226: [u8; 16]; // d1 | d3 | q1 | q3 | stack - 0x1f0 | stack - 0x3b0 | stack - 0xc8 | stack - 0xd0
  let mut v227: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x398 | stack - 0x3a0 | stack - 0xb8 | stack - 0xc0
  let mut v228: [u8; 16]; // d0 | d1 | q0 | q1 | q2 | stack - 0x128 | stack - 0x130 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x388 | stack - 0x390 | stack - 0xa8 | stack - 0xb0
  let mut v229: [u8; 16]; // d0 | q0 | q2 | q5 | stack - 0x118 | stack - 0x120 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x378 | stack - 0x380 | stack - 0xa0
  let mut v230: [u8; 16]; // d1 | q0 | q1 | q3 | stack - 0x108 | stack - 0x110 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x368 | stack - 0x370 | stack - 0x90
  let mut v231: *mut i64; // d0 | stack - 0x360
  let mut v232: *mut [u8; 16]; // q0 | stack - 0x358
  let mut v233: u64; // d1 | stack - 0x350 | stack - 0x3d0 | stack - 0xf0
  let mut v234: u64; // q1 | stack - 0x348 | stack - 0x3c8 | stack - 0xe8
  let mut v235: u64; // d0 | d2 | stack - 0x340 | stack - 0x3c0 | stack - 0xe0
  let mut v236: u64; // q0 | q2 | stack - 0x338 | stack - 0x3b8 | stack - 0xd8
  let mut v237: u64; // d1 | d3 | stack - 0x330 | stack - 0x3b0 | stack - 0xd0
  let mut v238: u64; // q1 | q3 | stack - 0x328 | stack - 0x3a8 | stack - 0xc8
  let mut v239: u64; // d0 | stack - 0x320 | stack - 0x3a0 | stack - 0xc0
  let mut v240: u64; // q0 | stack - 0x318 | stack - 0x398 | stack - 0xb8
  let mut v241: u64; // d1 | stack - 0x310 | stack - 0x390 | stack - 0xb0
  let mut v242: u64; // q1 | stack - 0x308 | stack - 0x388 | stack - 0xa8
  let mut v243: u64; // d0 | d1 | stack - 0x300 | stack - 0xa0
  let mut v244: u64; // q0 | q1 | stack - 0x2f8 | stack - 0x378 | stack - 0x98
  let mut v245: u64; // d0 | d1 | stack - 0x2f0 | stack - 0x90
  let mut v246: u64; // q0 | q1 | stack - 0x2e8 | stack - 0x368 | stack - 0x88
  let mut v247: [u8; 13]; // stack - 0x2e0
  let mut v248: [u8; 3]; // stack - 0x2b3 | stack - 0x2d3
  let mut v249: [u8; 5]; // stack - 0x2b0 | stack - 0x2d0
  let mut v250: u64; // d0 | stack - 0x1a0 | stack - 0x2c0
  let mut v251: [u8; 5]; // stack - 0x2b8
  let mut v252: [u8; 3]; // stack - 0x2b3 | stack - 0x2d3
  let mut v253: [u8; 5]; // stack - 0x2b0 | stack - 0x2d0
  let mut v254: *mut i64; // q0 | stack - 0x178 | stack - 0x298
  let mut v255: *mut i64; // d1 | stack - 0x170 | stack - 0x290
  let mut v256: *mut i64; // q1 | stack - 0x168 | stack - 0x288
  let mut v257: i64; // d0 | stack - 0x140 | stack - 0x260
  let mut v258: i64; // q0 | stack - 0x138 | stack - 0x258
  let mut v259: i64; // d1 | stack - 0x130 | stack - 0x250
  let mut v260: i64; // q1 | stack - 0x128 | stack - 0x248
  let mut v261: i64; // d0 | stack - 0x120 | stack - 0x240
  let mut v262: i64; // q0 | stack - 0x118 | stack - 0x238
  let mut v263: i64; // d1 | stack - 0x110 | stack - 0x230
  let mut v264: i64; // q1 | stack - 0x108 | stack - 0x228
  let mut v265: [u8; 7]; // stack - 0x21f
  let mut v266: [u8; 5]; // stack - 0x218
  let mut v267: [u8; 3]; // stack - 0x213
  let mut v268: [u8; 5]; // stack - 0x210
  let mut v269: [u8; 3]; // stack - 0x20b
  let mut v270: *mut i64; // q1 | q4 | stack - 0x168 | stack - 0x208 | stack - 0x3c8
  let mut v271: i64; // d0 | d1 | stack - 0x148 | stack - 0x160 | stack - 0x200
  let mut v272: i64; // q0 | q1 | stack - 0x140 | stack - 0x158 | stack - 0x1f8
  let mut v273: [u8; 16]; // d0 | d1 | q0 | q1 | q7 | stack - 0x130 | stack - 0x138 | stack - 0x148 | stack - 0x150 | stack - 0x1e8 | stack - 0x1f0
  let mut v274: i64; // d0 | d1 | d2 | stack - 0x128 | stack - 0x140 | stack - 0x1e0 | stack - 0x3a0
  let mut v275: i64; // q0 | q1 | q2 | stack - 0x120 | stack - 0x138 | stack - 0x1d8 | stack - 0x398
  let mut v276: i64; // d0 | d1 | d2 | stack - 0x118 | stack - 0x130 | stack - 0x1d0 | stack - 0x390
  let mut v277: i64; // q0 | q1 | q2 | stack - 0x110 | stack - 0x128 | stack - 0x1c8 | stack - 0x388
  let mut v278: i64; // d0 | stack - 0x108 | stack - 0x120 | stack - 0x1c0 | stack - 0x380 | x8
  let mut v279: i64; // q0 | stack - 0x118 | stack - 0x1b8 | stack - 0x378
  let mut v280: i64; // d1 | d4 | stack - 0x110 | stack - 0x1b0 | stack - 0x370
  let mut v281: i64; // q1 | q4 | stack - 0x108 | stack - 0x1a8 | stack - 0x368
  let mut v282: u16; // stack - 0x19f
  let mut v283: u32; // stack - 0x19d | w8
  let mut v284: u8; // stack - 0x199
  let mut v285: [u8; 5]; // stack - 0x198 | stack - 0x218 | stack - 0x2b8
  let mut v286: [u8; 3]; // stack - 0x193 | stack - 0x213 | stack - 0x2b3
  let mut v287: [u8; 5]; // stack - 0x190 | stack - 0x210 | stack - 0x2b0
  let mut v288: *mut i64; // q0 | stack - 0x178 | stack - 0x3998 | stack - 0x3d8 | x0 | x11 | x25 | x9
  let mut v289: *mut i64; // d1 | q1 | stack - 0x168 | stack - 0x208 | stack - 0x220 | stack - 0x3c8 | x0 | x24
  let mut v290: i64; // d0 | q1 | stack - 0x160 | stack - 0x200 | stack - 0x218 | stack - 0x3d0 | x8
  let mut v291: u64; // d1 | q2 | stack - 0x150 | stack - 0x1f0 | stack - 0x208
  let mut v292: u64; // d1 | q1 | stack - 0x148 | stack - 0x1e8 | stack - 0x200
  let mut v293: i64; // d0 | q1 | stack - 0x140 | stack - 0x1e0 | stack - 0x1f8 | stack - 0x3a0
  let mut v294: i64; // d0 | q0 | stack - 0x138 | stack - 0x1d8 | stack - 0x1f0 | stack - 0x398
  let mut v295: i64; // d1 | q0 | stack - 0x130 | stack - 0x1d0 | stack - 0x1e8 | stack - 0x390
  let mut v296: i64; // d0 | d1 | q1 | stack - 0x128 | stack - 0x1c8 | stack - 0x1e0 | stack - 0x388
  let mut v297: i64; // d0 | q0 | q1 | stack - 0x120 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x380
  let mut v298: i64; // d2 | q0 | stack - 0x118 | stack - 0x1b8 | stack - 0x1d0 | stack - 0x378
  let mut v299: i64; // d1 | q2 | stack - 0x110 | stack - 0x1b0 | stack - 0x1c8 | stack - 0x370
  let mut v300: i64; // q1 | stack - 0x108 | stack - 0x1a8 | stack - 0x1c0 | stack - 0x368 | x8
  let mut v301: *mut i64; // stack - 0x100 | x8
  let mut v302: *mut [u8; 16]; // stack - 0xf8 | x8
  let mut v303: u64; // d0 | d1 | stack - 0x3d0 | stack - 0xf0
  let mut v304: u64; // q0 | q1 | stack - 0x3c8 | stack - 0xe8
  let mut v305: u64; // d0 | d2 | stack - 0x3c0 | stack - 0xe0
  let mut v306: u64; // q0 | q2 | stack - 0x3b8 | stack - 0xd8
  let mut v307: u64; // d1 | d3 | stack - 0x3b0 | stack - 0xd0
  let mut v308: u64; // q1 | q3 | stack - 0x3a8 | stack - 0xc8
  let mut v309: u64; // d0 | d1 | stack - 0x3a0 | stack - 0xc0
  let mut v310: u64; // q0 | q1 | stack - 0x398 | stack - 0xb8
  let mut v311: u64; // d0 | d1 | stack - 0x390 | stack - 0xb0
  let mut v312: u64; // q0 | q1 | stack - 0x388 | stack - 0xa8
  let mut v313: [u8; 16]; // d1 | q1 | q2 | stack - 0x378 | stack - 0x380 | stack - 0xa0
  let mut v314: [u8; 16]; // d0 | q0 | q3 | stack - 0x368 | stack - 0x370 | stack - 0x90
  let mut v315: *mut i64; // d0 | stack - 0x360 | stack - 0x80
  let mut v316: *mut [u8; 16]; // q0 | stack - 0x358 | stack - 0x78
  
  v203 = 0;
  v202 = 0;
  v201 = 0;
  v16 = 0;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot25trailing_draft_boundaries(&mut v14,a1);
  v45 = v14 as u32;
  v82 = v158;
  v83 = v159;
  v84 = v160;
  v85 = v161;
  v86 = v162;
  v87 = v163;
  v89 = v165;
  v88 = v164;
  v90 = v166;
  v74 = CONCAT17(v149,v148);
  v75 = CONCAT17(v151,v150);
  v76 = CONCAT17(v153 as u8,v152);
  v77 = CONCAT53(v154,v153._1_3_);
  v78 = v155;
  v79 = v27;
  v80 = v156;
  v81 = v157;
  v103 = v173;
  v104 = v174;
  v105 = v175;
  v106 = v176;
  v107 = v177;
  v108 = v178;
  v109 = v179;
  v110 = v180;
  v95 = v172;
  v96 = v28[0];
  v97 = v28[1];
  v98 = v28[2];
  v99 = v28[3];
  v100 = v28[4];
  v101 = v28[5];
  v102 = v28[6];
  v91 = v168;
  v92 = v169;
  v93 = v170;
  v94 = v171;
  v123 = v193;
  v124 = v194;
  v125 = v195;
  v126 = v196;
  v127 = v197;
  v128 = v198;
  v129 = v199;
  v130 = v200;
  v115 = v185;
  v116 = v186;
  v117 = v187;
  v118 = v188;
  v119 = v189;
  v120 = v190;
  v121 = v191;
  v122 = v192;
  v111 = v181;
  v112 = v182;
  v113 = v183;
  v114 = v184;
  v42 = v167;
  if v14 != 0xff { // branch-flip
    v134 = v158;
    v136 = ((v159 as u64) >> 0x38) as u8;
    v135 = v159 as [u8; 7];
    v138 = ((v160 as u64) >> 0x38) as u8;
    v137 = v160 as [u8; 7];
    v140 = ((v161 as u64) >> 0x38) as u8;
    v139 = v161 as [u8; 7];
    v141 = v162;
    v142 = v163;
    v145 = ((v165 as [u8; 7]) >> 0x20) as [u8; 3];
    v144 = v165 as i32;
    v143 = v164;
    v146 = v166;
    v131 = v14;
    v147 = v167;
    v46 = *((a1 as i64 + 0x1b8) as *mut i64);
    v132 = v76; // branch-flip
    v133 = v77;
    if *((a1 as i64 + 0x1a0) as *mut i64) != 0 {
      if v46 != 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
// label_1051aade8:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1051aadf4:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
        (*(SoftwareBreakpoint(1,0x1051aae04) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v14 = 0;
      v46 = a1 as i64 + 0x1a0;
    }
    else {
      v14 = 1;
      if v46 == 0 {
        v14 = 2;
      }
    }
    v153 = 0;
    v152 = (((a1 as i64 + 0x198) as u64) >> 8) as [u8; 7];
    v151 = (a1 as i64 + 0x198) as u8;
    v148 = 0;
    v150 = ((v46 as u64) >> 8) as [u8; 7];
    v149 = v46 as u8;
    v15 = v167;
    v17 = v74;
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1b_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2E_16transcript_index17TranscriptSummaryENtB3y_10SeekPrefixNtNtB8_9allocator11RcAllocatorE17seek_forward_withNtB3y_16OffsetSeekTargetNtB19_14BufferSnapshotEB2E_(&mut v14,&mut v15,0,a1);
    v18 = 0;
    v204 = 8;
    v205 = 0;
    v26 = 0;
    v206 = 8;
    v207 = 0;
    v19._0_16_ = dat_1098acaf0;
    v208 = dat_1098acb00;
    v209 = dat_1098acb08;
    if v153 != 0 {
      v30 = 0;
      v73 = CONCAT44(v73._4_4_,(v146 as u8) as u32);
      v71 = CONCAT44(v71._4_4_,v140 as u32);
      v70 = CONCAT17(v143,v142);
      v64 = (&mut v15 as u64 | 1) as *mut u32;
      v72 = CONCAT71(v139,v138);
      v66 = CONCAT71(v137,v136);
      v67 = v141;
      v65 = (v17 as u8) as u32;
// label_1051a9c80:
      v34 = *(&mut (&mut Stackffffffffffffc638)[v153 as u64 * 800] as *mut *mut i64);
      if (*v34 == 1 && (v38 = (&mut v16)[v153 as u64 * 100], v38 < *(&mut v34[2] as *mut u32))) {
        v1 = &mut v34[v38 * 0xfe + 0xea] as *mut [u8; 16];
        v7._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(a1,&mut v34[v38 * 0xfe + 0xea]);
        v37 = SUB168(v7._0_16_,8);
        if SUB168(v7._0_16_,0) != 1 || v37 < v42 {
// label_1051a9c70:
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4nextB2D_(&mut v14);
          /* kuna: unstructured goto to label_1051a9c7c */ panic!("kuna: unstructured goto to label_1051a9c7c");
        }
        v2 = &mut v34[v38 * 0xfe + 4] as *mut u64;
        if !v30 {
          if (*v1)[0] as u8 == v45 {
            v31 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v34[v38 * 0xfe + 0xeb],&mut v17 as i64 + 7);
            if (v45 != 2 || (v31 == 0)) {
              v31 ^= 1;
              if v45 == 2 {
                v31 = 1;
              }
              if v31 & 1 == 0 {
                /* kuna: unstructured goto to label_1051a9da8 */ panic!("kuna: unstructured goto to label_1051a9da8");
              }
            }
            else if (*(&mut v34[v38 * 0xfe + 0xf9] as *mut u8) == v73 as u32 && ((v34[v38 * 0xfe + 0xf5] == v72 && (*(&mut v34[v38 * 0xfe + 0xf6] as *mut u8) == v71 as u32)))) {
              v3 = (v34 as i64 + v38 * 0x7f0 + 0x7b1) as *mut i64;
              if v71 as u32 != 0 { // branch-flip
                if *((v34 as i64 + v38 * 0x7f0 + 0x7b9) as *mut i64) == v70 && *v3 == v67 {
// label_1051a9d88:
                  if (v34[v38 * 0xfe + 0xf4] == v66 && (*((v34 as i64 + v38 * 0x7f0 + 0x751) as *mut u8) == v65)) {
                    /* kuna: unstructured goto to label_1051a9da8 */ panic!("kuna: unstructured goto to label_1051a9da8");
                  }
                }
              }
              else if (*v3 == v141 && *((v34 as i64 + v38 * 0x7f0 + 0x7b9) as *mut i64) == CONCAT17(v143,v142)) && *((v34 as i64 + v38 * 0x7f0 + 0x7c1) as *mut i32) == v144 {
                /* kuna: unstructured goto to label_1051a9d88 */ panic!("kuna: unstructured goto to label_1051a9d88");
              }
            }
          }
          /* kuna: unstructured goto to label_1051a9c70 */ panic!("kuna: unstructured goto to label_1051a9c70");
        }
// label_1051a9da8:
        v46 = v205;
        v33 = 0xf;
        if 0xf <= *v2 {
          v33 = *v2 - 0xf;
        }
        if 0xf < v33 {
          /* kuna: unstructured goto to label_1051aab18 */ panic!("kuna: unstructured goto to label_1051aab18");
        }
        if 1 << (v33 & 0x3f) & 0x2c00 != 0 {
          v216 = v34[v38 * 0xfe + 0xf2];
          v217 = v34[v38 * 0xfe + 0xf3];
          v218 = v34[v38 * 0xfe + 0xf4];
          v219 = v34[v38 * 0xfe + 0xf5];
          v220 = v34[v38 * 0xfe + 0xf6];
          v221 = v34[v38 * 0xfe + 0xf7];
          v222 = v34[v38 * 0xfe + 0xf8];
          v223 = v34[v38 * 0xfe + 0xf9];
          v210 = *(*v1 as *mut i64);
          v211 = v34[v38 * 0xfe + 0xeb];
          v212 = v34[v38 * 0xfe + 0xec];
          v213 = v34[v38 * 0xfe + 0xed];
          v214._0_16_ = *(&mut v34[v38 * 0xfe + 0xee] as *mut [u8; 16]);
          v215._0_16_ = *(&mut v34[v38 * 0xfe + 0xf0] as *mut [u8; 16]);
          if v205 == v18 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread17UserMessageAnchorE8grow_oneBO_(&mut v18);
          }
          v3 = (v204 + v46 * 0x80) as *mut i64;
          v3[8] = v216;
          v3[9] = v217;
          v3[10] = v218;
          v3[0xb] = v219;
          v3[0xc] = v220;
          v3[0xd] = v221;
          v3[0xe] = v222;
          v3[0xf] = v223;
          *v3 = v210;
          v3[1] = v211;
          v3[2] = v212;
          v3[3] = v213;
          *(&mut v3[4] as *mut [u8; 16]) = v214._0_16_;
          *(&mut v3[6] as *mut [u8; 16]) = v215._0_16_;
          v205 = v46 + 1;
          v46 = 0xf;
          if 0xf <= *v2 {
            v46 = *v2 - 0xf;
          }
          if v46 != 0xd {
            if v46 == 0xb {
              v7._0_16_ = *(&mut v34[v38 * 0xfe + 8] as *mut [u8; 16]);
              v251 = SUB165(v7._0_16_,8);
              v250 = SUB168(v7._0_16_,0);
              v35 = *((v34 as i64 + v38 * 0x7f0 + 0x4d) as *mut u64);
              v253 = ((v35 as u64) >> 0x18) as [u8; 5];
              v252 = v35 as [u8; 3];
              v247._0_13_ = SUB1613(v7._0_16_,0);
              v63 = v37;
              v248 = v252;
              v249 = v253;
              __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot26user_message_content_range(&mut v15,a1,v1);
              if v15 as u64 & 1 != 0 {
                v61 = v288;
                /* kuna: unstructured goto to label_1051a9f7c */ panic!("kuna: unstructured goto to label_1051a9f7c");
              }
            }
            /* kuna: unstructured goto to label_1051aab18 */ panic!("kuna: unstructured goto to label_1051aab18");
          }
          v68 = CONCAT44(v68._4_4_,v45) as *mut u8;
          v7._0_16_ = *(&mut v34[v38 * 0xfe + 0x27] as *mut [u8; 16]);
          v251 = SUB165(v7._0_16_,8);
          v250 = SUB168(v7._0_16_,0);
          v35 = *((v34 as i64 + v38 * 0x7f0 + 0x145) as *mut u64);
          v253 = ((v35 as u64) >> 0x18) as [u8; 5];
          v252 = v35 as [u8; 3];
          v247._0_13_ = SUB1613(v7._0_16_,0);
          v69 = v42;
          v248 = v252;
          v249 = v253;
          __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot28comment_summary_header_range(&mut v15,a1,v1);
          v3 = v22;
          v13 = v15;
          v63 = v37;
          __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot29message_enclosure_for_segment(&mut v15,a1,v2,v37);
          v45 = v68 as u32;
          v42 = v69;
          if v15 != 0x1 as *mut i64 {
            /* kuna: unstructured goto to label_1051aab18 */ panic!("kuna: unstructured goto to label_1051aab18");
          }
          if v13 as i32 == 0 {
            v3 = v63;
          }
          v61 = v22;
          if v3 <= v22 {
            v61 = v3;
          }
// label_1051a9f7c:
          v35 = *((a1 as i64 + 0x200) as *mut u64);
          v62 = v22;
          if __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1b_NtNtB8_9allocator12ArcAllocatorE3getB1b_ECsd3o7nXBhynO_6thread(v35,v1) == 0 {
            v69 = v42;
            v288 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBU_B1b_uNtNtB8_9allocator12ArcAllocatorEB2d_E3getB1b_ECsd3o7nXBhynO_6thread(*((a1 as i64 + 0x208) as *mut u64),v1) as *mut i64;
            v15 = 0x1 as *mut i64;
            v22 = 0xffffffffffffffff as *mut i64;
            v24 = -1;
            while __RINvNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten17and_then_or_clearINtNtB4_3map3MapINtNtNtB6_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB21_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtB23_9allocator12ArcAllocatorE4iter0ENCNCNvMsu_Csd3o7nXBhynO_6threadNtB4P_25DraftGroupMembershipIndex18members_for_parent00ERB37_NvYB16_NtNtNtB6_6traits8iterator8Iterator4nextEB4P_(&mut v22) == 0 {
              v42 = v288;
              if (v15 != 0x1 as *mut i64 || (v288 = core::ptr::null_mut__, v42 == core::ptr::null_mut__)) {
                if __RINvNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten17and_then_or_clearINtNtB4_3map3MapINtNtNtB6_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB21_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtB23_9allocator12ArcAllocatorE4iter0ENCNCNvMsu_Csd3o7nXBhynO_6threadNtB4P_25DraftGroupMembershipIndex18members_for_parent00ERB37_NvYB16_NtNtNtB6_6traits8iterator8Iterator4nextEB4P_(&mut v24) == 0 {
                  if v22 != 0xffffffffffffffff as *mut i64 && v22 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v289,(v22 as i64) << 4,8);
                  }
                  v42 = v69;
                  if (v24 != -1 && (v24 != 0)) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v291,v24 << 4,8);
                  }
                  v288 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBU_B1b_uNtNtB8_9allocator12ArcAllocatorEB2d_E3getB1b_ECsd3o7nXBhynO_6thread(*((a1 as i64 + 0x1f8) as *mut u64),v1) as *mut i64;
                  v15 = 0x1 as *mut i64;
                  v22 = 0xffffffffffffffff as *mut i64;
                  v24 = -1;
                  /* kuna: unstructured goto to label_1051aa648 */ panic!("kuna: unstructured goto to label_1051aa648");
                }
                break;
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
              if v37 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1051aade8 */ panic!("kuna: unstructured goto to label_1051aade8");
              }
              *v37 = *v42 + 0x10;
              v37[1] = 0;
              if (v22 != 0xffffffffffffffff as *mut i64 && (v22 != core::ptr::null_mut__)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v289,(v22 as i64) << 4,8);
              }
              v22 = 0x1 as *mut i64;
              v289 = v37;
              v290 = 1;
            }
            if v22 != 0xffffffffffffffff as *mut i64 && v22 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v289,(v22 as i64) << 4,8);
            }
            v42 = v69;
            if (v24 != -1 && (v24 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v291,v24 << 4,8);
            }
          }
          /* kuna: unstructured goto to label_1051a9f8c */ panic!("kuna: unstructured goto to label_1051a9f8c");
        }
        if 1 << (v33 & 0x3f) & 0x9203 == 0 {
          /* kuna: unstructured goto to label_1051aab18 */ panic!("kuna: unstructured goto to label_1051aab18");
        }
      }
      /* kuna: unstructured goto to label_1051aabb4 */ panic!("kuna: unstructured goto to label_1051aabb4");
    }
// label_1051aabb4:
    v41 = v206;
    v46 = v204;
    v72 = v205;
    v73 = v26;
    v70 = v18;
    v71 = v207;
    v35 = v19._8_8_;
    if v19._8_8_ != 0 {
      v69 = v42;
      v68 = CONCAT44(v68._4_4_,v45) as *mut u8;
      if v209 != 0 {
        v34 = (v19._0_8_ + 8) as *mut i64;
        v48 = *(v19._0_8_ as *mut i64);
        v38 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
        v42 = v19._0_8_ as *mut i64;
        v48 = v209;
        loop {
          while v38 == 0 {
            v37 = &mut v34[1];
            v49 = *v34;
            v42 = &mut v42[-0x110];
            v38 = CONCAT17(-(0 <= v49),CONCAT16(-(b'\0' <= (((v49 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v49 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v49 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v49 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v49 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v49 as u64) >> 8) as u8)),-(b'\0' <= (v49 as u8))))))))) & 0x8080808080808080;
            v34 = v37;
          }
          v33 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v37 = v42[-(((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) as i32) as i64 * 0x22 + -2] as *mut i64;
          v49 = *v37;
          *v37 = v49 + -1;
          LORelease();
          if v49 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(&mut v42[-(((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) as i32) as i64 * 0x22 + -2]);
          }
          v38 = v38 - 1 & v38;
          v48 -= 1;
          if !(v48 != 0) {
            break;
          }
        }
      }
      v42 = v69;
      v48 = v35 * 0x111 + 0x119;
      v45 = v68 as u32;
      if v48 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19._0_8_ + v35 * -0x110 + -0x110,v48,8);
      }
    }
    v44 = v45 as u8;
    if v153 != 0 {
      v48 = 0;
      v38 = v153 as u64;
      loop {
        if *((&mut v27 as i64 + v48 + 7) as *mut u8) != 0xff {
          (**((*((v28 as i64 + v48) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v28 as i64 + v48 + 0x18) as *mut u64),*((v28 as i64 + v48 + 8) as *mut u64),*((v28 as i64 + v48 + 0x10) as *mut u64));
        }
        if *((v29 as i64 + v48) as *mut u64) != 0xffffffffffffffff && 2 <= *((v29 as i64 + v48) as *mut u64) {
          (**((*((v29 as i64 + v48 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v29 as i64 + v48 + 0x20) as *mut u64),*((v29 as i64 + v48 + 0x10) as *mut u64),*((v29 as i64 + v48 + 0x18) as *mut u64));
        }
        v48 += 800;
        if !(v38 * 800 - v48 != 0) {
          break;
        }
      }
    }
  }
  else {
    v73 = 0;
    v72 = 0;
    v71 = 0;
    v70 = 0;
    v41 = 8;
    v46 = 8;
    v44 = 0xff;
  }
  *a0 = v70;
  a0[1] = v46;
  a0[2] = v72;
  a0[3] = v73;
  a0[4] = v41;
  a0[5] = v71;
  *(&mut a0[0x2e] as *mut u8) = v44;
  a0[0x3c] = CONCAT71(v89,v88);
  a0[0x3d] = v90;
  *((a0 as i64 + 0x1b1) as *mut u64) = v82;
  *((a0 as i64 + 0x1b9) as *mut u64) = v83;
  *((a0 as i64 + 0x1c1) as *mut u64) = v84;
  *((a0 as i64 + 0x1c9) as *mut u64) = v85;
  *((a0 as i64 + 0x1d1) as *mut i64) = v86;
  *((a0 as i64 + 0x1d9) as *mut u64) = CONCAT17(v88,v87);
  *((a0 as i64 + 0x171) as *mut u64) = v74;
  *((a0 as i64 + 0x179) as *mut u64) = v75;
  *((a0 as i64 + 0x181) as *mut u64) = v76;
  *((a0 as i64 + 0x189) as *mut u64) = v77;
  *((a0 as i64 + 0x191) as *mut u64) = v78;
  *((a0 as i64 + 0x199) as *mut u64) = v79;
  *((a0 as i64 + 0x1a1) as *mut u64) = v80;
  *((a0 as i64 + 0x1a9) as *mut u64) = v81;
  a0[0x3e] = v42 as i64;
  a0[0x16] = v107;
  a0[0x17] = v108;
  a0[0x18] = v109;
  a0[0x19] = v110;
  a0[0x12] = v103;
  a0[0x13] = v104;
  a0[0x14] = v105;
  a0[0x15] = v106;
  a0[0xe] = v99;
  a0[0xf] = v100;
  a0[0x10] = v101;
  a0[0x11] = v102;
  a0[10] = v95;
  a0[0xb] = v96;
  a0[0xc] = v97;
  a0[0xd] = v98;
  a0[6] = v91;
  a0[7] = v92;
  a0[8] = v93;
  a0[9] = v94;
  a0[0x26] = v123;
  a0[0x27] = v124;
  a0[0x28] = v125;
  a0[0x29] = v126;
  a0[0x2a] = v127;
  a0[0x2b] = v128;
  a0[0x2c] = v129;
  a0[0x2d] = v130;
  a0[0x1e] = v115;
  a0[0x1f] = v116;
  a0[0x20] = v117;
  a0[0x21] = v118;
  a0[0x22] = v119;
  a0[0x23] = v120;
  a0[0x24] = v121;
  a0[0x25] = v122;
  a0[0x1a] = v111;
  a0[0x1b] = v112;
  a0[0x1c] = v113;
  a0[0x1d] = v114;
  return;
// label_1051aa648:
  __RINvNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten17and_then_or_clearINtNtB4_3map3MapINtNtNtB6_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB21_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIduNtNtB23_9allocator12ArcAllocatorE4iter0ENCNCNvMss_Csd3o7nXBhynO_6threadNtB4A_22DraftAuthorClaimsIndex18actors_for_message00EB37_NvYB16_NtNtNtB6_6traits8iterator8Iterator4nextEB4A_(&mut v25,&mut v22);
  if v25 != 0x2 {
    /* kuna: unstructured goto to label_1051aa734 */ panic!("kuna: unstructured goto to label_1051aa734");
  }
  v37 = v288;
  if (v15 != 0x1 as *mut i64 || (v288 = core::ptr::null_mut__, v37 == core::ptr::null_mut__)) {
// label_1051aab30:
    __RINvNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten17and_then_or_clearINtNtB4_3map3MapINtNtNtB6_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB21_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIduNtNtB23_9allocator12ArcAllocatorE4iter0ENCNCNvMss_Csd3o7nXBhynO_6threadNtB4A_22DraftAuthorClaimsIndex18actors_for_message00EB37_NvYB16_NtNtNtB6_6traits8iterator8Iterator4nextEB4A_(&mut v23,&mut v24);
    /* kuna: unstructured goto to label_1051aab48 */ panic!("kuna: unstructured goto to label_1051aab48");
  }
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtB1d_24MentionNotificationStateNtNtB7_9allocator12ArcAllocatorE4iterB1f_(v21,v37);
  if v21._0_8_ == -1 {
    /* kuna: unstructured goto to label_1051aab30 */ panic!("kuna: unstructured goto to label_1051aab30");
  }
  if (v22 != 0xffffffffffffffff as *mut i64 && (v22 != core::ptr::null_mut__)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v289,(v22 as i64) << 4,8);
  }
  v289 = SUB168(v21._0_16_,8);
  v22 = SUB168(v21._0_16_,0);
  v290 = v224._0_8_;
  /* kuna: unstructured goto to label_1051aa648 */ panic!("kuna: unstructured goto to label_1051aa648");
// label_1051aa734:
  v285 = v266;
  v284 = ((v265 as [u8; 7]) >> 0x30) as u8;
  v283 = ((v265 as [u8; 7]) >> 0x10) as u32;
  v282 = v265 as u16;
  v23 = v25;
  v287 = v268;
  v286 = v267;
// label_1051aab48:
  v50 = v23;
  if v22 != 0xffffffffffffffff as *mut i64 && v22 != core::ptr::null_mut__ { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v289,(v22 as i64) << 4,8);
    if !(v24 != -1 && v24 != 0) {
      /* kuna: unstructured goto to label_1051aab6c */ panic!("kuna: unstructured goto to label_1051aab6c");
    }
// label_1051aab98:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v291,v24 << 4,8);
    if v50 != 0x2 {
      /* kuna: unstructured goto to label_1051a9f8c */ panic!("kuna: unstructured goto to label_1051a9f8c");
    }
// label_1051aa324:
    v227._0_16_ = *(&mut v34[v38 * 0xfe + 0xf2] as *mut [u8; 16]);
    v276 = v34[v38 * 0xfe + 0xf4];
    v277 = v34[v38 * 0xfe + 0xf5];
    v226._0_16_ = *(&mut v34[v38 * 0xfe + 0xf0] as *mut [u8; 16]);
    v274 = v34[v38 * 0xfe + 0xf2];
    v275 = v34[v38 * 0xfe + 0xf3];
    v228._0_16_ = *(&mut v34[v38 * 0xfe + 0xf4] as *mut [u8; 16]);
    v278 = v34[v38 * 0xfe + 0xf6];
    v279 = v34[v38 * 0xfe + 0xf7];
    v229._0_16_ = *(&mut v34[v38 * 0xfe + 0xf6] as *mut [u8; 16]);
    v280 = v34[v38 * 0xfe + 0xf8];
    v281 = v34[v38 * 0xfe + 0xf9];
    v270 = v34[v38 * 0xfe + 0xed] as *mut i64;
    v265 = ((*(*v1 as *mut i64) as u64) >> 8) as [u8; 7];
    v25 = *(*v1 as *mut i64) as u8;
    v267 = ((v34[v38 * 0xfe + 0xeb] as u64) >> 0x28) as [u8; 3];
    v266 = v34[v38 * 0xfe + 0xeb] as [u8; 5];
    v269 = ((v34[v38 * 0xfe + 0xec] as u64) >> 0x28) as [u8; 3];
    v268 = v34[v38 * 0xfe + 0xec] as [u8; 5];
    v271 = v34[v38 * 0xfe + 0xee];
    v272 = v34[v38 * 0xfe + 0xef];
    v273._0_16_ = *(&mut v34[v38 * 0xfe + 0xf0] as *mut [u8; 16]);
    v21._0_16_ = *v1;
    v224._0_16_ = *(&mut v34[v38 * 0xfe + 0xec] as *mut [u8; 16]);
    v225._0_16_ = *(&mut v34[v38 * 0xfe + 0xee] as *mut [u8; 16]);
    v230._0_16_ = *(&mut v34[v38 * 0xfe + 0xf8] as *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v32 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1051aadf4 */ panic!("kuna: unstructured goto to label_1051aadf4");
    }
    v47._8_8_ = 1;
    v47._0_8_ = 1;
    v6._13_3_ = v248;
    v6._0_13_ = v247._0_13_;
    *v32 = v47._0_16_;
    v32[1] = v6._0_16_;
    *(&mut v32[1][0xd] as *mut u64) = CONCAT53(v249,v248);
    v37 = 0x1 as *mut i64;
  }
  else {
    if !(v24 == -1 || v24 == 0) {
      /* kuna: unstructured goto to label_1051aab98 */ panic!("kuna: unstructured goto to label_1051aab98");
    }
// label_1051aab6c:
    if v50 == 0x2 {
      /* kuna: unstructured goto to label_1051aa324 */ panic!("kuna: unstructured goto to label_1051aa324");
    }
// label_1051a9f8c:
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot36draft_group_root_for_located_message(&mut v15,a1,v1,v63);
    if v15 as u8 == 0xff {
      /* kuna: unstructured goto to label_1051aab18 */ panic!("kuna: unstructured goto to label_1051aab18");
    }
    v257 = v293;
    v258 = v294;
    v259 = v295;
    v260 = v296;
    v261 = v297;
    v262 = v298;
    v263 = v299;
    v264 = v300;
    v20 = v15;
    v254 = v288;
    v255 = v22;
    v256 = v289;
    v10._8_8_ = v24;
    v10._0_8_ = v290;
    v11._8_8_ = v292;
    v11._0_8_ = v291;
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread16transcript_index18ResolvedDraftGroupINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB1W_(&mut v15,v19,&mut v20);
    if v15 as u8 != 0xff { // branch-flip
      v12 = v64;
      v274 = v296;
      v275 = v297;
      v276 = v298;
      v277 = v299;
      v265 = ((v289 as u64) >> 8) as [u8; 7];
      v25 = v289 as u8;
      v267 = ((v290 as u64) >> 0x28) as [u8; 3];
      v266 = v290 as [u8; 5];
      v269 = ((v24 as u64) >> 0x28) as [u8; 3];
      v268 = v24 as [u8; 5];
      v270 = v291 as *mut i64;
      v273._0_8_ = v294;
      v273._8_8_ = v295;
      v271 = v292;
      v272 = v293;
      v7._8_5_ = v266;
      v7._0_8_ = v289 as u64;
      v7._13_3_ = v267;
      v290 = SUB168(v7._0_16_,8);
      v4 = *v64;
      v282 = ((v4 as u32) >> 8) as u16;
      v23 = v4 as u8;
      v283 = *((v64 as i64 + 3) as *mut u32);
      v278 = v300;
      v63 = v301;
      v59 = v288;
      v60 = v302;
      v68 = CONCAT44(v68._4_4_,(v15 as u8) as u32) as *mut u8;
      *v64 = CONCAT13(v283 as u8,v4 as [u8; 3]);
      *((v64 as i64 + 3) as *mut u32) = v283;
      v58 = v22;
      __RINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB6_14ThreadSnapshot27resolve_draft_group_at_rootuEB8_(v21,a1,&mut v15);
      if v21[0] == 0xff {
        /* kuna: unstructured goto to label_1051aa324 */ panic!("kuna: unstructured goto to label_1051aa324");
      }
      v313._0_16_ = v229._0_16_;
      v314._0_16_ = v230._0_16_;
      v315 = v231;
      v316 = v232;
      v305 = v225._0_8_;
      v306 = v225._8_8_;
      v307 = v226._0_8_;
      v308 = v226._8_8_;
      v309 = v227._0_8_;
      v310 = v227._8_8_;
      v311 = v228._0_8_;
      v312 = v228._8_8_;
      v301 = v21._0_8_ as *mut i64;
      v302 = v21._8_8_ as *mut [u8; 16];
      v303 = v224._0_8_;
      v304 = v224._8_8_;
      v294 = v273._0_8_;
      v295 = v273._8_8_;
      v296 = v274;
      v297 = v275;
      v298 = v276;
      v299 = v277;
      v289 = CONCAT71(v265,v25) as *mut i64;
      v8._8_5_ = v266;
      v8._0_8_ = v289 as u64;
      v8._13_3_ = v267;
      v24 = CONCAT35(v269,v268);
      v290 = SUB168(v8._0_16_,8);
      v291 = v270 as u64;
      v15 = CONCAT71(v15._1_7_,v68 as u8) as *mut i64;
      *v12 = CONCAT13(v283 as u8,CONCAT21(v282,v23));
      *((v12 as i64 + 3) as *mut u32) = v283;
      v288 = v59;
      v22 = v58;
      v300 = v278;
      v293 = v272;
      v292 = v271;
      v37 = __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread16transcript_index18ResolvedDraftGroupEE14insert_no_growB1M_(v63,v60,&mut v15) as *mut i64;
    }
    else {
      v37 = v288;
    }
    v274 = v34[v38 * 0xfe + 0xf2];
    v275 = v34[v38 * 0xfe + 0xf3];
    v276 = v34[v38 * 0xfe + 0xf4];
    v277 = v34[v38 * 0xfe + 0xf5];
    v278 = v34[v38 * 0xfe + 0xf6];
    v279 = v34[v38 * 0xfe + 0xf7];
    v280 = v34[v38 * 0xfe + 0xf8];
    v281 = v34[v38 * 0xfe + 0xf9];
    v270 = v34[v38 * 0xfe + 0xed] as *mut i64;
    v265 = ((*(*v1 as *mut i64) as u64) >> 8) as [u8; 7];
    v25 = *(*v1 as *mut i64) as u8;
    v267 = ((v34[v38 * 0xfe + 0xeb] as u64) >> 0x28) as [u8; 3];
    v266 = v34[v38 * 0xfe + 0xeb] as [u8; 5];
    v269 = ((v34[v38 * 0xfe + 0xec] as u64) >> 0x28) as [u8; 3];
    v268 = v34[v38 * 0xfe + 0xec] as [u8; 5];
    v271 = v34[v38 * 0xfe + 0xee];
    v272 = v34[v38 * 0xfe + 0xef];
    v273._0_16_ = *(&mut v34[v38 * 0xfe + 0xf0] as *mut [u8; 16]);
    v227._0_16_ = *(&mut v37[-10] as *mut [u8; 16]);
    v228._0_16_ = *(&mut v37[-8] as *mut [u8; 16]);
    v229._0_16_ = *(&mut v37[-6] as *mut [u8; 16]);
    v230._0_16_ = *(&mut v37[-4] as *mut [u8; 16]);
    v21._0_16_ = *(&mut v37[-0x12] as *mut [u8; 16]);
    v224._0_16_ = *(&mut v37[-0x10] as *mut [u8; 16]);
    v225._0_16_ = *(&mut v37[-0xe] as *mut [u8; 16]);
    v226._0_16_ = *(&mut v37[-0xc] as *mut [u8; 16]);
    v32 = v37[-2] as *mut [u8; 16];
    v37 = v37[-1] as *mut i64;
    v46 = *(*v32 as *mut i64);
    *(*v32 as *mut i64) = v46 + 1;
    if v46 <= -1 {
      (*(SoftwareBreakpoint(1,0x1051aae04) as *mut *const ()))();
      return;
    }
  }
  v63 = v37;
  if *v2 != 0x1c { // branch-flip
    v30 = 0;
  }
  else {
    v46 = *((a1 as i64 + 0x210) as *mut i64);
    v283 &= 0xffffff00;
    v282 = 0;
    v23 = b'\0';
    v60 = v32;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher32ECsd3o7nXBhynO_6thread(v1,&mut v23);
    v31 = 0;
    v41 = *((v46 + 0x10) as *mut i64);
    while v41 == 0 {
      v5 = 1 << ((CONCAT13(v283 as u8,CONCAT21(v282,v23)) >> ((v31 & 0x1f) as u64) & 0x1f) as u64);
      if *((v46 + 0x120) as *mut u32) & v5 == 0 {
        v40 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_1051aa93c */ panic!("kuna: unstructured goto to label_1051aa93c");
      }
      v5 = *((v46 + 0x120) as *mut u32) & v5 - 1;
      v50 = POPCOUNT((v5 >> 8) as u8);
      v51 = POPCOUNT((v5 >> 0x10) as u8);
      v52 = POPCOUNT((v5 >> 0x18) as u8);
      v46 = *((v46 + CONCAT41(CONCAT13(v52,CONCAT12(v51,CONCAT11(v50,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v50 + v51 + v52) as u64 * 8 + 0x20) as *mut i64);
      v31 += 5;
      v41 = *((v46 + 0x10) as *mut i64);
    }
    v69 = v42;
    if v41 != 1 { // branch-flip
      if *((v46 + 0x28) as *mut i64) == 0 {
        /* kuna: unstructured goto to label_1051aa72c */ panic!("kuna: unstructured goto to label_1051aa72c");
      }
      v40 = *((v46 + 0x20) as *mut *mut u8);
      v46 = *((v46 + 0x28) as *mut i64) * 0x88;
      v50 = *(&mut v34[v38 * 0xfe + 0xea] as *mut u8);
      if v50 != 0x2 {
        v39 = v40;
        loop {
          v43 = &mut v39[0x88];
          if *v39 == v50 {
            v68 = v40;
            v33 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v40[8],&mut v34[v38 * 0xfe + 0xeb]);
            v39 = v68;
            if v33 & 1 != 0 {
              /* kuna: unstructured goto to label_1051aa924 */ panic!("kuna: unstructured goto to label_1051aa924");
            }
          }
          v46 -= 0x88;
          v40 = v43;
          v39 = v43;
          if !(v46 != 0) {
            break;
          }
        }
        /* kuna: unstructured goto to label_1051aa72c */ panic!("kuna: unstructured goto to label_1051aa72c");
      }
      v68 = CONCAT44(v68._4_4_,v45) as *mut u8;
      v41 = 0;
      v59 = CONCAT44(v59._4_4_,*(&mut v34[v38 * 0xfe + 0xf9] as *mut u8) as u32) as *mut i64;
      v58 = v34[v38 * 0xfe + 0xf5] as *mut i64;
      v57 = *(&mut v34[v38 * 0xfe + 0xf6] as *mut u8) as u32;
      v55 = *((v34 as i64 + v38 * 0x7f0 + 0x7b1) as *mut i64);
      v56 = *((v34 as i64 + v38 * 0x7f0 + 0x7b9) as *mut i64);
      v54 = v34[v38 * 0xfe + 0xf4];
      v53 = *((v34 as i64 + v38 * 0x7f0 + 0x751) as *mut u8) as u32;
      loop {
        if (((v40[v41] == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v40[v41 + 8],&mut v34[v38 * 0xfe + 0xeb]) != 0)) && (v40[v41 + 0x78] as u8 == v59 as u32)) && ((*(&mut v40[v41 + 0x58] as *mut *mut i64) == v58 && (v40[v41 + 0x60] as u8 == v57)))) {
          if v57 != 0 { // branch-flip
            if *(&mut v40[v41 + 0x69] as *mut i64) == v56 && *(&mut v40[v41 + 0x61] as *mut i64) == v55 {
// label_1051aa8f0:
              if (*(&mut v40[v41 + 0x50] as *mut i64) == v54 && (v39 = &mut v40[v41], v39[1] as u8 == v53)) {
                /* kuna: unstructured goto to label_1051aa920 */ panic!("kuna: unstructured goto to label_1051aa920");
              }
            }
          }
          else if (*(&mut v40[v41 + 0x61] as *mut i64) == *((v34 as i64 + v38 * 0x7f0 + 0x7b1) as *mut i64) && *(&mut v40[v41 + 0x69] as *mut i64) == *((v34 as i64 + v38 * 0x7f0 + 0x7b9) as *mut i64)) && *(&mut v40[v41 + 0x71] as *mut i32) == *((v34 as i64 + v38 * 0x7f0 + 0x7c1) as *mut i32) {
            /* kuna: unstructured goto to label_1051aa8f0 */ panic!("kuna: unstructured goto to label_1051aa8f0");
          }
        }
        v41 += 0x88;
        if !(v46 - v41 != 0) {
          break;
        }
      }
// label_1051aa91c:
      v39 = core::ptr::null_mut__;
// label_1051aa920:
      v45 = v68 as u32;
    }
    else {
      v33 = *((v46 + 0x20) as *mut u64);
      v40 = *(((v46 + 0x18) as *mut u8) as *mut *mut u8);
      if *((v46 + 0x238) as *mut u64) <= 4 {
        v33 = *((v46 + 0x238) as *mut u64);
        v40 = (v46 + 0x18) as *mut u8;
      }
      if v33 != 0 {
        v46 = v33 * 0x88;
        v50 = *(&mut v34[v38 * 0xfe + 0xea] as *mut u8);
        if v50 == 0x2 {
          v68 = CONCAT44(v68._4_4_,v45) as *mut u8;
          v41 = 0;
          v59 = CONCAT44(v59._4_4_,*(&mut v34[v38 * 0xfe + 0xf9] as *mut u8) as u32) as *mut i64;
          v58 = v34[v38 * 0xfe + 0xf5] as *mut i64;
          v57 = *(&mut v34[v38 * 0xfe + 0xf6] as *mut u8) as u32;
          v55 = *((v34 as i64 + v38 * 0x7f0 + 0x7b1) as *mut i64);
          v56 = *((v34 as i64 + v38 * 0x7f0 + 0x7b9) as *mut i64);
          v54 = v34[v38 * 0xfe + 0xf4];
          v53 = *((v34 as i64 + v38 * 0x7f0 + 0x751) as *mut u8) as u32;
          loop {
            if (((v40[v41] == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v40[v41 + 8],&mut v34[v38 * 0xfe + 0xeb]) != 0)) && (v40[v41 + 0x78] as u8 == v59 as u32)) && ((*(&mut v40[v41 + 0x58] as *mut *mut i64) == v58 && (v40[v41 + 0x60] as u8 == v57)))) {
              if v57 != 0 { // branch-flip
                if *(&mut v40[v41 + 0x69] as *mut i64) == v56 && *(&mut v40[v41 + 0x61] as *mut i64) == v55 {
// label_1051aa810:
                  if (*(&mut v40[v41 + 0x50] as *mut i64) == v54 && (v39 = &mut v40[v41], v39[1] as u8 == v53)) {
                    /* kuna: unstructured goto to label_1051aa920 */ panic!("kuna: unstructured goto to label_1051aa920");
                  }
                }
              }
              else if (*(&mut v40[v41 + 0x61] as *mut i64) == *((v34 as i64 + v38 * 0x7f0 + 0x7b1) as *mut i64) && *(&mut v40[v41 + 0x69] as *mut i64) == *((v34 as i64 + v38 * 0x7f0 + 0x7b9) as *mut i64)) && *(&mut v40[v41 + 0x71] as *mut i32) == *((v34 as i64 + v38 * 0x7f0 + 0x7c1) as *mut i32) {
                /* kuna: unstructured goto to label_1051aa810 */ panic!("kuna: unstructured goto to label_1051aa810");
              }
            }
            v41 += 0x88;
            if !(v46 - v41 != 0) {
              break;
            }
          }
          /* kuna: unstructured goto to label_1051aa91c */ panic!("kuna: unstructured goto to label_1051aa91c");
        }
        v39 = v40;
        loop {
          v43 = &mut v39[0x88];
          if *v39 == v50 {
            v68 = v40;
            v33 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v40[8],&mut v34[v38 * 0xfe + 0xeb]);
            v39 = v68;
            if v33 & 1 != 0 {
              /* kuna: unstructured goto to label_1051aa924 */ panic!("kuna: unstructured goto to label_1051aa924");
            }
          }
          v46 -= 0x88;
          v40 = v43;
          v39 = v43;
          if !(v46 != 0) {
            break;
          }
        }
      }
// label_1051aa72c:
      v39 = core::ptr::null_mut__;
    }
// label_1051aa924:
    v40 = core::ptr::null_mut__;
    if v39 != core::ptr::null_mut__ {
      v40 = &mut v39[0x84];
    }
    v42 = v69;
// label_1051aa93c:
    v30 = v40 != core::ptr::null_mut__;
    v32 = v60;
  }
  v46 = v207;
  v293 = v274;
  v294 = v275;
  v295 = v276;
  v296 = v277;
  v297 = v278;
  v298 = v279;
  v299 = v280;
  v300 = v281;
  v15 = CONCAT71(v265,v25) as *mut i64;
  v288 = CONCAT35(v267,v266) as *mut i64;
  v22 = CONCAT35(v269,v268) as *mut i64;
  v289 = v270;
  v290 = v271;
  v24 = v272;
  v291 = v273._0_8_;
  v292 = v273._8_8_;
  v305 = v225._0_8_;
  v306 = v225._8_8_;
  v307 = v226._0_8_;
  v308 = v226._8_8_;
  v301 = v21._0_8_ as *mut i64;
  v302 = v21._8_8_ as *mut [u8; 16];
  v303 = v224._0_8_;
  v304 = v224._8_8_;
  v313._0_16_ = v229._0_16_;
  v314._0_16_ = v230._0_16_;
  v309 = v227._0_8_;
  v310 = v227._8_8_;
  v311 = v228._0_8_;
  v312 = v228._8_8_;
  v284 = ((v250 as u64) >> 0x38) as u8;
  v283 = ((v250 as u64) >> 0x18) as u32;
  v282 = ((v250 as u64) >> 8) as u16;
  v23 = v250 as u8;
  v285 = v251;
  v287 = v253;
  v286 = v252;
  v239 = v227._0_8_;
  v240 = v227._8_8_;
  v241 = v228._0_8_;
  v242 = v228._8_8_;
  v314._0_8_ = SUB168(v230._0_16_,0);
  v314._8_8_ = SUB168(v230._0_16_,8);
  v313._0_8_ = SUB168(v229._0_16_,0);
  v313._8_8_ = SUB168(v229._0_16_,8);
  v245 = v314._0_8_;
  v246 = v314._8_8_;
  v243 = v313._0_8_;
  v244 = v313._8_8_;
  v231 = v21._0_8_ as *mut i64;
  v232 = v21._8_8_ as *mut [u8; 16];
  v233 = v224._0_8_;
  v234 = v224._8_8_;
  v235 = v225._0_8_;
  v236 = v225._8_8_;
  v237 = v226._0_8_;
  v238 = v226._8_8_;
  v227._8_8_ = v275;
  v227._0_8_ = v274;
  v228._8_8_ = v277;
  v228._0_8_ = v276;
  v229._8_8_ = v279;
  v229._0_8_ = v278;
  v230._8_8_ = v281;
  v230._0_8_ = v280;
  v21._8_8_ = v288 as u64;
  v21._0_8_ = v15 as u64;
  v224._8_8_ = v270 as u64;
  v224._0_8_ = v22 as u64;
  v225._8_8_ = v272;
  v225._0_8_ = v271;
  v226._0_16_ = v273._0_16_;
  if v207 == v26 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread16transcript_index13DraftFragmentE8grow_oneBQ_(&mut v26);
  }
  v36 = (v206 + v46 * 0x138) as *mut u64;
  v36[0x18] = v239;
  v36[0x19] = v240;
  v36[0x1a] = v241;
  v36[0x1b] = v242;
  v36[0x1c] = v243;
  v36[0x1d] = v244;
  v36[0x1e] = v245;
  v36[0x1f] = v246;
  v36[0x10] = v231 as u64;
  v36[0x11] = v232 as u64;
  v36[0x12] = v233;
  v36[0x13] = v234;
  v36[0x14] = v235;
  v36[0x15] = v236;
  v36[0x16] = v237;
  v36[0x17] = v238;
  v36[8] = v227._0_8_;
  v36[9] = v227._8_8_;
  v36[10] = v228._0_8_;
  v36[0xb] = v228._8_8_;
  v36[0xc] = v229._0_8_;
  v36[0xd] = v229._8_8_;
  v36[0xe] = v230._0_8_;
  v36[0xf] = v230._8_8_;
  *v36 = v21._0_8_;
  v36[1] = v21._8_8_;
  v36[2] = v224._0_8_;
  v36[3] = v224._8_8_;
  v36[4] = v225._0_8_;
  v36[5] = v225._8_8_;
  v36[6] = v226._0_8_;
  v36[7] = v226._8_8_;
  v36[0x20] = v61 as u64;
  v36[0x21] = v62 as u64;
  v36[0x22] = v32 as u64;
  v36[0x23] = v63 as u64;
  v9._1_2_ = v282;
  v9[0] = v23;
  v9._3_4_ = v283;
  v9[7] = v284;
  v9._8_5_ = v285;
  v9._13_3_ = v286;
  *(&mut v36[0x24] as *mut [u8; 16]) = v9._0_16_;
  *((v36 as i64 + 0x12d) as *mut u64) = CONCAT53(v287,v286);
  *((v36 as i64 + 0x135) as *mut bool) = v30;
  v207 = v46 + 1;
// label_1051aab18:
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4nextB2D_(&mut v14);
  v30 = 1;
// label_1051a9c7c:
  if v153 == 0 {
    /* kuna: unstructured goto to label_1051aabb4 */ panic!("kuna: unstructured goto to label_1051aabb4");
  }
  /* kuna: unstructured goto to label_1051a9c80 */ panic!("kuna: unstructured goto to label_1051a9c80");
}
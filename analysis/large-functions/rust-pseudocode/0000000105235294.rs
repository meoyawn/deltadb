// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105235294
// Symbol: __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread46admit_received_messages_with_response_boundary
// Demangled: <thread::Thread>::admit_received_messages_with_response_boundary

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread46admit_received_messages_with_response_boundary(mut a0: *mut u8, mut a1: *mut (), mut a2: u8, mut a3: *mut u8) // return-dupe
{
  let mut v1: u8; // stack - 0x3000 | w23 | w27 | w8 | w9
  let mut v2: [u8; 16]; // q1 | stack - 0x3268 | stack - 0x3270 | stack - 0x65c0
  let mut v3: [u8; 16]; // q0 | stack - 0x3258 | stack - 0x3260 | stack - 0x65b0
  let mut v4: u8; // stack - 0x32a0 | stack - 0x64c0 | stack - 0x6540 | w21 | w22
  let mut v5: [u8; 7]; // stack - 0x64bf
  let mut v6: u64; // stack - 0x3298 | x23
  let mut v7: u64; // d0 | stack - 0x7060
  let mut v8: u8; // stack - 0x64c0 | stack - 0x7120 | w2 | w8
  let mut v9: [u8; 16]; // q0 | stack - 0x3288 | stack - 0x3298 | stack - 0x32a0 | stack - 0x6560 | stack - 0x66a0 | stack - 0x74b8 | w21 | w8 | x0 | x1 | x19 | x22 | x23 | x8 | x9
  let mut v10: [u8; 544]; // stack - 0x74b0
  let mut v11: [i32; 2]; // stack - 0x6b88 | w8
  let mut v12: [i32; 4]; // stack - 0x6b80
  let mut v13: [u8; 17]; // stack - 0x71
  let mut v14: u64; // d0 | stack - 0x6fe0
  let mut v15: [i64; 4]; // stack - 0x7098 | x8
  let mut v16: u8; // stack - 0x66b0
  let mut v17: u64; // d0 | stack - 0x6540 | stack - 0x6688 | w22 | w8
  let mut v18: i64; // stack - 0x6560 | x9
  let mut v19: [u64; 17]; // stack - 0x67c0
  let mut v20: bool; // tmpzr | zr
  let mut v21: i64; // tmp_ldxn | x8
  let mut v22: u32; // w0
  let mut v23: u32; // w0 | w8
  let mut v24: *mut u8; // x0 | x24 | x25 | x27 | x8
  let mut v25: u64; // stack - 0x3288 | stack - 0x3298 | stack - 0x32a0 | x1 | x19 | x22
  let mut v26: *mut u8; // x2
  let mut v27: i64; // stack - 0x3278 | x0 | x22 | x25 | x8
  let mut v28: *mut i64; // x23 | x26 | x8
  let mut v29: u64; // stack - 0x30b0 | stack - 0x3288 | stack - 0x3298 | stack - 0x32a0 | stack - 0x64c0 | stack - 0x7078 | x0 | x1 | x19 | x22 | x23 | x8
  let mut v30: *mut (); // x1 | x20
  let mut v31: *mut u8; // x21 | x3
  let mut v32: *mut i32; // x22
  let mut v33: u64; // stack - 0x3298 | stack - 0x32a0 | stack - 0x64c0 | x1 | x19 | x22 | x23 | x24 | x8
  let mut v34: u64; // stack - 0x30b0 | stack - 0x6b70 | x0 | x22 | x9
  let mut v35: *mut u64; // x23
  let mut v36: *mut u64; // x24
  let mut v37: *mut u8; // x0 | x25
  let mut v38: *mut u8; // stack - 0x32a0 | x0 | x19 | x25 | x26
  let mut v39: *mut u8; // x28
  let mut v40: [u8; 16]; // x1:x0
  let mut v41: u64; // stack - 0x3290 | stack - 0x6558 | stack - 0x6690 | stack - 0x74d0 | x0 | x1 | x10 | x8
  let mut v42: i64; // stack - 0x6548 | stack - 0x66a8 | stack - 0x74c8 | x0 | x8 | x9
  let mut v43: u64; // stack - 0x3288 | stack - 0x6550 | stack - 0x6698 | stack - 0x74c0 | x2 | x8 | x9
  let mut v44: i64; // stack - 0x3298 | stack - 0x6560 | stack - 0x66a0 | stack - 0x74b8 | x1 | x8 | x9
  let mut v45: i64; // stack - 0x7290 | x8
  let mut v46: u8; // stack - 0x7120 | w8
  let mut v47: [u8; 7]; // stack - 0x711f
  let mut v48: u64; // q0 | stack - 0x64b8 | stack - 0x7118
  let mut v49: u64; // d1 | stack - 0x64b0 | stack - 0x7110
  let mut v50: u64; // q1 | stack - 0x64a8 | stack - 0x7108
  let mut v51: u64; // d0 | stack - 0x64a0 | stack - 0x7100
  let mut v52: i64; // q0 | stack - 0x70f8
  let mut v53: u64; // d1 | stack - 0x6490 | stack - 0x70f0
  let mut v54: u64; // q1 | stack - 0x70e8
  let mut v55: u64; // d0 | stack - 0x6480 | stack - 0x70e0
  let mut v56: u64; // q0 | stack - 0x6478 | stack - 0x70d8
  let mut v57: u64; // d1 | stack - 0x6470 | stack - 0x70d0
  let mut v58: u64; // q1 | stack - 0x6468 | stack - 0x70c8
  let mut v59: u64; // d0 | stack - 0x6460 | stack - 0x70c0
  let mut v60: u64; // q0 | stack - 0x6458 | stack - 0x70b8
  let mut v61: u64; // d1 | stack - 0x6450 | stack - 0x70b0
  let mut v62: u64; // q1 | stack - 0x70a8
  let mut v63: u64; // stack - 0x7078
  let mut v64: u64; // q0 | stack - 0x7058
  let mut v65: u64; // d1 | stack - 0x7050
  let mut v66: u64; // q1 | stack - 0x7048
  let mut v67: [u8; 16]; // q0 | stack - 0x7040
  let mut v68: [u8; 16]; // q1 | stack - 0x7030
  let mut v69: u64; // d0 | stack - 0x7020
  let mut v70: u64; // q0 | stack - 0x7018
  let mut v71: u64; // d1 | stack - 0x7010
  let mut v72: u64; // q1 | stack - 0x7008
  let mut v73: u64; // d0 | stack - 0x7000
  let mut v74: u64; // q0 | stack - 0x6ff8
  let mut v75: u64; // d1 | stack - 0x6ff0
  let mut v76: u64; // q1 | stack - 0x6fe8
  let mut v77: u64; // q0 | stack - 0x6fd8
  let mut v78: u64; // d1 | stack - 0x6fd0
  let mut v79: u64; // q1 | stack - 0x6fc8
  let mut v80: [u8; 16]; // q0 | stack - 0x6fc0
  let mut v81: [u8; 16]; // q1 | stack - 0x6fb0
  let mut v82: u64; // d0 | stack - 0x6fa0
  let mut v83: u64; // q0 | stack - 0x6f98
  let mut v84: u64; // d1 | stack - 0x6f90
  let mut v85: u64; // q1 | stack - 0x6f88
  let mut v86: u64; // d0 | stack - 0x6f80
  let mut v87: u64; // q0 | stack - 0x6f78
  let mut v88: u64; // d1 | stack - 0x6f70
  let mut v89: u64; // q1 | stack - 0x6f68
  let mut v90: u64; // stack - 0x6b70 | x9
  let mut v91: u64; // d1 | stack - 0x6738
  let mut v92: u64; // d0 | q1 | stack - 0x6730
  let mut v93: u64; // d0 | q0 | stack - 0x6728
  let mut v94: u64; // d1 | q0 | stack - 0x6720
  let mut v95: u64; // d0 | q1 | stack - 0x6718
  let mut v96: u64; // d0 | q0 | stack - 0x6710
  let mut v97: u64; // d1 | q0 | stack - 0x6708
  let mut v98: u64; // d1 | q1 | stack - 0x6700
  let mut v99: u64; // d1 | q1 | stack - 0x66f8
  let mut v100: u64; // d0 | q1 | stack - 0x66f0
  let mut v101: u64; // d0 | q0 | stack - 0x66e8
  let mut v102: u64; // d1 | q0 | stack - 0x66e0
  let mut v103: u64; // d0 | q1 | stack - 0x66d8
  let mut v104: u64; // d0 | q0 | stack - 0x66d0
  let mut v105: u64; // d1 | q0 | stack - 0x66c8
  let mut v106: u64; // d1 | q1 | stack - 0x66c0
  let mut v107: u64; // q1 | stack - 0x66b8 | x8
  let mut v108: [u8; 7]; // stack - 0x66af
  let mut v109: i64; // stack - 0x66a8 | stack - 0x74c8 | x8 | x9
  let mut v110: i64; // stack - 0x66a0 | stack - 0x74b8 | x1 | x8
  let mut v111: u64; // stack - 0x6698 | stack - 0x74c0 | x2 | x8
  let mut v112: u64; // stack - 0x6690 | stack - 0x74d0 | x0 | x8
  let mut v113: u64; // d0 | stack - 0x6540 | stack - 0x6688
  let mut v114: u64; // q0 | stack - 0x6680
  let mut v115: u64; // d1 | stack - 0x6678
  let mut v116: u64; // q1 | stack - 0x6670
  let mut v117: [u8; 16]; // q0 | stack - 0x6668
  let mut v118: [u8; 16]; // q1 | stack - 0x6658
  let mut v119: u64; // d1 | stack - 0x6648
  let mut v120: u64; // q1 | stack - 0x6640
  let mut v121: i64; // d2 | stack - 0x6638
  let mut v122: i64; // q2 | stack - 0x6630
  let mut v123: u64; // d1 | stack - 0x64e0 | stack - 0x6628
  let mut v124: u64; // q1 | stack - 0x64d8 | stack - 0x6620
  let mut v125: [u8; 16]; // q2 | stack - 0x64d0 | stack - 0x6618
  let mut v126: u64; // d0 | stack - 0x6600
  let mut v127: [u8; 5]; // stack - 0x65f8
  let mut v128: [u8; 3]; // stack - 0x65f3
  let mut v129: [u8; 5]; // stack - 0x65f0
  let mut v130: u64; // d0 | stack - 0x3290 | stack - 0x65e0
  let mut v131: u64; // q0 | stack - 0x3288 | stack - 0x65d8
  let mut v132: i64; // d1 | stack - 0x3280 | stack - 0x65d0
  let mut v133: i64; // q1 | stack - 0x3278 | stack - 0x65c8
  let mut v134: u64; // d0 | stack - 0x3250 | stack - 0x65a0
  let mut v135: u64; // q0 | stack - 0x3248 | stack - 0x6598
  let mut v136: u64; // d1 | stack - 0x3240 | stack - 0x6590
  let mut v137: u64; // q1 | stack - 0x3238 | stack - 0x6588
  let mut v138: u64; // d0 | stack - 0x3230 | stack - 0x6580
  let mut v139: u64; // q0 | stack - 0x3228 | stack - 0x6578
  let mut v140: u32; // stack - 0x2fff | stack - 0x6568 | w8 | w9
  let mut v141: [u8; 3]; // stack - 0x6564
  let mut v142: u64; // stack - 0x6558 | x10
  let mut v143: u64; // stack - 0x6550 | x8
  let mut v144: i64; // stack - 0x6548 | x8
  let mut v145: u64; // q0 | stack - 0x6538 | stack - 0x6680
  let mut v146: u64; // d1 | stack - 0x6530 | stack - 0x6678
  let mut v147: u64; // q1 | stack - 0x6528 | stack - 0x6670
  let mut v148: [u8; 16]; // q0 | stack - 0x6520 | stack - 0x6668
  let mut v149: [u8; 16]; // q1 | stack - 0x6510 | stack - 0x6658
  let mut v150: u64; // d1 | stack - 0x6500 | stack - 0x6648
  let mut v151: u64; // q1 | stack - 0x64f8 | stack - 0x6640
  let mut v152: i64; // d2 | stack - 0x64f0 | stack - 0x6638 | x8
  let mut v153: i64; // q2 | stack - 0x64e8 | stack - 0x6630 | x8
  let mut v154: u8; // stack - 0x64e0 | w8
  let mut v155: [u8; 7]; // stack - 0x64df
  let mut v156: u8; // stack - 0x64d8
  let mut v157: [u8; 7]; // stack - 0x64d7
  let mut v158: u8; // stack - 0x64d0
  let mut v159: i32; // stack - 0x64cf | w12
  let mut v160: u32; // stack - 0x64cb | w8
  let mut v161: [u8; 7]; // stack - 0x64c7
  let mut v162: [u8; 7]; // stack - 0x64bf | stack - 0x711f
  let mut v163: u8; // stack - 0x64b8
  let mut v164: [u8; 7]; // stack - 0x64b7
  let mut v165: u8; // stack - 0x64b0
  let mut v166: [u8; 7]; // stack - 0x64af
  let mut v167: u32; // stack - 0x64a8 | w22
  let mut v168: u32; // stack - 0x64a4
  let mut v169: u8; // stack - 0x64a0
  let mut v170: [u8; 7]; // stack - 0x649f
  let mut v171: i64; // q0 | stack - 0x3270 | stack - 0x3278 | stack - 0x6498 | stack - 0x70f8
  let mut v172: u8; // stack - 0x6490
  let mut v173: [u8; 7]; // stack - 0x648f
  let mut v174: u64; // q1 | stack - 0x3260 | stack - 0x3268 | stack - 0x6488 | stack - 0x70e8
  let mut v175: u8; // stack - 0x6480
  let mut v176: [u8; 7]; // stack - 0x647f
  let mut v177: u8; // stack - 0x6478
  let mut v178: [u8; 7]; // stack - 0x6477
  let mut v179: u8; // stack - 0x6470
  let mut v180: [u8; 7]; // stack - 0x646f
  let mut v181: u8; // stack - 0x6468
  let mut v182: [u8; 7]; // stack - 0x6467
  let mut v183: u8; // stack - 0x6460
  let mut v184: [u8; 7]; // stack - 0x645f
  let mut v185: u8; // stack - 0x6458
  let mut v186: [u8; 7]; // stack - 0x30c7 | stack - 0x6457
  let mut v187: u8; // stack - 0x30c0 | stack - 0x6450
  let mut v188: [u8; 7]; // stack - 0x30bf | stack - 0x644f
  let mut v189: u64; // q0 | q1 | stack - 0x30b8 | stack - 0x3220 | stack - 0x3228 | stack - 0x6448 | stack - 0x70a8
  let mut v190: u64; // stack - 0x3220 | stack - 0x6440 | x8
  let mut v191: [u8; 16]; // d0 | q0 | q1 | stack - 0x3288 | stack - 0x3290 | stack - 0x3298 | stack - 0x32a0 | stack - 0x6550 | stack - 0x6558 | stack - 0x6690 | stack - 0x6698 | stack - 0x74c0 | stack - 0x74d0 | x0 | x10 | x19 | x2 | x22 | x8 | x9
  let mut v192: i64; // d0 | d1 | q1 | stack - 0x3280 | stack - 0x64a0 | stack - 0x64a8 | stack - 0x6548 | stack - 0x66a8 | stack - 0x74c8 | x8 | x9
  let mut v193: i64; // q0 | q1 | stack - 0x3278 | x25
  let mut v194: i64; // d1 | stack - 0x3270 | stack - 0x6490
  let mut v195: u64; // q1 | stack - 0x3268
  let mut v196: u64; // d0 | d1 | stack - 0x3260 | stack - 0x6480
  let mut v197: u64; // d0 | q0 | q1 | stack - 0x3258 | stack - 0x6478 | stack - 0x6480
  let mut v198: u64; // d0 | q0 | stack - 0x3250 | stack - 0x6470 | stack - 0x6478
  let mut v199: u64; // d1 | q0 | stack - 0x3248 | stack - 0x6468 | stack - 0x6470
  let mut v200: u64; // d0 | d1 | q1 | stack - 0x3240 | stack - 0x6460 | stack - 0x6468
  let mut v201: u64; // d0 | q0 | q1 | stack - 0x3238 | stack - 0x6458 | stack - 0x6460
  let mut v202: u64; // d0 | d1 | q0 | stack - 0x3230 | stack - 0x6450 | stack - 0x6458
  let mut v203: u64; // d1 | q0 | q1 | stack - 0x3228 | stack - 0x6450
  let mut v204: u64; // q1 | stack - 0x3220 | x8
  let mut v205: u64; // d0 | stack - 0x312f | stack - 0x64bf
  let mut v206: u64; // q0 | stack - 0x3127 | stack - 0x64b7
  let mut v207: u64; // d1 | stack - 0x311f | stack - 0x64af
  let mut v208: u64; // q1 | stack - 0x3117 | stack - 0x64a7
  let mut v209: [u8; 16]; // q0 | stack - 0x310f | stack - 0x649f
  let mut v210: [u8; 16]; // q1 | stack - 0x30ff | stack - 0x648f
  let mut v211: u64; // d0 | stack - 0x30ef | stack - 0x647f
  let mut v212: u64; // q0 | stack - 0x30e7 | stack - 0x6477
  let mut v213: u64; // d1 | stack - 0x30df | stack - 0x646f
  let mut v214: u64; // q1 | stack - 0x30d7 | stack - 0x6467
  let mut v215: u64; // d0 | stack - 0x30cf | stack - 0x645f
  let mut v216: [u8; 7]; // stack - 0x30c7
  let mut v217: u8; // stack - 0x30c0
  let mut v218: [u8; 7]; // stack - 0x30bf
  let mut v219: u64; // q0 | stack - 0x30b8
  let mut v220: u64; // stack - 0x30b0 | x22
  let mut v221: u64; // d1 | stack - 0x30a0 | stack - 0x6738
  let mut v222: u64; // q1 | stack - 0x3098 | stack - 0x6730
  let mut v223: u64; // d0 | stack - 0x3090 | stack - 0x6728
  let mut v224: u64; // q0 | stack - 0x3088 | stack - 0x6720
  let mut v225: u64; // d0 | stack - 0x3080 | stack - 0x6718
  let mut v226: u64; // q0 | stack - 0x3078 | stack - 0x6710
  let mut v227: u64; // d1 | stack - 0x3070 | stack - 0x6708
  let mut v228: u64; // q1 | stack - 0x3068 | stack - 0x6700
  let mut v229: u64; // d1 | stack - 0x3060 | stack - 0x66f8
  let mut v230: u64; // q1 | stack - 0x3058 | stack - 0x66f0
  let mut v231: u64; // d0 | stack - 0x3050 | stack - 0x66e8
  let mut v232: u64; // q0 | stack - 0x3048 | stack - 0x66e0
  let mut v233: u64; // d0 | stack - 0x3040 | stack - 0x66d8
  let mut v234: u64; // q0 | stack - 0x3038 | stack - 0x66d0
  let mut v235: u64; // d1 | stack - 0x3030 | stack - 0x66c8
  let mut v236: u64; // q1 | stack - 0x3028 | stack - 0x66c0
  let mut v237: u64; // stack - 0x3020 | stack - 0x66b8 | x8
  let mut v238: u64; // d0 | stack - 0x3018 | stack - 0x6600
  let mut v239: [u8; 5]; // stack - 0x3010 | stack - 0x65f8
  let mut v240: [u8; 3]; // stack - 0x300b | stack - 0x65f3
  let mut v241: [u8; 5]; // stack - 0x3008 | stack - 0x65f0
  let mut v242: u8; // stack - 0x3000 | w27
  let mut v243: u32; // stack - 0x2fff | stack - 0x6568 | w9
  let mut v244: [u8; 3]; // stack - 0x2ffb | stack - 0x6564
  let mut v245: u64; // stack - 0x2ff8 | stack - 0x3298 | x22
  let mut v246: u64; // d0 | stack - 0x2ff0 | stack - 0x65e0
  let mut v247: u64; // q0 | stack - 0x2fe8 | stack - 0x65d8
  let mut v248: i64; // d1 | stack - 0x2fe0 | stack - 0x65d0
  let mut v249: i64; // q1 | stack - 0x2fd8 | stack - 0x65c8
  let mut v250: [u8; 16]; // q1 | stack - 0x2fd0 | stack - 0x65c0
  let mut v251: [u8; 16]; // q0 | stack - 0x2fc0 | stack - 0x65b0
  let mut v252: u64; // d0 | stack - 0x2fb0 | stack - 0x65a0
  let mut v253: u64; // q0 | stack - 0x2fa8 | stack - 0x6598
  let mut v254: u64; // d1 | stack - 0x2fa0 | stack - 0x6590
  let mut v255: u64; // q1 | stack - 0x2f98 | stack - 0x6588
  let mut v256: u64; // d0 | stack - 0x2f90 | stack - 0x6580
  let mut v257: u64; // q0 | stack - 0x2f88 | stack - 0x6578
  
  v7 = 0;
  v41 = 0;
  v27 = *((a1 as i64 + 0x990) as *mut i64);
  v8 = a2;
  if 0x7fffffffffffffff <= *((v27 + 0x10) as *mut u64) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aac98);
// label_1052356fc:
    __RINvMNtNtCs8Mbv00yxnRz_4core4cell4onceINtB3_8OnceCellINtNtB7_6option6OptionNtNtCsd3o7nXBhynO_6thread16transcript_index24FinalTranscriptSeparatorEE8try_initNCINvB2_11get_or_initNCNvMs8_B1d_NtB1d_14ThreadSnapshot31final_transcript_separator_kind0E0zEB1f_(v15,v10);
    a1 = v30;
    a3 = v31;
    a0 = v37;
    v29 = v63;
// label_105235714:
    if v15[0] == 2 {
      v29 = __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatejNCNvMsF_BR_NtBR_6Thread3len0EBR_(a1 as i64 + 0x10);
      v9._8_8_ = v29;
      v9._0_8_ = v29;
      v191._8_8_ = 2;
      v191._0_8_ = 0x1090f13a8;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0EBR_(&mut v8,a1 as i64 + 0x10,v9);
      if CONCAT71(v162,v8) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v164,v163),CONCAT71(v162,v8) << 4,8);
      }
    }
// label_10523571c:
    v27 = *((a1 as i64 + 0x13f0) as *mut i64);
    if *((v27 + 0x10) as *mut i64) != 0 {
      /* kuna: unstructured goto to label_10523617c */ panic!("kuna: unstructured goto to label_10523617c");
    }
    *((v27 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvMs_NtCsd3o7nXBhynO_6thread16transcript_indexNtB4_15TranscriptIndex4sync(&mut v14,v27 + 0x18);
    *((v27 + 0x10) as *mut i64) = *((v27 + 0x10) as *mut i64) + 1;
    v27 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot40source_segment_entry_at_or_before_offset(&mut v14,v29);
    if v27 != 0 {
      __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(v9,&mut v14,v27 + 0x730);
      if v9._0_8_ != -1 {
        memcpy(&mut v8,v9,0x3220);
        v33 = v167 as u64;
        if v167 != 0 {
          v28 = v19[v167 as u64 * 100 + 1] as *mut i64;
          if (*v28 != 1 || ((*(&mut v28[2] as *mut u32) as u64) <= v19[v167 as u64 * 100])) {
            v35 = core::ptr::null_mut__;
          }
          else {
            v35 = &mut v28[v19[v167 as u64 * 100] * 0xfe + 4] as *mut u64;
          }
          v24 = &mut v8;
          loop {
            if v24[0x30] != 0xff {
              (**((*(&mut v24[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v24[200] as *mut u64),*(&mut v24[0xb8] as *mut u64),*(&mut v24[0xc0] as *mut u64));
            }
            if *(&mut v24[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v24[0x318] as *mut u64) {
              (**((*(&mut v24[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v24[0x338] as *mut u64),*(&mut v24[0x328] as *mut u64),*(&mut v24[0x330] as *mut u64));
            }
            v24 = &mut v24[800];
            v33 -= 1;
            if !(v33 != 0) {
              break;
            }
          }
          v38 = a0;
          if v35 != core::ptr::null_mut__ {
            v27 = 0xf;
            if 0xf <= *v35 {
              v27 = *v35 - 0xf;
            }
            if v27 != 9 { // branch-flip
              if v27 != 0xf {
                /* kuna: unstructured goto to label_105235a50 */ panic!("kuna: unstructured goto to label_105235a50");
              }
              v27 = 400;
            }
            else {
              v27 = 0xb8;
            }
            v40 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(&mut v14,v35 as i64 + v27 + 0x80);
            v33 = SUB168(v40,8);
            if (SUB168(v40,0) == 1 && (v29 < v33)) {
              __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot18trailing_draft_run(v9,&mut v14);
              v29 = v220;
              if v39[0x170] != 0xff { // branch-flip
                v188 = v218;
                v189 = v219;
                v177 = ((v211 as u64) >> 0x38) as u8;
                v176 = v211 as [u8; 7];
                v179 = ((v212 as u64) >> 0x38) as u8;
                v178 = v212 as [u8; 7];
                v181 = ((v213 as u64) >> 0x38) as u8;
                v180 = v213 as [u8; 7];
                v183 = ((v214 as u64) >> 0x38) as u8;
                v182 = v214 as [u8; 7];
                v185 = ((v215 as u64) >> 0x38) as u8;
                v184 = v215 as [u8; 7];
                v187 = v217;
                v186 = v216;
                v163 = ((v205 as u64) >> 0x38) as u8;
                v162 = v205 as [u8; 7];
                v165 = ((v206 as u64) >> 0x38) as u8;
                v164 = v206 as [u8; 7];
                v167._0_1_ = ((v207 as u64) >> 0x38) as u8;
                v166 = v207 as [u8; 7];
                v169 = ((v208 as u64) >> 0x38) as u8;
                v168 = ((v208 as u64) >> 0x18) as u32;
                v167._1_3_ = v208 as [u8; 3];
                v172 = SUB161(v209._0_16_,0xf);
                v171 = SUB168(v209._0_16_,7);
                v170 = SUB167(v209._0_16_,0);
                v175 = SUB161(v210._0_16_,0xf);
                v174 = SUB168(v210._0_16_,7);
                v173 = SUB167(v210._0_16_,0);
                v8 = v39[0x170];
                __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(v11,&mut v14,&mut v8);
                v34 = v90;
                if v11[0] == 0 {
                  v34 = v29;
                }
                __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(&mut v14);
              }
              else {
                v34 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(&mut v14);
              }
              if v9._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_ << 7,8);
              }
              if v193 != 0 {
                v36 = (v192 + 0x110) as *mut u64;
                v38 = 0xffffffffffffffff as *mut u8;
                v27 = v193;
                loop {
                  v21 = *(*v36 as *mut i64);
                  *(*v36 as *mut i64) = v21 + -1;
                  LORelease();
                  if v21 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v36);
                  }
                  v36 = &mut v36[0x27];
                  v27 -= 1;
                  if !(v27 != 0) {
                    break;
                  }
                }
              }
              if v191._8_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v191._8_8_ * 0x138,8);
              }
              v29 = 0;
              if v33 <= v34 {
                v29 = v34 - v33;
              }
              if (v29 <= 1 || (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(&mut v14,v33,0x1090f13a8,2) & 1 == 0)) {
                v9._8_8_ = v33;
                v9._0_8_ = v33;
                v191._8_8_ = 2;
                v191._0_8_ = 0x1090f13a8;
                __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0EBR_(&mut v8,a1 as i64 + 0x10,v9);
                if CONCAT71(v162,v8) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v164,v163),CONCAT71(v162,v8) << 4,8);
                }
              }
              v29 = v33;
            }
          }
        }
      }
    }
// label_105235a50:
    v27 = *((a1 as i64 + 0x13f0) as *mut i64);
    if *((v27 + 0x10) as *mut i64) != 0 {
      /* kuna: unstructured goto to label_10523617c */ panic!("kuna: unstructured goto to label_10523617c");
    }
    *((v27 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvMs_NtCsd3o7nXBhynO_6thread16transcript_indexNtB4_15TranscriptIndex4sync(v11,v27 + 0x18);
    *((v27 + 0x10) as *mut i64) = *((v27 + 0x10) as *mut i64) + 1;
    if a3 == core::ptr::null_mut__ {
      v38 = 0x2 as *mut u8;
// label_105235f2c:
      v162 = (v29 >> 8) as [u8; 7];
      v5 = v162;
      v8 = v29 as u8;
      v4 = v8;
      v16 = 0;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_13buffer_anchor12BufferAnchorENCNvMsF_BR_NtBR_6Thread13create_anchor0EBR_(v9,a1 as i64 + 0x10,&mut v8,&mut v16);
      v1 = *v39;
      if v1 == 0xff {
        /* kuna: unstructured goto to label_105236188 */ panic!("kuna: unstructured goto to label_105236188");
      }
      v140 = *(&mut v39[1] as *mut u32);
      v141 = ((*(&mut v39[4] as *mut u32) as u32) >> 8) as [u8; 3];
      v140._0_3_ = *(&mut v39[1] as *mut u32) as [u8; 3];
      v140._3_1_ = *(&mut v39[4] as *mut u32) as u8;
      v25 = v9._8_8_;
      v134 = v198;
      v135 = v199;
      v136 = v200;
      v137 = v201;
      v138 = v202;
      v139 = v203;
      v130 = v191._0_8_;
      v131 = v191._8_8_;
      v132 = v192;
      v133 = v193;
      v3._8_8_ = v197;
      v3._0_8_ = v196;
      v2._8_8_ = v195;
      v2._0_8_ = v194;
      v16 = 1;
      v8 = v4;
      v162 = v5;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_13buffer_anchor12BufferAnchorENCNvMsF_BR_NtBR_6Thread13create_anchor0EBR_(v9,a1 as i64 + 0x10,&mut v8,&mut v16);
      v4 = v9[0];
      if v9[0] != 0xff {
        *(&mut a0[1] as *mut u32) = v9._1_4_;
        *(&mut a0[4] as *mut u32) = v9._4_4_;
        v6 = v9._8_8_;
        *(&mut a0[0x50] as *mut u64) = v198;
        *(&mut a0[0x58] as *mut u64) = v199;
        *(&mut a0[0x60] as *mut u64) = v200;
        *(&mut a0[0x68] as *mut u64) = v201;
        *(&mut a0[0x70] as *mut u64) = v202;
        *(&mut a0[0x78] as *mut u64) = v203;
        *(&mut a0[0x10] as *mut u64) = v191._0_8_;
        *(&mut a0[0x18] as *mut u64) = v191._8_8_;
        *(&mut a0[0x20] as *mut i64) = v192;
        *(&mut a0[0x28] as *mut i64) = v193;
        *(&mut a0[0x30] as *mut i64) = v194;
        *(&mut a0[0x38] as *mut u64) = v195;
        *(&mut a0[0x40] as *mut u64) = v196;
        *(&mut a0[0x48] as *mut u64) = v197;
        v9._8_8_ = v44;
        v9._0_8_ = v38 as u64;
        v191._8_8_ = v43;
        v191._0_8_ = v41;
        v192 = v42;
        v193 = 0;
        v195 = 0xffffffffffffffff;
        v220 = 0xffffffffffffffff;
        v233 = v103;
        v234 = v104;
        v235 = v105;
        v236 = v106;
        v237 = v107;
        v225 = v95;
        v226 = v96;
        v227 = v97;
        v228 = v98;
        v231 = v101;
        v232 = v102;
        v229 = v99;
        v230 = v100;
        v223 = v93;
        v224 = v94;
        v221 = v91;
        v222 = v92;
        v238 = v126;
        v239 = v127;
        v241 = v129;
        v240 = v128;
        v244 = v141;
        v243 = v140;
        v245 = v25;
        v252 = v134;
        v253 = v135;
        v254 = v136;
        v255 = v137;
        v256 = v138;
        v257 = v139;
        v246 = v130;
        v247 = v131;
        v248 = v132;
        v249 = v133;
        v251._0_16_ = v3._0_16_;
        v250._0_16_ = v2._0_16_;
        v242 = v1;
        __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateuNCNvMsg_NtBR_9subagentsNtBR_6Thread46admit_received_messages_with_response_boundarys8_0EBR_(a1 as i64 + 0x10,v9);
        *a0 = v4;
        *(&mut a0[8] as *mut u64) = v6;
        /* kuna: unstructured goto to label_105236120 */ panic!("kuna: unstructured goto to label_105236120");
      }
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v8);
      v24 = _could_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_;
      v25 = 0x38;
      /* kuna: unstructured goto to label_1052361cc */ panic!("kuna: unstructured goto to label_1052361cc");
    }
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot33turn_boundary_at_or_before_offset(&mut v16,v11,v29);
    v33 = CONCAT71(v108,v16);
    if v33 != 0xffffffffffffffff {
      v44 = v110;
      v42 = v109;
      v43 = v111;
      v41 = v112;
      v150 = v119;
      v151 = v120;
      v152 = v121;
      v153 = v122;
      v155 = ((v123 as u64) >> 8) as [u8; 7];
      v154 = v123 as u8;
      v157 = ((v124 as u64) >> 8) as [u8; 7];
      v156 = v124 as u8;
      v161 = SUB167(v125._0_16_,9);
      v160 = SUB164(v125._0_16_,5);
      v159 = SUB164(v125._0_16_,1);
      v158 = SUB161(v125._0_16_,0);
      v17 = v113;
      v145 = v114;
      v146 = v115;
      v147 = v116;
      v148._0_16_ = v117._0_16_;
      v149._0_16_ = v118._0_16_;
      v17._0_1_ = v113 as u8;
      v4 = v17 as u8;
      v1 = *a3;
      v20 = v17 as u8 != v1;
      if v20 { // branch-flip
// label_105235be4:
        __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(v9,v11,&mut v17);
        if v9._0_8_ != -1 { // branch-flip
          memcpy(&mut v8,v9,0x3220);
          v34 = v167 as u64;
          if v167 != 0 {
            v28 = v19[v167 as u64 * 100 + 1] as *mut i64;
            if (*v28 != 1 || ((*(&mut v28[2] as *mut u32) as u64) <= v19[v167 as u64 * 100])) {
              v28 = core::ptr::null_mut__;
            }
            else {
              v28 = &mut v28[v19[v167 as u64 * 100] * 0xfe + 4];
            }
            v24 = &mut v8;
            loop {
              if v24[0x30] != 0xff {
                (**((*(&mut v24[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v24[200] as *mut u64),*(&mut v24[0xb8] as *mut u64),*(&mut v24[0xc0] as *mut u64));
              }
              if *(&mut v24[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v24[0x318] as *mut u64) {
                (**((*(&mut v24[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v24[0x338] as *mut u64),*(&mut v24[0x328] as *mut u64),*(&mut v24[0x330] as *mut u64));
              }
              v24 = &mut v24[800];
              v34 -= 1;
              if !(v34 != 0) {
                break;
              }
            }
            if (((v28 == core::ptr::null_mut__ || (*v28 != 0x10)) || (*(&mut v28[0x42] as *mut u8) == 0xff)) || (*(&mut v28[0x42] as *mut u8) != v1)) {
              /* kuna: unstructured goto to label_105235d64 */ panic!("kuna: unstructured goto to label_105235d64");
            }
            v23 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v28[0x43],&mut a3[8]);
            v22 = 0;
            if v1 != 0x2 {
              v22 = v23;
            }
            v34 = v22 as u64;
            if (v1 == 0x2 && (v23 != 0)) {
              if (*(&mut v28[0x51] as *mut u8) == a3[0x78] && ((v28[0x4d] == *(&mut a3[0x58] as *mut i64) && (*(&mut v28[0x4e] as *mut u8) == a3[0x60])))) {
                if *(&mut v28[0x4e] as *mut u8) != b'\0' { // branch-flip
                  if *((v28 as i64 + 0x279) as *mut i64) == *(&mut a3[0x69] as *mut i64) && *((v28 as i64 + 0x271) as *mut i64) == *(&mut a3[0x61] as *mut i64) {
// label_105236224:
                    if v28[0x4c] == *(&mut a3[0x50] as *mut i64) {
                      v34 = (*((v28 as i64 + 0x211) as *mut u8) == a3[1]) as u64;
                      /* kuna: unstructured goto to label_105235d6c */ panic!("kuna: unstructured goto to label_105235d6c");
                    }
                  }
                }
                else if (*((v28 as i64 + 0x271) as *mut i64) == *(&mut a3[0x61] as *mut i64) && *((v28 as i64 + 0x279) as *mut i64) == *(&mut a3[0x69] as *mut i64)) && *((v28 as i64 + 0x281) as *mut i32) == *(&mut a3[0x71] as *mut i32) {
                  /* kuna: unstructured goto to label_105236224 */ panic!("kuna: unstructured goto to label_105236224");
                }
              }
              v34 = 0;
            }
          }
        }
        else {
// label_105235d64:
          v34 = 0;
        }
      }
      else {
        v22 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v17 as u64 | 8,&mut a3[8]);
        if (v4 == 0x2 && (v22 != 0)) {
          if (v160._3_1_ == a3[0x78] && ((v153 == *(&mut a3[0x58] as *mut i64) && (v154 == a3[0x60] as u8)))) {
            if v154 & 1 != 0 { // branch-flip
              if CONCAT17(v158,v157) == *(&mut a3[0x69] as *mut i64) && CONCAT17(v156,v155) == *(&mut a3[0x61] as *mut i64) {
// label_105235bc4:
                if (v152 == *(&mut a3[0x50] as *mut i64) && (v17._1_1_ == a3[1])) {
                  /* kuna: unstructured goto to label_105235b94 */ panic!("kuna: unstructured goto to label_105235b94");
                }
              }
            }
            else if (CONCAT17(v156,v155) == *(&mut a3[0x61] as *mut i64) && CONCAT17(v158,v157) == *(&mut a3[0x69] as *mut i64)) && v159 == *(&mut a3[0x71] as *mut i32) {
              /* kuna: unstructured goto to label_105235bc4 */ panic!("kuna: unstructured goto to label_105235bc4");
            }
          }
          /* kuna: unstructured goto to label_105235be4 */ panic!("kuna: unstructured goto to label_105235be4");
        }
        v23 = 0;
        if v4 != 0x2 {
          v23 = v22;
        }
        if v23 & 1 == 0 {
          /* kuna: unstructured goto to label_105235be4 */ panic!("kuna: unstructured goto to label_105235be4");
        }
// label_105235b94:
        v34 = 1;
      }
// label_105235d6c:
      if 2 <= v33 {
        (**((v109 + 0x20) as *mut *mut *const ()))(v112,v110,v111);
      }
      if v34 & 1 != 0 {
        v38 = 0x2 as *mut u8;
        /* kuna: unstructured goto to label_105235f2c */ panic!("kuna: unstructured goto to label_105235f2c");
      }
    }
    __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(v9,v11,a3);
    if v9._0_8_ != -1 {
      memcpy(&mut v8,v9,0x3220);
      v33 = v167 as u64;
      if v167 != 0 {
        v28 = v19[v167 as u64 * 100 + 1] as *mut i64;
        if (*v28 != 1 || ((*(&mut v28[2] as *mut u32) as u64) <= v19[v167 as u64 * 100])) {
          v28 = core::ptr::null_mut__;
        }
        else {
          v28 = &mut v28[v19[v167 as u64 * 100] * 0xfe + 4];
        }
        v24 = &mut v8;
        loop {
          if v24[0x30] != 0xff {
            (**((*(&mut v24[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v24[200] as *mut u64),*(&mut v24[0xb8] as *mut u64),*(&mut v24[0xc0] as *mut u64));
          }
          if *(&mut v24[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v24[0x318] as *mut u64) {
            (**((*(&mut v24[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v24[0x338] as *mut u64),*(&mut v24[0x328] as *mut u64),*(&mut v24[0x330] as *mut u64));
          }
          v24 = &mut v24[800];
          v33 -= 1;
          if !(v33 != 0) {
            break;
          }
        }
        if (v28 != core::ptr::null_mut__ && (*v28 == 0x10)) {
          v127 = SUB165(*(&mut v28[0x52] as *mut [u8; 16]),8);
          v126 = SUB168(*(&mut v28[0x52] as *mut [u8; 16]),0);
          v129 = ((*((v28 as i64 + 0x29d) as *mut u64) as u64) >> 0x18) as [u8; 5];
          v128 = *((v28 as i64 + 0x29d) as *mut u64) as [u8; 3];
          if v28[1] != 1 { // branch-flip
            v38 = core::ptr::null_mut__;
          }
          else {
            if v28[2] as *mut u64 != core::ptr::null_mut__ { // branch-flip
              (**((v28[2] as *mut u64) as *mut *mut *const ()))(&mut v18,&mut v28[5],v28[3],v28[4]);
            }
            else {
              v18 = 0;
            }
            v38 = 0x1 as *mut u8;
          }
          v100 = *(&mut a3[0x40] as *mut u64);
          v101 = *(&mut a3[0x48] as *mut u64);
          v102 = *(&mut a3[0x50] as *mut u64);
          v103 = *(&mut a3[0x58] as *mut u64);
          v104 = *(&mut a3[0x60] as *mut u64);
          v105 = *(&mut a3[0x68] as *mut u64);
          v106 = *(&mut a3[0x70] as *mut u64);
          v107 = *(&mut a3[0x78] as *mut u64);
          v92 = *(a3 as *mut u64);
          v93 = *(&mut a3[8] as *mut u64);
          v94 = *(&mut a3[0x10] as *mut u64);
          v95 = *(&mut a3[0x18] as *mut u64);
          v96 = *(&mut a3[0x20] as *mut u64);
          v97 = *(&mut a3[0x28] as *mut u64);
          v98 = *(&mut a3[0x30] as *mut u64);
          v99 = *(&mut a3[0x38] as *mut u64);
          v43 = v143;
          v44 = v18;
          v41 = v142;
          v42 = v144;
          /* kuna: unstructured goto to label_105235f2c */ panic!("kuna: unstructured goto to label_105235f2c");
        }
      }
    }
    *(&mut a0[8] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread(_the_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_,0x31);
    *a0 = 0xfe;
  }
  else {
    v192 = *((v27 + 0x460) as *mut i64);
    v193 = *((v27 + 0x468) as *mut i64);
    v9._0_16_ = *((v27 + 0xa8) as *mut [u8; 16]);
    v191._0_16_ = *((v27 + 0xb8) as *mut [u8; 16]);
    if __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatebNCNvMsg_NtBR_9subagentsNtBR_6Thread45has_unanswered_received_message_in_transcript0EBR_(a1 as i64 + 0x10,&mut v8,v9) & 1 == 0 {
      if __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatebNCINvMsg_NtBR_9subagentsNtBR_6Thread31has_pending_agent_message_whereNCNvB1C_26has_pending_agent_messages0E0EBR_(a1 as i64 + 0x10,v13) & 1 != 0 {
        __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateuNCNvMsg_NtBR_9subagentsNtBR_6Thread46admit_received_messages_with_response_boundary0EBR_(a1 as i64 + 0x10);
      }
      *a0 = 0xff;
      return;
    }
    v39 = v9;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread14composer_state(v9,a1);
    if v9[0] == 0x4 {
      v176 = ((v197 as u64) >> 8) as [u8; 7];
      v175 = v197 as u8;
      v178 = ((v198 as u64) >> 8) as [u8; 7];
      v177 = v198 as u8;
      v180 = ((v199 as u64) >> 8) as [u8; 7];
      v179 = v199 as u8;
      v182 = ((v200 as u64) >> 8) as [u8; 7];
      v181 = v200 as u8;
      v184 = ((v201 as u64) >> 8) as [u8; 7];
      v183 = v201 as u8;
      v186 = ((v202 as u64) >> 8) as [u8; 7];
      v185 = v202 as u8;
      v188 = ((v203 as u64) >> 8) as [u8; 7];
      v187 = v203 as u8;
      v189 = v204;
      v162 = SUB167(v9._0_16_,9);
      v8 = SUB161(v9._0_16_,8);
      v164 = SUB167(v191._0_16_,1);
      v163 = SUB161(v191._0_16_,0);
      v166 = SUB167(v191._0_16_,9);
      v165 = SUB161(v191._0_16_,8);
      v168 = ((v192 as u64) >> 0x20) as u32;
      v167 = v192 as u32;
      v171 = v194;
      v170 = ((v193 as u64) >> 8) as [u8; 7];
      v169 = v193 as u8;
      v174 = v196;
      v173 = ((v195 as u64) >> 8) as [u8; 7];
      v172 = v195 as u8;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatebNCNvMsF_BR_NtBR_6Thread36remove_empty_trailing_composer_draft0EBR_(a1 as i64 + 0x10,&mut v8);
    }
    v27 = *((a1 as i64 + 0x13f0) as *mut i64);
    if *((v27 + 0x10) as *mut i64) == 0 {
      *((v27 + 0x10) as *mut u64) = 0xffffffffffffffff;
      __RNvMs_NtCsd3o7nXBhynO_6thread16transcript_indexNtB4_15TranscriptIndex4sync(v10,v27 + 0x18);
      *((v27 + 0x10) as *mut i64) = *((v27 + 0x10) as *mut i64) + 1;
      v32 = v11;
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread14composer_state(v11,a1);
      v1 = v11[0] as u8 - 3;
      if (v11[0] as u8) <= 2 {
        v1 = 0x2;
      }
      if v1 == b'\0' {
        v30 = a1;
        v31 = a3;
        v37 = a0;
        v29 = v63;
        if v15[0] == -1 {
          /* kuna: unstructured goto to label_1052356fc */ panic!("kuna: unstructured goto to label_1052356fc");
        }
        /* kuna: unstructured goto to label_105235714 */ panic!("kuna: unstructured goto to label_105235714");
      }
      if v1 == 0x1 {
        v32 = v12;
      }
      v69 = *(&mut v32[0x10] as *mut u64);
      v70 = *(&mut v32[0x12] as *mut u64);
      v71 = *(&mut v32[0x14] as *mut u64);
      v72 = *(&mut v32[0x16] as *mut u64);
      v73 = *(&mut v32[0x18] as *mut u64);
      v74 = *(&mut v32[0x1a] as *mut u64);
      v75 = *(&mut v32[0x1c] as *mut u64);
      v76 = *(&mut v32[0x1e] as *mut u64);
      v7 = *(v32 as *mut u64);
      v64 = *(&mut v32[2] as *mut u64);
      v65 = *(&mut v32[4] as *mut u64);
      v66 = *(&mut v32[6] as *mut u64);
      v67._0_16_ = *(&mut v32[8] as *mut [u8; 16]);
      v68._0_16_ = *(&mut v32[0xc] as *mut [u8; 16]);
      if v45 != -1 { // branch-flip
        if v46 != 0xff { // branch-flip
          v176 = ((v55 as u64) >> 8) as [u8; 7];
          v175 = v55 as u8;
          v178 = ((v56 as u64) >> 8) as [u8; 7];
          v177 = v56 as u8;
          v180 = ((v57 as u64) >> 8) as [u8; 7];
          v179 = v57 as u8;
          v182 = ((v58 as u64) >> 8) as [u8; 7];
          v181 = v58 as u8;
          v184 = ((v59 as u64) >> 8) as [u8; 7];
          v183 = v59 as u8;
          v186 = ((v60 as u64) >> 8) as [u8; 7];
          v185 = v60 as u8;
          v188 = ((v61 as u64) >> 8) as [u8; 7];
          v187 = v61 as u8;
          v189 = v62;
          v162 = v47;
          v8 = v46;
          v164 = ((v48 as u64) >> 8) as [u8; 7];
          v163 = v48 as u8;
          v166 = ((v49 as u64) >> 8) as [u8; 7];
          v165 = v49 as u8;
          v168 = ((v50 as u64) >> 0x20) as u32;
          v167 = v50 as u32;
          v170 = ((v51 as u64) >> 8) as [u8; 7];
          v169 = v51 as u8;
          v171 = v52;
          v173 = ((v53 as u64) >> 8) as [u8; 7];
          v172 = v53 as u8;
          v174 = v54;
        }
        else {
          v8 = v46;
        }
      }
      else {
        __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot25trailing_draft_boundaries(v9,v10);
        v184 = ((v200 as u64) >> 8) as [u8; 7];
        v183 = v200 as u8;
        v186 = ((v201 as u64) >> 8) as [u8; 7];
        v185 = v201 as u8;
        v188 = ((v202 as u64) >> 8) as [u8; 7];
        v187 = v202 as u8;
        v189 = v203;
        v190 = v204;
        v170 = ((v192 as u64) >> 8) as [u8; 7];
        v169 = v192 as u8;
        v171 = v193;
        v173 = ((v194 as u64) >> 8) as [u8; 7];
        v172 = v194 as u8;
        v174 = v195;
        v180 = ((v198 as u64) >> 8) as [u8; 7];
        v179 = v198 as u8;
        v182 = ((v199 as u64) >> 8) as [u8; 7];
        v181 = v199 as u8;
        v176 = ((v196 as u64) >> 8) as [u8; 7];
        v175 = v196 as u8;
        v178 = ((v197 as u64) >> 8) as [u8; 7];
        v177 = v197 as u8;
        v166 = SUB167(v191._0_16_,1);
        v165 = SUB161(v191._0_16_,0);
        v168 = SUB164(v191._0_16_,0xc);
        v167 = SUB164(v191._0_16_,8);
        v162 = SUB167(v9._0_16_,1);
        v8 = SUB161(v9._0_16_,0);
        v164 = SUB167(v9._0_16_,9);
        v163 = SUB161(v9._0_16_,8);
      }
      v24 = &mut v7 as *mut u8;
      if v8 != 0xff {
        v24 = &mut v8;
      }
      v82 = *(&mut v24[0x40] as *mut u64);
      v83 = *(&mut v24[0x48] as *mut u64);
      v84 = *(&mut v24[0x50] as *mut u64);
      v85 = *(&mut v24[0x58] as *mut u64);
      v86 = *(&mut v24[0x60] as *mut u64);
      v87 = *(&mut v24[0x68] as *mut u64);
      v88 = *(&mut v24[0x70] as *mut u64);
      v89 = *(&mut v24[0x78] as *mut u64);
      v14 = *(v24 as *mut u64);
      v77 = *(&mut v24[8] as *mut u64);
      v78 = *(&mut v24[0x10] as *mut u64);
      v79 = *(&mut v24[0x18] as *mut u64);
      v80._0_16_ = *(&mut v24[0x20] as *mut [u8; 16]);
      v81._0_16_ = *(&mut v24[0x30] as *mut [u8; 16]);
      v40 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot29draft_separator_storage_start(v10,&mut v14);
      v29 = SUB168(v40,8);
      if SUB168(v40,0) != 1 { // branch-flip
        v40 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v10,&mut v14);
        v33 = SUB168(v40,8);
        if SUB168(v40,0) & 1 == 0 {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v9);
          v24 = _the_composer_boundary_is_not_visiblenot_a_subthreadcould_not_anchor_the_received_message_s_preceding_separatorcould_not_anchor_the_end_of_the_preceding_separatorthe_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_;
          v26 = v9;
          v25 = 0x24;
// label_105236294:
          *(&mut a0[8] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread(v24,v25,v26);
          *a0 = 0xfe;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v10); // return-dupe
          return;
        }
        v162 = SUB167(v40,9);
        v8 = SUB161(v40,8);
        if 2 <= v33 {
          v29 = v33 - 2;
          if __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(v10,v33 - 2,0x1090f13a8,2) & 0xffffffff == 1 {
            /* kuna: unstructured goto to label_10523571c */ panic!("kuna: unstructured goto to label_10523571c");
          }
        }
        __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateuNCNvMsg_NtBR_9subagentsNtBR_6Thread46admit_received_messages_with_response_boundarys1_0EBR_(a1 as i64 + 0x10,&mut v8,&mut v14);
        v29 = v33;
      }
      else {
        __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(v9,v10,&mut v14);
        if v9._0_4_ & 1 == 0 {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v8);
          v24 = _the_composer_enclosure_is_not_visiblethe_active_generation_s_assistant_turn_is_missingcould_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_;
          v26 = &mut v8;
          v25 = 0x25;
          /* kuna: unstructured goto to label_105236294 */ panic!("kuna: unstructured goto to label_105236294");
        }
        v25 = v191._8_8_;
        v33 = 0;
        if v29 <= (v191._8_8_ as u64) {
          v33 = v191._8_8_ - v29;
        }
        if v33 > 1 {
          if __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(v10,v29,0x1090f13a8,2) & 1 != 0 {
            /* kuna: unstructured goto to label_10523571c */ panic!("kuna: unstructured goto to label_10523571c");
          }
        }
        v9._8_8_ = v25;
        v9._0_8_ = v25;
        v191._8_8_ = 2;
        v191._0_8_ = 0x1090f13a8;
        __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0EBR_(&mut v8,a1 as i64 + 0x10,v9);
        if CONCAT71(v162,v8) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v164,v163),CONCAT71(v162,v8) << 4,8);
        }
        v29 = v25;
      }
      /* kuna: unstructured goto to label_10523571c */ panic!("kuna: unstructured goto to label_10523571c");
    }
// label_10523617c:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098ad738);
// label_105236188:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v8);
    v24 = _could_not_anchor_the_agent_message_response_boundarycould_not_anchor_agent_output_after_the_received_messagezed_devforward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_;
    v25 = 0x34;
// label_1052361cc:
    *(&mut a0[8] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread(v24,v25,&mut v8);
    *a0 = 0xfe;
    if (v38 as u64 & 1 != 0 && (v44 != 0)) {
      (**((v44 + 0x20) as *mut *mut *const ()))(v42,v41,v43);
    }
  }
// label_105236120:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v11);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(&mut v14);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v10);
  return;
}
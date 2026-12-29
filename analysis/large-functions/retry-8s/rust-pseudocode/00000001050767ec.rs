// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1050767ec; symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector19read_snapshot_slice

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector19read_snapshot_slice(mut a0: i64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u32)
{
  let mut v1: u8; // stack - 0x32b0 | w26
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0x6b90 | stack - 0x6ba8 | stack - 0xa5c1 | stack - 0xa5c8 | stack - 0xa5d0 | stack - 0xa5e8 | x0
  let mut v4: [u8; 16]; // d0 | q0 | q1 | stack - 0x64c8 | stack - 0x64ce | stack - 0x64cf | stack - 0x64d0 | stack - 0x6af0 | x8
  let mut v5: [u8; 16]; // d1 | q0 | q1 | stack - 0x64b4 | stack - 0x64b8 | stack - 0x64c0 | stack - 0x6ae0
  let mut v6: [u8; 16]; // q0 | q1 | ram 0x1098a9790 | stack - 0xa4a8 | stack - 0xa830
  let mut v7: [u8; 16]; // stack - 0xa4a8 | x1:x0
  let mut v8: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0xa4a8 | stack - 0xa820 | x1:x0
  let mut v9: i64; // stack - 0xa3c8 | x26
  let mut v10: i64; // stack - 0xa3a0 | stack - 0xa848 | x8 | x9
  let mut v11: u64; // stack - 0xa398 | stack - 0xa858 | x0 | x8
  let mut v12: [u8; 16]; // d1 | q1 | stack - 0x6340 | stack - 0x6348 | stack - 0x7288 | stack - 0xa4b0 | stack - 0xa538 | x1 | x22 | x23 | x8 | x9
  let mut v13: u64; // d0 | d1 | stack - 0x32b0 | stack - 0x6e98 | stack - 0x7090 | w8 | x20 | x8 | x9
  let mut v14: [u64; 96]; // stack - 0x35b0
  let mut v15: [*mut (); 3]; // stack - 0xa798 | stack - 0xa7a0 | stack - 0xa7a8 | x1 | x10 | x11 | x8 | x9
  let mut v16: u8; // stack - 0x64d0 | stack - 0xa6d8 | w20 | w8
  let mut v17: u64; // stack - 0xa6e0
  let mut v18: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0xa630 | stack - 0xa7b0 | stack - 0xa7b8 | stack - 0xa820 | x11 | x27 | x9
  let mut v19: u64; // q0 | q1 | stack - 0x32a8 | stack - 0x7088 | x8
  let mut v20: [u8; 688]; // stack - 0x6e90
  let mut v21: [u8; 132]; // stack - 0xa788
  let mut v22: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0xa700 | stack - 0xa820 | x25 | x27 | x9
  let mut v23: i64; // stack - 0x6eb0 | stack - 0xa7e0 | x8
  let mut v24: i64; // stack - 0xa658 | w8 | x0 | x19
  let mut v25: u64; // stack - 0x6e98 | x8
  let mut v26: u64; // q1 | stack - 0x6bd8 | stack - 0xa4a8 | stack - 0xa618 | x25 | x8
  let mut v27: u8; // stack - 0x64d0 | stack - 0xa6d8 | w20 | w8
  let mut v28: [u8; 8]; // stack - 0x7098
  let mut v29: u64; // d0 | d1 | stack - 0x32b0 | stack - 0x6ad0 | stack - 0x7090
  let mut v30: [u64; 5]; // stack - 0x67d0
  let mut v31: [u8; 16]; // q1 | stack - 0x6a40 | stack - 0x6b10 | x8
  let mut v32: [u8; 392]; // stack - 0x6780
  let mut v33: [u8; 72]; // stack - 0x65f0
  let mut v34: u64; // q0 | q1 | stack - 0x32a8 | stack - 0x68a8
  let mut v35: u64; // stack - 0x6788 | stack - 0x6e98 | x8
  let mut v36: u64; // q0 | stack - 0xa6d0
  let mut v37: i64; // d0 | stack - 0xa610
  let mut v38: [u8; 16]; // q0 | q1 | stack - 0x6b08 | stack - 0x6b10 | stack - 0x70c8 | stack - 0x70d0 | stack - 0xa630 | stack - 0xa7c8 | x10 | x26 | x8 | x9
  let mut v39: u64; // d1 | stack - 0x6be0 | stack - 0xa4a8 | stack - 0xa620 | x20 | x8
  let mut v40: [u8; 136]; // stack - 0x3120
  let mut v41: [u8; 380]; // stack - 0xa390
  let mut v42: bool; // cy | tmpcy | tmpzr | w25 | zr
  let mut v43: u32; // w0
  let mut v44: u32; // stack - 0xa7c8 | w0 | w8 | w9
  let mut v45: u64; // d0 | d1 | q1 | stack - 0x6928 | stack - 0x6940 | stack - 0x6a08 | stack - 0x6ba8 | stack - 0xa488 | stack - 0xa5e8 | stack - 0xa620 | stack - 0xa630 | stack - 0xa7b8 | stack - 0xa7c0 | x0 | x11 | x27 | x8
  let mut v46: u64; // stack - 0xa398 | stack - 0xa3b0 | stack - 0xa850 | stack - 0xa858 | x0 | x8 | x9
  let mut v47: u64; // d1 | q0 | stack - 0x6a18 | stack - 0x6bb8 | stack - 0x6be0 | stack - 0xa480 | stack - 0xa5b9 | stack - 0xa5f8 | stack - 0xa620 | stack - 0xa700 | stack - 0xa810 | x1 | x20 | x27 | x8
  let mut v48: u32; // stack - 0x3230 | stack - 0xa7c8 | w0 | w23 | w8 | w9
  let mut v49: *mut i64; // x8
  let mut v50: *mut *const (); // pc | x8
  let mut v51: i64; // stack - 0x3010 | stack - 0x31a0 | stack - 0x31b8 | stack - 0x70d0 | stack - 0xa7c8 | x1 | x26 | x27 | x8
  let mut v52: u8; // b8 | d8 | h8 | s8 | w9
  let mut v53: *mut (); // x9
  let mut v54: i64; // d1 | q1 | stack - 0x6930 | stack - 0x6948 | stack - 0x6a10 | stack - 0x6b98 | stack - 0x6bb0 | stack - 0x6ea0 | stack - 0xa5d8 | stack - 0xa5f0 | x11 | x2 | x20 | x22 | x23 | x24 | x8 | x9
  let mut v55: u8; // stack - 0x3014 | stack - 0x64d0 | stack - 0x65f8 | stack - 0xa214 | stack - 0xa6d8 | w20 | w25 | w26 | w8
  let mut v56: u64; // d0 | stack - 0x6e98 | stack - 0xa3d0 | stack - 0xa808 | x10 | x11 | x20 | x22 | x25 | x26 | x28 | x8 | x9
  let mut v57: i64; // stack - 0x7290 | x1 | x21 | x8
  let mut v58: *mut u8; // x22
  let mut v59: u64; // x22
  let mut v60: u64; // stack - 0xa800 | x10 | x23
  let mut v61: u64; // d0 | d1 | stack - 0x3240 | stack - 0x32b0 | stack - 0x6af8 | stack - 0x6bd8 | stack - 0x6e98 | stack - 0x70b8 | stack - 0xa3e8 | x10 | x20 | x24 | x25 | x27 | x28 | x8 | x9
  let mut v62: *mut u64; // stack - 0x67a0 | stack - 0x6ea8 | stack - 0x6ec0 | stack - 0xa7c8 | stack - 0xa7d8 | x24
  let mut v63: *mut u64; // stack - 0x6ea8 | stack - 0xa7d8 | x1 | x24
  let mut v64: i64; // stack - 0xa3a0 | stack - 0xa3b8 | stack - 0xa848 | x11 | x25 | x26 | x8 | x9
  let mut v65: *mut u64; // stack - 0x6ea8 | stack - 0xa7d8 | x24 | x26
  let mut v66: i64; // stack - 0xa490 | stack - 0xa838 | x10 | x25 | x26 | x8
  let mut v67: *mut u64; // x26 | x27
  let mut v68: *mut u8; // x28 | x8
  let mut v69: u64; // d0 | stack - 0xa498 | stack - 0xa630 | stack - 0xa7b8 | stack - 0xa7d8 | x8 | x9
  let mut v70: u64; // d9 | q0 | stack - 0x6b90 | stack - 0xa478 | stack - 0xa5d0 | stack - 0xa628 | stack - 0xa6f8 | stack - 0xa840 | x0 | x25 | x8
  let mut v71: u64; // d9 | q0 | q1 | stack - 0xa3c0 | stack - 0xa618 | x28
  let mut v72: u64; // d0 | d9 | stack - 0x3198 | stack - 0x31b0 | stack - 0xa4b0 | stack - 0xa5c1 | stack - 0xa7c0 | x0 | x23
  let mut v73: u8; // h9
  let mut v74: u8; // s9
  let mut v75: u8; // s9
  let mut v76: u8; // d9
  let mut v77: u8; // d9
  let mut v78: u8; // d9
  let mut v79: u8; // d9
  let mut v80: i64; // stack - 0xa7f8 | x8
  let mut v81: i64; // stack - 0x6eb0 | stack - 0xa7e0 | x8 | x9
  let mut v82: i64; // stack - 0xa7d0 | x1 | x8
  let mut v83: i64; // stack - 0xa7c0 | x8
  let mut v84: u64; // stack - 0xa628 | stack - 0xa7b0 | x8 | x9
  let mut v85: u32; // stack - 0xa790 | w4
  let mut v86: u8; // stack - 0xa704
  let mut v87: [u8; 16]; // q0 | q1 | ram 0x1098a9790 | stack - 0xa6f0 | stack - 0xa830 | x9
  let mut v88: u8; // stack - 0x64cf | stack - 0xa6d7 | stack - 0xa7c0 | w8 | w9
  let mut v89: [u8; 6]; // stack - 0xa6d6
  let mut v90: u64; // d1 | stack - 0xa6c8
  let mut v91: u64; // q1 | stack - 0x64b8 | stack - 0xa6c0
  let mut v92: u64; // d0 | stack - 0xa6b8
  let mut v93: u64; // q0 | stack - 0xa6b0
  let mut v94: u64; // d1 | stack - 0xa6a8
  let mut v95: u64; // q1 | stack - 0xa6a0
  let mut v96: u64; // d1 | stack - 0xa698
  let mut v97: u64; // q1 | stack - 0xa690
  let mut v98: u64; // d0 | stack - 0x6480 | stack - 0xa688 | stack - 0xa7b8 | x10 | x8 | x9
  let mut v99: u64; // q0 | stack - 0x6478 | stack - 0xa680 | x25 | x8
  let mut v100: u8; // stack - 0x6470 | stack - 0xa678 | w24 | w8
  let mut v101: [u8; 7]; // stack - 0x646f | stack - 0xa677
  let mut v102: u8; // stack - 0x6468 | stack - 0xa670
  let mut v103: [u8; 7]; // stack - 0x6467 | stack - 0xa66f
  let mut v104: u8; // stack - 0x6460 | stack - 0xa668
  let mut v105: i32; // stack - 0xa667 | w12
  let mut v106: [u8; 3]; // stack - 0xa663
  let mut v107: u8; // stack - 0x6458 | stack - 0xa660 | w23 | w8
  let mut v108: *mut u8; // stack - 0xa650 | x8
  let mut v109: *mut u64; // stack - 0xa648 | x8
  let mut v110: *mut *mut (); // stack - 0xa640 | x9
  let mut v111: *mut *mut (); // stack - 0xa638 | x8
  let mut v112: [u8; 16]; // d1 | q0 | q1 | ram 0x1098a9790 | stack - 0x6be0 | stack - 0xa620 | stack - 0xa830 | x20 | x8
  let mut v113: u64; // q0 | stack - 0xa608
  let mut v114: i64; // d0 | stack - 0xa600
  let mut v115: u64; // q0 | stack - 0xa5f8
  let mut v116: i64; // d0 | d1 | stack - 0xa5f0
  let mut v117: u64; // q0 | q1 | stack - 0xa5e8
  let mut v118: u64; // d0 | d1 | stack - 0xa5e0
  let mut v119: i64; // q0 | q1 | stack - 0xa5d8
  let mut v120: u64; // d0 | stack - 0xa5d0
  let mut v121: [u8; 7]; // stack - 0xa5c8
  let mut v122: u8; // stack - 0xa5c1
  let mut v123: [u8; 7]; // stack - 0xa5c0
  let mut v124: u8; // stack - 0xa5b9
  let mut v125: [u8; 7]; // stack - 0xa5b8
  let mut v126: u64; // d1 | stack - 0xa5b0
  let mut v127: u64; // q1 | stack - 0xa5a8
  let mut v128: u64; // d1 | stack - 0xa5a0
  let mut v129: u64; // q1 | stack - 0xa598
  let mut v130: u64; // d0 | stack - 0xa590
  let mut v131: u64; // q0 | stack - 0xa588
  let mut v132: u64; // d0 | stack - 0xa580
  let mut v133: u64; // q0 | stack - 0xa578
  let mut v134: u64; // d1 | stack - 0xa570
  let mut v135: u64; // q1 | stack - 0xa568
  let mut v136: u64; // stack - 0xa560 | x8
  let mut v137: [u8; 16]; // stack - 0xa538
  let mut v138: [u8; 16]; // stack - 0xa528
  let mut v139: i64; // stack - 0xa518
  let mut v140: u64; // stack - 0xa510
  let mut v141: u64; // stack - 0xa508
  let mut v142: u64; // stack - 0xa500
  let mut v143: u64; // stack - 0xa4f8
  let mut v144: u64; // stack - 0xa4f0
  let mut v145: u64; // stack - 0xa4e8
  let mut v146: u64; // stack - 0xa4e0
  let mut v147: u64; // stack - 0xa4d8
  let mut v148: u64; // stack - 0xa4d0
  let mut v149: u64; // stack - 0xa4c8
  let mut v150: u64; // stack - 0xa4c0
  let mut v151: u32; // stack - 0xa430 | stack - 0xa4b8 | w8
  let mut v152: [u8; 16]; // q0 | stack - 0x6330 | stack - 0x6338 | stack - 0xa4a0 | stack - 0xa528 | stack - 0xa7b8 | w20 | x10 | x8 | x9
  let mut v153: i64; // d0 | stack - 0x6328 | stack - 0xa490 | stack - 0xa518 | stack - 0xa838 | x10 | x8
  let mut v154: u64; // q0 | stack - 0x6320 | stack - 0xa488 | stack - 0xa510 | stack - 0xa7c0 | x8
  let mut v155: u64; // d1 | stack - 0x6318 | stack - 0xa480 | stack - 0xa508 | stack - 0xa810 | x8
  let mut v156: u64; // q1 | stack - 0x6310 | stack - 0xa478 | stack - 0xa500 | stack - 0xa840 | x0 | x8
  let mut v157: u64; // d1 | stack - 0x6308 | stack - 0xa470 | stack - 0xa4f8
  let mut v158: u64; // q1 | stack - 0x6300 | stack - 0xa468 | stack - 0xa4f0
  let mut v159: u64; // d0 | stack - 0x62f8 | stack - 0xa460 | stack - 0xa4e8
  let mut v160: u64; // q0 | stack - 0x62f0 | stack - 0xa458 | stack - 0xa4e0
  let mut v161: u64; // d0 | stack - 0x62e8 | stack - 0xa450 | stack - 0xa4d8
  let mut v162: u64; // q0 | stack - 0x62e0 | stack - 0xa448 | stack - 0xa4d0
  let mut v163: u64; // d1 | stack - 0x62d8 | stack - 0xa440 | stack - 0xa4c8
  let mut v164: u64; // q1 | stack - 0x62d0 | stack - 0xa438 | stack - 0xa4c0
  let mut v165: u64; // stack - 0x62c8 | stack - 0xa430 | w8 | x8
  let mut v166: u64; // stack - 0xa3e8 | x27
  let mut v167: u64; // stack - 0xa3d0 | x22
  let mut v168: i64; // stack - 0xa3c8 | x26
  let mut v169: u64; // stack - 0xa3c0 | x28
  let mut v170: i64; // stack - 0xa3b8 | x25
  let mut v171: u64; // stack - 0xa3b0 | stack - 0xa850 | x0 | x9
  let mut v172: i64; // stack - 0xa3a0 | stack - 0xa848 | x8 | x9
  let mut v173: u64; // stack - 0xa398 | stack - 0xa858 | x0 | x8
  let mut v174: u8; // stack - 0xa214 | w20
  let mut v175: [u8; 3]; // stack - 0xa213 | stack - 0xa658
  let mut v176: u64; // stack - 0xa070
  let mut v177: i64; // stack - 0x7290 | x21
  let mut v178: u64; // stack - 0x7288 | stack - 0xa4b0 | x1 | x22 | x8
  let mut v179: i64; // stack - 0x6b10 | stack - 0x70d0 | stack - 0xa7c8 | x26 | x8
  let mut v180: u64; // stack - 0x6b08 | stack - 0x70c8 | x10
  let mut v181: u64; // stack - 0x6b00 | stack - 0x70c0 | x11
  let mut v182: u64; // stack - 0x6af8 | stack - 0x70b8 | x27
  let mut v183: *mut u64; // stack - 0x70b0 | x8
  let mut v184: u64; // stack - 0x70a8
  let mut v185: u64; // stack - 0x70a0
  let mut v186: u64; // stack - 0x7090
  let mut v187: u64; // stack - 0x7088
  let mut v188: u64; // stack - 0x7080
  let mut v189: u64; // stack - 0x7078
  let mut v190: [u8; 16]; // stack - 0x7070
  let mut v191: [u8; 16]; // stack - 0x7060
  let mut v192: u64; // stack - 0x7050
  let mut v193: u64; // stack - 0x7048
  let mut v194: u64; // stack - 0x7040
  let mut v195: u64; // stack - 0x7038
  let mut v196: u64; // d0 | stack - 0x3250 | stack - 0x7030
  let mut v197: u64; // q0 | stack - 0x3248 | stack - 0x7028
  let mut v198: u64; // d1 | stack - 0x3240 | stack - 0x7020
  let mut v199: u64; // stack - 0x7018
  let mut v200: u64; // stack - 0x7010 | x9
  let mut v201: *mut u64; // stack - 0x67a0 | stack - 0x6ec0 | stack - 0xa7c8 | x24
  let mut v202: *mut u64; // stack - 0x6ea8 | x24
  let mut v203: i64; // stack - 0x6ea0 | x20
  let mut v204: i64; // d0 | stack - 0x6bd0 | stack - 0xa4b0 | stack - 0xa610 | x8 | x9
  let mut v205: u64; // q0 | stack - 0x6bc8 | stack - 0xa608 | x10 | x8
  let mut v206: i64; // d0 | stack - 0x6bc0 | stack - 0xa600 | x8
  let mut v207: u64; // q0 | stack - 0x6bb8 | stack - 0xa5f8 | x1
  let mut v208: i64; // d1 | stack - 0x6bb0 | stack - 0xa5f0 | x2 | x8
  let mut v209: u64; // q1 | stack - 0x6ba8 | stack - 0xa5e8 | x0
  let mut v210: u64; // d1 | stack - 0x6ba0 | stack - 0xa5e0
  let mut v211: i64; // q1 | stack - 0x6b98 | stack - 0xa5d8 | x8
  let mut v212: u64; // d1 | stack - 0x6b70 | stack - 0xa5b0
  let mut v213: u64; // q1 | stack - 0x6b68 | stack - 0xa5a8
  let mut v214: u64; // d1 | stack - 0x6b60 | stack - 0xa5a0
  let mut v215: u64; // q1 | stack - 0x6b58 | stack - 0xa598
  let mut v216: u64; // d0 | stack - 0x6b50 | stack - 0xa590
  let mut v217: u64; // q0 | stack - 0x6b48 | stack - 0xa588
  let mut v218: u64; // d0 | stack - 0x6b40 | stack - 0xa580
  let mut v219: u64; // q0 | stack - 0x6b38 | stack - 0xa578
  let mut v220: u64; // d1 | stack - 0x6b30 | stack - 0xa570
  let mut v221: u64; // q1 | stack - 0x6b28 | stack - 0xa568
  let mut v222: u64; // stack - 0x6b20 | stack - 0xa560 | x8
  let mut v223: [u8; 16]; // q0 | q1 | stack - 0x6af8 | stack - 0x6b00 | stack - 0x70b8 | stack - 0x70c0 | stack - 0xa620 | x11 | x27
  let mut v224: u64; // q0 | q1 | stack - 0x32a8 | stack - 0x6ac8 | stack - 0x7088
  let mut v225: u64; // d0 | d1 | stack - 0x32a0 | stack - 0x6ac0 | stack - 0x7080
  let mut v226: u64; // q0 | q1 | stack - 0x3298 | stack - 0x6ab8 | stack - 0x7078
  let mut v227: u64; // d0 | stack - 0x3290 | stack - 0x6ab0
  let mut v228: u64; // q0 | stack - 0x3288 | stack - 0x6aa8
  let mut v229: u64; // d1 | stack - 0x3280 | stack - 0x6aa0
  let mut v230: u64; // q1 | stack - 0x3278 | stack - 0x6a98
  let mut v231: u64; // d0 | d1 | stack - 0x3270 | stack - 0x6a90 | stack - 0x7050
  let mut v232: u64; // q0 | q1 | stack - 0x3268 | stack - 0x6a88 | stack - 0x7048
  let mut v233: u64; // d0 | d1 | stack - 0x3260 | stack - 0x6a80 | stack - 0x7040
  let mut v234: u64; // q0 | q1 | stack - 0x3258 | stack - 0x6a78 | stack - 0x7038
  let mut v235: u64; // d0 | stack - 0x6a70
  let mut v236: u64; // q0 | stack - 0x6a68
  let mut v237: u64; // d1 | stack - 0x6a60
  let mut v238: u64; // q1 | stack - 0x3238 | stack - 0x6a58 | stack - 0x7018
  let mut v239: u64; // stack - 0x6a50 | stack - 0x7010 | x8 | x9
  let mut v240: [u8; 16]; // q0 | stack - 0x6a30 | stack - 0x6b00 | x8
  let mut v241: i64; // d0 | stack - 0x6a20 | stack - 0x6af0 | x8
  let mut v242: u64; // q0 | stack - 0x6a18 | stack - 0x6ae8 | x1
  let mut v243: i64; // d1 | stack - 0x6a10 | stack - 0x6ae0 | x2
  let mut v244: u64; // q1 | stack - 0x6a08 | stack - 0x6ad8 | x0
  let mut v245: u64; // d1 | stack - 0x6a00 | stack - 0x6ad0
  let mut v246: u64; // q1 | stack - 0x69f8 | stack - 0x6ac8
  let mut v247: u64; // d0 | stack - 0x69f0 | stack - 0x6ac0
  let mut v248: u64; // q0 | stack - 0x69e8 | stack - 0x6ab8
  let mut v249: u64; // d0 | stack - 0x69e0 | stack - 0x6ab0
  let mut v250: u64; // q0 | stack - 0x69d8 | stack - 0x6aa8
  let mut v251: u64; // d1 | stack - 0x69d0 | stack - 0x6aa0
  let mut v252: u64; // q1 | stack - 0x69c8 | stack - 0x6a98
  let mut v253: u64; // d1 | stack - 0x69c0 | stack - 0x6a90
  let mut v254: u64; // q1 | stack - 0x69b8 | stack - 0x6a88
  let mut v255: u64; // d0 | stack - 0x69b0 | stack - 0x6a80
  let mut v256: u64; // q0 | stack - 0x69a8 | stack - 0x6a78
  let mut v257: u64; // d0 | stack - 0x69a0 | stack - 0x6a70
  let mut v258: u64; // q0 | stack - 0x6998 | stack - 0x6a68
  let mut v259: u64; // d1 | stack - 0x6990 | stack - 0x6a60
  let mut v260: u64; // q1 | stack - 0x6988 | stack - 0x6a58
  let mut v261: u64; // stack - 0x6980 | stack - 0x6a50 | x8
  let mut v262: u64; // stack - 0x6978 | x8
  let mut v263: u64; // q1 | stack - 0x6970 | stack - 0xa618
  let mut v264: i64; // d0 | stack - 0x6968 | stack - 0xa610
  let mut v265: u64; // stack - 0x6960 | x8
  let mut v266: i64; // stack - 0x6958 | x8
  let mut v267: u64; // stack - 0x6950
  let mut v268: i64; // stack - 0x6948 | x8
  let mut v269: u64; // stack - 0x6940 | x0
  let mut v270: u64; // d1 | stack - 0x6938 | stack - 0xa5e0
  let mut v271: i64; // stack - 0x6930 | x8
  let mut v272: u64; // stack - 0x6928 | x0
  let mut v273: u64; // d1 | stack - 0x6908 | stack - 0xa5b0
  let mut v274: u64; // q1 | stack - 0x6900 | stack - 0xa5a8
  let mut v275: u64; // d1 | stack - 0x68f8 | stack - 0xa5a0
  let mut v276: u64; // q1 | stack - 0x68f0 | stack - 0xa598
  let mut v277: u64; // d0 | stack - 0x68e8 | stack - 0xa590
  let mut v278: u64; // q0 | stack - 0x68e0 | stack - 0xa588
  let mut v279: u64; // d0 | stack - 0x68d8 | stack - 0xa580
  let mut v280: u64; // q0 | stack - 0x68d0 | stack - 0xa578
  let mut v281: u64; // d1 | stack - 0x68c8 | stack - 0xa570
  let mut v282: u64; // q1 | stack - 0x68c0 | stack - 0xa568
  let mut v283: u64; // stack - 0x68b8 | stack - 0xa560 | x8
  let mut v284: u8; // stack - 0x68b0 | w8
  let mut v285: u8; // stack - 0x68af | w9
  let mut v286: u64; // d0 | d1 | stack - 0x32a0 | stack - 0x68a0
  let mut v287: u64; // q0 | q1 | stack - 0x3298 | stack - 0x6898
  let mut v288: u64; // d0 | stack - 0x3290 | stack - 0x6890
  let mut v289: u64; // q0 | stack - 0x3288 | stack - 0x6888
  let mut v290: u64; // d1 | stack - 0x3280 | stack - 0x6880
  let mut v291: u64; // q1 | stack - 0x3278 | stack - 0x6878
  let mut v292: u64; // d0 | d1 | stack - 0x3270 | stack - 0x6870
  let mut v293: u64; // q0 | q1 | stack - 0x3268 | stack - 0x6868
  let mut v294: i64; // stack - 0x6860 | x9
  let mut v295: i64; // stack - 0x6858 | x9
  let mut v296: u8; // stack - 0x6850 | w9
  let mut v297: [u8; 7]; // stack - 0x324f | stack - 0x684f
  let mut v298: u8; // stack - 0x3248 | stack - 0x6848
  let mut v299: [u8; 7]; // stack - 0x3247 | stack - 0x6847
  let mut v300: u8; // stack - 0x3240 | stack - 0x6840
  let mut v301: i32; // stack - 0x323f | stack - 0x683f | w13
  let mut v302: u8; // stack - 0x6838 | w9
  let mut v303: i32; // stack - 0x6830 | w9
  let mut v304: u8; // stack - 0x682c | w9
  let mut v305: u8; // stack - 0x67a4
  let mut v306: u64; // stack - 0x6798 | stack - 0xa630 | stack - 0xa7b8 | x11 | x27
  let mut v307: u64; // stack - 0x6790 | stack - 0xa628 | stack - 0xa7b0 | x8 | x9
  let mut v308: u8; // stack - 0x65f8 | w20
  let mut v309: u8; // stack - 0x65f7 | w8
  let mut v310: i64; // stack - 0x65a8 | x8
  let mut v311: i64; // stack - 0x65a0 | x8
  let mut v312: u8; // stack - 0x6598 | w8
  let mut v313: i64; // stack - 0x6597 | x8
  let mut v314: i64; // stack - 0x658f | x9
  let mut v315: i32; // stack - 0x6587 | w12
  let mut v316: u8; // stack - 0x6580 | w8
  let mut v317: i32; // stack - 0x6578 | w8
  let mut v318: u8; // stack - 0x6574 | w8
  let mut v319: u8; // stack - 0x64cf | stack - 0xa6d7 | stack - 0xa7c0 | w9
  let mut v320: [u8; 6]; // stack - 0x64ce | stack - 0xa6d6
  let mut v321: u64; // q0 | stack - 0x64c8 | stack - 0xa6d0
  let mut v322: u64; // d1 | stack - 0x64c0 | stack - 0xa6c8
  let mut v323: u32; // stack - 0x64b8 | w25
  let mut v324: u32; // stack - 0x64b4
  let mut v325: u64; // d0 | stack - 0x64b0 | stack - 0xa6b8
  let mut v326: u64; // q0 | stack - 0x64a8 | stack - 0xa6b0
  let mut v327: u64; // d1 | stack - 0x64a0 | stack - 0xa6a8
  let mut v328: u64; // q1 | stack - 0x6498 | stack - 0xa6a0
  let mut v329: u64; // d1 | stack - 0x6490 | stack - 0xa698
  let mut v330: u64; // q1 | stack - 0x6488 | stack - 0xa690
  let mut v331: u64; // d0 | stack - 0x6480 | stack - 0xa688 | stack - 0xa7b8 | x10 | x9
  let mut v332: u64; // q0 | stack - 0x6478 | stack - 0xa680 | x25
  let mut v333: u8; // stack - 0x6470 | stack - 0xa678 | w24
  let mut v334: [u8; 7]; // stack - 0x646f | stack - 0xa677
  let mut v335: u8; // stack - 0x6468 | stack - 0xa670
  let mut v336: [u8; 7]; // stack - 0x6467 | stack - 0xa66f
  let mut v337: u8; // stack - 0x6460 | stack - 0xa668
  let mut v338: i32; // stack - 0x645f | stack - 0xa667 | w13
  let mut v339: [u8; 3]; // stack - 0x645b | stack - 0xa663
  let mut v340: u64; // stack - 0x6348
  let mut v341: u64; // stack - 0x6340
  let mut v342: u64; // stack - 0x6338
  let mut v343: u64; // stack - 0x6330
  let mut v344: i64; // stack - 0x6328
  let mut v345: u64; // stack - 0x6320
  let mut v346: u64; // stack - 0x6318
  let mut v347: u64; // stack - 0x6310
  let mut v348: u64; // stack - 0x6308
  let mut v349: u64; // stack - 0x6300
  let mut v350: u64; // stack - 0x62f8
  let mut v351: u64; // stack - 0x62f0
  let mut v352: u64; // stack - 0x62e8
  let mut v353: u64; // stack - 0x62e0
  let mut v354: u64; // stack - 0x62d8
  let mut v355: u64; // stack - 0x62d0
  let mut v356: u64; // stack - 0x62c8
  let mut v357: u64; // d0 | d1 | stack - 0x32a0 | stack - 0x7080 | x10
  let mut v358: u64; // q0 | q1 | stack - 0x3298 | stack - 0x7078 | w24 | x8
  let mut v359: [u8; 16]; // d0 | q0 | stack - 0x3290 | stack - 0x7070 | x8
  let mut v360: [u8; 16]; // d1 | q1 | stack - 0x3280 | stack - 0x7060
  let mut v361: u64; // d0 | d1 | stack - 0x3270 | stack - 0x7050
  let mut v362: u64; // q0 | q1 | stack - 0x3268 | stack - 0x7048
  let mut v363: u64; // d0 | d1 | stack - 0x3260 | stack - 0x7040 | x8
  let mut v364: u64; // q0 | q1 | stack - 0x3258 | stack - 0x7038 | x8
  let mut v365: u8; // stack - 0x3250 | w8
  let mut v366: [u8; 7]; // stack - 0x324f
  let mut v367: u8; // stack - 0x3248
  let mut v368: [u8; 7]; // stack - 0x3247
  let mut v369: u8; // stack - 0x3240
  let mut v370: i32; // stack - 0x323f | w12
  let mut v371: [u8; 3]; // stack - 0x323b
  let mut v372: u64; // q1 | stack - 0x3238 | stack - 0x7018 | w8
  let mut v373: u32; // stack - 0x3230 | w23
  let mut v374: u32; // stack - 0x322c
  let mut v375: u64; // stack - 0x31e8 | x8
  let mut v376: u64; // stack - 0x31d0 | x8
  let mut v377: i64; // stack - 0x31c8 | x8
  let mut v378: u64; // stack - 0x31c0
  let mut v379: i64; // stack - 0x31b8 | x8
  let mut v380: u64; // stack - 0x31b0 | x0
  let mut v381: i64; // stack - 0x31a0 | x8
  let mut v382: u64; // stack - 0x3198 | x0
  let mut v383: u64; // d1 | stack - 0x3098 | stack - 0xa4b0
  let mut v384: u64; // q1 | stack - 0x3090 | stack - 0xa4a8
  let mut v385: [u8; 16]; // q0 | stack - 0x3088 | stack - 0xa4a0 | stack - 0xa528
  let mut v386: i64; // d0 | stack - 0x3078 | stack - 0xa490 | stack - 0xa518 | stack - 0xa838 | x10 | x8
  let mut v387: u64; // q0 | stack - 0x3070 | stack - 0xa488 | stack - 0xa510 | stack - 0xa7c0 | x8
  let mut v388: u64; // d1 | stack - 0x3068 | stack - 0xa480 | stack - 0xa508 | stack - 0xa810 | x8
  let mut v389: u64; // q1 | stack - 0x3060 | stack - 0xa478 | stack - 0xa500 | stack - 0xa840 | x0 | x8
  let mut v390: u64; // d1 | stack - 0x3058 | stack - 0xa470 | stack - 0xa4f8
  let mut v391: u64; // q1 | stack - 0x3050 | stack - 0xa468 | stack - 0xa4f0
  let mut v392: u64; // d0 | stack - 0x3048 | stack - 0xa460 | stack - 0xa4e8
  let mut v393: u64; // q0 | stack - 0x3040 | stack - 0xa458 | stack - 0xa4e0
  let mut v394: u64; // d0 | stack - 0x3038 | stack - 0xa450 | stack - 0xa4d8
  let mut v395: u64; // q0 | stack - 0x3030 | stack - 0xa448 | stack - 0xa4d0
  let mut v396: u64; // d1 | stack - 0x3028 | stack - 0xa440 | stack - 0xa4c8
  let mut v397: u64; // q1 | stack - 0x3020 | stack - 0xa438 | stack - 0xa4c0
  let mut v398: u32; // stack - 0x3018 | stack - 0xa430 | w8
  let mut v399: u8; // stack - 0x3014 | stack - 0xa214 | w20 | w8
  let mut v400: u16; // stack - 0x3013 | stack - 0xa658 | w8
  let mut v401: u8; // stack - 0x3011 | stack - 0xa656 | w8
  let mut v402: i64; // stack - 0x3010 | x27 | x8
  
  v176 = 0;
  v15[0] = a1;
  v15[1] = a2 as *mut ();
  v15[2] = a3 as *mut ();
  v85 = a4;
  if *((a0 + 0x1438) as *mut i64) != 0 {
    v57 = *((a1 as i64 + 0x40) as *mut i64);
    loop {
      v61 = 0;
      if *((a0 + 0x1420) as *mut u64) <= *((a0 + 0x1430) as *mut u64) {
        v61 = *((a0 + 0x1420) as *mut u64);
      }
      v54 = *((a0 + 0x1428) as *mut i64) + (*((a0 + 0x1430) as *mut u64) - v61) * 0x80;
      __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(v12,v57,v54);
      if v12._0_8_ != -1 {
        memcpy(&mut v13,v12,0x3220);
        v61 = v358 & 0xffffffff;
        if v358 as i32 != 0 {
          if *(v14[(v358 & 0xffffffff) * 100 + 1] as *mut i64) != 1 { // branch-flip
            v42 = 1;
          }
          else {
            v42 = (*(&mut (v14[(v358 & 0xffffffff) * 100 + 1] as *mut i64)[2] as *mut u32) as u64) <= v14[(v358 & 0xffffffff) * 100];
          }
          v67 = &mut v13;
          loop {
            if *(&mut v67[6] as *mut u8) != 0xff {
              (**((v67[0x16] + 0x20) as *mut *mut *const ()))(v67[0x19],v67[0x17],v67[0x18]);
            }
            if v67[99] != 0xffffffffffffffff && 2 <= (v67[99] as u64) {
              (**((v67[100] + 0x20) as *mut *mut *const ()))(v67[0x67],v67[0x65],v67[0x66]);
            }
            v67 = &mut v67[100];
            v61 -= 1;
            if !(v61 != 0) {
              break;
            }
          }
          if !v42 {
            if *((a0 + 0x1438) as *mut i64) != 0 {
              v61 = 0;
              if *((a0 + 0x1420) as *mut u64) <= *((a0 + 0x1430) as *mut u64) {
                v61 = *((a0 + 0x1420) as *mut u64);
              }
              v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,*((a0 + 0x1428) as *mut i64) + (*((a0 + 0x1430) as *mut u64) - v61) * 0x80);
              if SUB168(v8._0_16_,0) & 1 != 0 {
                v19 = *((v57 + 0x1b8) as *mut u64);
                if *((v57 + 0x1a0) as *mut i64) != 0 { // branch-flip
                  if v19 != 0 {
                    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                  }
                  v13 = 0;
                  v19 = v57 + 0x1a0;
                }
                else {
                  v13 = 1;
                  if v19 == 0 {
                    v13 = 2;
                  }
                }
                v357 = v57 + 0x198;
                v358 &= 0xffffffff00000000;
                v12._0_8_ = SUB168(v8._0_16_,8);
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1b_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2E_16transcript_index17TranscriptSummaryENtB3y_10SeekPrefixNtNtB8_9allocator11RcAllocatorE17seek_forward_withNtB3y_16OffsetSeekTargetNtB19_14BufferSnapshotEB2E_(&mut v13,v12,0,v57);
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4prevB2D_(&mut v13);
                memcpy(v12,&mut v13,0x3220);
                v177 = v57;
                v178 = SUB168(v8._0_16_,8);
                /* kuna: unstructured goto to label_105076ae4 */ panic!("kuna: unstructured goto to label_105076ae4");
              }
              if *((a0 + 0x1438) as *mut i64) != 0 {
                *((a0 + 0x1438) as *mut u64) = 0;
              }
            }
            break;
          }
        }
      }
      v6._8_8_ = 0;
      v6._0_8_ = v12._8_8_;
      v12._0_16_ = v6._0_16_ << 0x40;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v54,v12);
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0ECsd3o7nXBhynO_6thread(v12,a0 + 0x1670,v12._0_8_,v54);
      if *((a0 + 0x1438) as *mut i64) == 0 {
        break;
      }
      v61 = *((a0 + 0x1430) as *mut i64) + 1;
      v56 = 0;
      if *((a0 + 0x1420) as *mut u64) <= v61 {
        v56 = *((a0 + 0x1420) as *mut u64);
      }
      *((a0 + 0x1430) as *mut u64) = v61 - v56;
      v54 = *((a0 + 0x1438) as *mut i64) + -1;
      *((a0 + 0x1438) as *mut i64) = v54;
      if !(v54 != 0) {
        break;
      }
    }
  }
  *((a0 + 0x1430) as *mut u64) = 0;
  if *((a0 + 0x1688) as *mut i64) != 0 {
    v61 = *((a0 + 0x1678) as *mut u64);
    if v61 != 0 { // branch-flip
      _quirks_memset_memset(*((a0 + 0x1670) as *mut u64),0xff,v61 + 9);
      if 8 <= v61 {
        v61 = (v61 + 1 >> 3) * 7;
      }
    }
    else {
      v61 = 0;
    }
    *((a0 + 0x1688) as *mut u64) = 0;
    *((a0 + 0x1680) as *mut u64) = v61;
    return;
  }
  return;
// label_1050771dc:
  if v51 == 2 {
    /* kuna: unstructured goto to label_105077210 */ panic!("kuna: unstructured goto to label_105077210");
  }
  v61 = v223._8_8_;
  /* kuna: unstructured goto to label_1050771f0 */ panic!("kuna: unstructured goto to label_1050771f0");
// label_105077a20:
  v48 = v44;
  if v16 != 0xff {
    if v16 != v55 {
      /* kuna: unstructured goto to label_105077b74 */ panic!("kuna: unstructured goto to label_105077b74");
    }
    v43 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v36,v51 + 0x738);
    v48 = 0; // branch-flip
    if v55 != 0x2 {
      v48 = v43;
    }
    else if v43 != 0 {
      if ((v107 == *((v51 + 0x7a8) as *mut u8) && (v99 == *((v51 + 0x788) as *mut u64))) && (v100 == *((v51 + 0x790) as *mut u8))) {
        if v100 != 0 { // branch-flip
          if CONCAT17(v104,v103) == *((v51 + 0x799) as *mut i64) && CONCAT17(v102,v101) == *((v51 + 0x791) as *mut i64) {
// label_105077b50:
            if v98 == *((v51 + 0x780) as *mut u64) {
              v48 = (v88 == *((v51 + 0x731) as *mut u8)) as u32;
              /* kuna: unstructured goto to label_105077b78 */ panic!("kuna: unstructured goto to label_105077b78");
            }
          }
        }
        else if (CONCAT17(v102,v101) == *((v51 + 0x791) as *mut i64) && CONCAT17(v104,v103) == *((v51 + 0x799) as *mut i64)) && v105 == *((v51 + 0x7a1) as *mut i32) {
          /* kuna: unstructured goto to label_105077b50 */ panic!("kuna: unstructured goto to label_105077b50");
        }
      }
// label_105077b74:
      v48 = 0;
    }
// label_105077b78:
    if (v48 & 1 == 0 && ((v44 ^ 1) & 1 == 0)) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateEBF_(&mut v13);
      /* kuna: unstructured goto to label_105077fec */ panic!("kuna: unstructured goto to label_105077fec");
    }
  }
  if ((!v42 || (v82 == 0)) || (v399 != 0x2)) {
    /* kuna: unstructured goto to label_105077bb8 */ panic!("kuna: unstructured goto to label_105077bb8");
  }
  v161 = v352;
  v162 = v353;
  v163 = v354;
  v164 = v355;
  v165 = v356;
  v153 = v344;
  v154 = v345;
  v155 = v346;
  v156 = v347;
  v157 = v348;
  v158 = v349;
  v159 = v350;
  v160 = v351;
  v12._8_8_ = v341;
  v12._0_8_ = v340;
  v152._8_8_ = v343;
  v152._0_8_ = v342;
  v18._0_16_ = v8._0_16_;
  v112._0_16_ = v6._0_16_;
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v18,1,&mut v37,1);
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v18,v12);
  v38._0_16_ = v18._0_16_;
  v223._0_16_ = v112._0_16_;
  v4[0] = 1;
  v7._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,v402 + 0x730);
  if SUB168(v7._0_16_,0) != 1 {
    /* kuna: unstructured goto to label_105077f7c */ panic!("kuna: unstructured goto to label_105077f7c");
  }
  __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6locate(v12,a0,*((v15[0] as i64 + 0x40) as *mut u64),*((v15[0] as i64 + 0x48) as *mut u64),v38,SUB168(v7._0_16_,8),1);
  v205 = v12._8_8_ + v152._0_8_ * 0x2b8;
  v39 = v12._8_8_;
  v26 = v12._8_8_;
  v204 = v12._0_8_;
  __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvB1N_4find5checkBX_NCNvMs4_BZ_NtBZ_13ItemProjector19read_snapshot_slices1_0E0INtNtNtB1V_3ops12control_flow11ControlFlowBX_EEB11_(v12,&mut v39,v40);
  v72 = v12._0_8_;
  if v12._0_8_ != -1 { // branch-flip
    v11 = v173;
    v10 = v172;
    v46 = v171;
    v64 = v170;
    v71 = v169;
    v9 = v168;
    v56 = v167;
    v61 = v166;
    v70 = v156;
    v47 = v155;
    v45 = v154;
    v66 = v153;
    v69 = v152._8_8_;
    memcpy(v18,v41,0x17c);
    v55 = v174;
    v24 = CONCAT53(v24._3_5_,v175);
    v161 = v147;
    v162 = v148;
    v163 = v149;
    v164 = v150;
    v165 = CONCAT44(v165._4_4_,v151);
    v153 = v139;
    v154 = v140;
    v155 = v141;
    v156 = v142;
    v157 = v143;
    v158 = v144;
    v159 = v145;
    v160 = v146;
    v12._0_16_ = v137._0_16_;
    v152._0_16_ = v138._0_16_;
    v51 = 2;
    if 2 <= v61 {
      v51 = v61 - 2;
    }
    if v51 != 2 { // branch-flip
      if v51 != 1 { // branch-flip
        if ((v51 == 0 && (v9 != 2)) && (v10 != 0)) {
          v46 = v11;
          v64 = v10;
// label_105077e84:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v64 * 0x15,1);
        }
      }
      else if v64 != 0 {
        /* kuna: unstructured goto to label_105077e84 */ panic!("kuna: unstructured goto to label_105077e84");
      }
    }
    else if 2 <= v56 {
      (**((v9 + 0x20) as *mut *mut *const ()))(v46,v71,v64);
    }
    if (v72 != 2 && (2 <= (v69 as u64))) {
      (**((v66 + 0x20) as *mut *mut *const ()))(v70,v45,v47);
    }
  }
  else {
    v55 = 0x2;
  }
  v394 = v161;
  v395 = v162;
  v396 = v163;
  v397 = v164;
  v398 = v165 as u32;
  v386 = v153;
  v387 = v154;
  v388 = v155;
  v389 = v156;
  v390 = v157;
  v391 = v158;
  v392 = v159;
  v393 = v160;
  v383 = v12._0_8_;
  v384 = v12._8_8_;
  v385._0_16_ = v152._0_16_;
  v400 = v24 as u16;
  v401 = v24._2_1_;
  v399 = v55;
  if v205 - v26 != 0 {
    v56 = (v205 - v26) / 0x2b8;
    v61 = v26;
    loop {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateEBF_(v61);
      v61 += 0x2b8;
      v56 -= 1;
      if !(v56 != 0) {
        break;
      }
    }
  }
  if v204 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v204 * 0x2b8,8);
  }
// label_105077f7c:
  if (v38._8_8_ != 0 && (v51 = v38._8_8_ * 0x89 + 0x91, v51 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38._0_8_ + v38._8_8_ * -0x88 + -0x88,v51,8);
  }
// label_105077bb8:
  __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6report(a0,v15[0],&mut v13,0);
  v51 = 2;
  if 2 <= v375 {
    v51 = v375 - 2;
  }
  if v51 != 2 { // branch-flip
    if v51 != 1 { // branch-flip
      if ((v51 != 0 || (v377 == 2)) || (v381 == 0)) {
        /* kuna: unstructured goto to label_105077c54 */ panic!("kuna: unstructured goto to label_105077c54");
      }
      v72 = v382;
      v51 = v381;
    }
    else {
      if v379 == 0 {
        /* kuna: unstructured goto to label_105077c54 */ panic!("kuna: unstructured goto to label_105077c54");
      }
      v72 = v380;
      v51 = v379;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v51 * 0x15,1);
  }
  else if 2 <= v376 {
    (**((v377 + 0x20) as *mut *mut *const ()))(v380,v378,v379);
  }
// label_105077c54:
  if (v13 != 2 && (2 <= v358)) {
    (**((v359._0_8_ + 0x20) as *mut *mut *const ()))(v360._8_8_,v359._8_8_,v360._0_8_);
  }
  v42 = 0;
  v44 = v48;
// label_1050777d8:
  v63 = v65;
  if v65 == &mut v62[v54 * 0x57] {
    /* kuna: unstructured goto to label_105077fec */ panic!("kuna: unstructured goto to label_105077fec");
  }
  /* kuna: unstructured goto to label_1050777e4 */ panic!("kuna: unstructured goto to label_1050777e4");
  loop {
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4prevB2D_(v12);
    v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(v177,&mut v49[v53 as i64 * 0xfe + 0xea]);
    if SUB168(v8._0_16_,0) == 1 && SUB168(v8._0_16_,8) < v178 {
      break;
    }
// label_105076ae4:
    if v152._8_4_ == 0 {
      v82 = 0;
      /* kuna: unstructured goto to label_105076bc0 */ panic!("kuna: unstructured goto to label_105076bc0");
    }
    v49 = v15[ZEXT48(v152._8_4_) * 100];
    if (*v49 != 1 || (v53 = v15[ZEXT48(v152._8_4_) * 100 + -1], ((*(&mut v49[2] as *mut u32) as u64) as *mut ()) <= v53)) {
      v82 = 0;
      /* kuna: unstructured goto to label_105076b60 */ panic!("kuna: unstructured goto to label_105076b60");
    }
  }
  v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,&mut v49[v53 as i64 * 0xfe + 0xea]);
  v82 = SUB168(v8._0_16_,8);
  if SUB168(v8._0_16_,0) & 1 == 0 {
    v82 = 0;
  }
  if v152._8_4_ != 0 {
// label_105076b60:
    v61 = v152._8_4_ as u64;
    v58 = v12;
    loop {
      if v58[0x30] != 0xff {
        (**((*(&mut v58[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v58[200] as *mut u64),*(&mut v58[0xb8] as *mut u64),*(&mut v58[0xc0] as *mut u64));
      }
      if *(&mut v58[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v58[0x318] as *mut u64) {
        (**((*(&mut v58[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v58[0x338] as *mut u64),*(&mut v58[0x328] as *mut u64),*(&mut v58[0x330] as *mut u64));
      }
      v58 = &mut v58[800];
      v61 -= 1;
      if !(v61 != 0) {
        break;
      }
    }
  }
// label_105076bc0:
  v6._0_16_ = dat_1098a9790;
  v8._0_16_ = dat_1098a9780;
  v86 = 2;
  v22._0_16_ = dat_1098a9780;
  v87._0_16_ = dat_1098a9790;
  v17 = 0;
  v16 = 0xff;
  v108 = &mut v16;
  v109 = &mut v17;
  v110 = &mut v15[1];
  v111 = &mut v15[2];
  v72 = *((v15[0] as i64 + 0x40) as *mut u64);
  v69 = *((v15[0] as i64 + 0x48) as *mut u64);
  v24 = a0;
  __RNvMsc_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24source_items_from_offset(v12,v72,v82);
  v23 = 0;
  v202 = 0x8 as *mut u64;
  v203 = 0;
  v25 = 0xffffffffffffffff;
  __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v18,v12);
  if v112._0_8_ != -1 {
    loop {
      v56 = v25;
      v62 = v201;
      v61 = v182;
      v51 = v179;
      v45 = v18._0_8_;
      v84 = v18._8_8_;
      v218 = v132;
      v219 = v133;
      v220 = v134;
      v221 = v135;
      v222 = v136;
      v212 = v126;
      v213 = v127;
      v216 = v130;
      v217 = v131;
      v214 = v128;
      v215 = v129;
      v206 = v114;
      v207 = v115;
      v208 = v116;
      v209 = v117;
      v47 = v112._0_8_;
      v204 = v37;
      v205 = v113;
      v39 = v112._0_8_;
      v26 = v112._8_8_;
      v3._8_7_ = v121;
      v3._0_8_ = v120;
      v3[0xf] = v122;
      v54 = 2;
      if 2 <= (v112._0_8_ as u64) {
        v54 = v112._0_8_ - 2;
      }
      v210 = v118;
      v211 = v119;
      v70 = v120; // branch-flip
      if v54 != 0 {
        if v54 == 1 {
          v25 = 0xffffffffffffffff;
          if v56 != 0xffffffffffffffff {
            v13 = v56;
            memcpy(&mut v19,v20,0x2b0);
            if __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector19read_snapshot_slices0_0EB4_(&mut v13,v21,v22,&mut v23,&mut v24) & 1 != 0 {
              v54 = v203;
              v62 = v202;
              v81 = v23;
              if v208 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v209,v208 * 0x15,1);
              }
              /* kuna: unstructured goto to label_10507776c */ panic!("kuna: unstructured goto to label_10507776c");
            }
          }
          __RNvMs_NtNtCsd3o7nXBhynO_6thread14item_projector8commentsNtB6_13ItemProjector17comment_only_turn(&mut v25,a0,v45,&mut v26);
// label_105076db8:
          if v208 == 0 {
            /* kuna: unstructured goto to label_105076cb8 */ panic!("kuna: unstructured goto to label_105076cb8");
          }
          v3._0_8_ = v209;
          v54 = v208;
          /* kuna: unstructured goto to label_105076ca8 */ panic!("kuna: unstructured goto to label_105076ca8");
        }
        v70 = v120; // branch-flip
        if v201 != core::ptr::null_mut__ {
          if v179 != 2 { // branch-flip
            v361 = v192;
            v362 = v193;
            v363 = v194;
            v364 = v195;
            v372 = v199;
            v366 = ((v196 as u64) >> 8) as [u8; 7];
            v365 = v196 as u8;
            v368 = ((v197 as u64) >> 8) as [u8; 7];
            v367 = v197 as u8;
            v371 = ((v198 as u64) >> 0x28) as [u8; 3];
            v370 = ((v198 as u64) >> 8) as i32;
            v369 = v198 as u8;
            v13 = v186;
            v19 = v187;
            v357 = v188;
            v358 = v189;
            v359._0_16_ = v190._0_16_;
            v360._0_16_ = v191._0_16_;
            if v182 == 2 {
              (*(*v183 as *mut *const ()))(&mut v27,v28,v184,v185);
            }
            v231 = v361;
            v232 = v362;
            v233 = v363;
            v234 = v364;
            v235 = CONCAT71(v366,v365);
            v236 = CONCAT71(v368,v367);
            v237 = CONCAT35(v371,CONCAT41(v370,v369));
            v238 = v372;
            v29 = v13;
            v224 = v19;
            v225 = v357;
            v226 = v358;
            v227 = v359._0_8_;
            v228 = v359._8_8_;
            v229 = v360._0_8_;
            v230 = v360._8_8_;
            v5._8_4_ = v323;
            v5._0_8_ = v322;
            v5._12_4_ = v324;
            v4[1] = v319;
            v4[0] = v27;
            v4._2_6_ = v320;
            v4._8_8_ = v321;
            v38._8_8_ = v180;
            v38._0_8_ = v179;
            v223._8_8_ = v61;
            v223._0_8_ = v181;
            v239 = v200;
            __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v13,v72,&mut v29);
            if v13 != 0xffffffffffffffff {
              memcpy(&mut v27,&mut v13,0x3220);
              v56 = v323 as u64;
              if v323 != 0 {
                v49 = v30[v323 as u64 * 100 + 1] as *mut i64;
                if (*v49 != 1 || ((*(&mut v49[2] as *mut u32) as u64) <= v30[v323 as u64 * 100])) {
                  v65 = core::ptr::null_mut__;
                }
                else {
                  v65 = &mut v49[v30[v323 as u64 * 100] * 0xfe + 4] as *mut u64;
                }
                v68 = &mut v27;
                loop {
                  if v68[0x30] != 0xff {
                    (**((*(&mut v68[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v68[200] as *mut u64),*(&mut v68[0xb8] as *mut u64),*(&mut v68[0xc0] as *mut u64));
                  }
                  if *(&mut v68[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v68[0x318] as *mut u64) {
                    (**((*(&mut v68[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v68[0x338] as *mut u64),*(&mut v68[0x328] as *mut u64),*(&mut v68[0x330] as *mut u64));
                  }
                  v68 = &mut v68[800];
                  v56 -= 1;
                  if !(v56 != 0) {
                    break;
                  }
                }
                if v65 != core::ptr::null_mut__ {
                  v56 = 0xf;
                  if 0xf <= *v65 {
                    v56 = *v65 - 0xf;
                  }
                  if v56 <= 0xd && 1 << (v56 & 0x3f) & 0x2c00 != 0 {
// label_1050771f0:
                    if 2 <= v61 {
                      (**((v4._0_8_ + 0x20) as *mut *mut *const ()))(v5._8_8_,v4._8_8_,v5._0_8_);
                    }
// label_105077210:
                    v70 = v3._0_8_;
                    /* kuna: unstructured goto to label_105077218 */ panic!("kuna: unstructured goto to label_105077218");
                  }
                }
              }
            }
          }
          else {
            v38._0_8_ = 2;
          }
          if *((a0 + 0x1628) as *mut i64) != 0 {
            v13 = 0;
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v62[0xe6],&mut v13);
            v80 = 0;
            v60 = *((a0 + 0x1618) as *mut u64);
            v64 = *((a0 + 0x1610) as *mut i64);
            v52 = (v13 >> 0x39) as u8;
            v56 = v13 & v60;
            v70 = *((v64 + v56) as *mut u64);
            v61 = CONCAT17(-(((v70 as u64) >> 0x38) as u8 == v52),CONCAT16(-(((v70 as u64) >> 0x30) as u8 == v52),CONCAT15(-(((v70 as u64) >> 0x28) as u8 == v52),CONCAT14(-(((v70 as u64) >> 0x20) as u8 == v52),CONCAT13(-(((v70 as u64) >> 0x18) as u8 == v52),CONCAT12(-(((v70 as u64) >> 0x10) as u8 == v52),CONCAT11(-(((v70 as u64) >> 8) as u8 == v52),-(v70 as u8 == v52))))))));
            loop {
              v61 &= 0x8080808080808080;
              if v61 != 0 {
                v55 = *(&mut v62[0xe6] as *mut u8);
                if v55 != 0x2 { // branch-flip
                  loop {
                    v59 = (v61 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v61 >> 7 & 0xff00ff00ff00ff) << 8;
                    v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
                    v66 = v64 + (v56 + ((LZCOUNT(v59 >> 0x20 | v59 << 0x20) as u64) >> 3) & v60) * -0x80;
                    if (v55 == *((v66 + -0x80) as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v62[0xe7],v66 + -0x78) & 1 != 0)) {
                      /* kuna: unstructured goto to label_1050771dc */ panic!("kuna: unstructured goto to label_1050771dc");
                    }
                    v61 = v61 - 1 & v61;
                    if !(v61 != 0) {
                      break;
                    }
                  }
                }
                else {
                  loop {
                    v59 = (v61 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v61 >> 7 & 0xff00ff00ff00ff) << 8;
                    v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
                    v66 = v64 + (v56 + ((LZCOUNT(v59 >> 0x20 | v59 << 0x20) as u64) >> 3) & v60) * -0x80;
                    if (((*((v66 + -0x80) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v62[0xe7],v66 + -0x78) != 0)) && (*(&mut v62[0xf5] as *mut u8) == *((v66 + -8) as *mut u8))) && ((v62[0xf1] == *((v66 + -0x28) as *mut u64) && (*(&mut v62[0xf2] as *mut u8) == *((v66 + -0x20) as *mut u8))))) {
                      if *(&mut v62[0xf2] as *mut u8) != b'\0' { // branch-flip
                        if *((v62 as i64 + 0x799) as *mut i64) == *((v66 + -0x17) as *mut i64) && *((v62 as i64 + 0x791) as *mut i64) == *((v66 + -0x1f) as *mut i64) {
// label_1050770f0:
                          if (v62[0xf0] == *((v66 + -0x30) as *mut u64) && (*((v62 as i64 + 0x731) as *mut u8) == *((v66 + -0x7f) as *mut u8))) {
                            /* kuna: unstructured goto to label_1050771dc */ panic!("kuna: unstructured goto to label_1050771dc");
                          }
                        }
                      }
                      else if (*((v62 as i64 + 0x791) as *mut i64) == *((v66 + -0x1f) as *mut i64) && *((v62 as i64 + 0x799) as *mut i64) == *((v66 + -0x17) as *mut i64)) && *((v62 as i64 + 0x7a1) as *mut i32) == *((v66 + -0xf) as *mut i32) {
                        /* kuna: unstructured goto to label_1050770f0 */ panic!("kuna: unstructured goto to label_1050770f0");
                      }
                    }
                    v61 = v61 - 1 & v61;
                    if !(v61 != 0) {
                      break;
                    }
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(((v70 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v70 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v70 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v70 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v70 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v70 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v70 as u64) >> 8) as u8 == 0xff),-(v70 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v80 += 8;
              v56 = v56 + v80 & v60;
              v70 = *((v64 + v56) as *mut u64);
              v61 = CONCAT17(-(((v70 as u64) >> 0x38) as u8 == v52),CONCAT16(-(((v70 as u64) >> 0x30) as u8 == v52),CONCAT15(-(((v70 as u64) >> 0x28) as u8 == v52),CONCAT14(-(((v70 as u64) >> 0x20) as u8 == v52),CONCAT13(-(((v70 as u64) >> 0x18) as u8 == v52),CONCAT12(-(((v70 as u64) >> 0x10) as u8 == v52),CONCAT11(-(((v70 as u64) >> 8) as u8 == v52),-(v70 as u8 == v52))))))));
            }
          }
          if 2 <= (v47 as u64) { // branch-flip
            v44 = 0;
          }
          else {
            v61 = 0xf;
            if 0xf <= *v62 {
              v61 = *v62 - 0xf;
            }
            v44 = 0x13fc >> ((v61 as u32 & 0x1f) as u64);
            if 0xe <= v61 {
              v44 = 1;
            }
          }
          v361 = v62[0xee];
          v362 = v62[0xef];
          v363 = v62[0xf0];
          v364 = v62[0xf1];
          v61 = v62[0xf4];
          v372 = v62[0xf5];
          v366 = (v62[0xf2] >> 8) as [u8; 7];
          v365 = v62[0xf2] as u8;
          v368 = (v62[0xf3] >> 8) as [u8; 7];
          v367 = v62[0xf3] as u8;
          v371 = (v61 >> 0x28) as [u8; 3];
          v370 = (v61 >> 8) as i32;
          v369 = v61 as u8;
          v13 = v62[0xe6];
          v19 = v62[0xe7];
          v357 = v62[0xe8];
          v358 = v62[0xe9];
          v359._0_16_ = *(&mut v62[0xea] as *mut [u8; 16]);
          v360._0_16_ = *(&mut v62[0xec] as *mut [u8; 16]);
          v374 = CONCAT31(v374._1_3_,v44 as u8) & 0xffffff01;
          v373 = 1;
          if v87._8_8_ != 0 {
            v48 = 1;
            v47 = v22._0_8_;
            v70 = v22._8_8_;
// label_105077340:
            v320 = 0;
            v319 = b'\0';
            v27 = b'\0';
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v13,&mut v27);
            v54 = 0;
            v61 = v44 as u64 & 1 ^ ((v320 >> 0x2b) as u64 | CONCAT62(v320,CONCAT11(v319,v27)) << 5);
            v61 = (v48 as u64 ^ (v61 * 0x517cc1b727220a95 >> 0x3b | v61 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v52 = (v61 >> 0x39) as u8;
            loop {
              v61 &= v70;
              v71 = *((v47 + v61) as *mut u64);
              v73 = ((v71 as u64) >> 8) as u8;
              v74 = ((v71 as u64) >> 0x10) as u8;
              v75 = ((v71 as u64) >> 0x18) as u8;
              v76 = ((v71 as u64) >> 0x20) as u8;
              v77 = ((v71 as u64) >> 0x28) as u8;
              v78 = ((v71 as u64) >> 0x30) as u8;
              v79 = ((v71 as u64) >> 0x38) as u8;
              v56 = CONCAT17(-(v79 == v52),CONCAT16(-(v78 == v52),CONCAT15(-(v77 == v52),CONCAT14(-(v76 == v52),CONCAT13(-(v75 == v52),CONCAT12(-(v74 == v52),CONCAT11(-(v73 == v52),-(v71 as u8 == v52)))))))) & 0x8080808080808080;
              while v56 != 0 {
                v60 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
                v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
                if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(&mut v13,v47 + (v61 + ((LZCOUNT(v60 >> 0x20 | v60 << 0x20) as u64) >> 3) & v70) * -0x88 + -0x88) & 1 != 0 {
                  v48 += 1;
                  v373 = v48;
                  /* kuna: unstructured goto to label_105077340 */ panic!("kuna: unstructured goto to label_105077340");
                }
                v56 = v56 - 1 & v56;
              }
              if NEON_umaxv(CONCAT17(-(v79 == 0xff),CONCAT16(-(v78 == 0xff),CONCAT15(-(v77 == 0xff),CONCAT14(-(v76 == 0xff),CONCAT13(-(v75 == 0xff),CONCAT12(-(v74 == 0xff),CONCAT11(-(v73 == 0xff),-(v71 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v54 += 8;
              v61 += v54;
            }
          }
          v297 = v366;
          v299 = v368;
          v298 = v367;
          v301 = v370;
          v300 = v369;
          v288 = v359._0_8_;
          v289 = v359._8_8_;
          v290 = v360._0_8_;
          v291 = v360._8_8_;
          v292 = v361;
          v293 = v362;
          v34 = v19;
          v286 = v357;
          v287 = v358;
          v279 = v132;
          v280 = v133;
          v281 = v134;
          v282 = v135;
          v283 = v136;
          v273 = v126;
          v274 = v127;
          v275 = v128;
          v276 = v129;
          v277 = v130;
          v278 = v131;
          v270 = v118;
          v263 = v112._8_8_;
          v264 = v37;
          v257 = v235;
          v258 = v236;
          v259 = v237;
          v260 = v238;
          v249 = v227;
          v250 = v228;
          v251 = v229;
          v252 = v230;
          v255 = v233;
          v256 = v234;
          v253 = v231;
          v254 = v232;
          v241 = v4._0_8_;
          v242 = v4._8_8_;
          v243 = v5._0_8_;
          v244 = v5._8_8_;
          v247 = v225;
          v248 = v226;
          v245 = v29;
          v246 = v224;
          v240._0_16_ = v223._0_16_;
          v31._0_16_ = v38._0_16_;
          v261 = v239;
          v306 = v45;
          v307 = v84;
          v305 = 2;
          if __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector14is_projectable(a0,v72,v69,v31) & 1 != 0 { // branch-flip
            v61 = v25;
            v25 = 0xffffffffffffffff;
            if v61 != 0xffffffffffffffff {
              v35 = v61;
              memcpy(v32,v20,0x2b0);
              if ((v318 == v304 && (v55 = v308, v317 == v303)) && (v308 == v284)) {
                v44 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v33,&mut v34);
                if (v55 != 0x2 || (v44 == 0)) {
                  v48 = 0;
                  if v55 != 0x2 {
                    v48 = v44;
                  }
                  if v48 & 1 != 0 {
// label_105077688:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateEBF_(&mut v35);
                    /* kuna: unstructured goto to label_105077708 */ panic!("kuna: unstructured goto to label_105077708");
                  }
                }
                else if (v316 == v302 && ((v311 == v295 && (v312 == v296)))) {
                  if v312 != b'\0' { // branch-flip
                    v42 = v314 == CONCAT17(v300,v299) && v313 == CONCAT17(v298,v297);
                  }
                  else {
                    v42 = 0;
                    if v313 == CONCAT17(v298,v297) && v314 == CONCAT17(v300,v299) {
                      v42 = v315 == v301;
                    }
                  }
                  if ((v42 && (v310 == v294)) && (v309 == v285)) {
                    /* kuna: unstructured goto to label_105077688 */ panic!("kuna: unstructured goto to label_105077688");
                  }
                }
              }
              if __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector19read_snapshot_slices0_0EB4_(&mut v35,v21,v22,&mut v23,&mut v24) != 0 {
                v54 = v203;
                v62 = v202;
                v81 = v23;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateEBF_(v31);
                /* kuna: unstructured goto to label_10507776c */ panic!("kuna: unstructured goto to label_10507776c");
              }
            }
// label_105077708:
            if __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector19read_snapshot_slices0_0EB4_(v31,v21,v22,&mut v23,&mut v24) & 1 != 0 {
              /* kuna: unstructured goto to label_10507775c */ panic!("kuna: unstructured goto to label_10507775c");
            }
          }
          else {
            v54 = 2;
            if 2 <= v262 {
              v54 = v262 - 2;
            }
            if v54 != 2 { // branch-flip
              if v54 != 1 { // branch-flip
                if ((v54 == 0 && (v266 != 2)) && (v271 != 0)) {
                  v45 = v272;
                  v54 = v271;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v54 * 0x15,1); // crossjump-dupe
                }
              }
              else if v268 != 0 {
                v45 = v269;
                v54 = v268;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v54 * 0x15,1);
              }
            }
            else if 2 <= v265 {
              (**((v266 + 0x20) as *mut *mut *const ()))(v269,v267,v268);
            }
            if (v31._0_8_ != 2 && (2 <= (v240._8_8_ as u64))) {
              v50 = *((v241 + 0x20) as *mut *mut *const ());
              v45 = v244;
              v47 = v242;
              v54 = v243;
              (*v50)(v45,v47,v54); // crossjump-dupe
            }
          }
        }
        else {
// label_105077218:
          v3._0_8_ = v70;
          if v54 != 2 { // branch-flip
            if v54 == 1 {
              /* kuna: unstructured goto to label_105076db8 */ panic!("kuna: unstructured goto to label_105076db8");
            }
            v70 = v3._0_8_;
            if v54 == 0 {
              /* kuna: unstructured goto to label_10507722c */ panic!("kuna: unstructured goto to label_10507722c");
            }
          }
          else if 2 <= v205 {
            v50 = *((v206 + 0x20) as *mut *mut *const ());
            v45 = v209;
            v47 = v207;
            v54 = v208;
            (*v50)(v45,v47,v54);
          }
        }
      }
      else {
// label_10507722c:
        v3._0_8_ = v70;
        if (v206 == 2 || (v211 == 0)) {
          /* kuna: unstructured goto to label_105076cb8 */ panic!("kuna: unstructured goto to label_105076cb8");
        }
        v54 = v211;
// label_105076ca8:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._0_8_,v54 * 0x15,1);
      }
// label_105076cb8:
      __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v18,v12);
      if !(v112._0_8_ != -1) {
        break;
      }
    }
    if v25 != 0xffffffffffffffff {
      __RINvNtCsd3o7nXBhynO_6thread14item_projector6acceptNCNvMs4_B2_NtB2_13ItemProjector19read_snapshot_slices0_0EB4_(&mut v25,v21,v22,&mut v23,&mut v24);
    }
  }
// label_10507775c:
  v81 = v23;
  v54 = v203;
  v62 = v202;
// label_10507776c:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkEBF_(v12);
  v65 = v62;
  if v54 != 0 {
    v44 = 0;
    v42 = 1;
    v63 = v62;
// label_1050777e4:
    v65 = &mut v63[0x57];
    v61 = *v63;
    memcpy(&mut v27,&mut v63[1],0x2b0);
    if v61 != 0xffffffffffffffff {
      v13 = v61;
      memcpy(&mut v19,&mut v27,0x2b0);
      if *((a0 + 0x1688) as *mut i64) != 0 {
        v51 = v402;
        v7._8_8_ = 0;
        v7._0_8_ = v12._8_8_;
        v12._0_16_ = v7._0_16_ << 0x40;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v402 + 0x730,v12);
        v83 = 0;
        v59 = *((a0 + 0x1678) as *mut u64);
        v64 = *((a0 + 0x1670) as *mut i64);
        v52 = SUB161(v12._0_16_,7) >> 1;
        v60 = v12._0_8_ & v59;
        v72 = *((v64 + v60) as *mut u64);
        v56 = CONCAT17(-(((v72 as u64) >> 0x38) as u8 == v52),CONCAT16(-(((v72 as u64) >> 0x30) as u8 == v52),CONCAT15(-(((v72 as u64) >> 0x28) as u8 == v52),CONCAT14(-(((v72 as u64) >> 0x20) as u8 == v52),CONCAT13(-(((v72 as u64) >> 0x18) as u8 == v52),CONCAT12(-(((v72 as u64) >> 0x10) as u8 == v52),CONCAT11(-(((v72 as u64) >> 8) as u8 == v52),-(v72 as u8 == v52))))))));
        loop {
          v56 &= 0x8080808080808080;
          if v56 != 0 {
            v55 = *((v51 + 0x730) as *mut u8);
            if v55 != 0x2 { // branch-flip
              loop {
                v2 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
                v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                v66 = v64 + (v60 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v59) * -0x80;
                if (v55 == *((v66 + -0x80) as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v51 + 0x738,v66 + -0x78) & 1 != 0)) {
                  /* kuna: unstructured goto to label_105077a20 */ panic!("kuna: unstructured goto to label_105077a20");
                }
                v56 = v56 - 1 & v56;
                if !(v56 != 0) {
                  break;
                }
              }
            }
            else {
              loop {
                v2 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
                v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                v66 = v64 + (v60 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v59) * -0x80;
                if ((*((v66 + -0x80) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v51 + 0x738,v66 + -0x78) != 0)) && ((*((v51 + 0x7a8) as *mut u8) == *((v66 + -8) as *mut u8) && ((*((v51 + 0x788) as *mut i64) == *((v66 + -0x28) as *mut i64) && (*((v51 + 0x790) as *mut u8) == *((v66 + -0x20) as *mut u8))))))) {
                  if *((v51 + 0x790) as *mut u8) != b'\0' { // branch-flip
                    if *((v51 + 0x799) as *mut i64) == *((v66 + -0x17) as *mut i64) && *((v51 + 0x791) as *mut i64) == *((v66 + -0x1f) as *mut i64) {
// label_10507792c:
                      if (*((v51 + 0x780) as *mut i64) == *((v66 + -0x30) as *mut i64) && (*((v51 + 0x731) as *mut u8) == *((v66 + -0x7f) as *mut u8))) {
                        v55 = 0x2;
                        /* kuna: unstructured goto to label_105077a20 */ panic!("kuna: unstructured goto to label_105077a20");
                      }
                    }
                  }
                  else if (*((v51 + 0x791) as *mut i64) == *((v66 + -0x1f) as *mut i64) && *((v51 + 0x799) as *mut i64) == *((v66 + -0x17) as *mut i64)) && *((v51 + 0x7a1) as *mut i32) == *((v66 + -0xf) as *mut i32) {
                    /* kuna: unstructured goto to label_10507792c */ panic!("kuna: unstructured goto to label_10507792c");
                  }
                }
                v56 = v56 - 1 & v56;
                if !(v56 != 0) {
                  break;
                }
              }
            }
          }
          if NEON_umaxv(CONCAT17(-(((v72 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v72 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v72 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v72 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v72 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v72 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v72 as u64) >> 8) as u8 == 0xff),-(v72 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v83 += 8;
          v60 = v60 + v83 & v59;
          v72 = *((v64 + v60) as *mut u64);
          v56 = CONCAT17(-(((v72 as u64) >> 0x38) as u8 == v52),CONCAT16(-(((v72 as u64) >> 0x30) as u8 == v52),CONCAT15(-(((v72 as u64) >> 0x28) as u8 == v52),CONCAT14(-(((v72 as u64) >> 0x20) as u8 == v52),CONCAT13(-(((v72 as u64) >> 0x18) as u8 == v52),CONCAT12(-(((v72 as u64) >> 0x10) as u8 == v52),CONCAT11(-(((v72 as u64) >> 8) as u8 == v52),-(v72 as u8 == v52))))))));
        }
      }
      v51 = 2;
      if 2 <= v375 {
        v51 = v375 - 2;
      }
      if v51 != 2 { // branch-flip
        if v51 != 1 { // branch-flip
          if ((v51 == 0 && (v377 != 2)) && (v381 != 0)) {
            v72 = v382;
            v51 = v381;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v51 * 0x15,1); // crossjump-dupe
          }
        }
        else if v379 != 0 {
          v72 = v380;
          v51 = v379;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v51 * 0x15,1);
        }
      }
      else if 2 <= v376 {
        (**((v377 + 0x20) as *mut *mut *const ()))(v380,v378,v379);
      }
      if (v61 != 2 && (2 <= v358)) {
        (**((v359._0_8_ + 0x20) as *mut *mut *const ()))(v360._8_8_,v359._8_8_,v360._0_8_);
      }
      /* kuna: unstructured goto to label_1050777d8 */ panic!("kuna: unstructured goto to label_1050777d8");
    }
    /* kuna: unstructured goto to label_105077fec */ panic!("kuna: unstructured goto to label_105077fec");
  }
// label_105077fec:
  v61 = &mut v62[v54 * 0x57] as i64 - v65 as i64;
  if v61 != 0 {
    v61 /= 0x2b8;
    loop {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateEBF_(v65);
      v65 = &mut v65[0x57];
      v61 -= 1;
      if !(v61 != 0) {
        break;
      }
    }
  }
  if v81 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v81 * 0x2b8,8);
  }
  v55 = v16;
  if v16 != 0xff { // branch-flip
    v339 = v106;
    v338 = v105;
    v337 = v104;
    v334 = v101;
    v333 = v100;
    v336 = v103;
    v335 = v102;
    v331 = v98;
    v332 = v99;
    v329 = v96;
    v330 = v97;
    v320 = v89;
    v319 = v88;
    v27 = v16;
    v321 = v36;
    v322 = v90;
    v324 = ((v91 as u64) >> 0x20) as u32;
    v323 = v91 as u32;
    v325 = v92;
    v326 = v93;
    v327 = v94;
    v328 = v95;
    v57 = *((a0 + 0x1438) as *mut i64);
    if v57 != 0 {
      v15[0] = CONCAT17(v104,v103) as *mut ();
      v67 = (&mut v13 as u64 | 1) as *mut u64;
      loop {
        v54 = *((a0 + 0x1430) as *mut i64);
        v61 = v54 + 1;
        v56 = 0;
        if *((a0 + 0x1420) as *mut u64) <= v61 {
          v56 = *((a0 + 0x1420) as *mut u64);
        }
        *((a0 + 0x1430) as *mut u64) = v61 - v56;
        *((a0 + 0x1438) as *mut i64) = v57 + -1;
        v68 = (*((a0 + 0x1428) as *mut i64) + v54 * 0x80) as *mut u8;
        v1 = *v68;
        v116 = *(&mut v68[0x41] as *mut i64);
        v117 = *(&mut v68[0x49] as *mut u64);
        v118 = *(&mut v68[0x51] as *mut u64);
        v119 = *(&mut v68[0x59] as *mut i64);
        v120 = *(&mut v68[0x61] as *mut u64);
        v121 = *(&mut v68[0x69] as *mut u64) as [u8; 7];
        v72 = *(&mut v68[0x70] as *mut u64);
        v47 = *(&mut v68[0x78] as *mut u64);
        v123 = ((v72 as u64) >> 8) as [u8; 7];
        v122 = v72 as u8;
        v125 = ((v47 as u64) >> 8) as [u8; 7];
        v124 = v47 as u8;
        v69 = *(*(&mut v68[1] as *mut [u8; 16]) as *mut u64);
        v70 = *(&mut v68[9] as *mut u64);
        v18._0_16_ = *(&mut v68[1] as *mut [u8; 16]);
        v45 = *(*(&mut v68[0x11] as *mut [u8; 16]) as *mut u64);
        v71 = *(&mut v68[0x19] as *mut u64);
        v112._0_16_ = *(&mut v68[0x11] as *mut [u8; 16]);
        v37 = *(*(&mut v68[0x21] as *mut [u8; 16]) as *mut i64);
        v113 = *(&mut v68[0x29] as *mut u64);
        v8._0_16_ = *(&mut v68[0x21] as *mut [u8; 16]);
        v114 = *(*(&mut v68[0x31] as *mut [u8; 16]) as *mut i64);
        v115 = *(&mut v68[0x39] as *mut u64);
        v6._0_16_ = *(&mut v68[0x31] as *mut [u8; 16]);
        if v1 == 0xff {
          break;
        }
        v13 = CONCAT71(v13._1_7_,v1);
        v67[8] = v116;
        v67[9] = v117;
        v67[10] = v118;
        v67[0xb] = v119;
        v67[0xc] = v120;
        v67[0xd] = CONCAT17(v122,v121);
        *((v67 as i64 + 0x6f) as *mut u64) = v72;
        *((v67 as i64 + 0x77) as *mut u64) = v47;
        *v67 = v69;
        v67[1] = v70;
        v67[2] = v45;
        v67[3] = v71;
        *(&mut v67[4] as *mut [u8; 16]) = v8._0_16_;
        *(&mut v67[6] as *mut [u8; 16]) = v6._0_16_;
        v8._8_8_ = 0;
        v8._0_8_ = v12._8_8_;
        v12._0_16_ = v8._0_16_ << 0x40;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v13,v12);
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0ECsd3o7nXBhynO_6thread(v12,a0 + 0x1670,v12._0_8_,&mut v13);
        if v1 == v55 {
          v44 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v19,&mut v27 as u64 | 8);
          if (v55 != 0x2 || (v44 == 0)) {
            v48 = 0;
            if v55 != 0x2 {
              v48 = v44;
            }
            if v48 & 1 != 0 {
              break;
            }
          }
          else if (v372 as u8 == v107 && ((v364 == v99 && (v365 == v100)))) {
            if v100 & 1 != 0 { // branch-flip
              if CONCAT17(v369,v368) as *mut () == v15[0] && CONCAT17(v367,v366) == CONCAT17(v102,v101) {
// label_105078290:
                if (v363 == v98 && (v13._1_1_ == v88)) {
                  break;
                }
              }
            }
            else if (CONCAT17(v367,v366) == CONCAT17(v335,v334) && CONCAT17(v369,v368) == CONCAT17(v337,v336)) && v370 == v338 {
              /* kuna: unstructured goto to label_105078290 */ panic!("kuna: unstructured goto to label_105078290");
            }
          }
        }
        v57 = *((a0 + 0x1438) as *mut i64);
        if !(v57 != 0) {
          break;
        }
      }
    }
  }
  else {
    if *((a0 + 0x1438) as *mut i64) != 0 {
      *((a0 + 0x1438) as *mut u64) = 0;
    }
    *((a0 + 0x1430) as *mut u64) = 0;
    if *((a0 + 0x1688) as *mut i64) != 0 {
      v61 = *((a0 + 0x1678) as *mut u64);
      if v61 != 0 { // branch-flip
        _quirks_memset_memset(*((a0 + 0x1670) as *mut u64),0xff,v61 + 9);
        if 8 <= v61 {
          v61 = (v61 + 1 >> 3) * 7;
        }
      }
      else {
        v61 = 0;
      }
      *((a0 + 0x1688) as *mut u64) = 0;
      *((a0 + 0x1680) as *mut u64) = v61;
    }
  }
  if (v22._8_8_ != 0 && (v57 = v22._8_8_ * 0x89 + 0x91, v57 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22._0_8_ + v22._8_8_ * -0x88 + -0x88,v57,8);
  }
  return;
}
// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1053c3648; symbol: __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker21apply_message_changes

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker21apply_message_changes(mut a0: *mut [u8; 16], mut a1: *mut u64)
{
  let mut v1: *mut [u8; 9]; // tmp
  let mut v2: *mut [u8; 12]; // tmp
  let mut v3: *mut u64; // x9
  let mut v4: *mut [u8; 16]; // d0 | d1 | stack - 0x3320 | stack - 0x65f0 | x10 | x12 | x13 | x8
  let mut v5: u64; // d1 | q1 | ram 0x1098acb00 | stack - 0x6478 | stack - 0x6580 | stack - 0x6588 | stack - 0x6658 | stack - 0x6bd8 | x8
  let mut v6: i32; // stack - 0x657f | stack - 0x6bf0 | w13 | w25 | w8
  let mut v7: u8; // stack - 0x3318 | stack - 0x6538 | stack - 0x6720 | w14 | w21 | w27 | w8
  let mut v8: [u8; 16]; // q0 | q1 | ram 0x1098b65d0 | stack - 0x3317 | stack - 0x3320 | stack - 0x6537 | stack - 0x6540 | stack - 0x6768 | stack - 0x6c60 | stack - 0xc0
  let mut v9: [u8; 16]; // q1 | q2 | stack - 0x3307 | stack - 0x6524 | stack - 0xb0
  let mut v10: [u8; 16]; // q1 | stack - 0x3307 | stack - 0x6527 | stack - 0xc0
  let mut v11: [u8; 16]; // q0 | q2 | stack - 0x32d1 | stack - 0x32e0 | stack - 0x32f7 | stack - 0x3300 | stack - 0x6470 | stack - 0x64f1 | stack - 0xd0 | stack - 0xf0
  let mut v12: u64; // q1 | stack - 0x3298 | stack - 0x65c8
  let mut v13: u64; // d0 | stack - 0x65c0
  let mut v14: [u8; 16]; // q1 | q2 | q3 | stack - 0x32c0 | stack - 0x32e7 | stack - 0x32f0 | stack - 0x3300 | stack - 0x6460 | stack - 0x6520 | stack - 0xc0 | stack - 0xe0
  let mut v15: u64; // q0 | stack - 0x65b8
  let mut v16: u64; // d1 | stack - 0x65b0
  let mut v17: u64; // q1 | stack - 0x65a8
  let mut v18: u64; // q1 | stack - 0x6588
  let mut v19: [u8; 16]; // q0 | stack - 0x32a9 | stack - 0x32b0 | stack - 0x32b1 | stack - 0x32b8 | stack - 0x66a0
  let mut v20: u64; // d0 | stack - 0x6580
  let mut v21: u64; // q0 | stack - 0x6578
  let mut v22: [u8; 9]; // tmp
  let mut v23: [u8; 9]; // tmp
  let mut v24: [u8; 16]; // stack - 0xd0 | stack - 0xe8
  let mut v25: [u8; 12]; // tmp
  let mut v26: [u8; 7]; // stack - 0x3317 | stack - 0x6537 | stack - 0x658f
  let mut v27: *mut *mut u64; // d1 | stack - 0x6530 | stack - 0x6660 | stack - 0x6710
  let mut v28: u32; // stack - 0x6524
  let mut v29: u8; // stack - 0x3308 | stack - 0x6518
  let mut v30: [u8; 7]; // stack - 0x3307 | stack - 0x6517 | stack - 0x6587
  let mut v31: u8; // stack - 0x32f8 | stack - 0x6510
  let mut v32: [u8; 7]; // stack - 0x32f7 | stack - 0x650f
  let mut v33: u8; // stack - 0x32f0 | stack - 0x6508
  let mut v34: [u8; 7]; // stack - 0x32ef | stack - 0x6507
  let mut v35: u8; // stack - 0x32e8 | stack - 0x6500
  let mut v36: [u8; 7]; // stack - 0x32e7 | stack - 0x64ff
  let mut v37: u8; // stack - 0x32e0 | stack - 0x64f8
  let mut v38: [u8; 6]; // stack - 0x32d7 | stack - 0x64f7
  let mut v39: u8; // stack - 0x32c8 | stack - 0x32d8 | stack - 0x64f1
  let mut v40: u8; // stack - 0x32d1 | stack - 0x64e8 | stack - 0x64f0
  let mut v41: [u8; 6]; // stack - 0x32cf | stack - 0x64ef
  let mut v42: u8; // stack - 0x32d0 | stack - 0x64e9
  let mut v43: u8; // stack - 0x32c9 | stack - 0x64e8
  let mut v44: [u8; 6]; // stack - 0x32c7 | stack - 0x64e7
  let mut v45: u8; // stack - 0x32a1 | stack - 0x32c8 | stack - 0x64e1
  let mut v46: u8; // stack - 0x3318 | stack - 0x6538 | stack - 0x671f | stack - 0x6c18 | w9
  let mut v47: [u8; 7]; // stack - 0x32a8 | stack - 0x32df | stack - 0x3317
  let mut v48: u8; // stack - 0x32a1 | stack - 0x32a9 | stack - 0x3308
  let mut v49: [u8; 7]; // stack - 0x32a8 | stack - 0x32b0 | stack - 0x3307
  let mut v50: *mut [u8; 16]; // d0 | d1 | stack - 0x3300 | stack - 0x65d0
  let mut v51: u8; // stack - 0x32a9 | stack - 0x32b1 | stack - 0x32f8
  let mut v52: [u8; 7]; // stack - 0x32b0 | stack - 0x32b8 | stack - 0x32f7
  let mut v53: u8; // stack - 0x32b1 | stack - 0x32c1 | stack - 0x32f0
  let mut v54: [u8; 7]; // stack - 0x32b8 | stack - 0x32df | stack - 0x32ef
  let mut v55: u8; // stack - 0x32c1 | stack - 0x32c8 | stack - 0x32e8
  let mut v56: [u8; 7]; // stack - 0x32e7 | stack - 0x64ff
  let mut v57: u8; // stack - 0x32c9 | stack - 0x32e0 | stack - 0x64e1
  let mut v58: [u8; 7]; // stack - 0x32df | stack - 0x32ef | stack - 0x6507
  let mut v59: u8; // stack - 0x32d0 | stack - 0x32d8 | stack - 0x64e8
  let mut v60: [u8; 6]; // stack - 0x32c7 | stack - 0x32d7 | stack - 0x64e7
  let mut v61: u8; // stack - 0x32d1 | stack - 0x64e8 | stack - 0x64e9
  let mut v62: u8; // stack - 0x32d0 | stack - 0x32d8 | stack - 0x64f0
  let mut v63: [u8; 6]; // stack - 0x32cf | stack - 0x64ef
  let mut v64: u8; // stack - 0x32c9 | stack - 0x32e0 | stack - 0x64f1
  let mut v65: u8; // stack - 0x32c8 | stack - 0x32e8 | stack - 0x64f8
  let mut v66: [u8; 6]; // stack - 0x32c7 | stack - 0x32d7 | stack - 0x64f7
  let mut v67: u8; // stack - 0x32c1 | stack - 0x32f0 | stack - 0x6500
  let mut v68: [u8; 7]; // stack - 0x32b8 | stack - 0x32f7 | stack - 0x650f
  let mut v69: u8; // stack - 0x32b1 | stack - 0x32f8 | stack - 0x6508
  let mut v70: [u8; 7]; // stack - 0x32b0 | stack - 0x3307 | stack - 0x6517
  let mut v71: u8; // stack - 0x32a9 | stack - 0x3308 | stack - 0x6510
  let mut v72: [u8; 7]; // stack - 0x32a8 | stack - 0x3317 | stack - 0x6537
  let mut v73: u8; // stack - 0x32a1 | stack - 0x64e1 | stack - 0x6518
  let mut v74: *mut [u8; 16]; // stack - 0x32a0
  let mut v75: *mut [u8; 16]; // d3 | stack - 0xa0
  let mut v76: *mut [u8; 16]; // q3 | stack - 0x98
  let mut v77: *mut [u8; 16]; // stack - 0x90 | x8
  let mut v78: *mut u64; // stack - 0x6550
  let mut v79: u8; // stack - 0x66c0 | stack - 0x6bd8 | w8 | w9
  let mut v80: i32; // stack - 0x657f
  let mut v81: [u8; 912]; // stack - 0x6bd0
  let mut v82: *mut [u8; 16]; // d0 | stack - 0x6720 | stack - 0x6c18 | w27 | w9 | x8
  let mut v83: *mut [u8; 16]; // d0 | d1 | stack - 0x3320 | stack - 0x6490 | stack - 0x6540 | stack - 0x65f0 | x8
  let mut v84: *mut [u8; 16]; // d0 | d1 | stack - 0x32a0 | stack - 0x6540 | stack - 0x6670 | stack - 0x6720 | stack - 0x6c00 | stack - 0x6c60 | x20 | x21 | x26
  let mut v85: [u64; 24]; // stack - 0x6840
  let mut v86: u64; // q0 | stack - 0x6538 | stack - 0x6718
  let mut v87: u64; // q0 | stack - 0x6668
  let mut v88: u64; // q1 | stack - 0x65e8
  let mut v89: [u8; 16]; // q2 | stack - 0xb0
  let mut v90: [u8; 8]; // stack - 0x6537 | stack - 0x6538
  let mut v91: [u64; 1589]; // stack - 0x3298
  let mut v92: [u8; 16]; // q0 | ram 0x1098b65d0 | stack - 0x6780 | stack - 0x6c60
  let mut v93: u8; // stack - 0x32e0
  let mut v94: [u8; 16]; // q0 | ram 0x1098b65d0 | stack - 0x6760 | stack - 0x6be8 | stack - 0x6c60 | x19 | x22 | x26 | x8 | x9
  let mut v95: *mut [u8; 16]; // d0 | stack - 0x6490
  let mut v96: *mut u64; // d0 | stack - 0x6550
  let mut v97: u8; // stack - 0x32f0
  let mut v98: *mut [u8; 16]; // d0 | stack - 0x6540 | stack - 0x6670 | stack - 0x6720 | w8 | w9
  let mut v99: [u8; 16]; // q0 | stack - 0x3320 | stack - 0xf0
  let mut v100: [u8; 16]; // q0 | ram 0x1098b65d0 | stack - 0x6740 | stack - 0x6c60 | x19 | x20
  let mut v101: u64; // stack - 0x6688 | stack - 0x6c30 | stack - 0x6c40 | x10 | x26 | x9
  let mut v102: i64; // d0 | stack - 0x32f7 | stack - 0x6520 | stack - 0x6650 | stack - 0x6700 | x8
  let mut v103: i32; // stack - 0x657f | stack - 0x6bf0 | w0 | w13 | w25
  let mut v104: u32; // stack - 0x6528 | w0 | w20 | w8
  let mut v105: u64; // d0 | d1 | stack - 0x32c0 | stack - 0x6590 | x0
  let mut v106: u64; // d9 | q0 | q1 | q2 | ram 0x1098acb08 | stack - 0x32f8 | stack - 0x6450 | stack - 0x6580 | stack - 0x6588 | stack - 0x6648 | x0
  let mut v107: u64; // d0 | d1 | d3 | stack - 0x32f0 | stack - 0x6448 | stack - 0x6507 | stack - 0x6578 | stack - 0x6580 | stack - 0x6588 | stack - 0x6640 | x0
  let mut v108: i64; // x1
  let mut v109: i64; // d0 | q1 | ram 0x1098b65e8 | stack - 0x6728 | stack - 0x6748 | stack - 0x6bd8 | stack - 0x6c68 | x1 | x21 | x24 | x27 | x8
  let mut v110: *mut i64; // stack - 0x6c08 | x23 | x28 | x8 | x9
  let mut v111: *mut i64; // stack - 0x6760 | x10 | x23 | x26 | x8
  let mut v112: u8; // b8 | d8 | h8 | s8 | w9
  let mut v113: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x3310 | stack - 0x6538 | stack - 0x65e0 | stack - 0x6c10 | x19 | x20 | x21 | x23 | x25 | x8 | x9
  let mut v114: *mut [u8; 16]; // d0 | stack - 0x3308 | stack - 0x3320 | stack - 0x6540 | stack - 0x6c80 | x20 | x22 | x23 | x8 | x9
  let mut v115: i64; // d0 | stack - 0x6567 | stack - 0x6748 | x11 | x27
  let mut v116: u64; // d0 | stack - 0x64e0 | stack - 0x6610 | x11 | x12 | x25 | x8
  let mut v117: u8; // b0 | d0 | h0 | s0 | stack - 0x6570 | stack - 0x66a8 | stack - 0x6be8 | w14 | w20 | w9
  let mut v118: *mut *mut [u8; 16]; // d1 | stack - 0x3310 | x19 | x23
  let mut v119: bool; // stack - 0x6570 | w20
  let mut v120: i64; // x20
  let mut v121: *mut [u8; 16]; // d0 | d1 | stack - 0x3320 | stack - 0x65f0 | stack - 0x6be8 | x20
  let mut v122: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x3310 | stack - 0x65e0 | stack - 0x6c10 | x20 | x21 | x8 | x9
  let mut v123: *mut *mut u64; // d1 | stack - 0x6530 | stack - 0x6660 | stack - 0x6710 | x20 | x8
  let mut v124: *mut i64; // stack - 0x6740 | x20
  let mut v125: *mut u64; // x10 | x21 | x9
  let mut v126: u64; // d0 | d1 | stack - 0x32c0 | stack - 0x32d0 | stack - 0x64e0 | stack - 0x6590 | x14 | x21 | x8
  let mut v127: u64; // d0 | d1 | q1 | stack - 0x32c0 | stack - 0x32c8 | stack - 0x32f8 | stack - 0x6590 | stack - 0x6678 | stack - 0x6c30 | x1 | x10 | x11 | x13 | x20 | x21 | x26 | x8 | x9
  let mut v128: *mut *mut [u8; 16]; // stack - 0x6480 | x12 | x21
  let mut v129: *mut *mut [u8; 16]; // x21
  let mut v130: *mut [u8; 16]; // stack - 0x30 | stack - 0x3320 | x22
  let mut v131: u64; // stack - 0x3318 | stack - 0x38 | x23
  let mut v132: u64; // q0 | stack - 0x64e0 | stack - 0x6590 | x23 | x24
  let mut v133: i64; // d0 | stack - 0x32f7 | stack - 0x6520 | stack - 0x6c78 | x10 | x24 | x8
  let mut v134: *mut [u8; 16]; // d0 | q0 | stack - 0x6540 | stack - 0x6670 | stack - 0x6720 | x10 | x25 | x26 | x27
  let mut v135: u64; // q0 | stack - 0x32d8 | stack - 0x3308 | stack - 0x6590 | stack - 0x6688 | stack - 0x6c30 | stack - 0x6c40 | x10 | x20 | x25 | x26 | x8 | x9
  let mut v136: *mut i64; // x25
  let mut v137: i64; // q0 | stack - 0x6598 | x26
  let mut v138: u64; // d0 | q0 | stack - 0x32c0 | stack - 0x32f8 | stack - 0x64e0 | stack - 0x6590 | stack - 0x6678 | stack - 0x6c30 | x10 | x20 | x26 | x8 | x9
  let mut v139: *mut [u8; 16]; // stack - 0x6490 | x13 | x14 | x15 | x27
  let mut v140: u64; // stack - 0x6430 | x28
  let mut v141: u64; // d0 | d1 | stack - 0x32d0 | stack - 0x6520 | stack - 0x6548 | stack - 0x6620 | stack - 0x6650 | stack - 0x6700 | stack - 0x6c28 | x1 | x20 | x28 | x8 | x9
  let mut v142: *mut i64; // x25 | x28
  let mut v143: *mut u64; // d0 | stack - 0x6550 | stack - 0x656f | x10 | x8
  let mut v144: *mut [u8; 16]; // d0 | stack - 0x32a0 | stack - 0x6540 | stack - 0x6670 | stack - 0x6720 | x11 | x13 | x14 | x21 | x27 | x8
  let mut v145: *mut [u8; 16]; // d0 | d1 | q1 | stack - 0x3300 | stack - 0x65d0 | stack - 0x6c18 | x26
  let mut v146: *mut [u8; 16]; // d0 | stack - 0x3300 | stack - 0x3320 | stack - 0x6517 | stack - 0x6540 | stack - 0x6680 | stack - 0x6c38 | x0 | x12 | x20 | x21 | x8
  let mut v147: i64; // d0 | stack - 0x6548 | stack - 0x6567 | stack - 0x6c88 | x1 | x9
  let mut v148: i64; // d0 | q0 | q1 | stack - 0x3308 | stack - 0x6548 | stack - 0x6618 | stack - 0x6c20 | x10 | x11 | x12
  let mut v149: *mut [u8; 16]; // d0 | d2 | stack - 0x32a0 | stack - 0x3300 | stack - 0x3320 | stack - 0x6540 | stack - 0x6680 | stack - 0x66c8 | stack - 0x6c00 | stack - 0x6c38 | x0 | x12 | x20 | x21 | x26 | x8 | x9
  let mut v150: i64; // d0 | q0 | stack - 0x3318 | stack - 0x6520 | stack - 0x6548 | stack - 0x6c20 | stack - 0x6c48 | x0 | x10 | x13 | x20 | x25 | x26 | x8 | x9
  let mut v151: u64; // d0 | d1 | q0 | q1 | q3 | stack - 0x32e7 | stack - 0x32e8 | stack - 0x6440 | stack - 0x64ff | stack - 0x6510 | stack - 0x6578 | stack - 0x6580 | stack - 0x6638
  let mut v152: u64; // d0 | d1 | q0 | q1 | stack - 0x32df | stack - 0x32e0 | stack - 0x6438 | stack - 0x64f7 | stack - 0x6508 | stack - 0x6630
  let mut v153: [u8; 16]; // d1 | q1 | q3 | stack - 0x32b1 | stack - 0xf0
  let mut v154: [u8; 16]; // d1 | q1 | stack - 0xe0
  let mut v155: u64; // d1 | q0 | ram 0x1098acaf8 | stack - 0x32f0 | stack - 0x6488 | stack - 0x6588 | stack - 0x6668 | stack - 0x6738 | stack - 0x6758 | stack - 0x6be8 | x19 | x22 | x8 | x9
  let mut v156: *mut *mut u64; // d1 | ram 0x1098b65e0 | stack - 0x6530 | stack - 0x6c70
  let mut v157: i64; // d0 | q1 | stack - 0x32c8 | stack - 0x6520 | stack - 0x65a0 | stack - 0x6650 | stack - 0x66d0 | stack - 0x6700 | stack - 0x6c10 | x28 | x9
  let mut v158: u64; // d0 | d1 | q0 | q1 | stack - 0x32d7 | stack - 0x32d8 | stack - 0x6428 | stack - 0x64ef | stack - 0x6500 | stack - 0x6628
  let mut v159: u64; // q0 | q1 | stack - 0x32cf | stack - 0x3308 | stack - 0x6420 | stack - 0x64f8 | stack - 0x65e8
  let mut v160: u64; // q0 | q1 | stack - 0x6418 | stack - 0x6528 | stack - 0x65d8
  let mut v161: *mut [u8; 16]; // stack - 0x6ca0 | x8
  let mut v162: u64; // stack - 0x6c90
  let mut v163: i64; // stack - 0x6c88
  let mut v164: *mut [u8; 16]; // stack - 0x6c80 | x20 | x8
  let mut v165: *mut [u8; 16]; // d1 | stack - 0x6c60
  let mut v166: u64; // stack - 0x3308 | stack - 0x6688 | stack - 0x6c30 | stack - 0x6c40 | x10 | x25 | x26 | x8 | x9
  let mut v167: *mut [u8; 16]; // stack - 0x3300 | stack - 0x6680 | stack - 0x6c38 | x0 | x12 | x21 | x8
  let mut v168: u64; // stack - 0x32f8 | stack - 0x6678 | stack - 0x6c30 | x10 | x20 | x26 | x8 | x9
  let mut v169: *mut [u8; 16]; // stack - 0x32a0 | stack - 0x66c8 | stack - 0x6c00 | x0 | x21 | x26 | x8 | x9
  let mut v170: u64; // stack - 0x6bf8 | x2
  let mut v171: u64; // stack - 0x6bf0 | w25 | x1 | x9
  let mut v172: *mut u64; // stack - 0x6550 | stack - 0x6be0 | x0 | x21 | x26 | x28 | x9
  let mut v173: *mut *mut u64; // d1 | ram 0x1098b65e0 | stack - 0x6770 | stack - 0x6c70
  let mut v174: i64; // q1 | ram 0x1098b65e8 | stack - 0x6768 | stack - 0x6c68
  let mut v175: *mut *mut u64; // d1 | ram 0x1098b65e0 | stack - 0x6750 | stack - 0x6c70
  let mut v176: i64; // q1 | ram 0x1098b65e8 | stack - 0x6748 | stack - 0x6c68 | x1 | x27
  let mut v177: *mut *mut u64; // d1 | ram 0x1098b65e0 | stack - 0x6730 | stack - 0x6c70
  let mut v178: i64; // q1 | ram 0x1098b65e8 | stack - 0x6728 | stack - 0x6c68 | x24
  let mut v179: *mut *mut u64; // d1 | stack - 0x6710
  let mut v180: u64; // q1 | stack - 0x6528 | stack - 0x6708
  let mut v181: i64; // d0 | stack - 0x6700
  let mut v182: u64; // q0 | stack - 0x6518 | stack - 0x66f8
  let mut v183: u64; // d1 | stack - 0x6510 | stack - 0x66f0
  let mut v184: u64; // q1 | stack - 0x6508 | stack - 0x66e8
  let mut v185: u64; // d0 | stack - 0x6500 | stack - 0x66e0
  let mut v186: u64; // q0 | stack - 0x64f8 | stack - 0x66d8
  let mut v187: i64; // d1 | stack - 0x64f0 | stack - 0x66d0 | stack - 0x6c10 | x9
  let mut v188: *mut [u8; 16]; // q1 | stack - 0x64e8 | stack - 0x66c8 | stack - 0x6c00 | x9
  let mut v189: u8; // stack - 0x66c0 | stack - 0x6bd8 | w8 | w9
  let mut v190: [u8; 7]; // stack - 0x66bf
  let mut v191: u8; // q0 | stack - 0x64d8 | stack - 0x66b8
  let mut v192: [u8; 7]; // q0 | stack - 0x64d7 | stack - 0x66b7
  let mut v193: u8; // stack - 0x66b0
  let mut v194: i32; // stack - 0x66af | w13
  let mut v195: [u8; 3]; // stack - 0x66ab
  let mut v196: u8; // stack - 0x66a8 | stack - 0x6be8 | w9
  let mut v197: u64; // stack - 0x6690
  let mut v198: *mut [u8; 16]; // stack - 0x3300 | stack - 0x6680 | stack - 0x6c38 | x0 | x12 | x21 | x8
  let mut v199: u64; // stack - 0x32f8 | stack - 0x6678 | stack - 0x6c30 | x10 | x20 | x26 | x8 | x9
  let mut v200: *mut *mut u64; // d1 | stack - 0x6530 | stack - 0x6660 | stack - 0x6710
  let mut v201: u64; // q1 | stack - 0x6658
  let mut v202: i64; // d0 | stack - 0x6520 | stack - 0x6650 | stack - 0x6700
  let mut v203: u64; // q0 | stack - 0x6648
  let mut v204: u64; // d1 | stack - 0x6640
  let mut v205: u64; // q1 | stack - 0x6638
  let mut v206: u64; // d0 | stack - 0x6630
  let mut v207: u64; // q0 | stack - 0x6628
  let mut v208: i64; // d1 | stack - 0x6620 | x9
  let mut v209: i64; // q1 | stack - 0x6618 | x9
  let mut v210: u8; // stack - 0x6610 | w9
  let mut v211: [u8; 7]; // stack - 0x660f
  let mut v212: u8; // q0 | stack - 0x64d8 | stack - 0x6608 | stack - 0x66b8
  let mut v213: [u8; 7]; // q0 | stack - 0x64d7 | stack - 0x6607 | stack - 0x66b7
  let mut v214: u8; // stack - 0x6600
  let mut v215: i32; // stack - 0x65ff | w13
  let mut v216: [u8; 3]; // stack - 0x65fb
  let mut v217: u64; // q1 | stack - 0x64c8 | stack - 0x65f8 | w9
  let mut v218: *mut [u8; 16]; // d0 | d1 | stack - 0x3320 | stack - 0x65f0 | w8 | w9
  let mut v219: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x3310 | stack - 0x65e0
  let mut v220: u64; // q0 | stack - 0x65d8
  let mut v221: *mut [u8; 16]; // d0 | d1 | stack - 0x3300 | stack - 0x65d0
  let mut v222: u64; // q1 | stack - 0x65c8
  let mut v223: u64; // d0 | stack - 0x65c0
  let mut v224: u64; // q0 | stack - 0x65b8
  let mut v225: u64; // d1 | stack - 0x65b0
  let mut v226: u64; // q1 | stack - 0x65a8
  let mut v227: i64; // d0 | stack - 0x65a0 | x9
  let mut v228: i64; // q0 | stack - 0x6598 | x9
  let mut v229: u64; // d0 | d1 | stack - 0x32c0 | stack - 0x658f | stack - 0x6590 | w9
  let mut v230: u64; // q1 | stack - 0x6587 | stack - 0x6588
  let mut v231: u64; // d0 | stack - 0x657f | stack - 0x6580 | w13
  let mut v232: u64; // q0 | stack - 0x6578 | w9
  let mut v233: u8; // stack - 0x6570 | w20 | w8
  let mut v234: *mut u64; // d0 | stack - 0x6550 | stack - 0x656f | x10
  let mut v235: i64; // q0 | stack - 0x6548 | stack - 0x6567 | x11
  let mut v236: i64; // q0 | stack - 0x6548
  let mut v237: *mut *mut u64; // d1 | ram 0x1098b65e0 | stack - 0x6530 | stack - 0x6660 | stack - 0x6710 | stack - 0x6c70 | x20 | x8
  let mut v238: u32; // stack - 0x6528 | w20
  let mut v239: u32; // stack - 0x6524
  let mut v240: u8; // stack - 0x6518
  let mut v241: [u8; 7]; // stack - 0x6517
  let mut v242: u8; // stack - 0x6510
  let mut v243: [u8; 7]; // stack - 0x650f
  let mut v244: u8; // stack - 0x6508
  let mut v245: [u8; 7]; // stack - 0x6507
  let mut v246: u8; // stack - 0x6500
  let mut v247: [u8; 7]; // stack - 0x64ff
  let mut v248: u8; // stack - 0x64f8
  let mut v249: [u8; 6]; // stack - 0x64f7
  let mut v250: u8; // stack - 0x32c8 | stack - 0x64f1
  let mut v251: u8; // stack - 0x64f0
  let mut v252: [u8; 6]; // stack - 0x64ef
  let mut v253: u8; // stack - 0x64e9
  let mut v254: u8; // stack - 0x32d1 | stack - 0x64e8
  let mut v255: [u8; 6]; // stack - 0x64e7
  let mut v256: u8; // stack - 0x64e1
  let mut v257: u64; // d0 | stack - 0x64e0 | stack - 0x6610 | x8
  let mut v258: u8; // q0 | stack - 0x64d8 | stack - 0x6608 | stack - 0x66b8
  let mut v259: [u8; 7]; // q0 | stack - 0x64d7 | stack - 0x6607 | stack - 0x66b7
  let mut v260: u64; // d1 | stack - 0x64d0 | stack - 0x6600
  let mut v261: u64; // q1 | stack - 0x64c8 | stack - 0x65f8
  let mut v262: u64; // q0 | stack - 0x3318 | stack - 0x6488
  let mut v263: *mut *mut [u8; 16]; // d1 | stack - 0x6480
  let mut v264: u64; // q1 | stack - 0x3308 | stack - 0x6478
  let mut v265: [u8; 16]; // q0 | stack - 0x3300 | stack - 0x6470
  let mut v266: [u8; 16]; // q1 | stack - 0x32f0 | stack - 0x6460
  let mut v267: u64; // d0 | stack - 0x32e0 | stack - 0x6450
  let mut v268: u64; // q0 | stack - 0x32d8 | stack - 0x6448
  let mut v269: u64; // d1 | stack - 0x32d0 | stack - 0x6440
  let mut v270: u64; // q1 | stack - 0x32c8 | stack - 0x6438
  let mut v271: u64; // d0 | stack - 0x6430
  let mut v272: u64; // q0 | stack - 0x32b8 | stack - 0x6428
  let mut v273: u64; // d1 | stack - 0x32b0 | stack - 0x6420
  let mut v274: u64; // q1 | stack - 0x32a8 | stack - 0x6418
  let mut v275: u64; // stack - 0x6070
  let mut v276: u8; // stack - 0x3318 | stack - 0x6538 | w8
  let mut v277: [u8; 7]; // stack - 0x3317 | stack - 0x6537
  let mut v278: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x3310 | stack - 0x6480 | stack - 0x65e0 | stack - 0x6c10 | x20 | x21 | x8 | x9
  let mut v279: u8; // stack - 0x3308
  let mut v280: [u8; 7]; // stack - 0x3307
  let mut v281: *mut [u8; 16]; // d0 | d1 | d2 | stack - 0x3300 | stack - 0x6517 | stack - 0x65d0
  let mut v282: u8; // stack - 0x32f8
  let mut v283: [u8; 7]; // stack - 0x32f7
  let mut v284: [u8; 7]; // stack - 0x32ef
  let mut v285: u8; // stack - 0x32e8
  let mut v286: [u8; 7]; // stack - 0x32e7
  let mut v287: [u8; 7]; // stack - 0x32df
  let mut v288: u8; // stack - 0x32d8
  let mut v289: [u8; 6]; // stack - 0x32d7
  let mut v290: u8; // stack - 0x32d1 | stack - 0x64e8
  let mut v291: u8; // stack - 0x32d0
  let mut v292: [u8; 6]; // stack - 0x32cf
  let mut v293: u8; // stack - 0x32c9
  let mut v294: u8; // stack - 0x32c8 | stack - 0x64f1
  let mut v295: [u8; 6]; // stack - 0x32c7
  let mut v296: u8; // stack - 0x32c1
  let mut v297: u64; // d0 | d1 | stack - 0x32c0 | stack - 0x6430 | stack - 0x6590 | x8
  let mut v298: [u8; 7]; // stack - 0x32b8
  let mut v299: u8; // stack - 0x32b1
  let mut v300: [u8; 7]; // stack - 0x32b0
  let mut v301: u8; // stack - 0x32a9
  let mut v302: [u8; 7]; // stack - 0x32a8
  let mut v303: u8; // stack - 0x32a1
  let mut v304: *mut [u8; 16]; // stack - 0x32a0 | stack - 0x6c00 | x21 | x26 | x8
  let mut v305: [u8; 16]; // q1 | stack - 0x3310 | stack - 0xe0 | x8
  let mut v306: [u8; 16]; // d1 | q1 | stack - 0xd0
  let mut v307: [u8; 16]; // d0 | q0 | stack - 0xc0
  let mut v308: *mut [u8; 16]; // d3 | stack - 0xa0
  let mut v309: *mut [u8; 16]; // q3 | stack - 0x98
  let mut v310: *mut [u8; 16]; // stack - 0x90 | x8
  
  v275 = 0;
  v161 = core::ptr::null_mut__;
  __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker34latch_changed_worktree_attachments();
  v5 = v231;
  v155 = v230;
  v135 = v229;
  v118 = a1[0x139] as *mut *mut [u8; 16];
  if v118[2] != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1053c4f24 */ panic!("kuna: unstructured goto to label_1053c4f24");
  }
  v118[2] = 0xffffffffffffffff as *mut [u8; 16];
  __RNvMs_NtCsd3o7nXBhynO_6thread16transcript_indexNtB4_15TranscriptIndex4sync(v81,&mut v118[3]);
  v229 = v135;
  v151 = v231;
  v107 = v230;
  v135 = v229;
  v118[2] = &mut (*v118[2])[1] as *mut [u8; 16];
  v106 = dat_1098acb08;
  v5 = dat_1098acb00;
  v155 = dat_1098acaf8;
  v109 = a1[0x13a];
  if *((v109 + 0x10) as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1053c4f30 */ panic!("kuna: unstructured goto to label_1053c4f30");
  }
  v130 = *((v109 + 0x18) as *mut *mut [u8; 16]);
  v133 = *((v109 + 0x20) as *mut i64);
  v115 = *((v109 + 0x30) as *mut i64);
  *((v109 + 0x18) as *mut u64) = dat_1098acaf0;
  *((v109 + 0x20) as *mut u64) = v155;
  *((v109 + 0x28) as *mut u64) = v5;
  *((v109 + 0x30) as *mut u64) = v106;
  v109 = dat_1098b65e8;
  v156 = dat_1098b65e0;
  v8._0_16_ = dat_1098b65d0;
  v92._0_16_ = dat_1098b65d0;
  v173 = dat_1098b65e0;
  v174 = dat_1098b65e8;
  v94._0_16_ = dat_1098b65d0;
  v175 = dat_1098b65e0;
  v176 = dat_1098b65e8;
  v100._0_16_ = dat_1098b65d0;
  v177 = dat_1098b65e0;
  v178 = dat_1098b65e8;
  v114 = a0;
  if a1[0x13d] != 0 {
    /* kuna: unstructured goto to label_1053c4f3c */ panic!("kuna: unstructured goto to label_1053c4f3c");
  }
  a1[0x13d] = 0xffffffffffffffff;
  if v133 != 0 { // branch-flip
    v147 = v133 * 0x81 + 0x89;
    v161 = &mut v130[v133 * -8 + -8];
    v162 = 8;
  }
  else {
    v162 = 0;
  }
  if v115 != 0 {
    v114 = *(*v130 as *mut *mut [u8; 16]);
    v118 = (*v130 as i64 + 8) as *mut *mut [u8; 16];
    v132 = CONCAT17(-(0 <= (v114 as i64)),CONCAT16(-(b'\0' <= (((v114 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v114 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v114 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v114 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v114 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v114 as u64) >> 8) as u8)),-(b'\0' <= (v114 as u8))))))))) & 0x8080808080808080;
    v110 = (&mut v82 as u64 | 1) as *mut i64;
    loop {
      while  {
        v5 = v231;
        v155 = v230;
        v135 = v229;
        v132 == 0
      } {
        v113 = &mut v118[1];
        v146 = *v118;
        v114 = &mut v114[-0x40];
        v132 = CONCAT17(-(0 <= (v146 as i64)),CONCAT16(-(b'\0' <= (((v146 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v146 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v146 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v146 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v146 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v146 as u64) >> 8) as u8)),-(b'\0' <= (v146 as u8))))))))) & 0x8080808080808080;
      }
      v138 = (v132 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v132 >> 7 & 0xff00ff00ff00ff) << 8;
      v138 = (v138 & 0xffff0000ffff0000) >> 0x10 | (v138 & 0xffff0000ffff) << 0x10;
      v138 = LZCOUNT(v138 >> 0x20 | v138 << 0x20) & 0x78;
      v146 = *((v114[0xfffffffffffffff8 - v138] as i64 + 1) as *mut *mut [u8; 16]);
      v150 = *((v114[0xfffffffffffffff8 - v138] as i64 + 9) as *mut i64);
      v113 = *((v114[0xfffffffffffffff9 - v138] as i64 + 1) as *mut *mut *mut [u8; 16]);
      v148 = *((v114[0xfffffffffffffff9 - v138] as i64 + 9) as *mut i64);
      v111 = (v114[0xfffffffffffffffa - v138] as i64 + 1) as *mut i64;
      v149 = *v111 as *mut [u8; 16];
      v106 = *((v114[0xfffffffffffffffa - v138] as i64 + 9) as *mut u64);
      v22 = *(v111 as *mut [u8; 9]);
      v1 = (v114[0xfffffffffffffffb - v138] as i64 + 1) as *mut [u8; 9];
      v107 = *(v1 as *mut u64);
      v151 = *((v114[0xfffffffffffffffb - v138] as i64 + 9) as *mut u64);
      v23 = *v1;
      v284 = ((v107 as u64) >> 8) as [u8; 7];
      v97 = v107 as u8;
      v286 = ((v151 as u64) >> 8) as [u8; 7];
      v285 = v151 as u8;
      v283 = ((v106 as u64) >> 8) as [u8; 7];
      v282 = v106 as u8;
      v280 = ((v148 as u64) >> 8) as [u8; 7];
      v279 = v148 as u8;
      v277 = SUB87((v150 as u64) >> 8,0);
      v276 = v150 as u8;
      v11._0_16_ = *((v114[0xfffffffffffffffc - v138] as i64 + 1) as *mut [u8; 16]);
      v141 = *((v114[0xfffffffffffffffd - v138] as i64 + 1) as *mut i64);
      v157 = *((v114[0xfffffffffffffffd - v138] as i64 + 9) as *mut i64);
      v14._0_16_ = *((v114[0xfffffffffffffffe - v138] as i64 + 1) as *mut [u8; 16]);
      v153._0_16_ = v114[0xffffffffffffffff - v138];
      v302 = SUB167(v153._0_16_,9);
      v301 = SUB161(v153._0_16_,8);
      v300 = SUB167(v153._0_16_,1);
      v299 = SUB161(v14._0_16_,0xf);
      v298 = SUB167(v14._0_16_,8);
      v297 = SUB168(v14._0_16_,0);
      v293 = (v141 >> 0x38) as u8;
      v292 = (v141 >> 8) as [u8; 6];
      v291 = v141 as u8;
      v296 = ((v157 as u64) >> 0x38) as u8;
      v295 = ((v157 as u64) >> 8) as [u8; 6];
      v294 = v157 as u8;
      v290 = SUB161(v11._0_16_,0xf);
      v289 = SUB166(v11._0_16_,9);
      v288 = SUB161(v11._0_16_,8);
      v287 = SUB167(v11._0_16_,1);
      v93 = SUB161(v11._0_16_,0);
      if v114[0xfffffffffffffff8 - v138][0] == 0xff {
        break;
      }
      v82 = CONCAT71(v82._1_7_,v114[0xfffffffffffffff8 - v138][0]) as *mut [u8; 16];
      v110[8] = SUB168(v11._0_16_,0);
      v110[9] = SUB168(v11._0_16_,8);
      v110[10] = v141;
      v110[0xb] = v157;
      v110[0xc] = v297;
      v110[0xd] = SUB168(v14._0_16_,8);
      *((v110 as i64 + 0x6f) as *mut u64) = CONCAT71(v300,v299);
      *((v110 as i64 + 0x77) as *mut i64) = SUB168(v153._0_16_,8);
      *v110 = v146 as i64;
      v110[1] = v150;
      v110[2] = v113 as i64;
      v110[3] = v148;
      v11._9_7_ = v283;
      v11._0_9_ = v22;
      v14._9_7_ = v286;
      v14._0_9_ = v23;
      *(&mut v110[4] as *mut [u8; 16]) = v11._0_16_;
      *(&mut v110[6] as *mut [u8; 16]) = v14._0_16_;
      __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v83,v81,&mut v82);
      v5 = v231;
      v155 = v230;
      v135 = v229;
      if v83 != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
        memcpy(&mut v84,&mut v83,0x3220);
        v5 = v231;
        v155 = v230;
        v138 = v229;
        v135 = v238 as u64;
        if v238 == 0 {
          /* kuna: unstructured goto to label_1053c39f0 */ panic!("kuna: unstructured goto to label_1053c39f0");
        }
        v111 = v85[v238 as u64 * 100 + 1] as *mut i64;
        if (*v111 != 1 || ((*(&mut v111[2] as *mut u32) as u64) <= v85[v238 as u64 * 100])) {
          v125 = core::ptr::null_mut__;
        }
        else {
          v125 = &mut v111[v85[v238 as u64 * 100] * 0xfe + 4] as *mut u64;
        }
        v113 = &mut v84;
        loop {
          v103 = v231._1_4_;
          v30 = v230._1_7_;
          v26 = v229._1_7_;
          if *(&mut v113[6] as *mut u8) != 0xff {
            (**(v113[0x16][2] as *mut *mut *const ()))(v113[0x19],v113[0x17],v113[0x18]);
            v5 = v231;
            v155 = v230;
            v138 = v229;
          }
          v103 = v231._1_4_;
          v30 = v230._1_7_;
          v26 = v229._1_7_;
          if v113[99] != 0xffffffffffffffff as *mut [u8; 16] && (0x2 as *mut [u8; 16]) <= v113[99] {
            (**(v113[100][2] as *mut *mut *const ()))(v113[0x67],v113[0x65],v113[0x66]);
            v5 = v231;
            v155 = v230;
            v138 = v229;
          }
          v103 = v231._1_4_;
          v30 = v230._1_7_;
          v26 = v229._1_7_;
          v113 = &mut v113[100];
          v135 -= 1;
          if !(v135 != 0) {
            break;
          }
        }
        if v125 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1053c39f0 */ panic!("kuna: unstructured goto to label_1053c39f0");
        }
        v247 = ((v185 as u64) >> 8) as [u8; 7];
        v246 = v185 as u8;
        v250 = ((v186 as u64) >> 0x38) as u8;
        v249 = ((v186 as u64) >> 8) as [u8; 6];
        v248 = v186 as u8;
        v253 = ((v187 as u64) >> 0x38) as u8;
        v252 = ((v187 as u64) >> 8) as [u8; 6];
        v251 = v187 as u8;
        v256 = ((v188 as u64) >> 0x38) as u8;
        v255 = ((v188 as u64) >> 8) as [u8; 6];
        v254 = SUB81(v188,0);
        v138 = CONCAT71(v190,v189);
        v260 = CONCAT35(v195,CONCAT41(v194,v193));
        v261 = v196 as u64;
        v84 = v82;
        v90._1_7_ = SUB87((v86 as u64) >> 8,0);
        v90[0] = v86 as u8;
        v237 = v179;
        v239 = ((v180 as u64) >> 0x20) as u32;
        v238 = v180 as u32;
        v102 = v181;
        v241 = ((v182 as u64) >> 8) as [u8; 7];
        v240 = v182 as u8;
        v243 = ((v183 as u64) >> 8) as [u8; 7];
        v242 = v183 as u8;
        v245 = ((v184 as u64) >> 8) as [u8; 7];
        v244 = v184 as u8;
        v135 = *v125;
        if 0xe < v135 {
          /* kuna: unstructured goto to label_1053c39f0 */ panic!("kuna: unstructured goto to label_1053c39f0");
        }
        v150 = v135 - 3;
        if v135 <= 2 {
          v150 = 10;
        }
        if v150 != 7 { // branch-flip
          if v150 != 8 {
            /* kuna: unstructured goto to label_1053c39f0 */ panic!("kuna: unstructured goto to label_1053c39f0");
          }
          v119 = *(&mut v125[0x1c] as *mut u8) & 1 != 0;
          if v119 {
            v143 = *((v125 as i64 + 0xe1) as *mut *mut u64);
            v150 = *((v125 as i64 + 0xe9) as *mut i64);
          }
          v135 = v125[0x13];
          v126 = v125[0x14];
          v127 = v125[0x15];
          v287 = (v125[0x12] >> 8) as [u8; 7];
          v93 = v125[0x12] as u8;
          v290 = (v135 >> 0x38) as u8;
          v289 = (v135 >> 8) as [u8; 6];
          v288 = v135 as u8;
          v293 = (v126 >> 0x38) as u8;
          v292 = (v126 >> 8) as [u8; 6];
          v291 = v126 as u8;
          v296 = (v127 >> 0x38) as u8;
          v295 = (v127 >> 8) as [u8; 6];
          v294 = v127 as u8;
          v126 = v125[0x16];
          v299 = (v125[0x17] >> 0x38) as u8;
          v298 = v125[0x17] as [u8; 7];
          v301 = (v125[0x18] >> 0x38) as u8;
          v300 = v125[0x18] as [u8; 7];
          v303 = (v125[0x19] >> 0x38) as u8;
          v302 = v125[0x19] as [u8; 7];
          v146 = v125[10] as *mut [u8; 16];
          v113 = v125[0xc] as *mut *mut [u8; 16];
          v277 = SUB87(v125[0xb] >> 8,0);
          v276 = v125[0xb] as u8;
          v280 = (v125[0xd] >> 8) as [u8; 7];
          v279 = v125[0xd] as u8;
          v11._0_16_ = *(&mut v125[0xe] as *mut [u8; 16]);
          v14._0_16_ = *(&mut v125[0x10] as *mut [u8; 16]);
          v283 = SUB167(v11._0_16_,9);
          v282 = SUB161(v11._0_16_,8);
          v281 = SUB168(v11._0_16_,0);
          v286 = SUB167(v14._0_16_,9);
          v285 = SUB161(v14._0_16_,8);
          v284 = SUB167(v14._0_16_,1);
          v97 = SUB161(v14._0_16_,0);
          v168 = v125[9];
          if v168 != 0 { // branch-flip
            v127 = v125[8];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v5 = v231;
            v155 = v230;
            v135 = v229;
            v146 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v168 * 0x68,8) as *mut [u8; 16];
            v5 = v231;
            v155 = v230;
            v135 = v229;
            if v146 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v168 * 0x68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v150 = v127 + 0x40;
            v167 = v146;
            v138 = v168;
            loop {
              v103 = v231._1_4_;
              v30 = v230._1_7_;
              v26 = v229._1_7_;
              v11._0_16_ = *((v150 + -0x20) as *mut [u8; 16]);
              v14._0_16_ = *((v150 + -0x10) as *mut [u8; 16]);
              __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v89,v150);
              v5 = v231;
              v155 = v230;
              v135 = v229;
              v121 = *((v150 + -0x40) as *mut *mut [u8; 16]);
              v145 = *((v150 + -0x38) as *mut *mut [u8; 16]);
              v149 = *((v150 + -0x30) as *mut *mut [u8; 16]);
              v134 = *((v150 + -0x28) as *mut *mut [u8; 16]);
              v146[4] = v89._0_16_;
              *(v146[5] as *mut *mut [u8; 16]) = v308;
              *((v146[5] as i64 + 8) as *mut *mut [u8; 16]) = v309;
              *(v146[6] as *mut *mut [u8; 16]) = v310;
              *(*v146 as *mut *mut [u8; 16]) = v121;
              *((*v146 as i64 + 8) as *mut *mut [u8; 16]) = v145;
              *(v146[1] as *mut *mut [u8; 16]) = v149;
              *((v146[1] as i64 + 8) as *mut *mut [u8; 16]) = v134;
              *(v146[2] as *mut u64) = v306._0_8_;
              *((v146[2] as i64 + 8) as *mut u64) = v306._8_8_;
              *(v146[3] as *mut u64) = v307._0_8_;
              *((v146[3] as i64 + 8) as *mut u64) = v307._8_8_;
              v146 = (v146[6] as i64 + 8) as *mut [u8; 16];
              v150 += 0x68;
              v138 -= 1;
              if !(v138 != 0) {
                break;
              }
            }
            v135 = v168;
          }
          else {
            v168 = 0;
            v135 = 0;
            v167 = 0x8 as *mut [u8; 16];
          }
        }
        else {
          v119 = *(&mut v125[0x19] as *mut u8) & 1 != 0;
          if v119 {
            v143 = *((v125 as i64 + 0xc9) as *mut *mut u64);
            v150 = *((v125 as i64 + 0xd1) as *mut i64);
          }
          v135 = v125[0x10];
          v126 = v125[0x11];
          v127 = v125[0x12];
          v287 = (v125[0xf] >> 8) as [u8; 7];
          v93 = v125[0xf] as u8;
          v290 = (v135 >> 0x38) as u8;
          v289 = (v135 >> 8) as [u8; 6];
          v288 = v135 as u8;
          v293 = (v126 >> 0x38) as u8;
          v292 = (v126 >> 8) as [u8; 6];
          v291 = v126 as u8;
          v296 = (v127 >> 0x38) as u8;
          v295 = (v127 >> 8) as [u8; 6];
          v294 = v127 as u8;
          v126 = v125[0x13];
          v299 = (v125[0x14] >> 0x38) as u8;
          v298 = v125[0x14] as [u8; 7];
          v301 = (v125[0x15] >> 0x38) as u8;
          v300 = v125[0x15] as [u8; 7];
          v303 = (v125[0x16] >> 0x38) as u8;
          v302 = v125[0x16] as [u8; 7];
          v146 = v125[7] as *mut [u8; 16];
          v113 = v125[9] as *mut *mut [u8; 16];
          v277 = SUB87(v125[8] >> 8,0);
          v276 = v125[8] as u8;
          v280 = (v125[10] >> 8) as [u8; 7];
          v279 = v125[10] as u8;
          v149 = v125[0xb] as *mut [u8; 16];
          v283 = (v125[0xc] >> 8) as [u8; 7];
          v282 = v125[0xc] as u8;
          v284 = (v125[0xd] >> 8) as [u8; 7];
          v97 = v125[0xd] as u8;
          v286 = (v125[0xe] >> 8) as [u8; 7];
          v285 = v125[0xe] as u8;
          v135 = 0xffffffffffffffff;
        }
        v103 = 0;
        v19._0_16_ = ZEXT816(8) << 0x40;
        v197 = 0;
        v152 = CONCAT71(v247,v246);
        v158 = CONCAT17(v250,CONCAT61(v249,v248));
        v141 = CONCAT17(v253,CONCAT61(v252,v251));
        v148 = CONCAT17(v256,CONCAT61(v255,v254));
        v211 = (v257 >> 8) as [u8; 7];
        v210 = v257 as u8;
        v216 = ((v260 as u64) >> 0x28) as [u8; 3];
        v215 = ((v260 as u64) >> 8) as i32;
        v214 = v260 as u8;
        v155 = CONCAT71(v90._1_7_,v90[0]);
        v5 = CONCAT44(v239,v238);
        v106 = CONCAT71(v241,v240);
        v107 = CONCAT71(v243,v242);
        v151 = CONCAT71(v245,v244);
        v20 = CONCAT17(v301,v300);
        v21 = CONCAT17(v303,v302);
        v18 = CONCAT17(v299,v298);
        v229._1_7_ = (v297 >> 8) as [u8; 7];
        v230._1_7_ = ((v18 as u64) >> 8) as [u8; 7];
        v231._1_4_ = ((v300 as [u8; 7]) >> 8) as i32;
        v157 = CONCAT17(v293,CONCAT61(v292,v291));
        v137 = CONCAT17(v296,CONCAT61(v295,v294));
        v16 = CONCAT71(v287,v93);
        v17 = CONCAT17(v290,CONCAT61(v289,v288));
        v13 = CONCAT71(v284,v97);
        v15 = CONCAT71(v286,v285);
        v12 = CONCAT71(v283,v282);
        v160 = CONCAT71(v280,v279);
        v159 = CONCAT71(v277,v276);
        v234 = v96;
        v235 = v236;
        v150 = a1[0x141];
        v171 &= 0xffffffff00000000;
      }
      else {
// label_1053c39f0:
        v6 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        v19._0_8_ = 0xffffffffffffffff;
        v103 = 1;
        v150 = a1[0x141];
        v171 = CONCAT44(v171._4_4_,1);
      }
      if v150 != 0 {
        v229._1_7_ = (v126 >> 8) as [u8; 7];
        v230._1_7_ = ((v18 as u64) >> 8) as [u8; 7];
        v231._1_4_ = ((v20 as u64) >> 8) as i32;
        v83 = core::ptr::null_mut__;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v82,&mut v83);
        v5 = v231;
        v155 = v230;
        v127 = v229;
        v117 = v196;
        v79 = v189;
        v149 = v188;
        v157 = v187;
        v150 = 0;
        v116 = a1[0x13f];
        v137 = a1[0x13e];
        v112 = ((v83 as u64) >> 0x39) as u8;
        v7 = v82 as u8;
        v148 = CONCAT17(v193,v192);
        v141 = CONCAT17(v191,v190);
        v169 = v188;
        v46 = v82._1_1_;
        v140 = v83 as u64 & v116;
        v106 = *((v137 + v140) as *mut u64);
        v126 = CONCAT17(-(((v106 as u64) >> 0x38) as u8 == v112),CONCAT16(-(((v106 as u64) >> 0x30) as u8 == v112),CONCAT15(-(((v106 as u64) >> 0x28) as u8 == v112),CONCAT14(-(((v106 as u64) >> 0x20) as u8 == v112),CONCAT13(-(((v106 as u64) >> 0x18) as u8 == v112),CONCAT12(-(((v106 as u64) >> 0x10) as u8 == v112),CONCAT11(-(((v106 as u64) >> 8) as u8 == v112),-(v106 as u8 == v112)))))))) & 0x8080808080808080;
        if v126 == 0 {
          /* kuna: unstructured goto to label_1053c3b9c */ panic!("kuna: unstructured goto to label_1053c3b9c");
        }
// label_1053c3a88:
        v103 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        if v7 != 0x2 { // branch-flip
          loop {
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v127 = (v126 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v126 >> 7 & 0xff00ff00ff00ff) << 8;
            v127 = (v127 & 0xffff0000ffff0000) >> 0x10 | (v127 & 0xffff0000ffff) << 0x10;
            v120 = v137 + (v140 + ((LZCOUNT(v127 >> 0x20 | v127 << 0x20) as u64) >> 3) & v116) * -0x1c8;
            if (v7 == *((v120 + -0x1c8) as *mut u8) && (v105 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v86,v120 + -0x1c0), v5 = v231, v155 = v230, v127 = v229, v105 & 1 != 0)) {
              /* kuna: unstructured goto to label_1053c3c2c */ panic!("kuna: unstructured goto to label_1053c3c2c");
            }
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v126 = v126 - 1 & v126;
            if !(v126 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v127 = (v126 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v126 >> 7 & 0xff00ff00ff00ff) << 8;
            v127 = (v127 & 0xffff0000ffff0000) >> 0x10 | (v127 & 0xffff0000ffff) << 0x10;
            v120 = v137 + (v140 + ((LZCOUNT(v127 >> 0x20 | v127 << 0x20) as u64) >> 3) & v116) * -0x1c8;
            if (((*((v120 + -0x1c8) as *mut u8) == 0x2 && (v103 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v86,v120 + -0x1c0), v5 = v231, v155 = v230, v127 = v229, v103 != 0)) && (v117 == *((v120 + -0x150) as *mut u8))) && ((v149 == *((v120 + -0x170) as *mut *mut [u8; 16]) && (v79 == *((v120 + -0x168) as *mut u8))))) {
              if v79 != b'\0' { // branch-flip
                if v148 == *((v120 + -0x15f) as *mut i64) && v141 == *((v120 + -0x167) as *mut i64) {
// label_1053c3b64:
                  if (v157 == *((v120 + -0x178) as *mut i64) && (v46 == *((v120 + -0x1c7) as *mut u8))) {
                    /* kuna: unstructured goto to label_1053c3c2c */ panic!("kuna: unstructured goto to label_1053c3c2c");
                  }
                }
              }
              else if (CONCAT17(v191,v190) == *((v120 + -0x167) as *mut i64) && CONCAT17(v193,v192) == *((v120 + -0x15f) as *mut i64)) && v194 == *((v120 + -0x157) as *mut i32) {
                /* kuna: unstructured goto to label_1053c3b64 */ panic!("kuna: unstructured goto to label_1053c3b64");
              }
            }
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v126 = v126 - 1 & v126;
            if !(v126 != 0) {
              break;
            }
          }
        }
// label_1053c3b9c:
        v103 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        if NEON_umaxv(CONCAT17(-(((v106 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v106 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v106 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v106 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v106 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v106 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v106 as u64) >> 8) as u8 == 0xff),-(v106 as u8 == 0xff)))))))),1) & 1 == 0 {
          /* kuna: unstructured goto to label_1053c3bb0 */ panic!("kuna: unstructured goto to label_1053c3bb0");
        }
        v120 = 0;
// label_1053c3c2c:
        v80 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        v6 = v171 as i32;
        if v120 == 0 {
          v6 = 1;
        }
        v103 = v171 as i32;
        v149 = v198;
        v134 = v98;
        v123 = v200;
        v141 = v202;
        v261 = v217;
        v121 = v218;
        v113 = v219;
        v145 = v221;
        if v6 != 0 {
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
        v7 = *((v120 + -0x118) as *mut u8);
        if v7 != v98 as u8 {
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
        v104 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v120 + -0x110,&mut v87);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        v149 = v198;
        v134 = v98;
        v123 = v200;
        v141 = v202;
        v261 = v217;
        v121 = v218;
        v113 = v219;
        v145 = v221;
        if (v7 == 0x2 && (v104 != 0)) {
          if (*((v120 + -0xa0) as *mut u8) == v217 as u8 && ((*((v120 + -0xc0) as *mut i64) == v209 && (*((v120 + -0xb8) as *mut u8) == v210)))) {
            if *((v120 + -0xb8) as *mut u8) != b'\0' { // branch-flip
              if *((v120 + -0xaf) as *mut i64) == CONCAT17(v214,v213) && *((v120 + -0xb7) as *mut i64) == CONCAT17(v212,v211) {
// label_1053c46d8:
                if (*((v120 + -200) as *mut i64) == v208 && (*((v120 + -0x117) as *mut u8) == v98._1_1_)) {
                  /* kuna: unstructured goto to label_1053c3cd8 */ panic!("kuna: unstructured goto to label_1053c3cd8");
                }
              }
            }
            else if (*((v120 + -0xb7) as *mut i64) == CONCAT17(v212,v211) && *((v120 + -0xaf) as *mut i64) == CONCAT17(v214,v213)) && *((v120 + -0xa7) as *mut i32) == v215 {
              /* kuna: unstructured goto to label_1053c46d8 */ panic!("kuna: unstructured goto to label_1053c46d8");
            }
          }
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
        v104 ^= 1;
        if v7 == 0x2 {
          v104 = 1;
        }
        if v104 & 1 != 0 {
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
// label_1053c3cd8:
        v7 = *((v120 + -0x98) as *mut u8);
        if v7 != v218 as u8 {
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
        v104 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v120 + -0x90,&mut v88);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        v149 = v198;
        v134 = v98;
        v123 = v200;
        v141 = v202;
        v261 = v217;
        v121 = v218;
        v113 = v219;
        v145 = v221;
        if (v7 == 0x2 && (v104 != 0)) {
          if (*((v120 + -0x20) as *mut u8) == v232 as u8 && (*((v120 + -0x40) as *mut i64) == v228)) {
            v229._0_1_ = v126 as u8;
            if *((v120 + -0x38) as *mut u8) == v229 as u8 {
              if *((v120 + -0x38) as *mut u8) != b'\0' { // branch-flip
                if *((v120 + -0x2f) as *mut i64) == CONCAT87(v5,v230._1_7_) && *((v120 + -0x37) as *mut i64) == CONCAT87(v155,v229._1_7_) {
// label_1053c4944:
                  if (*((v120 + -0x48) as *mut i64) == v227 && (*((v120 + -0x97) as *mut u8) == v218._1_1_)) {
                    /* kuna: unstructured goto to label_1053c4678 */ panic!("kuna: unstructured goto to label_1053c4678");
                  }
                }
              }
              else if (*((v120 + -0x37) as *mut i64) == CONCAT87(v155,v229._1_7_) && *((v120 + -0x2f) as *mut i64) == CONCAT87(v5,v230._1_7_)) && *((v120 + -0x27) as *mut i32) == v231._1_4_ {
                /* kuna: unstructured goto to label_1053c4944 */ panic!("kuna: unstructured goto to label_1053c4944");
              }
            }
          }
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
        v104 ^= 1;
        if v7 == 0x2 {
          v104 = 1;
        }
        if v104 & 1 != 0 {
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
// label_1053c4678:
        if *((v120 + -0x18) as *mut u8) == 0x1 {
          if (v233 & 1 != 0 && (*((v120 + -0xf) as *mut i64) == v235 && *((v120 + -0x17) as *mut *mut u64) == v234)) {
            /* kuna: unstructured goto to label_1053c4704 */ panic!("kuna: unstructured goto to label_1053c4704");
          }
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
        if v233 & 1 != 0 {
          /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
        }
// label_1053c4704:
        if (*((v120 + -0x130) as *mut u64) == 0xffffffffffffffff || (v135 == 0xffffffffffffffff)) {
          if v135 & *((v120 + -0x130) as *mut u64) != 0xffffffffffffffff {
            /* kuna: unstructured goto to label_1053c3f38 */ panic!("kuna: unstructured goto to label_1053c3f38");
          }
// label_1053c48e4:
          if v135 != 0xffffffffffffffff {
// label_1053c48f0:
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v101);
            v5 = v231;
            v155 = v230;
            v126 = v229;
            if v135 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v146,v135 * 0x68,8);
              v5 = v231;
              v155 = v230;
              v126 = v229;
            }
          }
          /* kuna: unstructured goto to label_1053c37b8 */ panic!("kuna: unstructured goto to label_1053c37b8");
        }
        if *((v120 + -0x120) as *mut u64) == v138 {
          if v138 == 0 {
            /* kuna: unstructured goto to label_1053c48f0 */ panic!("kuna: unstructured goto to label_1053c48f0");
          }
          v127 = 0;
          loop {
            v143 = (*((v120 + -0x128) as *mut i64) + v127 * 0x68) as *mut u64;
            v128 = (v146 as i64 + v127 * 0x68) as *mut *mut [u8; 16];
            if (((v143[5] as *mut [u8; 16] != v128[5] || v143[4] as *mut [u8; 16] != v128[4] || (v143[7] as *mut [u8; 16] != v128[7] || v143[6] as *mut [u8; 16] != v128[6])) || (*v143 as *mut [u8; 16] != *v128)) || (*(&mut v143[1] as *mut u8) != *(&mut v128[1] as *mut u8))) {
              break;
            }
            if *(&mut v143[1] as *mut u8) == b'\0' {
              if (*((v143 as i64 + 9) as *mut i64) == *((v128 as i64 + 9) as *mut i64) && *((v143 as i64 + 0x11) as *mut i64) == *((v128 as i64 + 0x11) as *mut i64)) && *((v143 as i64 + 0x19) as *mut i32) == *((v128 as i64 + 0x19) as *mut i32) {
                /* kuna: unstructured goto to label_1053c47f0 */ panic!("kuna: unstructured goto to label_1053c47f0");
              }
              break;
            }
            if *((v143 as i64 + 0x11) as *mut i64) != *((v128 as i64 + 0x11) as *mut i64) || *((v143 as i64 + 9) as *mut i64) != *((v128 as i64 + 9) as *mut i64) {
              break;
            }
// label_1053c47f0:
            v144 = v143[9] as *mut [u8; 16];
            v111 = v143[8] as *mut i64;
            if (v143[0xc] as *mut [u8; 16]) <= (0x1 as *mut [u8; 16]) {
              v144 = v143[0xc] as *mut [u8; 16];
              v111 = &mut v143[8];
            }
            v139 = v128[9];
            v4 = *(*(&mut v128[8] as *mut [u8; 16]) as *mut *mut [u8; 16]);
            if v128[0xc] <= (0x1 as *mut [u8; 16]) {
              v139 = v128[0xc];
              v4 = &mut v128[8] as *mut [u8; 16];
            }
            if v144 != v139 {
              break;
            }
            if v144 != core::ptr::null_mut__ {
              v150 = 0;
              while  {
                (*((v111 as i64 + v150) as *mut i64) == *((*v4 as i64 + v150) as *mut i64) && (v7 = *((v111 as i64 + v150 + 8) as *mut u8), v7 == *((*v4 as i64 + v150 + 8) as *mut u8)))
              } {
                if v7 == b'\0' {
                  if (*((v111 as i64 + v150 + 9) as *mut i64) == *((*v4 as i64 + v150 + 9) as *mut i64) && *((v111 as i64 + v150 + 0x11) as *mut i64) == *((v4[1] as i64 + v150 + 1) as *mut i64)) && *((v111 as i64 + v150 + 0x19) as *mut i32) == *((v4[1] as i64 + v150 + 9) as *mut i32) {
                    /* kuna: unstructured goto to label_1053c4864 */ panic!("kuna: unstructured goto to label_1053c4864");
                  }
                  break;
                }
                if *((v111 as i64 + v150 + 0x11) as *mut i64) != *((v4[1] as i64 + v150 + 1) as *mut i64) || *((v111 as i64 + v150 + 9) as *mut i64) != *((*v4 as i64 + v150 + 9) as *mut i64) {
                  break;
                }
// label_1053c4864:
                v150 += 0x20;
                v144 = &mut v144[-1][0xf] as *mut [u8; 16];
                if v144 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_1053c48c4 */ panic!("kuna: unstructured goto to label_1053c48c4");
                }
              }
              break;
            }
// label_1053c48c4:
            v127 += 1;
            if v127 == v138 {
              /* kuna: unstructured goto to label_1053c48e4 */ panic!("kuna: unstructured goto to label_1053c48e4");
            }
          }
        }
      }
// label_1053c3f38:
      v221 = v145;
      v219 = v113;
      v218 = v121;
      v217 = v261;
      v202 = v141;
      v200 = v123;
      v98 = v134;
      v198 = v149;
      v6 = v231._1_4_;
      v30 = v230._1_7_;
      v26 = v229._1_7_;
      v143 = &mut v82;
      v84 = core::ptr::null_mut__;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v82,&mut v84);
      v5 = v231;
      v155 = v230;
      v126 = v229;
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads21TrackedSubthreadMergeEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1J_E0EB1N_(&mut v83,&mut a1[0x13e],v84,&mut v82);
      v149 = v304;
      v5 = v231;
      v155 = v230;
      v126 = v229;
      if v304 != 0xffffffffffffffff as *mut [u8; 16] {
        memcpy(v90,v91,0x140);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        v169 = v149;
        v84 = v149;
        v287 = ((v267 as u64) >> 8) as [u8; 7];
        v93 = v267 as u8;
        v290 = ((v268 as u64) >> 0x38) as u8;
        v289 = ((v268 as u64) >> 8) as [u8; 6];
        v288 = v268 as u8;
        v293 = ((v269 as u64) >> 0x38) as u8;
        v292 = ((v269 as u64) >> 8) as [u8; 6];
        v291 = v269 as u8;
        v296 = ((v270 as u64) >> 0x38) as u8;
        v295 = ((v270 as u64) >> 8) as [u8; 6];
        v294 = v270 as u8;
        v297 = v271;
        v299 = ((v272 as u64) >> 0x38) as u8;
        v298 = v272 as [u8; 7];
        v301 = ((v273 as u64) >> 0x38) as u8;
        v300 = v273 as [u8; 7];
        v303 = ((v274 as u64) >> 0x38) as u8;
        v302 = v274 as [u8; 7];
        v83 = v95;
        v277 = SUB87((v262 as u64) >> 8,0);
        v276 = v262 as u8;
        v278 = v263;
        v280 = ((v264 as u64) >> 8) as [u8; 7];
        v279 = v264 as u8;
        v283 = SUB167(v265._0_16_,9);
        v282 = SUB161(v265._0_16_,8);
        v281 = SUB168(v265._0_16_,0);
        v286 = SUB167(v266._0_16_,9);
        v285 = SUB161(v266._0_16_,8);
        v284 = SUB167(v266._0_16_,1);
        v97 = SUB161(v266._0_16_,0);
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(v92,&mut v83);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        if v237 != core::ptr::null_mut__ {
          v134 = CONCAT71(v90._1_7_,v90[0]) as *mut [u8; 16];
          v121 = (v134 as i64 + v237 as i64 * 0x68) as *mut [u8; 16];
// label_1053c4000:
          loop {
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v150 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyNtBQ_15TrackedFrontierINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(&mut a1[0x146],v134);
            v5 = v231;
            v155 = v230;
            v126 = v229;
            if v150 != 0 {
              v83 = core::ptr::null_mut__;
              __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v82,&mut v83);
              v5 = v231;
              v155 = v230;
              v126 = v229;
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0ECsd3o7nXBhynO_6thread(&mut v83,v150 + 0x10,v83,&mut v82);
              v5 = v231;
              v155 = v230;
              v126 = v229;
              if *((v150 + 0x28) as *mut i64) == 0 {
                v145 = &mut v134[2];
                v127 = *(&mut v134[2][8] as *mut u64) ^ (((*(*v145 as *mut i64) * 0x517cc1b727220a95) as u64) >> 0x3b | *(*v145 as *mut i64) * 0x2f9836e4e44152a0);
                v127 = *(v134[3] as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                v127 = *(&mut v134[3][8] as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                v127 = *(*v134 as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                v127 = ((*v134)[8] as u8) as u64 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                if (*v134)[8] != 1 { // branch-flip
                  v127 = (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0) ^ 0x14;
                  v127 = *(&mut (*v134)[9] as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                  v127 = *(&mut v134[1][1] as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                  v127 = *(&mut v134[1][9] as *mut u32) as u64 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                }
                else {
                  v127 = *(&mut (*v134)[9] as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                  v127 = *(&mut v134[1][1] as *mut u64) ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                }
                v139 = &mut v134[4];
                v116 = *(&mut v134[4][8] as *mut u64);
                v144 = *(*v139 as *mut *mut [u8; 16]);
                if *(v134[6] as *mut u64) <= 1 {
                  v116 = *(v134[6] as *mut u64);
                  v144 = v139;
                }
                v127 = (v116 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                if v116 != 0 {
                  v125 = &mut v144[1][1] as *mut u64;
                  loop {
                    loop {
                      v127 = *((v125 as i64 + -0x11) as *mut u64) ^ (v127 >> 0x3b | v127 << 5);
                      v127 = *((v125 as i64 + -9) as *mut u8) as u64 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                      if *((v125 as i64 + -9) as *mut u8) != 1 {
                        break;
                      }
                      v127 = v125[-1] ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                      v127 = (*v125 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                      v3 = &mut v125[4];
                      v4 = (v125 as i64 + 0xf) as *mut [u8; 16];
                      v125 = v3;
                      if v4 == &mut v144[v116 * 2] {
                        /* kuna: unstructured goto to label_1053c41a0 */ panic!("kuna: unstructured goto to label_1053c41a0");
                      }
                    }
                    v127 = (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0) ^ 0x14;
                    v127 = v125[-1] ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                    v127 = *v125 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0);
                    v127 = (*(&mut v125[1] as *mut u32) as u64 ^ (v127 * 0x517cc1b727220a95 >> 0x3b | v127 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                    v3 = &mut v125[4];
                    v4 = (v125 as i64 + 0xf) as *mut [u8; 16];
                    v125 = v3;
                    if !(v4 != &mut v144[v116 * 2]) {
                      break;
                    }
                  }
                }
// label_1053c41a0:
                __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyNtBS_15TrackedFrontierEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1S_E0EBU_(&mut v83,&mut a1[0x146],v127,v134);
                v5 = v231;
                v155 = v230;
                v126 = v229;
                if CONCAT17(v299,v298) != -1 {
                  v144 = v304;
                  v150 = CONCAT17(v303,v302);
                  if 2 <= v297 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v287,v93),v297 << 5,8);
                    v5 = v231;
                    v155 = v230;
                    v126 = v229;
                  }
                  v103 = v231._1_4_;
                  v30 = v230._1_7_;
                  v26 = v229._1_7_;
                  if (v144 != core::ptr::null_mut__ && (v141 = v144 as i64 * 0x81 + 0x89, v141 != 0)) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v150 + v144 as i64 * -0x80 + -0x80,v141,8);
                    v5 = v231;
                    v155 = v230;
                    v126 = v229;
                  }
                }
                v103 = v231._1_4_;
                v30 = v230._1_7_;
                v26 = v229._1_7_;
                if a1[0x14d] != 0 {
                  v150 = 0;
                  v141 = *(v134[2] as *mut i64);
                  v127 = (*(&mut v134[2][8] as *mut u64) ^ (((v141 * 0x517cc1b727220a95) as u64) >> 0x3b | v141 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                  v116 = a1[0x14b];
                  v148 = a1[0x14a];
                  v117 = (v127 >> 0x39) as u8;
                  v127 &= v116;
                  v153._0_8_ = *((v148 + v127) as *mut u64);
                  v153._8_8_ = 0;
                  v126 = CONCAT17(-((v153._0_8_ >> 0x38) as u8 == v117),CONCAT16(-((v153._0_8_ >> 0x30) as u8 == v117),CONCAT15(-((v153._0_8_ >> 0x28) as u8 == v117),CONCAT14(-((v153._0_8_ >> 0x20) as u8 == v117),CONCAT13(-((v153._0_8_ >> 0x18) as u8 == v117),CONCAT12(-((v153._0_8_ >> 0x10) as u8 == v117),CONCAT11(-((v153._0_8_ >> 8) as u8 == v117),-(v153._0_8_ as u8 == v117)))))))) & 0x8080808080808080;
// label_1053c4248:
                  if v126 == 0 {
                    if NEON_umaxv(CONCAT17(-(SUB161(v154._0_16_,7) == 0xff),CONCAT16(-(SUB161(v154._0_16_,6) == 0xff),CONCAT15(-(SUB161(v154._0_16_,5) == 0xff),CONCAT14(-(SUB161(v154._0_16_,4) == 0xff),CONCAT13(-(SUB161(v154._0_16_,3) == 0xff),CONCAT12(-(SUB161(v154._0_16_,2) == 0xff),CONCAT11(-(SUB161(v154._0_16_,1) == 0xff),-(SUB161(v154._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
                      v150 += 8;
                      v127 = v127 + v150 & v116;
                      v154._0_8_ = *((v148 + v127) as *mut u64);
                      v154._8_8_ = 0;
                      v126 = CONCAT17(-((v154._0_8_ >> 0x38) as u8 == v117),CONCAT16(-((v154._0_8_ >> 0x30) as u8 == v117),CONCAT15(-((v154._0_8_ >> 0x28) as u8 == v117),CONCAT14(-((v154._0_8_ >> 0x20) as u8 == v117),CONCAT13(-((v154._0_8_ >> 0x18) as u8 == v117),CONCAT12(-((v154._0_8_ >> 0x10) as u8 == v117),CONCAT11(-((v154._0_8_ >> 8) as u8 == v117),-(v154._0_8_ as u8 == v117)))))))) & 0x8080808080808080;
                      /* kuna: unstructured goto to label_1053c4248 */ panic!("kuna: unstructured goto to label_1053c4248");
                    }
                    /* kuna: unstructured goto to label_1053c4434 */ panic!("kuna: unstructured goto to label_1053c4434");
                  }
                  v140 = (v126 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v126 >> 7 & 0xff00ff00ff00ff) << 8;
                  v140 = (v140 & 0xffff0000ffff0000) >> 0x10 | (v140 & 0xffff0000ffff) << 0x10;
                  v157 = v148 + (v127 + ((LZCOUNT(v140 >> 0x20 | v140 << 0x20) as u64) >> 3) & v116) * -0x30;
                  if *(&mut v134[2][8] as *mut u64) != *((v157 + -0x28) as *mut u64) || v141 != *((v157 + -0x30) as *mut i64) {
                    v126 = v126 - 1 & v126;
                    /* kuna: unstructured goto to label_1053c4248 */ panic!("kuna: unstructured goto to label_1053c4248");
                  }
                  v106 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEB1T_(v157,v134);
                  v5 = v231;
                  v155 = v230;
                  v126 = v229;
                  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyuEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0EBU_(&mut v83,v157 + -0x20,v106,v134);
                  v5 = v231;
                  v155 = v230;
                  v126 = v229;
                  if (v276 != 0x2 && (2 <= v297)) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v287,v93),v297 << 5,8);
                    v5 = v231;
                    v155 = v230;
                    v126 = v229;
                  }
                  v103 = v231._1_4_;
                  v30 = v230._1_7_;
                  v26 = v229._1_7_;
                  if *((v157 + -8) as *mut i64) == 0 {
                    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1E_E0EB2D_(&mut v83,&mut a1[0x14a],(*(&mut v134[2][8] as *mut u64) ^ (((*(v134[2] as *mut i64) * 0x517cc1b727220a95) as u64) >> 0x3b | *(v134[2] as *mut i64) * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,v145);
                    v113 = v278;
                    v5 = v231;
                    v155 = v230;
                    v126 = v229;
                    if (v278 != core::ptr::null_mut__ && (v150 = CONCAT71(v280,v279), v150 != 0)) {
                      v141 = CONCAT71(v283,v282);
                      if v141 != 0 {
                        v128 = &mut v278[1];
                        v144 = *v278;
                        v127 = CONCAT17(-(0 <= (v144 as i64)),CONCAT16(-(b'\0' <= (((v144 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v144 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v144 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v144 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v144 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v144 as u64) >> 8) as u8)),-(b'\0' <= (v144 as u8))))))))) & 0x8080808080808080;
                        loop {
                          while  {
                            v5 = v231;
                            v155 = v230;
                            v126 = v229;
                            v127 == 0
                          } {
                            v129 = &mut v128[1];
                            v144 = *v128;
                            v122 = &mut v122[-0x68];
                            v127 = CONCAT17(-(0 <= (v144 as i64)),CONCAT16(-(b'\0' <= (((v144 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v144 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v144 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v144 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v144 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v144 as u64) >> 8) as u8)),-(b'\0' <= (v144 as u8))))))))) & 0x8080808080808080;
                          }
                          v116 = (v127 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v127 >> 7 & 0xff00ff00ff00ff) << 8;
                          v116 = (v116 & 0xffff0000ffff0000) >> 0x10 | (v116 & 0xffff0000ffff) << 0x10;
                          v103 = ((LZCOUNT(v116 >> 0x20 | v116 << 0x20) as u64) >> 3) as i32;
                          if (0x2 as *mut [u8; 16]) <= v122[-v103 as i64 * 0xd + -1] {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122[-v103 as i64 * 0xd + -5],(v122[-v103 as i64 * 0xd + -1] as i64) << 5,8);
                            v5 = v231;
                            v155 = v230;
                            v126 = v229;
                          }
                          v103 = v231._1_4_;
                          v30 = v230._1_7_;
                          v26 = v229._1_7_;
                          v127 = v127 - 1 & v127;
                          v141 -= 1;
                          if !(v141 != 0) {
                            break;
                          }
                        }
                      }
                      v103 = v231._1_4_;
                      v30 = v230._1_7_;
                      v26 = v229._1_7_;
                      v141 = v150 * 0x69 + 0x71;
                      if v141 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v113[v150 * -0xd + -0xd],v141,8);
                        v5 = v231;
                        v155 = v230;
                        v126 = v229;
                      }
                    }
                    v103 = v231._1_4_;
                    v30 = v230._1_7_;
                    v26 = v229._1_7_;
                    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelyEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_yE0ECsd3o7nXBhynO_6thread(&mut v83,&mut a1[0x14e],(*(&mut v134[2][8] as *mut u64) ^ (((*(v134[2] as *mut i64) * 0x517cc1b727220a95) as u64) >> 0x3b | *(v134[2] as *mut i64) * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,v145);
                    v5 = v231;
                    v155 = v230;
                    v126 = v229;
                  }
                }
// label_1053c4434:
                v103 = v231._1_4_;
                v30 = v230._1_7_;
                v26 = v229._1_7_;
                v145 = *(*v145 as *mut *mut [u8; 16]);
                v155 = *(v134[3] as *mut u64);
                v283 = ((*(&mut v134[2][8] as *mut u64) as u64) >> 8) as [u8; 7];
                v282 = *(&mut v134[2][8] as *mut u64) as u8;
                v284 = ((v155 as u64) >> 8) as [u8; 7];
                v97 = v155 as u8;
                v286 = ((*(&mut v134[3][8] as *mut u64) as u64) >> 8) as [u8; 7];
                v285 = *(&mut v134[3][8] as *mut u64) as u8;
                v11._0_16_ = *v134;
                v14._0_16_ = v134[1];
                __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v93,v139);
                v5 = v231;
                v155 = v230;
                v126 = v229;
                v277 = SUB167(v99._0_16_,9);
                v276 = SUB161(v99._0_16_,8);
                v83 = SUB168(v99._0_16_,0);
                v280 = SUB167(v305._0_16_,9);
                v279 = SUB161(v305._0_16_,8);
                v278 = SUB168(v305._0_16_,0);
                __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v94,&mut v83);
                v5 = v231;
                v155 = v230;
                v126 = v229;
                v134 = &mut v134[6][8] as *mut [u8; 16];
                if v134 == v121 {
                  break;
                }
                /* kuna: unstructured goto to label_1053c4000 */ panic!("kuna: unstructured goto to label_1053c4000");
              }
            }
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v134 = &mut v134[6][8] as *mut [u8; 16];
            if !(v134 != v121) {
              break;
            }
          }
        }
        v103 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        v150 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecBO_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_ECsd3o7nXBhynO_6thread(&mut a1[0x142],&mut v95);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        if (v150 != 0 && (__RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorE6retainNCNvMNtCsd3o7nXBhynO_6thread16transcript_indexNtB1L_13Continuations6remove0EB1N_(v150,&mut v96), v5 = v231, v155 = v230, v126 = v229, *((v150 + 0x10) as *mut i64) == 0)) {
          v24._8_8_ = 0;
          v24._0_8_ = v99._8_8_;
          v99._0_16_ = v24._0_16_ << 0x40;
          __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v95,v99);
          v5 = v231;
          v155 = v230;
          v126 = v229;
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecBQ_EEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1J_E0ECsd3o7nXBhynO_6thread(&mut v83,&mut a1[0x142],v99._0_8_,&mut v95);
          v5 = v231;
          v155 = v230;
          v126 = v229;
          if (v304 != 0xffffffffffffffff as *mut [u8; 16] && (v304 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91[0],(v304 as i64) << 7,8);
            v5 = v231;
            v155 = v230;
            v126 = v229;
          }
        }
        v103 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        v150 = CONCAT44(v239,v238);
        if v150 != -1 {
          v141 = CONCAT71(v241,v240);
          if v141 != 0 {
            v125 = (v102 + 0x60) as *mut u64;
            loop {
              v103 = v231._1_4_;
              v30 = v230._1_7_;
              v26 = v229._1_7_;
              if 2 <= *v125 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v125[-4],*v125 << 5,8);
                v5 = v231;
                v155 = v230;
                v126 = v229;
              }
              v103 = v231._1_4_;
              v30 = v230._1_7_;
              v26 = v229._1_7_;
              v125 = &mut v125[0xd];
              v141 -= 1;
              if !(v141 != 0) {
                break;
              }
            }
            v150 = CONCAT44(v239,v238);
          }
          v103 = v231._1_4_;
          v30 = v230._1_7_;
          v26 = v229._1_7_;
          if v150 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v102,v150 * 0x68,8);
            v5 = v231;
            v155 = v230;
            v126 = v229;
          }
        }
        v103 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        if v237 != core::ptr::null_mut__ {
          v125 = (CONCAT71(v90._1_7_,v90[0]) + 0x60) as *mut u64;
          v123 = v237;
          loop {
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            if 2 <= *v125 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v125[-4],*v125 << 5,8);
              v5 = v231;
              v155 = v230;
              v126 = v229;
            }
            v103 = v231._1_4_;
            v30 = v230._1_7_;
            v26 = v229._1_7_;
            v125 = &mut v125[0xd];
            v123 = (v123 as i64 + -1) as *mut *mut u64;
            if !(v123 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        v6 = v231._1_4_;
        v30 = v230._1_7_;
        v26 = v229._1_7_;
        v103 = v171 as i32;
        if v149 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v90._1_7_,v90[0]),v149 as i64 * 0x68,8);
          v5 = v231;
          v155 = v230;
          v126 = v229;
        }
      }
      v6 = v231._1_4_;
      v30 = v230._1_7_;
      v26 = v229._1_7_;
      if v103 == 0 {
        memcpy(&mut v97,&mut v98,0x118);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        v149 = 0x8 as *mut [u8; 16];
        if v135 != 0xffffffffffffffff {
          v149 = v146;
        }
        v127 = 0;
        if v135 != 0xffffffffffffffff {
          v127 = v138;
        }
        v113 = (v149 as i64 + v127 * 0x68) as *mut *mut [u8; 16];
        v90._1_7_ = SUB87((v113 as u64) >> 8,0);
        v90[0] = v113 as u8;
        v123 = &mut v96;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2p_6filter6FilterINtNtNtB2t_5slice4iter4IterBU_ENCINvMs1_BW_NtBW_21TrackedSubthreadMerge26require_attached_frontiersNCNCNvMs3_BW_NtBW_21SubthreadMergeTracker3news_00E0EEE9from_iterBY_(v99,&mut v84);
        v5 = v231;
        v155 = v230;
        v126 = v229;
        v277 = SUB167(v99._0_16_,9);
        v276 = SUB161(v99._0_16_,8);
        v83 = SUB168(v99._0_16_,0);
        v278 = v305._0_8_ as *mut *mut [u8; 16];
        v280 = (v135 >> 8) as [u8; 7];
        v279 = v135 as u8;
        v283 = (v138 >> 8) as [u8; 7];
        v282 = v138 as u8;
        __RNvMs2_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_26SubthreadMergeTrackerState6insert(&mut a1[0x13e],&mut v83,v81,v92,v100);
        v5 = v231;
        v155 = v230;
        v126 = v229;
      }
// label_1053c37b8:
      v103 = v231._1_4_;
      v30 = v230._1_7_;
      v26 = v229._1_7_;
      v132 = v132 - 1 & v132;
      v115 -= 1;
      if !(v115 != 0) {
        break;
      }
    }
  }
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  if (v133 != 0 && (v147 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v161,v147,v162);
    v5 = v231;
    v155 = v230;
    v135 = v229;
  }
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  a1[0x13d] = a1[0x13d] + 1;
  v114 = ((v94._0_8_ as *mut *mut [u8; 16]) as i64 + v94._8_8_ + 1) as *mut [u8; 16];
  v118 = &mut (v94._0_8_ as *mut *mut [u8; 16])[1];
  v146 = *(v94._0_8_ as *mut *mut [u8; 16]);
  v131 = CONCAT17(-(0 <= (v146 as i64)),CONCAT16(-(b'\0' <= (((v146 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v146 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v146 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v146 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v146 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v146 as u64) >> 8) as u8)),-(b'\0' <= (v146 as u8))))))))) & 0x8080808080808080;
  v165 = SUB168(v8._0_16_,0);
  v84 = v165;
  v90._1_7_ = SUB167(v8._0_16_,9);
  v90[0] = SUB161(v8._0_16_,8);
  v239 = ((v109 as u64) >> 0x20) as u32;
  v238 = v109 as u32;
  v237 = v156;
  v109 = v176;
  v130 = v94._0_8_ as *mut [u8; 16];
  v164 = a0;
  v172 = a1;
  if v176 != 0 {
    /* kuna: unstructured goto to label_1053c4f48 */ panic!("kuna: unstructured goto to label_1053c4f48");
  }
  loop {
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    v82 = &mut v84 as *mut [u8; 16];
    v19._0_8_ = &mut v82 as u64;
    v277 = SUB87(v131 >> 8,0);
    v276 = v131 as u8;
    v280 = ((v114 as u64) >> 8) as [u8; 7];
    v279 = SUB81(v114,0);
    __RINvMsi_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_12RawIterRangeTNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyuEE9fold_implNCINvXsG_NtB8_3mapINtB2j_4IterBV_uENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvXsU_B2j_INtB2j_4KeysBV_uEB2J_4folduNCINvNtNtB2P_8adapters3map8map_foldRBV_NtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabeluNCNvMs3_BX_NtBX_21SubthreadMergeTracker21apply_message_changess1_0NCIB4r_B51_TB51_uEuNCINvXs8_NtB8_3setINtB7m_7HashSetB51_INtNtB2R_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB2N_7collect6ExtendB51_E6extendINtB4t_3MapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterBV_EB5Q_EE0NCINvNvB2J_8for_each4callB75_NCINvXs1i_B2j_INtB2j_7HashMapB51_uB7O_EIB8V_B75_E6extendIB9v_B9u_B7d_EE0E0E0E0E0E0uEBZ_(&mut v83,v109,v19);
    a0 = v84;
    v106 = v231;
    v5 = v230;
    v135 = v229;
    v155 = v94._8_8_;
    if v94._8_8_ != 0 { // branch-flip
      v171 = v94._8_8_ * 0x69 + 0x71;
      v169 = (v94._0_8_ + (v94._8_8_ * -0xd + -0xd) * 8) as *mut [u8; 16];
      v170 = 8;
    }
    else {
      v170 = 0;
    }
    v109 = CONCAT71(v90._1_7_,v90[0]);
    v133 = CONCAT44(v239,v238);
    if v176 == 0 {
      break;
    }
    v115 = *(v94._0_8_ as *mut i64);
    v110 = (v94._0_8_ + 8) as *mut i64;
    v132 = CONCAT17(-(0 <= v115),CONCAT16(-(b'\0' <= (((v115 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v115 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v115 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v115 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v115 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v115 as u64) >> 8) as u8)),-(b'\0' <= (v115 as u8))))))))) & 0x8080808080808080;
    v130 = &mut v84 as *mut [u8; 16];
    v118 = 0x68 as *mut *mut [u8; 16];
    loop {
      while  {
        v5 = v231;
        v106 = v230;
        v135 = v229;
        v132 == 0
      } {
        v142 = &mut v110[1];
        v147 = *v110;
        v111 = &mut v111[-0x68];
        v132 = CONCAT17(-(0 <= v147),CONCAT16(-(b'\0' <= (((v147 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v147 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v147 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v147 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v147 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v147 as u64) >> 8) as u8)),-(b'\0' <= (v147 as u8))))))))) & 0x8080808080808080;
      }
      v138 = (v132 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v132 >> 7 & 0xff00ff00ff00ff) << 8;
      v138 = (v138 & 0xffff0000ffff0000) >> 0x10 | (v138 & 0xffff0000ffff) << 0x10;
      v131 = v132 - 1 & v132;
      v103 = ((LZCOUNT(v138 >> 0x20 | v138 << 0x20) as u64) >> 3) as i32;
      v115 -= 1;
      v114 = v111[-v103 as i64 * 0xd + -0xd] as *mut [u8; 16];
      v7 = *(&mut v111[-v103 as i64 * 0xd + -0xc] as *mut u8);
      v107 = *((v111 as i64 + -v103 as i64 * 0x68 + -0x2f) as *mut u64);
      v151 = *((v111 as i64 + -v103 as i64 * 0x68 + -0x27) as *mut u64);
      v152 = *((v111 as i64 + -v103 as i64 * 0x68 + -0x1f) as *mut u64);
      v158 = *((v111 as i64 + -v103 as i64 * 0x68 + -0x17) as *mut u64);
      v11._0_16_ = *(&mut v111[-v103 as i64 * 0xd + -2] as *mut [u8; 16]);
      v14._0_16_ = *((v111 as i64 + -v103 as i64 * 0x68 + -0x3f) as *mut [u8; 16]);
      v295 = SUB166(v11._0_16_,10);
      v294 = SUB161(v11._0_16_,9);
      v293 = SUB161(v11._0_16_,8);
      v292 = SUB166(v11._0_16_,2);
      v291 = SUB161(v11._0_16_,1);
      v287 = ((v152 as u64) >> 8) as [u8; 7];
      v93 = v152 as u8;
      v290 = ((v158 as u64) >> 0x38) as u8;
      v289 = ((v158 as u64) >> 8) as [u8; 6];
      v288 = v158 as u8;
      v283 = SUB167(v14._0_16_,9);
      v282 = SUB161(v14._0_16_,8);
      v281 = SUB168(v14._0_16_,0);
      v284 = ((v107 as u64) >> 8) as [u8; 7];
      v97 = v107 as u8;
      v286 = ((v151 as u64) >> 8) as [u8; 7];
      v285 = v151 as u8;
      v8._0_16_ = *((v111 as i64 + -v103 as i64 * 0x68 + -0x5f) as *mut [u8; 16]);
      v142 = (v111 as i64 + -v103 as i64 * 0x68 + -0x4f) as *mut i64;
      v113 = *v142 as *mut *mut [u8; 16];
      v159 = *((v111 as i64 + -v103 as i64 * 0x68 + -0x47) as *mut u64);
      v22 = *(v142 as *mut [u8; 9]);
      v280 = ((v159 as u64) >> 8) as [u8; 7];
      v279 = v159 as u8;
      v277 = SUB167(v8._0_16_,9);
      v276 = SUB161(v8._0_16_,8);
      v83 = SUB168(v8._0_16_,0);
      if v7 == 0x2 {
        /* kuna: unstructured goto to label_1053c4bec */ panic!("kuna: unstructured goto to label_1053c4bec");
      }
      v242 = SUB161(v14._0_16_,7);
      v241 = SUB167(v14._0_16_,0);
      v244 = SUB161(v14._0_16_,0xf);
      v243 = SUB167(v14._0_16_,8);
      v246 = ((v107 as u64) >> 0x38) as u8;
      v245 = v107 as [u8; 7];
      v248 = ((v151 as u64) >> 0x38) as u8;
      v247 = v151 as [u8; 7];
      v251 = ((v152 as u64) >> 0x38) as u8;
      v250 = ((v152 as u64) >> 0x30) as u8;
      v249 = v152 as [u8; 6];
      v253 = ((v158 as u64) >> 0x30) as u8;
      v252 = v158 as [u8; 6];
      v132 = SUB168(v11._0_16_,8);
      v256 = SUB161(v11._0_16_,7);
      v255 = (CONCAT62(v292,CONCAT11(v291,v290)) >> 8) as [u8; 6];
      v254 = v290;
      v10._9_7_ = v280;
      v10._0_9_ = v22;
      v238._0_1_ = SUB161(v8._0_16_,0xf);
      v237 = SUB168(v8._0_16_,7);
      v90._1_7_ = SUB167(v8._0_16_,0);
      v240 = ((v159 as u64) >> 0x38) as u8;
      v102 = SUB168(v10._0_16_,7);
      v239 = ((v22 as [u8; 9]) >> 0x18) as u32;
      v238._1_3_ = v22 as [u8; 3];
      if v172[0x157] != 0 {
        break;
      }
      v172[0x157] = 0xffffffffffffffff;
      v107 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEB1T_(&mut v172[0x15c],&mut v84);
      v106 = v231;
      v5 = v230;
      v135 = v229;
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1S_E0EBU_(&mut v83,&mut v172[0x158],v107,&mut v84);
      v106 = v231;
      v5 = v230;
      v135 = v229;
      if v276 != 0x2 { // branch-flip
        v19[7] = v299;
        v19._0_7_ = v298;
        v19._8_7_ = v300;
        v19[0xf] = v301;
        if 2 <= v297 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v287,v93),v297 << 5,8);
          v106 = v231;
          v5 = v230;
          v135 = v229;
        }
      }
      else {
        v19[0] = 0xff;
      }
      v103 = v231._1_4_;
      v30 = v230._1_7_;
      v26 = v229._1_7_;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(v19);
      v106 = v231;
      v5 = v230;
      v135 = v229;
      v172[0x157] = v172[0x157] + 1;
      if 2 <= v257 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v247,v246),v257 << 5,8);
        v106 = v231;
        v5 = v230;
        v135 = v229;
      }
      v103 = v231._1_4_;
      v30 = v230._1_7_;
      v26 = v229._1_7_;
      if v115 == 0 {
        /* kuna: unstructured goto to label_1053c4c54 */ panic!("kuna: unstructured goto to label_1053c4c54");
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6a70);
    v5 = v231;
    v155 = v230;
    v135 = v229;
// label_1053c4f24:
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6aa0);
    v5 = v231;
    v155 = v230;
    v135 = v229;
// label_1053c4f30:
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(s_1098acc00);
    v5 = v231;
    v155 = v230;
    v135 = v229;
    v114 = a0;
// label_1053c4f3c:
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6a88);
    v5 = v231;
    v155 = v230;
    v135 = v229;
    v109 = v108;
// label_1053c4f48:
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCs4f27QHmVCtk_11comment_set9CommentIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECsd3o7nXBhynO_6thread(&mut v84,v109,&mut v102,1);
    v5 = v231;
    v155 = v230;
    v135 = v229;
  }
// label_1053c4c54:
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  if (v155 != 0 && (v171 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v169,v171,v170);
    v5 = v231;
    v155 = v230;
    v135 = v229;
  }
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  v114 = &mut a0[0xffffffffffffffff - v109];
  if v109 != 0 {
    v114 = (v109 * 0x11 + 0x19) as *mut [u8; 16];
  }
  v155 = 0;
  if v109 != 0 {
    v155 = 8;
  }
  if v133 != 0 {
    v146 = *(*a0 as *mut *mut [u8; 16]);
    v118 = (*a0 as i64 + 8) as *mut *mut [u8; 16];
    v135 = CONCAT17(-(0 <= (v146 as i64)),CONCAT16(-(b'\0' <= (((v146 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v146 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v146 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v146 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v146 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v146 as u64) >> 8) as u8)),-(b'\0' <= (v146 as u8))))))))) & 0x8080808080808080;
    loop {
      while  {
        v106 = v231;
        v5 = v230;
        v132 = v229;
        v135 == 0
      } {
        v113 = &mut v118[1];
        v149 = *v118;
        v146 = &mut v146[-8];
        v135 = CONCAT17(-(0 <= (v149 as i64)),CONCAT16(-(b'\0' <= (((v149 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v149 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v149 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v149 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v149 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v149 as u64) >> 8) as u8)),-(b'\0' <= (v149 as u8))))))))) & 0x8080808080808080;
      }
      v138 = (v135 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v135 >> 7 & 0xff00ff00ff00ff) << 8;
      v138 = (v138 & 0xffff0000ffff0000) >> 0x10 | (v138 & 0xffff0000ffff) << 0x10;
      v8._0_16_ = *((v146 as i64 + (LZCOUNT(v138 >> 0x20 | v138 << 0x20) & 0x78) * -2 + -0x10) as *mut [u8; 16]);
      v135 = v135 - 1 & v135;
      v133 -= 1;
      v277 = SUB167(v8._0_16_,9);
      v276 = SUB161(v8._0_16_,8);
      v83 = SUB168(v8._0_16_,0);
      __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker23prune_worktree_observer(v172,&mut v84);
      v106 = v231;
      v5 = v230;
      v132 = v229;
      if !(v133 != 0) {
        break;
      }
    }
  }
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  if (v109 != 0 && (v114 != core::ptr::null_mut__)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut a0[0xffffffffffffffff - v109],v114,v155);
    v5 = v231;
    v155 = v230;
    v135 = v229;
  }
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  v155 = v100._8_8_;
  v111 = (v100._0_8_ + (v100._8_8_ * -0xd + -0xd) * 8) as *mut i64;
  v110 = v111;
  if v100._8_8_ != 0 {
    v110 = (v100._8_8_ * 0x69 + 0x71) as *mut i64;
  }
  v5 = 0;
  if v100._8_8_ != 0 {
    v5 = 8;
  }
  if v178 != 0 {
    v109 = *(v100._0_8_ as *mut i64);
    v142 = (v100._0_8_ + 8) as *mut i64;
    v135 = CONCAT17(-(0 <= v109),CONCAT16(-(b'\0' <= (((v109 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v109 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v109 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v109 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v109 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v109 as u64) >> 8) as u8)),-(b'\0' <= (v109 as u8))))))))) & 0x8080808080808080;
    loop {
      while  {
        v106 = v231;
        v107 = v230;
        v132 = v229;
        v135 == 0
      } {
        v136 = &mut v142[1];
        v133 = *v142;
        v124 = &mut v124[-0x68];
        v135 = CONCAT17(-(0 <= v133),CONCAT16(-(b'\0' <= (((v133 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v133 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v133 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v133 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v133 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v133 as u64) >> 8) as u8)),-(b'\0' <= (v133 as u8))))))))) & 0x8080808080808080;
      }
      v138 = (v135 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v135 >> 7 & 0xff00ff00ff00ff) << 8;
      v138 = (v138 & 0xffff0000ffff0000) >> 0x10 | (v138 & 0xffff0000ffff) << 0x10;
      v135 = v135 - 1 & v135;
      v103 = ((LZCOUNT(v138 >> 0x20 | v138 << 0x20) as u64) >> 3) as i32;
      v109 -= 1;
      v114 = v124[-v103 as i64 * 0xd + -0xd] as *mut [u8; 16];
      v7 = *(&mut v124[-v103 as i64 * 0xd + -0xc] as *mut u8);
      v151 = *((v124 as i64 + -v103 as i64 * 0x68 + -0x2f) as *mut u64);
      v152 = *((v124 as i64 + -v103 as i64 * 0x68 + -0x27) as *mut u64);
      v158 = *((v124 as i64 + -v103 as i64 * 0x68 + -0x1f) as *mut u64);
      v159 = *((v124 as i64 + -v103 as i64 * 0x68 + -0x17) as *mut u64);
      v11._0_16_ = *(&mut v124[-v103 as i64 * 0xd + -2] as *mut [u8; 16]);
      v14._0_16_ = *((v124 as i64 + -v103 as i64 * 0x68 + -0x3f) as *mut [u8; 16]);
      v255 = SUB166(v11._0_16_,10);
      v254 = SUB161(v11._0_16_,9);
      v253 = SUB161(v11._0_16_,8);
      v252 = SUB166(v11._0_16_,2);
      v251 = SUB161(v11._0_16_,1);
      v247 = ((v158 as u64) >> 8) as [u8; 7];
      v246 = v158 as u8;
      v250 = ((v159 as u64) >> 0x38) as u8;
      v249 = ((v159 as u64) >> 8) as [u8; 6];
      v248 = v159 as u8;
      v241 = SUB167(v14._0_16_,9);
      v240 = SUB161(v14._0_16_,8);
      v102 = SUB168(v14._0_16_,0);
      v243 = ((v151 as u64) >> 8) as [u8; 7];
      v242 = v151 as u8;
      v245 = ((v152 as u64) >> 8) as [u8; 7];
      v244 = v152 as u8;
      v8._0_16_ = *((v124 as i64 + -v103 as i64 * 0x68 + -0x5f) as *mut [u8; 16]);
      v2 = (v124 as i64 + -v103 as i64 * 0x68 + -0x4f) as *mut [u8; 12];
      v156 = *(*v2 as *mut *mut *mut u64);
      v160 = *((v124 as i64 + -v103 as i64 * 0x68 + -0x47) as *mut u64);
      v25 = *v2;
      v239 = ((v160 as u64) >> 0x20) as u32;
      v238 = v160 as u32;
      v90._1_7_ = SUB167(v8._0_16_,9);
      v90[0] = SUB161(v8._0_16_,8);
      v84 = SUB168(v8._0_16_,0);
      if v7 == 0x2 {
        /* kuna: unstructured goto to label_1053c4e58 */ panic!("kuna: unstructured goto to label_1053c4e58");
      }
      v97 = SUB161(v14._0_16_,7);
      v283 = SUB167(v14._0_16_,0);
      v285 = SUB161(v14._0_16_,0xf);
      v284 = SUB167(v14._0_16_,8);
      v93 = ((v151 as u64) >> 0x38) as u8;
      v286 = v151 as [u8; 7];
      v288 = ((v152 as u64) >> 0x38) as u8;
      v287 = v152 as [u8; 7];
      v291 = ((v158 as u64) >> 0x38) as u8;
      v290 = ((v158 as u64) >> 0x30) as u8;
      v289 = v158 as [u8; 6];
      v293 = ((v159 as u64) >> 0x30) as u8;
      v292 = v159 as [u8; 6];
      v138 = SUB168(v11._0_16_,8);
      v296 = SUB161(v11._0_16_,7);
      v295 = (CONCAT62(v252,CONCAT11(v251,v250)) >> 8) as [u8; 6];
      v294 = v250;
      v9._12_4_ = v239;
      v9._0_12_ = v25;
      v279 = SUB161(v8._0_16_,0xf);
      v278 = SUB168(v8._0_16_,7);
      v277 = SUB167(v8._0_16_,0);
      v282 = ((v160 as u64) >> 0x38) as u8;
      v281 = SUB168(v9._0_16_,7);
      v280 = SUB127(v25,0);
      __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker20start_frontier_check(v172,&mut v83);
      v107 = v231;
      v106 = v230;
      v132 = v229;
      if !(v109 != 0) {
        break;
      }
    }
  }
// label_1053c4ec0:
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  if (v155 != 0 && (v110 != core::ptr::null_mut__)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v110,v5);
    v5 = v231;
    v155 = v230;
    v135 = v229;
  }
  v103 = v231._1_4_;
  v30 = v230._1_7_;
  v26 = v229._1_7_;
  v8._8_8_ = v174;
  v8._0_8_ = v173 as u64;
  *v164 = v92._0_16_;
  v164[1] = v8._0_16_;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v81);
  return;
// label_1053c3bb0:
  v150 += 8;
  v140 = v140 + v150 & v116;
  v106 = *((v137 + v140) as *mut u64);
  v126 = CONCAT17(-(((v106 as u64) >> 0x38) as u8 == v112),CONCAT16(-(((v106 as u64) >> 0x30) as u8 == v112),CONCAT15(-(((v106 as u64) >> 0x28) as u8 == v112),CONCAT14(-(((v106 as u64) >> 0x20) as u8 == v112),CONCAT13(-(((v106 as u64) >> 0x18) as u8 == v112),CONCAT12(-(((v106 as u64) >> 0x10) as u8 == v112),CONCAT11(-(((v106 as u64) >> 8) as u8 == v112),-(v106 as u8 == v112)))))))) & 0x8080808080808080;
  if v126 != 0 {
    /* kuna: unstructured goto to label_1053c3a88 */ panic!("kuna: unstructured goto to label_1053c3a88");
  }
  /* kuna: unstructured goto to label_1053c3b9c */ panic!("kuna: unstructured goto to label_1053c3b9c");
// label_1053c4bec:
  while v115 != 0 {
    while v132 == 0 {
      v142 = &mut v110[1];
      v148 = *v110;
      v111 = &mut v111[-0x68];
      v132 = CONCAT17(-(0 <= v148),CONCAT16(-(b'\0' <= (((v148 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v148 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v148 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v148 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v148 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v148 as u64) >> 8) as u8)),-(b'\0' <= (v148 as u8))))))))) & 0x8080808080808080;
    }
    v127 = (v132 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v132 >> 7 & 0xff00ff00ff00ff) << 8;
    v127 = (v127 & 0xffff0000ffff0000) >> 0x10 | (v127 & 0xffff0000ffff) << 0x10;
    v103 = ((LZCOUNT(v127 >> 0x20 | v127 << 0x20) as u64) >> 3) as i32;
    if 2 <= (v111[-v103 as i64 * 0xd + -1] as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111[-v103 as i64 * 0xd + -5],v111[-v103 as i64 * 0xd + -1] << 5,8);
      v106 = v231;
      v5 = v230;
      v135 = v229;
    }
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    v132 = v132 - 1 & v132;
    v115 -= 1;
  }
  /* kuna: unstructured goto to label_1053c4c54 */ panic!("kuna: unstructured goto to label_1053c4c54");
// label_1053c4e58:
  while v109 != 0 {
    while v135 == 0 {
      v136 = &mut v142[1];
      v150 = *v142;
      v124 = &mut v124[-0x68];
      v135 = CONCAT17(-(0 <= v150),CONCAT16(-(b'\0' <= (((v150 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v150 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v150 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v150 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v150 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v150 as u64) >> 8) as u8)),-(b'\0' <= (v150 as u8))))))))) & 0x8080808080808080;
    }
    v127 = (v135 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v135 >> 7 & 0xff00ff00ff00ff) << 8;
    v127 = (v127 & 0xffff0000ffff0000) >> 0x10 | (v127 & 0xffff0000ffff) << 0x10;
    v103 = ((LZCOUNT(v127 >> 0x20 | v127 << 0x20) as u64) >> 3) as i32;
    if 2 <= (v124[-v103 as i64 * 0xd + -1] as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124[-v103 as i64 * 0xd + -5],v124[-v103 as i64 * 0xd + -1] << 5,8);
      v107 = v231;
      v106 = v230;
      v132 = v229;
    }
    v103 = v231._1_4_;
    v30 = v230._1_7_;
    v26 = v229._1_7_;
    v135 = v135 - 1 & v135;
    v109 -= 1;
  }
  /* kuna: unstructured goto to label_1053c4ec0 */ panic!("kuna: unstructured goto to label_1053c4ec0");
}
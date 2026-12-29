// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1022ee30c; symbol: __RNvNtCs9gzNNEMJy83_12delta_runner4turn24agent_prompt_cache_event

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner4turn24agent_prompt_cache_event(mut a0: *mut u8, mut a1: *mut u64) // return-dupe x2
{
  let mut v1: *mut u8; // stack - 0x5b8 | stack - 0xdf8 | x11 | x25 | x8
  let mut v2: u8; // stack - 0xdb8 | w19 | w8
  let mut v3: u8; // w22
  let mut v4: [u8; 16]; // q0 | ram 0x107e0c453 | ram 0x107e0c454 | ram 0x107e0c455 | ram 0x107e0c456 | ram 0x107e0c457 | ram 0x107e0c458 | ram 0x107e0c459 | ram 0x107e0c45a | ram 0x107e0c45b | ram 0x107e0c45c | ram 0x107e0c45d | ram 0x107e0c45e | ram 0x107e0c45f | ram 0x107e0c460 | ram 0x107e0c461 | ram 0x107e0c462 | x1:x0
  let mut v5: [u8; 16]; // q0 | ram 0x107e0c48b | ram 0x107e0c48c | ram 0x107e0c48d | ram 0x107e0c48e | ram 0x107e0c48f | ram 0x107e0c490 | ram 0x107e0c491 | ram 0x107e0c492 | ram 0x107e0c493 | ram 0x107e0c494 | ram 0x107e0c495 | ram 0x107e0c496 | ram 0x107e0c497 | ram 0x107e0c498 | ram 0x107e0c499 | ram 0x107e0c49a
  let mut v6: [u8; 16]; // q0 | ram 0x107e0c4ad | ram 0x107e0c4ae | ram 0x107e0c4af | ram 0x107e0c4b0 | ram 0x107e0c4b1 | ram 0x107e0c4b2 | ram 0x107e0c4b3 | ram 0x107e0c4b4 | ram 0x107e0c4b5 | ram 0x107e0c4b6 | ram 0x107e0c4b7 | ram 0x107e0c4b8 | ram 0x107e0c4b9 | ram 0x107e0c4ba | ram 0x107e0c4bb | ram 0x107e0c4bc
  let mut v7: [u8; 16]; // q0 | ram 0x107e0c4d6 | ram 0x107e0c4d7 | ram 0x107e0c4d8 | ram 0x107e0c4d9 | ram 0x107e0c4da | ram 0x107e0c4db | ram 0x107e0c4dc | ram 0x107e0c4dd | ram 0x107e0c4de | ram 0x107e0c4df | ram 0x107e0c4e0 | ram 0x107e0c4e1 | ram 0x107e0c4e2 | ram 0x107e0c4e3 | ram 0x107e0c4e4 | ram 0x107e0c4e5
  let mut v8: [u8; 16]; // q0 | ram 0x107e0c504 | ram 0x107e0c505 | ram 0x107e0c506 | ram 0x107e0c507 | ram 0x107e0c508 | ram 0x107e0c509 | ram 0x107e0c50a | ram 0x107e0c50b | ram 0x107e0c50c | ram 0x107e0c50d | ram 0x107e0c50e | ram 0x107e0c50f | ram 0x107e0c510 | ram 0x107e0c511 | ram 0x107e0c512 | ram 0x107e0c513
  let mut v9: [u8; 16]; // q0 | ram 0x107e0c514 | ram 0x107e0c515 | ram 0x107e0c516 | ram 0x107e0c517 | ram 0x107e0c518 | ram 0x107e0c519 | ram 0x107e0c51a | ram 0x107e0c51b | ram 0x107e0c51c | ram 0x107e0c51d | ram 0x107e0c51e | ram 0x107e0c51f | ram 0x107e0c520 | ram 0x107e0c521 | ram 0x107e0c522 | ram 0x107e0c523
  let mut v10: [u8; 16]; // q0 | ram 0x107e0c53c | ram 0x107e0c53d | ram 0x107e0c53e | ram 0x107e0c53f | ram 0x107e0c540 | ram 0x107e0c541 | ram 0x107e0c542 | ram 0x107e0c543 | ram 0x107e0c544 | ram 0x107e0c545 | ram 0x107e0c546 | ram 0x107e0c547 | ram 0x107e0c548 | ram 0x107e0c549 | ram 0x107e0c54a | ram 0x107e0c54b
  let mut v11: [u8; 16]; // q0 | ram 0x107e0c551 | ram 0x107e0c552 | ram 0x107e0c553 | ram 0x107e0c554 | ram 0x107e0c555 | ram 0x107e0c556 | ram 0x107e0c557 | ram 0x107e0c558 | ram 0x107e0c559 | ram 0x107e0c55a | ram 0x107e0c55b | ram 0x107e0c55c | ram 0x107e0c55d | ram 0x107e0c55e | ram 0x107e0c55f | ram 0x107e0c560
  let mut v12: [u8; 16]; // q0 | ram 0x107e0c567 | ram 0x107e0c568 | ram 0x107e0c569 | ram 0x107e0c56a | ram 0x107e0c56b | ram 0x107e0c56c | ram 0x107e0c56d | ram 0x107e0c56e | ram 0x107e0c56f | ram 0x107e0c570 | ram 0x107e0c571 | ram 0x107e0c572 | ram 0x107e0c573 | ram 0x107e0c574 | ram 0x107e0c575 | ram 0x107e0c576
  let mut v13: [u8; 16]; // q0 | ram 0x107e0c5a7 | ram 0x107e0c5a8 | ram 0x107e0c5a9 | ram 0x107e0c5aa | ram 0x107e0c5ab | ram 0x107e0c5ac | ram 0x107e0c5ad | ram 0x107e0c5ae | ram 0x107e0c5af | ram 0x107e0c5b0 | ram 0x107e0c5b1 | ram 0x107e0c5b2 | ram 0x107e0c5b3 | ram 0x107e0c5b4 | ram 0x107e0c5b5 | ram 0x107e0c5b6
  let mut v14: [u8; 16]; // q0 | ram 0x107e0c5f8 | ram 0x107e0c5f9 | ram 0x107e0c5fa | ram 0x107e0c5fb | ram 0x107e0c5fc | ram 0x107e0c5fd | ram 0x107e0c5fe | ram 0x107e0c5ff | ram 0x107e0c600 | ram 0x107e0c601 | ram 0x107e0c602 | ram 0x107e0c603 | ram 0x107e0c604 | ram 0x107e0c605 | ram 0x107e0c606 | ram 0x107e0c607
  let mut v15: [u8; 16]; // q0 | ram 0x107e0c61a | ram 0x107e0c61b | ram 0x107e0c61c | ram 0x107e0c61d | ram 0x107e0c61e | ram 0x107e0c61f | ram 0x107e0c620 | ram 0x107e0c621 | ram 0x107e0c622 | ram 0x107e0c623 | ram 0x107e0c624 | ram 0x107e0c625 | ram 0x107e0c626 | ram 0x107e0c627 | ram 0x107e0c628 | ram 0x107e0c629
  let mut v16: [u8; 16]; // q2 | stack - 0x778 | stack - 0x90
  let mut v17: [u8; 16]; // q0 | stack - 0x90
  let mut v18: [u8; 16]; // q3 | stack - 0x768 | stack - 0x78 | stack - 0x80
  let mut v19: [u8; 16]; // stack - 0x98
  let mut v20: *mut u8; // stack - 0xdb0 | x25 | x8
  let mut v21: i64; // stack - 0xd40 | x8
  let mut v22: i64; // stack - 0xd28 | x8
  let mut v23: [u8; 16]; // d1 | q0 | q1 | stack - 0xa0 | stack - 0xcd8 | stack - 0xce0 | stack - 0xd00 | x8
  let mut v24: *mut u8; // stack - 0xcf0 | x8
  let mut v25: i64; // d0 | stack - 0xb0 | stack - 0xd10 | x8
  let mut v26: [u8; 16]; // d0 | q0 | q1 | stack - 0xa8 | stack - 0xb0 | stack - 0xce0 | stack - 0xd08 | stack - 0xd10 | stack - 0xd50 | x0 | x27
  let mut v27: bool; // tmpzr | w27 | w8 | zr
  let mut v28: *mut u32; // stack - 0xaa8 | stack - 0xe58 | stack - 0xeb0 | x0 | x17
  let mut v29: *mut u64; // stack - 0xb68 | stack - 0xe78 | x0 | x17 | x21
  let mut v30: *mut [u8; 16]; // stack - 0xe30 | x0 | x17
  let mut v31: *mut u8; // stack - 0xee8 | x0 | x17
  let mut v32: *mut u8; // stack - 0xdc8 | x0 | x1 | x17 | x8 | x9
  let mut v33: *mut [u8; 16]; // stack - 0xef0 | x0 | x17
  let mut v34: *mut u8; // stack - 0xf00 | x0 | x17
  let mut v35: *mut [u8; 16]; // stack - 0xdd0 | x0 | x11
  let mut v36: *mut u64; // stack - 0xf18 | x0 | x11
  let mut v37: *mut u8; // stack - 0xdb0 | stack - 0xe30 | stack - 0xf28 | x0 | x10 | x11 | x21 | x25 | x28 | x8
  let mut v38: *mut [u8; 16]; // stack - 0xf30 | x0 | x11
  let mut v39: *mut i64; // stack - 0xf58 | x0 | x11 | x22
  let mut v40: *mut [u8; 16]; // stack - 0xde0 | x0 | x11
  let mut v41: *mut [u8; 16]; // stack - 0xf38 | x0 | x11
  let mut v42: *mut [u8; 16]; // stack - 0xf48 | x0 | x10
  let mut v43: *mut u8; // stack - 0xdb8 | x0 | x10
  let mut v44: *mut u8; // x0 | x1 | x28 | x8 | x9
  let mut v45: *mut u8; // x0 | x23
  let mut v46: *mut u64; // stack - 0xf80 | x0 | x11
  let mut v47: *mut [u8; 16]; // stack - 0xf90 | x0 | x9
  let mut v48: *mut u8; // x0
  let mut v49: *mut (); // x1
  let mut v50: u64; // stack - 0x198 | x4
  let mut v51: i64; // x8
  let mut v52: u64; // x8
  let mut v53: u64; // stack - 0xae8 | stack - 0xe40 | x17 | x21 | x8
  let mut v54: u64; // x8
  let mut v55: u64; // stack - 0xa80 | stack - 0xa90 | stack - 0xe48 | x12 | x8
  let mut v56: *mut u8; // stack - 0x188 | x8
  let mut v57: i64; // stack - 0xa80 | stack - 0xa90 | stack - 0xb40 | stack - 0xb50 | stack - 0xe20 | stack - 0xe48 | stack - 0xe68 | stack - 0xfb8 | x12 | x8 | x9
  let mut v58: i64; // stack - 0xb0 | stack - 0xb40 | stack - 0xb50 | stack - 0xd50 | stack - 0xe20 | stack - 0xe38 | stack - 0xe68 | x12 | x27 | x8 | x9
  let mut v59: u64; // x9
  let mut v60: *mut (); // stack - 0xd58 | x19
  let mut v61: *mut (); // x0 | x1 | x19
  let mut v62: u64; // stack - 0x438 | x19
  let mut v63: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0x970 | stack - 0xdc0 | stack - 0xde8 | stack - 0xe48 | stack - 0xe88 | stack - 0xf10 | stack - 0xf68 | x0 | x10 | x14 | x16 | x17 | x19 | x21 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v64: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0x970 | stack - 0xdc0 | stack - 0xde8 | stack - 0xe88 | stack - 0xf10 | stack - 0xf68 | stack - 0xfa8 | x0 | x10 | x14 | x16 | x17 | x19 | x21 | x25 | x26 | x28 | x8 | x9
  let mut v65: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0x970 | stack - 0xdc0 | stack - 0xde8 | stack - 0xe88 | stack - 0xf10 | stack - 0xf68 | x0 | x10 | x14 | x16 | x17 | x19 | x21 | x25 | x26 | x28 | x8 | x9
  let mut v66: *mut i64; // stack - 0x558 | stack - 0x7f8 | stack - 0x918 | stack - 0xef8 | stack - 0xf20 | x17 | x22
  let mut v67: *mut i64; // stack - 0x918 | stack - 0xef8 | x17 | x22
  let mut v68: *mut i64; // stack - 0x558 | stack - 0x7f8 | stack - 0x918 | stack - 0xef8 | stack - 0xf20 | stack - 0xf58 | stack - 0xfe0 | x0 | x11 | x17 | x22
  let mut v69: *mut i64; // stack - 0x558 | stack - 0x7f8 | stack - 0x918 | stack - 0xef8 | stack - 0xf20 | stack - 0xf58 | stack - 0xfe0 | x0 | x11 | x17 | x22
  let mut v70: i64; // stack - 0xd08 | stack - 0xd20 | stack - 0xd68 | x19 | x20 | x22 | x23
  let mut v71: u64; // stack - 0x4f8 | stack - 0xf70 | x10 | x23
  let mut v72: u64; // stack - 0xcc0 | stack - 0xcd0 | stack - 0xe40 | x2 | x24 | x8
  let mut v73: *mut u8; // stack - 0x900 | stack - 0x910 | stack - 0x970 | stack - 0xa38 | stack - 0xb08 | stack - 0xdb0 | stack - 0xe30 | stack - 0xe48 | stack - 0xea8 | stack - 0xee0 | stack - 0xf10 | stack - 0xf78 | x0 | x10 | x17 | x19 | x21 | x25 | x26 | x27 | x28 | x8
  let mut v74: *mut u8; // stack - 0xed8 | x0 | x17 | x25
  let mut v75: *mut u8; // stack - 0xf60 | x0 | x10 | x25
  let mut v76: *mut u8; // stack - 0x1e8 | stack - 0x498 | x25 | x26
  let mut v77: *mut u8; // stack - 0xeb8 | x21 | x26 | x28 | x8 | x9
  let mut v78: *mut u8; // stack - 0x318 | stack - 0x498 | stack - 0x900 | stack - 0x910 | stack - 0xa38 | stack - 0xeb8 | stack - 0xee0 | stack - 0xf78 | stack - 0xfa0 | x10 | x17 | x21 | x25 | x26 | x28 | x8 | x9
  let mut v79: *mut u8; // stack - 0x6d8 | stack - 0x970 | stack - 0xdb0 | stack - 0xdd8 | stack - 0xe30 | stack - 0xe48 | stack - 0xf10 | x10 | x11 | x17 | x19 | x21 | x25 | x26 | x27 | x28 | x8
  let mut v80: *mut u8; // stack - 0x970 | stack - 0xb08 | stack - 0xdb0 | stack - 0xe30 | stack - 0xe48 | stack - 0xea8 | stack - 0xf10 | x0 | x10 | x17 | x19 | x21 | x25 | x26 | x27 | x28 | x8
  let mut v81: i64; // stack - 0xa8 | stack - 0xce0 | stack - 0xd00 | stack - 0xd18 | x0 | x12 | x19 | x20 | x22 | x23 | x27
  let mut v82: *mut u8; // stack - 0x318 | stack - 0x498 | stack - 0x900 | stack - 0x910 | stack - 0x970 | stack - 0xa38 | stack - 0xdb0 | stack - 0xe30 | stack - 0xe48 | stack - 0xe50 | stack - 0xeb8 | stack - 0xee0 | stack - 0xf10 | stack - 0xf78 | stack - 0xfa0 | x0 | x10 | x17 | x19 | x21 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v83: u64; // stack - 0x738 | stack - 0xf50 | x11 | x28
  let mut v84: *mut (); // stack - 0x1018 | x0 | x17
  let mut v85: i64; // stack - 0x1010 | x2 | x8
  let mut v86: u64; // stack - 0x1008 | stack - 0xe28 | x1 | x10 | x8 | x9
  let mut v87: u64; // stack - 0x1000 | x5 | x8
  let mut v88: u64; // stack - 0xff8 | x3 | x8
  let mut v89: u64; // stack - 0xff0 | x30 | x8
  let mut v90: *mut (); // stack - 0xfe8 | x0 | x10
  let mut v91: *mut i64; // stack - 0xfe0 | x12 | x22
  let mut v92: u64; // stack - 0xfd8 | x6 | x8
  let mut v93: *mut (); // stack - 0xfd0 | x0 | x11
  let mut v94: *mut (); // stack - 0xfc8 | x0 | x17
  let mut v95: *mut u8; // stack - 0xda0 | stack - 0xfc0 | x14 | x15 | x8
  let mut v96: u64; // stack - 0xfb8 | x12 | x8
  let mut v97: u64; // stack - 0xfb0 | x9
  let mut v98: u64; // stack - 0xf98 | x9
  let mut v99: u64; // stack - 0xf88 | x11
  let mut v100: *mut u64; // stack - 0xec8 | x0 | x17
  let mut v101: *mut (); // stack - 0xec0 | x0 | x17
  let mut v102: *mut u8; // stack - 0xd98 | stack - 0xda0 | stack - 0xea0 | x13 | x14 | x15 | x8
  let mut v103: *mut u8; // stack - 0xda0 | stack - 0xe98 | x13 | x14 | x8
  let mut v104: u64; // stack - 0xda8 | stack - 0xe90 | x11 | x8
  let mut v105: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0x970 | stack - 0xdc0 | stack - 0xde8 | stack - 0xe88 | stack - 0xf10 | stack - 0xf68 | x0 | x10 | x14 | x16 | x17 | x19 | x21 | x25 | x26 | x28 | x8 | x9
  let mut v106: *mut (); // stack - 0xe80 | x0 | x9
  let mut v107: *mut (); // stack - 0xe70 | x0 | x17
  let mut v108: *mut (); // stack - 0xe60 | x0 | x11
  let mut v109: *mut u32; // stack - 0xe58 | x0 | x9
  let mut v110: *mut u8; // stack - 0xe50 | x0 | x19 | x9
  let mut v111: u64; // stack - 0xe38 | x8 | x9
  let mut v112: u64; // stack - 0xe28 | x10 | x12 | x8
  let mut v113: u64; // stack - 0xe20 | x9
  let mut v114: u64; // stack - 0xe18 | x17
  let mut v115: *mut [u8; 16]; // stack - 0xe10 | x0 | x10
  let mut v116: u32; // stack - 0xe04 | w19 | w21
  let mut v117: *mut u8; // stack - 0xe00 | x0 | x9
  let mut v118: i32; // stack - 0xdf8 | w27 | w8
  let mut v119: u64; // stack - 0xdf0 | x0 | x13
  let mut v120: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0x970 | stack - 0xdc0 | stack - 0xde8 | stack - 0xe88 | stack - 0xf10 | stack - 0xf68 | x0 | x10 | x14 | x16 | x17 | x19 | x21 | x25 | x26 | x28 | x8 | x9
  let mut v121: u32; // stack - 0xde0 | w15 | w8
  let mut v122: i32; // stack - 0xdd8 | w8
  let mut v123: i32; // stack - 0xdd0 | w8
  let mut v124: u64; // stack - 0xdc8
  let mut v125: *mut u8; // stack - 0xdc0 | x10 | x21 | x8
  let mut v126: u64; // stack - 0xda8 | stack - 0xe90 | x8
  let mut v127: *mut u8; // stack - 0xda0 | x14
  let mut v128: *mut u8; // stack - 0xd98
  let mut v129: i64; // stack - 0xd90 | x1
  let mut v130: i64; // stack - 0xd88 | x0
  let mut v131: i64; // stack - 0xd80 | x9
  let mut v132: i64; // stack - 0xd78 | x8
  let mut v133: i64; // stack - 0xd70 | x0 | x19
  let mut v134: i64; // stack - 0xd68 | x20 | x8
  let mut v135: i64; // stack - 0xd60 | x8
  let mut v136: *mut (); // stack - 0xd58 | x19
  let mut v137: u64; // stack - 0xd50 | x27
  let mut v138: u8; // stack - 0xd48
  let mut v139: u8; // stack - 0xd47
  let mut v140: u64; // stack - 0xd38
  let mut v141: u64; // stack - 0xd30
  let mut v142: i64; // stack - 0xd20 | x19
  let mut v143: i64; // stack - 0xd18 | x20
  let mut v144: i64; // q0 | stack - 0xa8 | stack - 0xd08 | x19
  let mut v145: i64; // stack - 0xa0 | stack - 0xd00 | x20 | x8
  let mut v146: *mut u8; // stack - 0xb0 | stack - 0xce8 | stack - 0xe00 | x0 | x8 | x9
  let mut v147: i64; // d0 | ram 0x107e00e50 | stack - 0xa8 | stack - 0xce0 | x0
  let mut v148: u64; // q0 | ram 0x107e00e58 | stack - 0xcd8
  let mut v149: u64; // d0 | stack - 0xcc0 | stack - 0xcd0 | stack - 0xe40 | x24
  let mut v150: *mut u8; // q0 | stack - 0xcc8 | stack - 0xde8 | x0 | x21 | x9
  let mut v151: u64; // d1 | stack - 0xcc0 | stack - 0xcd0 | stack - 0xe40 | x24
  let mut v152: u64; // q1 | stack - 0xcb8
  let mut v153: u64; // stack - 0xcb0 | x8
  let mut v154: u64; // stack - 0xc90
  let mut v155: *mut [u8; 16]; // stack - 0xc88 | stack - 0xe10 | x0 | x10
  let mut v156: u64; // stack - 0xc80
  let mut v157: u64; // stack - 0xc78 | stack - 0xe18 | x17
  let mut v158: u64; // stack - 0xc70 | stack - 0xe38 | x8 | x9
  let mut v159: *mut (); // stack - 0xc68 | stack - 0xe70 | x0 | x17
  let mut v160: u64; // stack - 0xc60 | stack - 0xe38 | x8 | x9
  let mut v161: u64; // stack - 0xc30
  let mut v162: *mut u8; // stack - 0xc28 | stack - 0xe50 | x0 | x19 | x9
  let mut v163: u64; // d0 | ram 0x107e00ee0 | stack - 0xc20
  let mut v164: u64; // q0 | ram 0x107e00ee8 | stack - 0xc18
  let mut v165: u64; // d1 | ram 0x106fe7050 | stack - 0xc10
  let mut v166: u64; // q1 | ram 0x106fe7058 | stack - 0xc08
  let mut v167: u64; // stack - 0xbd0
  let mut v168: *mut u32; // stack - 0xbc8 | stack - 0xe58 | x0 | x9
  let mut v169: u64; // d0 | ram 0x107e00e90 | stack - 0xbc0
  let mut v170: u64; // q0 | ram 0x107e00e98 | stack - 0xbb8
  let mut v171: u64; // stack - 0xbb0 | stack - 0xe20 | x9
  let mut v172: *mut (); // stack - 0xba8 | stack - 0xe60 | x0 | x11
  let mut v173: u64; // stack - 0xba0 | stack - 0xe20 | x9
  let mut v174: u64; // stack - 0xb70
  let mut v175: *mut u64; // stack - 0xb68 | stack - 0xe78 | x0 | x17
  let mut v176: u64; // d0 | ram 0x107e00e70 | stack - 0xb60
  let mut v177: u64; // q0 | ram 0x107e00e78 | stack - 0xb58
  let mut v178: u64; // stack - 0xb40 | stack - 0xb50 | stack - 0xe68 | x12 | x9
  let mut v179: *mut (); // stack - 0xb48 | stack - 0xe80 | x0 | x9
  let mut v180: u64; // stack - 0xb40 | stack - 0xb50 | stack - 0xe68 | x12 | x9
  let mut v181: u64; // stack - 0xb10
  let mut v182: *mut u8; // stack - 0x970 | stack - 0xb08 | stack - 0xdb0 | stack - 0xe30 | stack - 0xe48 | stack - 0xea8 | stack - 0xf10 | x0 | x10 | x17 | x19 | x21 | x25 | x26 | x27 | x28 | x8
  let mut v183: u64; // d0 | ram 0x107dc4d40 | stack - 0xb00
  let mut v184: u64; // q0 | ram 0x107dc4d48 | stack - 0xaf8
  let mut v185: u64; // stack - 0xaf0
  let mut v186: u64; // stack - 0xae8 | stack - 0xe40 | x17 | x8
  let mut v187: u64; // stack - 0xab0
  let mut v188: *mut u32; // stack - 0xaa8 | stack - 0xeb0 | x0 | x17
  let mut v189: u64; // d0 | ram 0x107e00eb0 | stack - 0xaa0
  let mut v190: u64; // q0 | ram 0x107e00eb8 | stack - 0xa98
  let mut v191: u64; // stack - 0xa80 | stack - 0xa90 | stack - 0xe48 | x12 | x8
  let mut v192: *mut (); // stack - 0xa88 | stack - 0xec0 | x0 | x17
  let mut v193: u64; // stack - 0xa80 | stack - 0xa90 | stack - 0xe48 | x12 | x8
  let mut v194: u64; // stack - 0xa50
  let mut v195: *mut u64; // stack - 0xa48 | stack - 0xec8 | x0 | x17
  let mut v196: u64; // stack - 0xa40
  let mut v197: *mut u8; // stack - 0xa38 | stack - 0xee0 | x17 | x26
  let mut v198: u64; // stack - 0xa30 | stack - 0xfb8 | x12 | x8
  let mut v199: *mut (); // stack - 0x1018 | stack - 0xa28 | x0 | x17
  let mut v200: u64; // stack - 0xa20 | stack - 0xfb8 | x12 | x8
  let mut v201: u64; // stack - 0x9f0
  let mut v202: *mut [u8; 16]; // stack - 0x9e8 | stack - 0xe30 | x0 | x17
  let mut v203: u64; // d0 | ram 0x107e0ca30 | stack - 0x9e0
  let mut v204: u64; // q0 | ram 0x107e0ca38 | stack - 0x9d8
  let mut v205: u64; // stack - 0x9d0 | stack - 0xed0 | x17 | x8
  let mut v206: u64; // stack - 0x990
  let mut v207: *mut u8; // stack - 0x988 | stack - 0xed8 | x0 | x17
  let mut v208: u64; // d0 | ram 0x107e0ca40 | stack - 0x980
  let mut v209: u64; // q0 | ram 0x107e0ca48 | stack - 0x978
  let mut v210: *mut u8; // stack - 0x970 | stack - 0xf10 | x17 | x19 | x21 | x25 | x26 | x28 | x8
  let mut v211: u64; // stack - 0x930
  let mut v212: *mut u8; // stack - 0x928 | stack - 0xee8 | x0 | x17
  let mut v213: u64; // stack - 0x920
  let mut v214: *mut i64; // stack - 0x918 | stack - 0xef8 | x17 | x22
  let mut v215: *mut u8; // stack - 0x900 | stack - 0x910 | stack - 0xa38 | stack - 0xee0 | stack - 0xf78 | x10 | x17 | x26
  let mut v216: *mut (); // stack - 0x908 | stack - 0xfc8 | x0 | x17
  let mut v217: *mut u8; // stack - 0x900 | stack - 0x910 | stack - 0xa38 | stack - 0xee0 | stack - 0xf78 | x10 | x17 | x26
  let mut v218: u64; // stack - 0x8d0
  let mut v219: *mut u8; // stack - 0x8c8 | stack - 0xdc8 | x0 | x17
  let mut v220: u64; // stack - 0x8c0
  let mut v221: u64; // d0 | stack - 0x150 | stack - 0x8b8
  let mut v222: u64; // q0 | stack - 0x148 | stack - 0x8b0
  let mut v223: u64; // d1 | stack - 0x140 | stack - 0x8a8
  let mut v224: u64; // q1 | stack - 0x138 | stack - 0x8a0
  let mut v225: u64; // d1 | stack - 0x130 | stack - 0x898
  let mut v226: *mut u8; // q1 | stack - 0x128 | stack - 0x890
  let mut v227: u64; // d0 | stack - 0x120 | stack - 0x888
  let mut v228: u64; // q0 | stack - 0x118 | stack - 0x880
  let mut v229: u64; // stack - 0x110 | stack - 0x878 | x10
  let mut v230: u64; // stack - 0x870
  let mut v231: *mut [u8; 16]; // stack - 0x868 | stack - 0xef0 | x0 | x17
  let mut v232: u64; // stack - 0x860
  let mut v233: u64; // d1 | stack - 0x100 | stack - 0x858
  let mut v234: u64; // q1 | stack - 0x850 | stack - 0xf8
  let mut v235: u64; // d0 | stack - 0x848 | stack - 0xf0
  let mut v236: u64; // q0 | stack - 0x840 | stack - 0xe8
  let mut v237: u64; // d1 | stack - 0x838 | stack - 0xe0
  let mut v238: *mut u8; // q1 | stack - 0x830 | stack - 0xd8
  let mut v239: u64; // d0 | stack - 0x828 | stack - 0xd0
  let mut v240: u64; // q0 | stack - 0x820 | stack - 0xc8
  let mut v241: u64; // stack - 0x818 | stack - 0xc0 | x15
  let mut v242: u64; // stack - 0x810
  let mut v243: *mut u8; // stack - 0x808 | stack - 0xf00 | x0 | x17
  let mut v244: u64; // stack - 0x800
  let mut v245: *mut i64; // stack - 0x558 | stack - 0x7f8 | stack - 0xf20 | x17 | x22
  let mut v246: u64; // stack - 0x7f0 | stack - 0xf08 | x11 | x8
  let mut v247: u64; // stack - 0x7b0
  let mut v248: *mut [u8; 16]; // stack - 0x7a8 | stack - 0xdd0 | x0 | x11
  let mut v249: u64; // stack - 0x7a0
  let mut v250: [u8; 16]; // q0 | stack - 0x798 | stack - 0xb0
  let mut v251: [u8; 16]; // q1 | stack - 0x788 | stack - 0xa0
  let mut v252: u64; // stack - 0x70 | stack - 0x758 | x15
  let mut v253: u64; // stack - 0x750
  let mut v254: *mut u64; // stack - 0x748 | stack - 0xf18 | x0 | x11
  let mut v255: u64; // stack - 0x740
  let mut v256: u64; // stack - 0x738 | stack - 0xf50 | x11 | x28
  let mut v257: *mut u8; // stack - 0x730 | stack - 0xe88 | x16 | x21
  let mut v258: *mut (); // stack - 0x728 | stack - 0xfd0 | x0 | x11
  let mut v259: *mut u8; // stack - 0x720 | stack - 0xe88 | x16 | x21
  let mut v260: u64; // stack - 0x6f0
  let mut v261: *mut u8; // stack - 0x6e8 | stack - 0xf28 | x0 | x11
  let mut v262: u64; // stack - 0x6e0
  let mut v263: *mut u8; // stack - 0x6d8 | stack - 0xdd8 | x11 | x25 | x8
  let mut v264: u64; // stack - 0x6d0
  let mut v265: u64; // stack - 0x6c8 | stack - 0xda8 | stack - 0xe90 | x11 | x8
  let mut v266: u64; // stack - 0x690
  let mut v267: *mut [u8; 16]; // stack - 0x688 | stack - 0xf30 | x0 | x11
  let mut v268: u64; // stack - 0x680
  let mut v269: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0xf68 | x14 | x21 | x25
  let mut v270: u64; // stack - 0x670
  let mut v271: *mut u8; // stack - 0x668 | stack - 0xda0 | stack - 0xe98 | x13 | x14 | x8
  let mut v272: u64; // stack - 0x630
  let mut v273: *mut i64; // stack - 0x628 | stack - 0xf58 | x0 | x11 | x22
  let mut v274: u64; // stack - 0x620
  let mut v275: *mut u8; // stack - 0x618 | stack - 0x678 | stack - 0xf68 | x14 | x21 | x25
  let mut v276: u64; // stack - 0x610
  let mut v277: *mut u8; // stack - 0x608 | stack - 0xd98 | stack - 0xda0 | stack - 0xea0 | x13 | x14 | x15 | x8
  let mut v278: u64; // stack - 0x5d0
  let mut v279: *mut [u8; 16]; // stack - 0x5c8 | stack - 0xde0 | x0 | x11
  let mut v280: u64; // stack - 0x5c0
  let mut v281: *mut u8; // stack - 0x5b8 | stack - 0xdf8 | x11 | x25 | x8
  let mut v282: u64; // stack - 0x5b0
  let mut v283: *mut u8; // stack - 0x5a8 | stack - 0xda0 | stack - 0xfc0 | x14 | x15 | x8
  let mut v284: u64; // stack - 0x570
  let mut v285: *mut [u8; 16]; // stack - 0x568 | stack - 0xf38 | x0 | x11
  let mut v286: u64; // stack - 0x560
  let mut v287: *mut i64; // stack - 0x558 | stack - 0x7f8 | stack - 0xf20 | x17 | x22
  let mut v288: u64; // stack - 0x550 | stack - 0xf40 | x10 | x8
  let mut v289: u64; // stack - 0x510
  let mut v290: *mut [u8; 16]; // stack - 0x508 | stack - 0xf48 | x0 | x10
  let mut v291: u64; // stack - 0x500
  let mut v292: u64; // stack - 0x4f8 | stack - 0xf70 | x10 | x23
  let mut v293: u64; // stack - 0x4f0
  let mut v294: u64; // stack - 0x4e8 | stack - 0xfd8 | x6 | x8
  let mut v295: u64; // stack - 0x4b0
  let mut v296: *mut u8; // stack - 0x4a8 | stack - 0xdb8 | x0 | x10
  let mut v297: u64; // stack - 0x4a0
  let mut v298: *mut u8; // stack - 0x498 | x25 | x26
  let mut v299: u64; // stack - 0x490
  let mut v300: u64; // stack - 0x488 | stack - 0xe28 | x10 | x12 | x8
  let mut v301: u64; // stack - 0x450
  let mut v302: *mut u8; // stack - 0x448 | stack - 0xf60 | x0 | x10
  let mut v303: u64; // stack - 0x440
  let mut v304: u64; // stack - 0x438 | x19
  let mut v305: *mut i64; // stack - 0x430 | stack - 0xfe0 | x12 | x22
  let mut v306: *mut (); // stack - 0x428 | stack - 0xfe8 | x0 | x10
  let mut v307: *mut i64; // stack - 0x420 | stack - 0xfe0 | x12 | x22
  let mut v308: u64; // stack - 0x3f0
  let mut v309: *mut u8; // stack - 0x3e8 | x0 | x28
  let mut v310: u64; // stack - 0x3e0
  let mut v311: *mut u8; // stack - 0x3d8 | stack - 0xdc0 | x10 | x21 | x8
  let mut v312: u64; // stack - 0x3d0
  let mut v313: u64; // stack - 0x1008 | stack - 0x3c8 | stack - 0xe28 | x1 | x10 | x8 | x9
  let mut v314: u64; // stack - 0x390
  let mut v315: *mut i64; // stack - 0x388 | x0 | x22
  let mut v316: u64; // stack - 0x380
  let mut v317: *mut u8; // stack - 0x378 | stack - 0xdc0 | x10 | x21 | x8
  let mut v318: u64; // stack - 0x370
  let mut v319: i64; // stack - 0x1010 | stack - 0x368 | x2 | x8
  let mut v320: u64; // stack - 0x330
  let mut v321: *mut u8; // stack - 0x328 | x0 | x23
  let mut v322: u64; // stack - 0x320
  let mut v323: *mut u8; // stack - 0x318 | stack - 0xfa0 | x10 | x26
  let mut v324: u64; // stack - 0x310
  let mut v325: u64; // stack - 0x308 | stack - 0xff0 | x30 | x8
  let mut v326: u64; // stack - 0x2d0
  let mut v327: *mut u64; // stack - 0x2c8 | stack - 0xf80 | x0 | x11
  let mut v328: u64; // stack - 0x2c0
  let mut v329: u64; // stack - 0x2b8 | stack - 0xf88 | x11
  let mut v330: u64; // stack - 0x2b0
  let mut v331: u64; // stack - 0x2a8 | stack - 0xff8 | x3 | x8
  let mut v332: u64; // stack - 0x270
  let mut v333: *mut [u8; 16]; // stack - 0x268 | stack - 0xf90 | x0 | x9
  let mut v334: u64; // stack - 0x260
  let mut v335: u64; // stack - 0x258 | stack - 0xf98 | x9
  let mut v336: u64; // stack - 0x250
  let mut v337: u64; // stack - 0x1000 | stack - 0x248 | x5 | x8
  let mut v338: u64; // stack - 0x210
  let mut v339: *mut u8; // stack - 0x208 | stack - 0xfa8 | x0 | x10
  let mut v340: u64; // stack - 0x200
  let mut v341: u64; // stack - 0x1f8 | stack - 0xfb0 | x9
  let mut v342: u64; // stack - 0x1f0
  let mut v343: *mut u8; // stack - 0x1e8 | stack - 0x498 | x25 | x26
  let mut v344: u64; // stack - 0x1b0
  let mut v345: *mut u8; // stack - 0x1a8 | x0
  let mut v346: u64; // stack - 0x1a0
  let mut v347: u64; // stack - 0x198 | x4
  let mut v348: u64; // stack - 0x190
  let mut v349: *mut u8; // stack - 0x188 | x8
  let mut v350: [u8; 16]; // d0 | q0 | q1 | stack - 0x150
  let mut v351: [u8; 16]; // d1 | q0 | q1 | stack - 0x140 | stack - 0xcd8 | stack - 0xce0
  let mut v352: u64; // d0 | d1 | stack - 0x130 | stack - 0xcd0
  let mut v353: *mut u8; // q0 | q1 | stack - 0x128 | stack - 0xcc8
  let mut v354: u64; // d0 | d1 | stack - 0x120 | stack - 0xcc0
  let mut v355: u64; // q0 | q1 | stack - 0x118 | stack - 0xcb8
  let mut v356: u64; // stack - 0x110 | stack - 0xcb0 | x10 | x8
  let mut v357: [u8; 16]; // d1 | q1 | stack - 0x100
  let mut v358: [u8; 16]; // d0 | q0 | stack - 0xcd8 | stack - 0xce0 | stack - 0xf0
  let mut v359: u64; // d0 | d1 | stack - 0xcd0 | stack - 0xe0
  let mut v360: *mut u8; // q0 | q1 | stack - 0xcc8 | stack - 0xd8
  let mut v361: u64; // d0 | d1 | stack - 0xcc0 | stack - 0xd0
  let mut v362: u64; // q0 | q1 | stack - 0xc8 | stack - 0xcb8
  let mut v363: u64; // stack - 0xc0 | stack - 0xcb0 | x15 | x8
  let mut v364: u64; // d0 | stack - 0x90 | stack - 0xcd0
  let mut v365: *mut u8; // q0 | stack - 0x88 | stack - 0xcc8
  let mut v366: u64; // d1 | stack - 0x80 | stack - 0xcc0
  let mut v367: u64; // q1 | stack - 0x78 | stack - 0xcb8
  let mut v368: u64; // stack - 0x70 | stack - 0xcb0 | x15 | x8
  
  v70 = a1[0xe];
  if (v70 != 0 && (v66 = (v70 + 0xb8) as *mut i64, *v66 != 2)) {
    v112 = *((v70 + 0x180) as *mut u64);
    v2 = *((v70 + 0x188) as *mut u8);
    __RNvMs1_NtCs9gzNNEMJy83_12delta_runner12prompt_cacheNtB5_22PromptCacheFingerprint24compare_with_predecessor(&mut v20,v70,v66);
    v37 = v20;
    if v20 != 0xfffffffffffffffe as *mut u8 {
      /* kuna: unstructured goto to label_1022ee63c */ panic!("kuna: unstructured goto to label_1022ee63c");
    }
    v27 = 0;
    v81 = v70;
  }
  else {
    v66 = core::ptr::null_mut__;
    v20 = 0xfffffffffffffffe as *mut u8;
    v27 = 1;
    v2 = 2;
    v81 = 0;
  }
  v73 = core::ptr::null_mut__;
  v21 = 0;
  v140 = 8;
  v141 = 0;
  v22 = 0;
  v142 = 8;
  v143 = 0;
  v25 = 0;
  v144 = 8;
  v82 = 0x1 as *mut u8;
  v145 = 0;
  v122 = 0;
  if !v27 {
    v121 = 0;
    v79 = core::ptr::null_mut__;
    v123 = 1;
    v63 = core::ptr::null_mut__;
    /* kuna: unstructured goto to label_1022ee3e4 */ panic!("kuna: unstructured goto to label_1022ee3e4");
  }
  v61 = 0xffffffff as *mut ();
  v125 = 0x8000000000000000 as *mut u8;
  v121 = 0;
  v79 = core::ptr::null_mut__;
  v123 = 1;
  v124 = 1;
  v63 = core::ptr::null_mut__;
  loop {
    v116 = v61 as u32;
    v118 = v79 as i32;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v117 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u8;
    if v117 == core::ptr::null_mut__ {
      break;
    }
    v117[8] = b'd';
    *(v117 as *mut u64) = s_107e0b840._132_8_;
    v72 = a1[1];
    v37 = v73;
    if 0 <= (v72 as i64) {
      /* kuna: unstructured goto to label_1022ee4d8 */ panic!("kuna: unstructured goto to label_1022ee4d8");
    }
    v64 = core::ptr::null_mut__;
    loop {
      v116 = v61 as u32;
      v118 = v79 as i32;
      v117 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v64,v72) as *mut u8;
      v63 = v64;
      v37 = v73;
// label_1022ee4d8:
      v79 = v82;
      if v72 == 0 {
        v120 = 0x1 as *mut u8;
        /* kuna: unstructured goto to label_1022ee570 */ panic!("kuna: unstructured goto to label_1022ee570");
      }
      v61 = *a1 as *mut ();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v64 = 0x1 as *mut u8;
      v120 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v72,1) as *mut u8;
      v73 = v63;
      v82 = v37;
      if !(v120 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v120,v61,v72);
// label_1022ee570:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v115 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut [u8; 16];
    v73 = a0;
    if v115 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1022ef9e4 */ panic!("kuna: unstructured goto to label_1022ef9e4");
    }
    *v115 = dat_107397b80;
    v60 = a1[9] as *mut ();
    if v60 == core::ptr::null_mut__ {
      v114 = 0x8000000000000000;
      v68 = v66;
// label_1022ee5a8:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v82 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u8;
      v66 = v68;
      v73 = a0;
      if v82 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1022ef9f0 */ panic!("kuna: unstructured goto to label_1022ef9f0");
      }
      v82[0x10] = b's';
      v82[0x11] = b'i';
      v82[0x12] = b'o';
      v82[0x13] = b'n';
      *(v82 as *mut [u8; 16]) = s_107e0c208._567_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
      v64 = v63;
      if v28 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1022ef9fc */ panic!("kuna: unstructured goto to label_1022ef9fc");
      }
      *(&mut v28[1] as *mut u8) = 0x6c;
      *v28 = 0x65646f6d;
      v57 = a1[4];
      v58 = v57;
      if 0 <= v57 {
        v109 = v28; // branch-flip
        v110 = v82;
        v113 = v57;
        if v57 != 0 {
          v77 = a1[3] as *mut u8;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut ();
          v82 = 0x1 as *mut u8;
          if v61 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022ee740 */ panic!("kuna: unstructured goto to label_1022ee740");
          }
          v108 = v61;
          memcpy(v61,v77,v57);
        }
        else {
          v108 = 0x1 as *mut ();
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
        if v29 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1022efa08 */ panic!("kuna: unstructured goto to label_1022efa08");
        }
        *v29 = CONCAT26(dat_107e0c01e,dat_107e0c018);
        *((v29 as i64 + 6) as *mut u64) = CONCAT62(dat_107e0c020,dat_107e0c01e);
        v58 = a1[6];
        if 0 <= v58 {
          /* kuna: unstructured goto to label_1022ee74c */ panic!("kuna: unstructured goto to label_1022ee74c");
        }
      }
      v57 = v58;
      v73 = v63;
      v82 = core::ptr::null_mut__;
      v77 = a0;
      v63 = v79;
      /* kuna: unstructured goto to label_1022ee740 */ panic!("kuna: unstructured goto to label_1022ee740");
    }
    v58 = a1[10];
    if 0 <= v58 {
      /* kuna: unstructured goto to label_1022ee698 */ panic!("kuna: unstructured goto to label_1022ee698");
    }
    v53 = 0;
    v63 = v37;
// label_1022ee630:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v53,v58);
    v37 = v63;
// label_1022ee63c:
    __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecReEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1F_6copied6CopiedINtNtNtB1J_5slice4iter4IterNtNtCs9gzNNEMJy83_12delta_runner12prompt_cache20PromptCacheParameterEENvNtB3g_4turn28prompt_cache_parameter_labelEE9from_iterB3g_(&mut v21,v130,v130 + v131);
    __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtB8_6string6StringEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB22_5slice4iter4IterNtNtCs9gzNNEMJy83_12delta_runner12prompt_cache31PromptCacheToolDefinitionChangeENCNCNvNtB3c_4turn24agent_prompt_cache_events2_00EE9from_iterB3c_(&mut v22,v133,v133 + v134 * 0x20);
    v58 = v137;
    v73 = (v137 * 2) as *mut u8;
    v63 = (v137 * 0x18) as *mut u8;
    if 0x555555555555556 <= v137 {
      v72 = 0;
// label_1022ee68c:
      v115 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v72,v63) as *mut [u8; 16];
      v58 = v52;
      v79 = a0;
// label_1022ee698:
      a0 = v73;
      v68 = v66;
      if v58 == 0 {
        v111 = 0;
        v114 = 0x8000000000000003;
        v107 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_1022ee5a8 */ panic!("kuna: unstructured goto to label_1022ee5a8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = 1;
      v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,1) as *mut ();
      v111 = v58;
      if v61 != core::ptr::null_mut__ {
        v107 = v61;
        memcpy(v61,v60,v58);
        v114 = 0x8000000000000003;
        /* kuna: unstructured goto to label_1022ee5a8 */ panic!("kuna: unstructured goto to label_1022ee5a8");
      }
      /* kuna: unstructured goto to label_1022ee630 */ panic!("kuna: unstructured goto to label_1022ee630");
    }
    v60 = v136;
    if v63 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v72 = 8;
      v81 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v63,8);
      if v81 != 0 {
        /* kuna: unstructured goto to label_1022ee8d8 */ panic!("kuna: unstructured goto to label_1022ee8d8");
      }
      /* kuna: unstructured goto to label_1022ee68c */ panic!("kuna: unstructured goto to label_1022ee68c");
    }
    v58 = 0;
    v81 = 8;
// label_1022ee8d8:
    v26._8_8_ = v81;
    v26._0_8_ = v58;
    v24 = v23;
    v19._8_8_ = 0;
    v19._0_8_ = v23._8_8_;
    v23._0_16_ = v19._0_16_ << 0x40;
    v146 = core::ptr::null_mut__;
    v147 = v81;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtNtCs9gzNNEMJy83_12delta_runner12prompt_cache30PromptCacheSystemSectionChangeENCNCNvNtB1r_4turn24agent_prompt_cache_events3_00ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3r_8for_each4callNtNtCshxvaOLs88l5_5alloc6string6StringNCINvMsj_NtB4y_3vecINtB5f_3VecB4u_E14extend_trustedBN_E0E0EB1r_(v60,(v60 as i64 + v73 as i64) as *mut u8,&mut v24);
    v25 = v26._0_8_;
    v144 = v26._8_8_;
    v145 = v23._0_8_;
    if 2 <= (v37 as i64) { // branch-flip
      v104 = v126;
      if 4 <= (v37 as i64) { // branch-flip
        v103 = v127;
        if v37 != 0x4 as *mut u8 { // branch-flip
          v79 = core::ptr::null_mut__;
          v82 = core::ptr::null_mut__;
          v123 = 0;
          v102 = v128;
          v105 = 0x8 as *mut u8;
          v121 = 1;
          v122 = 1;
          v63 = 0x1 as *mut u8;
          v73 = _replacedsoft_;
          v81 = v70;
        }
        else {
          v102 = core::ptr::null_mut__;
          v79 = core::ptr::null_mut__;
          v82 = core::ptr::null_mut__;
          v123 = 0;
          v122 = 1;
          v105 = 0x7 as *mut u8;
          v121 = 1;
          v63 = 0x1 as *mut u8;
          v73 = _removedcache_schema_versionfingerprint_availablecomparison_availablepredecessor_thread_relationshipchanged_parameterstool_definition_changestool_order_changedsystem_section_changesmessage_changemessage_change_start_indexremoved_message_countadded_message_countchanged_message_countimage_presence_changedcache_breakpoint_countpredecessor_baseline_input_tokenspredecessor_baseline_kindexpected_cache_read_input_tokenscache_read_shortfall_input_tokenscache_read_input_tokenscache_creation_input_tokensmilliseconds_since_predecessor_request_startedAgent_Prompt_Cache_image_elided__the_conversation_s_image_payload_exceeded_request_size_limits__Re_read_the_source_file_if_this_image_is_still_needed__the_conversation_exceeds_its_context_window_tooioeof_;
          v81 = v70;
          v104 = v126;
        }
      }
      else {
        v27 = v37 != 0x2 as *mut u8;
        v102 = core::ptr::null_mut__;
        v103 = v127;
        if v27 {
          v103 = core::ptr::null_mut__;
          v102 = v127;
        }
        v121 = 1;
        v79 = core::ptr::null_mut__;
        v73 = _truncatedremovedcache_schema_versionfingerprint_availablecomparison_availablepredecessor_thread_relationshipchanged_parameterstool_definition_changestool_order_changedsystem_section_changesmessage_changemessage_change_start_indexremoved_message_countadded_message_countchanged_message_countimage_presence_changedcache_breakpoint_countpredecessor_baseline_input_tokenspredecessor_baseline_kindexpected_cache_read_input_tokenscache_read_shortfall_input_tokenscache_read_input_tokenscache_creation_input_tokensmilliseconds_since_predecessor_request_startedAgent_Prompt_Cache_image_elided__the_conversation_s_image_payload_exceeded_request_size_limits__Re_read_the_source_file_if_this_image_is_still_needed__the_conversation_exceeds_its_context_window_tooioeof_;
        if v27 {
          v73 = _insertedreplacedsoft_;
        }
        v105 = 0x9 as *mut u8;
        if v27 {
          v105 = 0x8 as *mut u8;
        }
// label_1022ee9f4:
        v122 = 1;
        v104 = v126;
        v63 = 0x1 as *mut u8;
        v82 = core::ptr::null_mut__;
        v123 = 0;
        v81 = v70;
      }
    }
    else {
      if v37 != 0xffffffffffffffff as *mut u8 {
        v82 = _editedtruncatedremovedcache_schema_versionfingerprint_availablecomparison_availablepredecessor_thread_relationshipchanged_parameterstool_definition_changestool_order_changedsystem_section_changesmessage_changemessage_change_start_indexremoved_message_countadded_message_countchanged_message_countimage_presence_changedcache_breakpoint_countpredecessor_baseline_input_tokenspredecessor_baseline_kindexpected_cache_read_input_tokenscache_read_shortfall_input_tokenscache_read_input_tokenscache_creation_input_tokensmilliseconds_since_predecessor_request_startedAgent_Prompt_Cache_image_elided__the_conversation_s_image_payload_exceeded_request_size_limits__Re_read_the_source_file_if_this_image_is_still_needed__the_conversation_exceeds_its_context_window_tooioeof_;
        v27 = v37 == core::ptr::null_mut__;
        v103 = v82;
        if !v27 {
          v103 = core::ptr::null_mut__;
        }
        v121 = !v27 as u32;
        v102 = v82;
        if !v27 {
          v102 = v127;
        }
        v79 = (v27 as u64) as *mut u8;
        v73 = v82;
        v95 = v127;
        if v37 != core::ptr::null_mut__ {
          v73 = _appendedcontractpresencechildrenafter_idlocationstart_mspaint_msstall_msServicesSettingsOpenCodepositionGroup_byOwned_byBookmarkmaximize_x1d_;
          v95 = v82;
        }
        v105 = 0x6 as *mut u8;
        if v37 != core::ptr::null_mut__ {
          v105 = 0x8 as *mut u8;
        }
        /* kuna: unstructured goto to label_1022ee9f4 */ panic!("kuna: unstructured goto to label_1022ee9f4");
      }
      v122 = 0;
      v121 = 0;
      v79 = core::ptr::null_mut__;
      v73 = core::ptr::null_mut__;
      v123 = 0;
      v82 = 0x1 as *mut u8;
      v63 = 0x1 as *mut u8;
      v81 = v70;
    }
// label_1022ee3e4:
    v72 = *((v81 + 0x20) as *mut u64);
    if (((v72 != v66[4] || (v49 = v66[3] as *mut (), v61 = *((v81 + 0x18) as *mut *mut ()), memcmp(v61,v49,v72) != 0)) || (v72 = *((v81 + 0x38) as *mut u64), v72 != v66[7])) || (v49 = v66[6] as *mut (), v61 = *((v81 + 0x30) as *mut *mut ()), memcmp(v61,v49,v72) != 0)) {
      v125 = 0x8000000000000000 as *mut u8;
    }
    else {
      v125 = 0x8000000000000000 as *mut u8;
      if (v2 != 2 && (v51 = a1[0xf], v51 != 0)) {
        v72 = *((v51 + 0xd8) as *mut u64);
        v86 = *((v51 + 0xd0) as *mut i64) + *((v51 + 0xc0) as *mut i64) + v72;
        if v112 <= v86 {
          v86 = v112;
        }
        v85 = 0;
        if v72 <= v86 {
          v85 = v86 - v72;
        }
        v125 = 0x8000000000000002 as *mut u8;
      }
    }
    v4._0_16_ = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant14duration_since(v81 + 0x1a0,v66[0x17],*(&mut v66[0x18] as *mut u32));
    v61 = SUB168(v4._0_16_,8);
    v119 = SUB168(v4._0_16_,0);
    v124 = 0;
  }
// label_1022ef9d8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
  v73 = a0;
// label_1022ef9e4:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
// label_1022ef9f0:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
  v64 = v63;
  v68 = v66;
  a0 = v73;
// label_1022ef9fc:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
// label_1022efa08:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
  /* kuna: unstructured goto to label_1022efa14 */ panic!("kuna: unstructured goto to label_1022efa14");
// label_1022eea0c:
  a0 = a1[7] as *mut u8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v74 = 0x1 as *mut u8;
  v101 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v55,1) as *mut ();
  v57 = v55;
  v73 = v79;
  v82 = v37;
  if v101 != core::ptr::null_mut__ {
    memcpy(v101,a0,v55);
// label_1022eea4c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v100 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u64;
    v65 = v63;
    v69 = v68;
    if v100 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1022efa68 */ panic!("kuna: unstructured goto to label_1022efa68");
    }
    *(&mut v100[1] as *mut u16) = 0x646e;
    *v100 = dat_107e0c00e;
    a0 = a1[0xc] as *mut u8;
    if a0 != core::ptr::null_mut__ { // branch-flip
      v57 = a1[0xd];
      if v57 < 0 {
        /* kuna: unstructured goto to label_1022ee894 */ panic!("kuna: unstructured goto to label_1022ee894");
      }
      if v57 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v74 = 0x1 as *mut u8;
        v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut ();
        v82 = v79;
        v96 = v57;
        if v61 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1022ee898 */ panic!("kuna: unstructured goto to label_1022ee898");
        }
        v84 = v61;
        memcpy(v61,a0,v57);
        v73 = 0x8000000000000003 as *mut u8;
      }
      else {
        v96 = 0;
        v73 = 0x8000000000000003 as *mut u8;
        v84 = 0x1 as *mut ();
      }
    }
    else {
      v73 = 0x8000000000000000 as *mut u8;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
    a0 = v73;
    if v30 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1022efa20 */ panic!("kuna: unstructured goto to label_1022efa20");
    }
    v4[0xd] = s_107e0c208[600];
    v4[0xe] = s_107e0c208[0x259];
    v4[0xf] = s_107e0c208[0x25a];
    v4[0] = s_107e0c208[0x24b];
    v4[1] = s_107e0c208[0x24c];
    v4[2] = s_107e0c208[0x24d];
    v4[3] = s_107e0c208[0x24e];
    v4[4] = s_107e0c208[0x24f];
    v4[5] = s_107e0c208[0x250];
    v4[6] = s_107e0c208[0x251];
    v4[7] = s_107e0c208[0x252];
    v4[8] = s_107e0c208[0x253];
    v4[9] = s_107e0c208[0x254];
    v4[10] = s_107e0c208[0x255];
    v4[0xb] = s_107e0c208[0x256];
    v4[0xc] = s_107e0c208[599];
    *v30 = v4._0_16_;
    *(&mut (*v30)[0xd] as *mut u64) = CONCAT53(s_107e0c208._603_5_,s_107e0c208._600_3_);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v74 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u8;
    if v74 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1022ef9f0 */ panic!("kuna: unstructured goto to label_1022ef9f0");
    }
    v74[0x10] = b'a';
    v74[0x11] = b'b';
    v74[0x12] = b'l';
    v74[0x13] = b'e';
    *(v74 as *mut [u8; 16]) = s_107e0c208._608_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1f,1) as *mut u8;
    if v31 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1022efa74 */ panic!("kuna: unstructured goto to label_1022efa74");
    }
    *(v31 as *mut u64) = s_107e0c208._628_8_;
    *(&mut v31[8] as *mut u64) = CONCAT17(s_107e0c208[0x283],s_107e0c208._636_7_);
    v5[1] = s_107e0c208[0x284];
    v5[2] = s_107e0c208[0x285];
    v5[3] = s_107e0c208[0x286];
    v5[4] = s_107e0c208[0x287];
    v5[5] = s_107e0c208[0x288];
    v5[6] = s_107e0c208[0x289];
    v5[7] = s_107e0c208[0x28a];
    v5[8] = s_107e0c208[0x28b];
    v5[9] = s_107e0c208[0x28c];
    v5[10] = s_107e0c208[0x28d];
    v5[0xb] = s_107e0c208[0x28e];
    v5[0xc] = s_107e0c208[0x28f];
    v5[0xd] = s_107e0c208[0x290];
    v5[0xe] = s_107e0c208[0x291];
    v5[0xf] = s_107e0c208[0x292];
    v5[0] = s_107e0c208[0x283];
    *(&mut v31[0xf] as *mut [u8; 16]) = v5._0_16_;
    if v124 & 1 != 0 { // branch-flip
      v67 = 0x8000000000000000 as *mut i64;
    }
    else {
      v3 = *(&mut v68[0x1c] as *mut u8);
      v68 = (v3 as u64) as *mut i64;
      v82 = 0xd as *mut u8;
      if v3 == 0 {
        v82 = 0xb as *mut u8;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v94 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v82,1) as *mut ();
      if v94 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1022efad4 */ panic!("kuna: unstructured goto to label_1022efad4");
      }
      v32 = _parent_threadobserved_cache_activityinferred_from_prompt_tokens__called__Result::unwrap____on_an__Err__value_;
      if v3 == 0 {
        v32 = _same_threadparent_threadobserved_cache_activityinferred_from_prompt_tokens__called__Result::unwrap____on_an__Err__value_;
      }
      memcpy(v94,v32,v82 as u64);
      v67 = 0x8000000000000003 as *mut i64;
      a0 = v82;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
    v68 = v67;
    v82 = a0;
    if v32 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1022efa44 */ panic!("kuna: unstructured goto to label_1022efa44");
    }
    v32[0x10] = b'r';
    v32[0x11] = b's';
    *(v32 as *mut [u8; 16]) = s_107e0c208._659_16_;
    __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecReEECs9gzNNEMJy83_12delta_runner(&mut v24,&mut v21);
    v66 = v67;
    if v24 != 0xffffffffffffffff as *mut u8 {
      v352 = v149;
      v353 = v150;
      v354 = v151;
      v355 = v152;
      v356 = v153;
      v350._8_8_ = v146 as u64;
      v350._0_8_ = v24 as u64;
      v351._8_8_ = v148;
      v351._0_8_ = v147;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut [u8; 16];
      v78 = a0;
      if v33 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1022efa50 */ panic!("kuna: unstructured goto to label_1022efa50");
      }
      v6[0xf] = s_107e0c208[0x2b4];
      v6[0] = s_107e0c208[0x2a5];
      v6[1] = s_107e0c208[0x2a6];
      v6[2] = s_107e0c208[0x2a7];
      v6[3] = s_107e0c208[0x2a8];
      v6[4] = s_107e0c208[0x2a9];
      v6[5] = s_107e0c208[0x2aa];
      v6[6] = s_107e0c208[0x2ab];
      v6[7] = s_107e0c208[0x2ac];
      v6[8] = s_107e0c208[0x2ad];
      v6[9] = s_107e0c208[0x2ae];
      v6[10] = s_107e0c208[0x2af];
      v6[0xb] = s_107e0c208[0x2b0];
      v6[0xc] = s_107e0c208[0x2b1];
      v6[0xd] = s_107e0c208[0x2b2];
      v6[0xe] = s_107e0c208[0x2b3];
      *v33 = v6._0_16_;
      *(&mut (*v33)[0xf] as *mut u64) = CONCAT71(s_107e0c208._693_7_,s_107e0c208[0x2b4]);
      __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB1Y_6string6StringEECs9gzNNEMJy83_12delta_runner(&mut v24,&mut v22);
      if v24 != 0xffffffffffffffff as *mut u8 {
        v359 = v149;
        v360 = v150;
        v361 = v151;
        v362 = v152;
        v363 = v153;
        v357._8_8_ = v146 as u64;
        v357._0_8_ = v24 as u64;
        v358._8_8_ = v148;
        v358._0_8_ = v147;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
        if v34 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1022efa44 */ panic!("kuna: unstructured goto to label_1022efa44");
        }
        v34[0x10] = b'e';
        v34[0x11] = b'd';
        *(v34 as *mut [u8; 16]) = s_107e0c208._700_16_;
        v66 = 0x8000000000000000 as *mut i64;
        if v123 == 0 {
          v66 = 0x8000000000000001 as *mut i64;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut [u8; 16];
        v68 = v66;
        if v35 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1022efa2c */ panic!("kuna: unstructured goto to label_1022efa2c");
        }
        v7[0xe] = s_107e0c208[0x2dc];
        v7[0xf] = s_107e0c208[0x2dd];
        v7[0] = s_107e0c208[0x2ce];
        v7[1] = s_107e0c208[0x2cf];
        v7[2] = s_107e0c208[0x2d0];
        v7[3] = s_107e0c208[0x2d1];
        v7[4] = s_107e0c208[0x2d2];
        v7[5] = s_107e0c208[0x2d3];
        v7[6] = s_107e0c208[0x2d4];
        v7[7] = s_107e0c208[0x2d5];
        v7[8] = s_107e0c208[0x2d6];
        v7[9] = s_107e0c208[0x2d7];
        v7[10] = s_107e0c208[0x2d8];
        v7[0xb] = s_107e0c208[0x2d9];
        v7[0xc] = s_107e0c208[0x2da];
        v7[0xd] = s_107e0c208[0x2db];
        *v35 = v7._0_16_;
        *(&mut (*v35)[0xe] as *mut u64) = CONCAT62(s_107e0c208._734_6_,s_107e0c208._732_2_);
        __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB1Y_6string6StringEECs9gzNNEMJy83_12delta_runner(&mut v24,&mut v25);
        if v24 != 0xffffffffffffffff as *mut u8 {
          v364 = v149;
          v365 = v150;
          v366 = v151;
          v367 = v152;
          v368 = v153;
          v26._8_8_ = v146 as u64;
          v26._0_8_ = v24 as u64;
          v23._8_8_ = v148;
          v23._0_8_ = v147;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
          if v36 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa08 */ panic!("kuna: unstructured goto to label_1022efa08");
          }
          *v36 = CONCAT26(s_107e0c208._746_2_,s_107e0c208._740_6_);
          *((v36 as i64 + 6) as *mut u64) = CONCAT62(s_107e0c208._748_6_,s_107e0c208._746_2_);
          if v79 as u64 & 1 != 0 { // branch-flip
            v83 = 0x8000000000000000;
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v93 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v105,1) as *mut ();
            v69 = v66;
            if v93 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v105); // return-dupe
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v69); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            memcpy(v93,v37,v105 as u64);
            v83 = 0x8000000000000003;
            v65 = v105;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a,1) as *mut u8;
          if v37 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa80 */ panic!("kuna: unstructured goto to label_1022efa80");
          }
          v75 = 0x8000000000000002 as *mut u8;
          *(v37 as *mut u64) = s_107e0c208._754_8_;
          *(&mut v37[8] as *mut u64) = CONCAT62(s_107e0c208._764_6_,s_107e0c208._762_2_);
          v8[6] = s_107e0c208[0x302];
          v8[7] = s_107e0c208[0x303];
          v8[8] = s_107e0c208[0x304];
          v8[9] = s_107e0c208[0x305];
          v8[10] = s_107e0c208[0x306];
          v8[0xb] = s_107e0c208[0x307];
          v8[0xc] = s_107e0c208[0x308];
          v8[0xd] = s_107e0c208[0x309];
          v8[0xe] = s_107e0c208[0x30a];
          v8[0xf] = s_107e0c208[0x30b];
          v8[0] = s_107e0c208[0x2fc];
          v8[1] = s_107e0c208[0x2fd];
          v8[2] = s_107e0c208[0x2fe];
          v8[3] = s_107e0c208[0x2ff];
          v8[4] = s_107e0c208[0x300];
          v8[5] = s_107e0c208[0x301];
          *(&mut v37[10] as *mut [u8; 16]) = v8._0_16_;
          v68 = 0x8000000000000000 as *mut i64;
          v79 = v75;
          if v122 == 0 {
            v79 = 0x8000000000000000 as *mut u8;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
          v64 = v65;
          if v38 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa20 */ panic!("kuna: unstructured goto to label_1022efa20");
          }
          v9[0xd] = s_107e0c208[0x319];
          v9[0xe] = s_107e0c208[0x31a];
          v9[0xf] = s_107e0c208[0x31b];
          v9[0] = s_107e0c208[0x30c];
          v9[1] = s_107e0c208[0x30d];
          v9[2] = s_107e0c208[0x30e];
          v9[3] = s_107e0c208[0x30f];
          v9[4] = s_107e0c208[0x310];
          v9[5] = s_107e0c208[0x311];
          v9[6] = s_107e0c208[0x312];
          v9[7] = s_107e0c208[0x313];
          v9[8] = s_107e0c208[0x314];
          v9[9] = s_107e0c208[0x315];
          v9[10] = s_107e0c208[0x316];
          v9[0xb] = s_107e0c208[0x317];
          v9[0xc] = s_107e0c208[0x318];
          *v38 = v9._0_16_;
          *(&mut (*v38)[0xd] as *mut u64) = CONCAT53(s_107e0c208._796_5_,s_107e0c208._793_3_);
          v65 = v75;
          if v121 == 0 {
            v65 = 0x8000000000000000 as *mut u8;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut i64;
          if v39 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa8c */ panic!("kuna: unstructured goto to label_1022efa8c");
          }
          builtin_strncpy((v39 as i64 + 0xf) as *mut u8,_ount_,4);
          *(v39 as *mut [u8; 16]) = s_107e0c208._801_16_;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
          v64 = v65;
          v68 = v39;
          if v40 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa20 */ panic!("kuna: unstructured goto to label_1022efa20");
          }
          v10[0xd] = s_107e0c208[0x341];
          v10[0xe] = s_107e0c208[0x342];
          v10[0xf] = s_107e0c208[0x343];
          v10[0] = s_107e0c208[0x334];
          v10[1] = s_107e0c208[0x335];
          v10[2] = s_107e0c208[0x336];
          v10[3] = s_107e0c208[0x337];
          v10[4] = s_107e0c208[0x338];
          v10[5] = s_107e0c208[0x339];
          v10[6] = s_107e0c208[0x33a];
          v10[7] = s_107e0c208[0x33b];
          v10[8] = s_107e0c208[0x33c];
          v10[9] = s_107e0c208[0x33d];
          v10[10] = s_107e0c208[0x33e];
          v10[0xb] = s_107e0c208[0x33f];
          v10[0xc] = s_107e0c208[0x340];
          *v40 = v10._0_16_;
          *(&mut (*v40)[0xd] as *mut u64) = CONCAT53(s_107e0c208._836_5_,s_107e0c208._833_3_);
          v1 = v75;
          if v118 == 0 {
            v1 = 0x8000000000000000 as *mut u8;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut [u8; 16];
          if v41 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa2c */ panic!("kuna: unstructured goto to label_1022efa2c");
          }
          v11[0xe] = s_107e0c208[0x357];
          v11[0xf] = s_107e0c208[0x358];
          v11[0] = s_107e0c208[0x349];
          v11[1] = s_107e0c208[0x34a];
          v11[2] = s_107e0c208[0x34b];
          v11[3] = s_107e0c208[0x34c];
          v11[4] = s_107e0c208[0x34d];
          v11[5] = s_107e0c208[0x34e];
          v11[6] = s_107e0c208[0x34f];
          v11[7] = s_107e0c208[0x350];
          v11[8] = s_107e0c208[0x351];
          v11[9] = s_107e0c208[0x352];
          v11[10] = s_107e0c208[0x353];
          v11[0xb] = s_107e0c208[0x354];
          v11[0xc] = s_107e0c208[0x355];
          v11[0xd] = s_107e0c208[0x356];
          *v41 = v11._0_16_;
          *(&mut (*v41)[0xe] as *mut u64) = CONCAT62(s_107e0c208._857_6_,s_107e0c208._855_2_);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut [u8; 16];
          if v42 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa2c */ panic!("kuna: unstructured goto to label_1022efa2c");
          }
          v12[0xe] = s_107e0c208[0x36d];
          v12[0xf] = s_107e0c208[0x36e];
          v12[0] = s_107e0c208[0x35f];
          v12[1] = s_107e0c208[0x360];
          v12[2] = s_107e0c208[0x361];
          v12[3] = s_107e0c208[0x362];
          v12[4] = s_107e0c208[0x363];
          v12[5] = s_107e0c208[0x364];
          v12[6] = s_107e0c208[0x365];
          v12[7] = s_107e0c208[0x366];
          v12[8] = s_107e0c208[0x367];
          v12[9] = s_107e0c208[0x368];
          v12[10] = s_107e0c208[0x369];
          v12[0xb] = s_107e0c208[0x36a];
          v12[0xc] = s_107e0c208[0x36b];
          v12[0xd] = s_107e0c208[0x36c];
          *v42 = v12._0_16_;
          *(&mut (*v42)[0xe] as *mut u64) = CONCAT62(s_107e0c208._879_6_,s_107e0c208._877_2_);
          if v70 != 0 { // branch-flip
            v92 = *((v70 + 0xa8) as *mut u64);
            v71 = 0x8000000000000002;
          }
          else {
            v71 = 0x8000000000000000;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21,1) as *mut u8;
          v69 = v39;
          if v43 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa5c */ panic!("kuna: unstructured goto to label_1022efa5c");
          }
          v43[0x20] = b's';
          *(v43 as *mut [u8; 16]) = s_107e0c208._885_16_;
          *(&mut v43[0x10] as *mut [u8; 16]) = s_107e0c208._901_16_;
          v82 = 0x8000000000000000 as *mut u8;
          if v2 != 2 {
            v82 = v75;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v75 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut u8;
          if v75 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa98 */ panic!("kuna: unstructured goto to label_1022efa98");
          }
          *(v75 as *mut u64) = s_107e0c208._918_8_;
          *(&mut v75[8] as *mut u64) = CONCAT71(s_107e0c208._927_7_,s_107e0c208[0x39e]);
          v13[7] = s_107e0c208[0x3a6];
          v13[8] = s_107e0c208[0x3a7];
          v13[9] = s_107e0c208[0x3a8];
          v13[10] = s_107e0c208[0x3a9];
          v13[0xb] = s_107e0c208[0x3aa];
          v13[0xc] = s_107e0c208[0x3ab];
          v13[0xd] = s_107e0c208[0x3ac];
          v13[0xe] = s_107e0c208[0x3ad];
          v13[0xf] = s_107e0c208[0x3ae];
          v13[0] = s_107e0c208[0x39f];
          v13[1] = s_107e0c208[0x3a0];
          v13[2] = s_107e0c208[0x3a1];
          v13[3] = s_107e0c208[0x3a2];
          v13[4] = s_107e0c208[0x3a3];
          v13[5] = s_107e0c208[0x3a4];
          v13[6] = s_107e0c208[0x3a5];
          *(&mut v75[9] as *mut [u8; 16]) = v13._0_16_;
          if v2 != 2 { // branch-flip
            v69 = 0x1b as *mut i64;
            if v2 & 1 == 0 {
              v69 = 0x17 as *mut i64;
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v90 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v69,1) as *mut ();
            if v90 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v69);
            }
            v44 = _inferred_from_prompt_tokens__called__Result::unwrap____on_an__Err__value_;
            if v2 & 1 == 0 {
              v44 = _observed_cache_activityinferred_from_prompt_tokens__called__Result::unwrap____on_an__Err__value_;
            }
            memcpy(v90,v44,v69 as u64);
            v62 = 0x8000000000000003;
            v91 = v69;
          }
          else {
            v62 = 0x8000000000000000;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,1) as *mut u8;
          v68 = v69;
          if v44 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efaa4 */ panic!("kuna: unstructured goto to label_1022efaa4");
          }
          *(v44 as *mut [u8; 16]) = s_107e0c208._943_16_;
          *(&mut v44[0x10] as *mut [u8; 16]) = s_107e0c208._959_16_;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v68 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21,1) as *mut i64;
          if v68 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa5c */ panic!("kuna: unstructured goto to label_1022efa5c");
          }
          *(&mut v68[4] as *mut u8) = b's';
          *(v68 as *mut [u8; 16]) = s_107e0c208._975_16_;
          *(&mut v68[2] as *mut [u8; 16]) = s_107e0c208._991_16_;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
          v64 = v120;
          if v45 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa14 */ panic!("kuna: unstructured goto to label_1022efa14");
          }
          v45[8] = b'k';
          v45[9] = b'e';
          v45[10] = b'n';
          v45[0xb] = b's';
          *(v45 as *mut u64) = s_107e0bb2d._0_8_;
          v81 = a1[0xf];
          if v81 != 0 { // branch-flip
            v89 = *((v81 + 0xc0) as *mut u64);
            v78 = 0x8000000000000002 as *mut u8;
          }
          else {
            v78 = 0x8000000000000000 as *mut u8;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
          if v46 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efab0 */ panic!("kuna: unstructured goto to label_1022efab0");
          }
          *v46 = CONCAT35(s_107e0bb3d._5_3_,s_107e0bb3d._0_5_);
          *((v46 as i64 + 5) as *mut u64) = CONCAT53(s_107e0bb3d._8_5_,s_107e0bb3d._5_3_);
          if v81 != 0 { // branch-flip
            v88 = *((v81 + 200) as *mut u64);
            v99 = 0x8000000000000002;
          }
          else {
            v99 = 0x8000000000000000;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut [u8; 16];
          if v47 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efa50 */ panic!("kuna: unstructured goto to label_1022efa50");
          }
          v14[0xf] = s_107e0c208[0x3ff];
          v14[0] = s_107e0c208[0x3f0];
          v14[1] = s_107e0c208[0x3f1];
          v14[2] = s_107e0c208[0x3f2];
          v14[3] = s_107e0c208[0x3f3];
          v14[4] = s_107e0c208[0x3f4];
          v14[5] = s_107e0c208[0x3f5];
          v14[6] = s_107e0c208[0x3f6];
          v14[7] = s_107e0c208[0x3f7];
          v14[8] = s_107e0c208[0x3f8];
          v14[9] = s_107e0c208[0x3f9];
          v14[10] = s_107e0c208[0x3fa];
          v14[0xb] = s_107e0c208[0x3fb];
          v14[0xc] = s_107e0c208[0x3fc];
          v14[0xd] = s_107e0c208[0x3fd];
          v14[0xe] = s_107e0c208[0x3fe];
          *v47 = v14._0_16_;
          *(&mut (*v47)[0xf] as *mut u64) = CONCAT71(s_107e0c208._1024_7_,s_107e0c208[0x3ff]);
          if v81 != 0 { // branch-flip
            v87 = *((v81 + 0xd8) as *mut u64);
            v98 = 0x8000000000000002;
          }
          else {
            v98 = 0x8000000000000000;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1b,1) as *mut u8;
          if v64 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efabc */ panic!("kuna: unstructured goto to label_1022efabc");
          }
          *(v64 as *mut u64) = s_107e0c208._1031_8_;
          *(&mut v64[8] as *mut u64) = CONCAT53(s_107e0c208._1042_5_,s_107e0c208._1039_3_);
          v15[5] = s_107e0c208[0x417];
          v15[6] = s_107e0c208[0x418];
          v15[7] = s_107e0c208[0x419];
          v15[8] = s_107e0c208[0x41a];
          v15[9] = s_107e0c208[0x41b];
          v15[10] = s_107e0c208[0x41c];
          v15[0xb] = s_107e0c208[0x41d];
          v15[0xc] = s_107e0c208[0x41e];
          v15[0xd] = s_107e0c208[0x41f];
          v15[0xe] = s_107e0c208[0x420];
          v15[0xf] = s_107e0c208[0x421];
          v15[0] = s_107e0c208[0x412];
          v15[1] = s_107e0c208[0x413];
          v15[2] = s_107e0c208[0x414];
          v15[3] = s_107e0c208[0x415];
          v15[4] = s_107e0c208[0x416];
          *(&mut v64[0xb] as *mut [u8; 16]) = v15._0_16_;
          if v81 != 0 { // branch-flip
            v76 = *((v81 + 0xd0) as *mut *mut u8);
            v97 = 0x8000000000000002;
          }
          else {
            v97 = 0x8000000000000000;
            v76 = v82;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e,1) as *mut u8;
          if v48 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1022efac8 */ panic!("kuna: unstructured goto to label_1022efac8");
          }
          v56 = _milliseconds_since_predecessor_request_startedAgent_Prompt_Cache_image_elided__the_conversation_s_image_payload_exceeded_request_size_limits__Re_read_the_source_file_if_this_image_is_still_needed__the_conversation_exceeds_its_context_window_tooioeof_;
          *(v48 as *mut u64) = s_107e0c208._1058_8_;
          *(&mut v48[8] as *mut u64) = s_107e0c208._1066_8_;
          *(&mut v48[0x10] as *mut u64) = s_107e0c208._1074_8_;
          *(&mut v48[0x18] as *mut u64) = CONCAT26(s_107e0c208._1088_2_,s_107e0c208._1082_6_);
          *(&mut v48[0x1e] as *mut u64) = CONCAT62(s_107e0c208._1090_6_,s_107e0c208._1088_2_);
          *(&mut v48[0x26] as *mut u64) = s_107e0c208._1096_8_;
          if v116 != 0xffffffff { // branch-flip
            v81 = SUB168(ZEXT816(v119) * ZEXT816(1000),8);
            v56 = (v119 * 1000 + v116 as u64 / 1000000) as *mut u8;
            if CARRY8(v119 * 1000,v116 as u64 / 1000000) {
              v81 += 1;
            }
            if v81 != 0 {
              v56 = 0xffffffffffffffff as *mut u8;
            }
            v50 = 0x8000000000000002;
          }
          else {
            v50 = 0x8000000000000000;
          }
          v157 = v114;
          v159 = v107;
          v192 = v101;
          v195 = v100;
          v199 = v84;
          v202 = v30;
          v207 = v74;
          v212 = v31;
          v216 = v94;
          v219 = v32;
          v231 = v33;
          v243 = v34;
          v248 = v35;
          v254 = v36;
          v258 = v93;
          v261 = v37;
          v265 = v104;
          v267 = v38;
          v271 = v103;
          v273 = v39;
          v277 = v102;
          v279 = v40;
          v283 = v95;
          v285 = v41;
          v290 = v42;
          v294 = v92;
          v296 = v43;
          v300 = v112;
          v302 = v75;
          v306 = v90;
          v309 = v44;
          v313 = v86;
          v315 = v68;
          v319 = v85;
          v321 = v45;
          v325 = v89;
          v24 = 0x9 as *mut u8;
          v146 = v117;
          v147 = dat_107e00e50;
          v148 = dat_107e00e58;
          v150 = v120;
          v154 = 0x10;
          v155 = v115;
          v156 = 0x10;
          v158 = v111;
          v160 = v111;
          v161 = 0x14;
          v162 = v110;
          v163 = dat_107e00ee0;
          v164 = dat_107e00ee8;
          v165 = dat_106fe7050;
          v166 = dat_106fe7058;
          v167 = 5;
          v168 = v109;
          v169 = dat_107e00e90;
          v170 = dat_107e00e98;
          v171 = v113;
          v172 = v108;
          v173 = v113;
          v174 = 0xe;
          v176 = dat_107e00e70;
          v177 = dat_107e00e78;
          v179 = v106;
          v181 = 0xc;
          v183 = dat_107dc4d40;
          v184 = dat_107dc4d48;
          v185 = 0;
          v187 = 7;
          v189 = dat_107e00eb0;
          v190 = dat_107e00eb8;
          v194 = 10;
          v196 = 10;
          v198 = v96;
          v200 = v96;
          v201 = 0x15;
          v203 = dat_107e0ca30;
          v204 = dat_107e0ca38;
          v206 = 0x14;
          v208 = dat_107e0ca40;
          v209 = dat_107e0ca48;
          v211 = 0x1f;
          v213 = 0x1f;
          v218 = 0x12;
          v220 = 0x12;
          v225 = v352;
          v226 = v353;
          v227 = v354;
          v228 = v355;
          v221 = v350._0_8_;
          v222 = v350._8_8_;
          v223 = v351._0_8_;
          v224 = v351._8_8_;
          v229 = v356;
          v230 = 0x17;
          v232 = 0x17;
          v237 = v359;
          v238 = v360;
          v239 = v361;
          v240 = v362;
          v233 = v357._0_8_;
          v234 = v357._8_8_;
          v235 = v358._0_8_;
          v236 = v358._8_8_;
          v241 = v363;
          v242 = 0x12;
          v244 = 0x12;
          v247 = 0x16;
          v249 = 0x16;
          v16._8_8_ = v365 as u64;
          v16._0_8_ = v364;
          v18._8_8_ = v367;
          v18._0_8_ = v366;
          v250._0_16_ = v26._0_16_;
          v251._0_16_ = v23._0_16_;
          v252 = v368;
          v253 = 0xe;
          v255 = 0xe;
          v257 = v105;
          v259 = v105;
          v260 = 0x1a;
          v262 = 0x1a;
          v264 = 0;
          v266 = 0x15;
          v268 = 0x15;
          v270 = 0;
          v272 = 0x13;
          v274 = 0x13;
          v276 = 0;
          v278 = 0x15;
          v280 = 0x15;
          v282 = 0;
          v284 = 0x16;
          v286 = 0x16;
          v289 = 0x16;
          v291 = 0x16;
          v293 = 0;
          v295 = 0x21;
          v297 = 0x21;
          v299 = 0;
          v301 = 0x19;
          v303 = 0x19;
          v305 = v91;
          v307 = v91;
          v308 = 0x20;
          v310 = 0x20;
          v311 = v125;
          v312 = 0;
          v314 = 0x21;
          v316 = 0x21;
          v317 = v125;
          v318 = 0;
          v320 = 0xc;
          v322 = 0xc;
          v324 = 0;
          v326 = 0xd;
          v327 = v46;
          v328 = 0xd;
          v329 = v99;
          v330 = 0;
          v331 = v88;
          v332 = 0x17;
          v333 = v47;
          v334 = 0x17;
          v335 = v98;
          v336 = 0;
          v337 = v87;
          v338 = 0x1b;
          v339 = v64;
          v340 = 0x1b;
          v341 = v97;
          v342 = 0;
          v344 = 0x2e;
          v345 = v48;
          v346 = 0x2e;
          v348 = 0;
          v149 = v72;
          v151 = v72;
          v175 = v29;
          v178 = v58;
          v180 = v58;
          v182 = v80;
          v186 = v53;
          v188 = v28;
          v191 = v55;
          v193 = v55;
          v197 = v73;
          v205 = (v70 != 0) as u64;
          v210 = v63;
          v214 = v67;
          v215 = a0;
          v217 = a0;
          v245 = v66;
          v246 = v138 as u64;
          v256 = v83;
          v263 = v79;
          v269 = v65;
          v275 = v65;
          v281 = v1;
          v287 = v66;
          v288 = v139 as u64;
          v292 = v71;
          v298 = v82;
          v304 = v62;
          v323 = v78;
          v343 = v76;
          v347 = v50;
          v349 = v56;
          __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_B1H_EE9from_iterAB3o_j1f_ECs9gzNNEMJy83_12delta_runner(v26,&mut v24);
          __RNvMs0_NtNtCscGBhQFTJiu4_15delta_telemetry6events9executionNtB5_20TurnTelemetryContext22insert_turn_properties(a1[2],v26);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
          v64 = v125;
          if v37 != core::ptr::null_mut__ {
            v70 = v144;
            *(v37 as *mut u64) = s_107e0c208._1104_8_;
            *(&mut v37[8] as *mut u64) = s_107e0c208._1112_8_;
            *(&mut v77[0x18] as *mut u64) = v26._0_8_;
            *(&mut v77[0x20] as *mut u64) = v26._8_8_;
            v37[0x10] = b'h';
            v37[0x11] = b'e';
            *(&mut v77[0x28] as *mut u64) = v23._0_8_;
            *(&mut v77[0x30] as *mut u64) = v23._8_8_;
            v17._8_8_ = v365 as u64;
            v17._0_8_ = v364;
            *(&mut v77[0x38] as *mut [u8; 16]) = v17._0_16_;
            v77[0] = 0x12;
            v77[1] = b'\0';
            v77[2] = b'\0';
            v77[3] = b'\0';
            v77[4] = b'\0';
            v77[5] = b'\0';
            v77[6] = b'\0';
            v77[7] = b'\0';
            *(&mut v77[8] as *mut *mut u8) = v37;
            v77[0x10] = 0x12;
            v77[0x11] = b'\0';
            v77[0x12] = b'\0';
            v77[0x13] = b'\0';
            v77[0x14] = b'\0';
            v77[0x15] = b'\0';
            v77[0x16] = b'\0';
            v77[0x17] = b'\0';
            if v145 != 0 {
              v29 = (v144 + 8) as *mut u64;
              v81 = v145;
              loop {
                if v29[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v29,v29[-1],1);
                }
                v29 = &mut v29[3];
                v81 -= 1;
                if !(v81 != 0) {
                  break;
                }
              }
            }
            if v25 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v25 * 0x18,8);
            }
            v70 = v142;
            if v143 != 0 {
              v29 = (v142 + 8) as *mut u64;
              v81 = v143;
              loop {
                if v29[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v29,v29[-1],1);
                }
                v29 = &mut v29[3];
                v81 -= 1;
                if !(v81 != 0) {
                  break;
                }
              }
            }
            if v22 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v22 * 0x18,8);
            }
            if v21 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v140,v21 << 4,8);
            }
            if v20 == 0xfffffffffffffffe as *mut u8 {
              return;
            }
            if v129 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130,v129,1);
            }
            if v134 != 0 {
              v29 = (v133 + 8) as *mut u64;
              v70 = v134;
              loop {
                if v29[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v29,v29[-1],1);
                }
                v29 = &mut v29[4];
                v70 -= 1;
                if !(v70 != 0) {
                  break;
                }
              }
            }
            if v132 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v132 << 5,8);
            }
            if v135 == 0 {
              return;
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v135 << 1,1);
            return;
          }
          /* kuna: unstructured goto to label_1022efa44 */ panic!("kuna: unstructured goto to label_1022efa44");
        }
      }
    }
    v26._0_8_ = v146 as u64;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__value_,0x2b,v26,0x10961d4d8,0x10961d5e0);
    /* kuna: unstructured goto to label_1022ef9d8 */ panic!("kuna: unstructured goto to label_1022ef9d8");
  }
  /* kuna: unstructured goto to label_1022ee898 */ panic!("kuna: unstructured goto to label_1022ee898");
  loop {
    v77 = a1[5] as *mut u8;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v106 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,1) as *mut ();
    v57 = v58;
    v73 = a0;
    v82 = 0x1 as *mut u8;
    if v106 != core::ptr::null_mut__ {
      break;
    }
// label_1022ee740:
    v79 = v63;
    a0 = v77;
    v37 = v82;
    v63 = v73;
    v29 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v37,v57) as *mut u64;
    v58 = v59;
// label_1022ee74c:
    if v58 == 0 {
      v106 = 0x1 as *mut ();
      /* kuna: unstructured goto to label_1022ee824 */ panic!("kuna: unstructured goto to label_1022ee824");
    }
  }
  memcpy(v106,v77,v58);
// label_1022ee824:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v73 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
  v64 = v63;
  if v73 != core::ptr::null_mut__ {
    v73[8] = b'm';
    v73[9] = b'b';
    v73[10] = b'e';
    v73[0xb] = b'r';
    *(v73 as *mut u64) = s_107e0bf16._21_8_;
    v53 = a1[0xb];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
    v82 = a0;
    if v28 != core::ptr::null_mut__ {
      *((v28 as i64 + 3) as *mut u32) = 0x656d6f63;
      *v28 = 0x6374756f;
      v57 = a1[8];
      v55 = v57;
      v77 = a0;
      v80 = v73;
      if 0 <= v57 {
        /* kuna: unstructured goto to label_1022ee8a4 */ panic!("kuna: unstructured goto to label_1022ee8a4");
      }
// label_1022ee894:
      v74 = core::ptr::null_mut__;
      v82 = v79;
// label_1022ee898:
      v28 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v74,v57) as *mut u32;
      v55 = v54;
      v37 = v74;
      v77 = a0;
      v80 = v73;
      v79 = v82;
// label_1022ee8a4:
      if v55 != 0 {
        /* kuna: unstructured goto to label_1022eea0c */ panic!("kuna: unstructured goto to label_1022eea0c");
      }
      v101 = 0x1 as *mut ();
      a0 = v77;
      v73 = v80;
      /* kuna: unstructured goto to label_1022eea4c */ panic!("kuna: unstructured goto to label_1022eea4c");
    }
    /* kuna: unstructured goto to label_1022efa38 */ panic!("kuna: unstructured goto to label_1022efa38");
  }
// label_1022efa14:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
// label_1022efa20:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
// label_1022efa2c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x16);
  v82 = a0;
// label_1022efa38:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
// label_1022efa44:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
  v78 = v82;
// label_1022efa50:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
  v69 = v68;
// label_1022efa5c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x21);
  v65 = v64;
  a0 = v78;
// label_1022efa68:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
  v68 = v69;
// label_1022efa74:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1f);
// label_1022efa80:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1a);
// label_1022efa8c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13);
// label_1022efa98:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19);
  v78 = a0;
// label_1022efaa4:
  v120 = v65;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
// label_1022efab0:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
// label_1022efabc:
  v82 = v78;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b);
// label_1022efac8:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2e);
  v63 = v120;
// label_1022efad4:
  v105 = v63;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v82);
  v69 = v68;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v105);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v69);
}
// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x00000001000223d4; symbol: delta::main

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta4main() -> u64
{
  let mut v1: *mut i64; // x8
  let mut v2: i32; // w8 | w9
  let mut v3: [u8; 16]; // q0 | stack - 0x510 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620
  let mut v4: [u8; 16]; // q1 | stack - 0x510 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620
  let mut v5: [u8; 16]; // q1 | stack - 0x510 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620 | stack - 0x630 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x500 | stack - 0x5f5 | stack - 0x5f6 | stack - 0x5f8 | stack - 0x5ff | stack - 0x600
  let mut v7: [u8; 16]; // d1 | q0 | stack - 0x4f8 | stack - 0x4ff | stack - 0x500 | stack - 0x5ff | stack - 0x600 | stack - 0x698
  let mut v8: [u8; 16]; // q0 | q1 | stack - 0x4ef | stack - 0x4f0 | stack - 0x4f8 | stack - 0x620 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x718 | stack - 0x738 | stack - 0xe0 | x19 | x20 | x25 | x8 | x9
  let mut v9: [u8; 16]; // d1 | q1 | stack - 0x4e5 | stack - 0x4e6 | stack - 0x4e8 | stack - 0x4ef | stack - 0x4f0 | stack - 0x688
  let mut v10: [u8; 16]; // q1 | stack - 0x190 | stack - 0x1df | stack - 0x1e0
  let mut v11: [u8; 16]; // q0 | stack - 0x180 | stack - 0x1d5 | stack - 0x1d6 | stack - 0x1d7 | stack - 0x1d8
  let mut v12: [u8; 16]; // d0 | q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x50f
  let mut v13: [u8; 16]; // q0 | stack - 0x4d8 | stack - 0x520 | stack - 0x5f8 | stack - 0x628 | stack - 0x630 | stack - 0x6c8 | stack - 0x6cd | stack - 0x6ce | stack - 0x6cf | stack - 0x6d0 | stack - 0x724 | stack - 0x748 | stack - 0xe0 | stack - 0xee | stack - 0xef | stack - 0xf0 | w19 | w24 | w26 | w28 | w8 | x10 | x20 | x8 | x9
  let mut v14: [u8; 16]; // q0 | stack - 0x150 | stack - 0x618 | stack - 0x97 | stack - 0x98 | stack - 0x9f | stack - 0xa0 | x8
  let mut v15: [u8; 16]; // stack - 0x518
  let mut v16: u8; // stack - 0x730 | w8
  let mut v17: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x630 | stack - 0x6f8 | stack - 0xb0 | x0 | x19 | x25
  let mut v18: bool; // tmp
  let mut v19: [u8; 8]; // stack - 0x630 | x28
  let mut v20: [u8; 8]; // stack - 0x630 | stack - 0x708 | x1 | x8
  let mut v21: u64; // stack - 0x518 | x24
  let mut v22: u64; // stack - 0x190 | x19 | x20
  let mut v23: i64; // stack - 0x6d8 | stack - 0x748 | stack - 0xe0 | x8 | x9
  let mut v24: *mut *mut *mut *mut *mut *mut *mut i64; // tmp
  let mut v25: [u8; 16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x158 | stack - 0x520 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620 | stack - 0x628 | stack - 0x630 | stack - 0xc8 | stack - 0xe8 | stack - 0xf0 | x0 | x1 | x20 | x22 | x23 | x24 | x8 | x9
  let mut v26: [u8; 8]; // q0 | q1 | stack - 0x520 | stack - 0x630 | stack - 0x708 | x0 | x1 | x20 | x28 | x8
  let mut v27: u64; // d0 | stack - 0x560 | stack - 0x61f | x8 | x9
  let mut v28: *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | w8 | x1
  let mut v29: *mut u8; // d0 | stack - 0x210 | stack - 0x520 | x0 | x19 | x28 | x8 | x9
  let mut v30: i64; // d0 | stack - 0x1a0 | x1
  let mut v31: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x630 | stack - 0x700 | x19 | x8 | x9
  let mut v32: *mut *mut *mut *mut *mut *mut i64; // stack - 0x160 | x1 | x8
  let mut v33: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x620 | stack - 0x630 | stack - 0xb0 | x19 | x22 | x8
  let mut v34: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xd0 | x1 | x25 | x8
  let mut v35: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | q1 | stack - 0x508 | stack - 0x618
  let mut v36: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1c0 | x1
  let mut v37: [u8; 24]; // stack - 0x130
  let mut v38: *mut *mut *mut *mut *mut i64; // stack - 0x738 | stack - 0xc8 | x8
  let mut v39: u8; // stack - 0x200 | stack - 0x510 | stack - 0x610 | stack - 0x620 | w8
  let mut v40: u64; // stack - 0xee | stack - 0xef | stack - 0xf0 | w8
  let mut v41: *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x625 | stack - 0x626 | stack - 0x627 | stack - 0x628 | stack - 0x630 | stack - 0x6f8 | stack - 0x710 | stack - 0x720 | stack - 0x724 | stack - 0x730 | stack - 0x740 | stack - 0x748 | stack - 0x74c | stack - 0xa8 | w19 | w21 | w24 | w25 | w26 | w27 | w28 | w8 | x19 | x22 | x23 | x25 | x26 | x8 | x9
  let mut v42: u8; // stack - 0x4f0 | stack - 0x98
  let mut v43: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x158 | x0 | x25 | x8
  let mut v44: [u8; 16]; // stack - 0x6d8 | stack - 0x6e0 | stack - 0x720 | stack - 0x748 | stack - 0xe0 | x20 | x8 | x9
  let mut v45: bool; // tmpzr | zr
  let mut v46: u32; // w0
  let mut v47: u64; // stack - 0x520 | stack - 0x630 | stack - 0x718 | x0 | x19 | x2 | x25 | x26
  let mut v48: *mut u64; // stack - 0x610 | stack - 0xc0 | x0 | x19 | x26 | x8
  let mut v49: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x108 | stack - 0x1b8 | stack - 0x608 | stack - 0x628 | stack - 0x6f0 | stack - 0x6f8 | stack - 0x700 | stack - 0x708 | stack - 0x730 | stack - 0xa8 | stack - 0xb0 | stack - 0xe8 | x0 | x1 | x11 | x19 | x20 | x22 | x25 | x8 | x9
  let mut v50: [u8; 8]; // stack - 0x630 | x0
  let mut v51: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x210 | stack - 0x708 | stack - 0x710 | stack - 0xb0 | x0 | x19 | x22 | x24 | x25 | x8
  let mut v52: *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x160 | stack - 0x210 | x0 | x1
  let mut v53: i64; // stack - 0x520 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x738 | stack - 0xe0 | x0 | x1 | x20 | x24 | x26 | x8 | x9
  let mut v54: *mut u8; // x1
  let mut v55: u8; // stack - 0x628 | stack - 0x6d0 | stack - 0x724 | w19 | w2 | w8
  let mut v56: u64; // stack - 0x198 | x19 | x2 | x24 | x25 | x26
  let mut v57: u8; // stack - 0x628 | stack - 0x730 | w8
  let mut v58: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b8 | stack - 0x6c0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x740 | stack - 0xe8 | x10 | x25 | x8 | x9
  let mut v59: i64; // stack - 0x150 | stack - 0x1b0 | stack - 0x520 | stack - 0x6e0 | stack - 0x6e8 | stack - 0xe0 | x1 | x20 | x23 | x8 | x9
  let mut v60: *mut *mut *mut *mut *mut i64; // x8
  let mut v61: u64; // x8 | x9
  let mut v62: u8; // stack - 0x610 | w19
  let mut v63: u64; // stack - 0x100 | stack - 0x520 | stack - 0x630 | stack - 0x6c8 | x0 | x19 | x20 | x25 | x8 | x9
  let mut v64: u8; // stack - 0x628 | w21
  let mut v65: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x708 | stack - 0xd0 | x1 | x21 | x24
  let mut v66: *mut *mut *mut *mut *mut *mut i64; // stack - 0x700 | x22
  let mut v67: *mut u8; // stack - 0x6e8 | x23
  let mut v68: u8; // stack - 0x628 | stack - 0x6cd | w24
  let mut v69: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x6d8 | stack - 0x6f8 | stack - 0x708 | stack - 0x740 | stack - 0xe8 | x0 | x20 | x24 | x25 | x26 | x9
  let mut v70: u8; // stack - 0x628 | stack - 0x74c | w25
  let mut v71: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x108 | stack - 0x608 | stack - 0x620 | stack - 0x628 | stack - 0x6f8 | stack - 0x700 | stack - 0x718 | stack - 0x730 | stack - 0xa8 | stack - 0xd0 | stack - 0xe8 | x0 | x1 | x19 | x20 | x24 | x25 | x28 | x8 | x9
  let mut v72: u8; // stack - 0x628 | stack - 0x6ce | w26
  let mut v73: u8; // stack - 0x628 | stack - 0x63f | w27
  let mut v74: u8; // stack - 0x628 | stack - 0x6cf | w28
  let mut v75: u8; // stack - 0x625 | stack - 0x74c
  let mut v76: u8; // stack - 0x626 | stack - 0x748
  let mut v77: u64; // stack - 0x600 | stack - 0x627 | stack - 0x740 | x8
  let mut v78: *mut *mut *mut *mut *mut i64; // stack - 0x618 | stack - 0x738 | x9
  let mut v79: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x6f0 | stack - 0x730 | stack - 0xe8 | x0 | x10 | x11 | x25 | x8 | x9
  let mut v80: u8; // stack - 0x628 | stack - 0x724 | w19
  let mut v81: u64; // stack - 0x6d8 | stack - 0x720 | x8
  let mut v82: u64; // stack - 0x6f0 | stack - 0x718 | x25 | x9
  let mut v83: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x6e0 | stack - 0x710 | x10 | x25 | x8
  let mut v84: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x708 | x24 | x25 | x8
  let mut v85: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x628 | stack - 0x6f8
  let mut v86: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x5f0 | stack - 0x6c0 | x25 | x9
  let mut v87: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x5e8 | stack - 0x6b8
  let mut v88: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x5e0 | stack - 0x6b0
  let mut v89: i64; // d1 | q0 | stack - 0x5d8 | stack - 0x6a8 | w8 | x8
  let mut v90: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x5d0 | stack - 0x6a0
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x4e0 | stack - 0x5a8 | stack - 0x5e0 | stack - 0x678
  let mut v92: i64; // d0 | q0 | stack - 0x4d8 | stack - 0x5a0 | stack - 0x5d8 | stack - 0x670
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | stack - 0x4d0 | stack - 0x598 | stack - 0x5d0 | stack - 0x668
  let mut v94: i64; // d0 | q1 | stack - 0x4c8 | stack - 0x590 | stack - 0x5c8 | stack - 0x660
  let mut v95: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x4c0 | stack - 0x588 | stack - 0x5c0 | stack - 0x658
  let mut v96: i64; // d1 | q0 | stack - 0x4b8 | stack - 0x580 | stack - 0x5b8 | stack - 0x650
  let mut v97: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x4b0 | stack - 0x578 | stack - 0x5b0 | stack - 0x648 | x8
  let mut v98: u8; // stack - 0x628 | stack - 0x640 | w21
  let mut v99: u8; // stack - 0x628 | stack - 0x63f | w27
  let mut v100: [u8; 6]; // stack - 0x63e
  let mut v101: u8; // stack - 0x510 | stack - 0x620 | stack - 0xa0 | w8
  let mut v102: [u8; 7]; // stack - 0x50f | stack - 0x61f
  let mut v103: u8; // stack - 0x510 | stack - 0x618 | stack - 0xa0
  let mut v104: [u8; 7]; // stack - 0x50f | stack - 0x617 | stack - 0x9f
  let mut v105: u8; // stack - 0x500 | stack - 0x610 | stack - 0x98 | w19
  let mut v106: u8; // stack - 0x60f | stack - 0x738
  let mut v107: u32; // stack - 0x118 | stack - 0x168 | stack - 0x60e | w11 | w8
  let mut v108: u16; // stack - 0x114 | stack - 0x164 | stack - 0x60a | w11 | w8
  let mut v109: u8; // stack - 0x500 | stack - 0x608 | stack - 0x90
  let mut v110: [u8; 7]; // stack - 0x4ff | stack - 0x548 | stack - 0x607 | stack - 0x87 | stack - 0x8f
  let mut v111: u8; // stack - 0x4f0 | stack - 0x541 | stack - 0x600 | stack - 0x80 | stack - 0x88
  let mut v112: [u8; 7]; // stack - 0x4ef | stack - 0x540 | stack - 0x5ff | stack - 0x7f | stack - 0x87
  let mut v113: u16; // stack - 0x4e8 | stack - 0x5f8 | stack - 0x78 | w10
  let mut v114: u8; // stack - 0x4e6 | stack - 0x5f6 | stack - 0x76 | w9
  let mut v115: [u8; 5]; // stack - 0x4e5 | stack - 0x5f5
  let mut v116: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x4e0 | stack - 0x4f0 | stack - 0x5f0 | stack - 0x6c0
  let mut v117: i64; // d1 | q1 | stack - 0x4e8 | stack - 0x5e8 | stack - 0x6b8 | stack - 0x6c0
  let mut v118: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x4d0 | stack - 0x5e0 | stack - 0x6b0 | stack - 0x6b8
  let mut v119: i64; // q0 | stack - 0x4c8 | stack - 0x5d8 | stack - 0x6a8
  let mut v120: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x4c0 | stack - 0x5d0 | stack - 0x6a0
  let mut v121: i64; // q0 | q1 | stack - 0x4b8 | stack - 0x5c8 | stack - 0x698
  let mut v122: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x4b0 | stack - 0x5c0
  let mut v123: i64; // q0 | q1 | stack - 0x4a8 | stack - 0x5b8 | stack - 0x688
  let mut v124: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x4a0 | stack - 0x5b0 | x8 | x9
  let mut v125: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x5a8 | stack - 0x678
  let mut v126: i64; // d0 | stack - 0x5a0 | stack - 0x670
  let mut v127: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x598 | stack - 0x668
  let mut v128: i64; // d0 | stack - 0x590 | stack - 0x660
  let mut v129: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x588 | stack - 0x658
  let mut v130: i64; // d1 | stack - 0x580 | stack - 0x650
  let mut v131: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x578 | stack - 0x648
  let mut v132: u64; // stack - 0x570 | x8
  let mut v133: u64; // q0 | stack - 0x558 | stack - 0x617 | x9
  let mut v134: u64; // d1 | stack - 0x550 | stack - 0x60f
  let mut v135: [u8; 7]; // stack - 0x548 | stack - 0x87
  let mut v136: u8; // stack - 0x541 | stack - 0x80
  let mut v137: [u8; 7]; // stack - 0x540 | stack - 0x7f
  let mut v138: i64; // stack - 0x530 | x9
  let mut v139: [u8; 7]; // stack - 0x50f | stack - 0x61f
  let mut v140: u8; // stack - 0x500 | stack - 0x600 | stack - 0x610
  let mut v141: [u8; 7]; // stack - 0x4ff | stack - 0x5ff
  let mut v142: u64; // q0 | q1 | stack - 0x4f8 | stack - 0x600 | stack - 0x608
  let mut v143: u8; // stack - 0x181 | stack - 0x1e0 | stack - 0x4f0 | stack - 0x600
  let mut v144: [u8; 7]; // stack - 0x180 | stack - 0x1df | stack - 0x4ef | stack - 0x5ff
  let mut v145: u16; // stack - 0x4e8 | stack - 0x5f8 | w11
  let mut v146: u8; // stack - 0x1d6 | stack - 0x4e6 | stack - 0x5f6 | w10
  let mut v147: [u8; 5]; // stack - 0x4e5 | stack - 0x5f5
  let mut v148: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x4e0 | stack - 0x5e0 | stack - 0x5f0 | stack - 0x6c0
  let mut v149: i64; // q0 | q1 | stack - 0x4d8 | stack - 0x5d8 | stack - 0x6d0 | stack - 0x80 | x9
  let mut v150: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x4d0 | stack - 0x5d0 | stack - 0x5e0 | stack - 0x6b0
  let mut v151: i64; // q0 | q1 | stack - 0x4c8 | stack - 0x5c8 | stack - 0x5d8 | stack - 0x6a8
  let mut v152: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x4c0 | stack - 0x5c0 | stack - 0x5d0 | stack - 0x6a0
  let mut v153: i64; // q0 | q1 | stack - 0x4b8 | stack - 0x5b8 | stack - 0x5c8 | stack - 0x698
  let mut v154: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x4b0 | stack - 0x5b0 | stack - 0x5c0 | x8
  let mut v155: i64; // q0 | q1 | stack - 0x4a8 | stack - 0x5b8 | stack - 0x688
  let mut v156: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x4a0 | stack - 0x5b0 | x9
  let mut v157: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x498 | stack - 0x5a8 | stack - 0x678
  let mut v158: i64; // d0 | stack - 0x490 | stack - 0x5a0 | stack - 0x670
  let mut v159: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x488 | stack - 0x598 | stack - 0x668
  let mut v160: i64; // d0 | stack - 0x480 | stack - 0x590 | stack - 0x660
  let mut v161: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x478 | stack - 0x588 | stack - 0x658
  let mut v162: i64; // d1 | stack - 0x470 | stack - 0x580 | stack - 0x650
  let mut v163: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x468 | stack - 0x578 | stack - 0x648
  let mut v164: u64; // stack - 0x460 | stack - 0x570 | x8
  let mut v165: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x1b8 | stack - 0x208 | stack - 0x518 | stack - 0x710 | x0 | x25 | x8
  let mut v166: u8; // stack - 0x200 | w8
  let mut v167: [u8; 7]; // stack - 0x1ff
  let mut v168: u8; // stack - 0x1f8
  let mut v169: [u8; 7]; // stack - 0x1f7
  let mut v170: u8; // stack - 0x1f0
  let mut v171: [u8; 7]; // stack - 0x1ef
  let mut v172: u8; // stack - 0x1e8
  let mut v173: [u8; 7]; // stack - 0x1e7
  let mut v174: u8; // stack - 0x1e0
  let mut v175: [u8; 7]; // stack - 0x1df
  let mut v176: u8; // stack - 0x1d8 | w9
  let mut v177: u8; // stack - 0x1d7 | w8
  let mut v178: u8; // stack - 0x1d6 | w10
  let mut v179: [u8; 13]; // stack - 0x1d5
  let mut v180: u64; // stack - 0x1c8 | x9
  let mut v181: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b8 | x8
  let mut v182: i64; // stack - 0x1b0 | x8
  let mut v183: u64; // q0 | stack - 0x198 | x19 | x2 | x24 | x26
  let mut v184: u64; // d1 | stack - 0x190 | x19 | x20
  let mut v185: [u8; 7]; // stack - 0x188 | stack - 0x1e7
  let mut v186: u8; // stack - 0x181 | stack - 0x1e0
  let mut v187: [u8; 7]; // stack - 0x180 | stack - 0x1df
  let mut v188: [u8; 9]; // stack - 0x179
  let mut v189: u64; // stack - 0x170 | stack - 0x1c8 | x9
  let mut v190: u32; // stack - 0x118 | stack - 0x168 | w8
  let mut v191: u16; // stack - 0x114 | stack - 0x164 | w8
  let mut v192: u64; // d1 | stack - 0x140 | stack - 0x608
  let mut v193: u64; // q1 | stack - 0x138 | stack - 0x600
  let mut v194: u32; // stack - 0x10e | stack - 0x118 | stack - 0x168 | w8
  let mut v195: u16; // stack - 0x10a | stack - 0x114 | stack - 0x164 | w8
  let mut v196: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x108 | x0 | x25 | x8
  let mut v197: u64; // stack - 0x100 | x8
  let mut v198: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x620 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x6f0 | stack - 0x730 | stack - 0x740 | stack - 0xb0 | stack - 0xe8 | x0 | x10 | x11 | x19 | x20 | x22 | x25 | x8 | x9
  let mut v199: i64; // stack - 0x618 | stack - 0x6d0 | stack - 0x6d8 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x738 | stack - 0x748 | stack - 0xa0 | stack - 0xe0 | x10 | x19 | x20 | x8 | x9
  let mut v200: *mut u64; // stack - 0xc0 | x19 | x8
  let mut v201: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x628 | stack - 0x630 | stack - 0xa8 | x25 | x26 | x8 | x9
  let mut v202: u8; // stack - 0xa0 | w8
  let mut v203: [u8; 7]; // stack - 0x9f
  let mut v204: [u8; 7]; // stack - 0x4ef | stack - 0x97
  let mut v205: u8; // stack - 0x90
  let mut v206: [u8; 7]; // stack - 0x8f
  let mut v207: u8; // stack - 0x88
  let mut v208: [u8; 7]; // stack - 0x87
  let mut v209: u8; // stack - 0x80
  let mut v210: [u8; 7]; // stack - 0x7f
  let mut v211: u16; // stack - 0x78 | w10 | w8
  let mut v212: u8; // stack - 0x76 | w9
  
  v75 = 0;
  v70 = v75;
  v75 = 0;
  __RNvXs6_Cs40CL2fjZNU_5deltaNtB5_7OptionsNtNtCs8oSmXJFo3OY_12clap_builder6derive14CommandFactory7command(v25);
  __RNvNtCs82bWklYMk3w_3std3env7args_os(v26);
  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder7builder7commandNtB3_7Command16get_matches_fromNtNtCs82bWklYMk3w_3std3env6ArgsOsNtNtNtB1o_3ffi6os_str8OsStringECs40CL2fjZNU_5delta(&mut v27,v25,v26);
  v64 = 0x6;
  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs40CL2fjZNU_5delta(v26,&mut v27,s_10067c620,6);
  v29 = s_10067c620;
  v165 = 0x6 as *mut *const ();
  if v26._0_8_ != 2 { // branch-flip
    v5._1_7_ = v102;
    v5[0] = v101;
    v5[8] = v103;
    v5._9_7_ = v104;
    v25._0_16_ = v26._0_16_;
    v35 = SUB168(v5._0_16_,8);
    v139 = v102;
    v39 = v101;
    v141 = (CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8) as [u8; 7];
    v140 = v105;
    v31 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
    v85 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v8._8_8_ = __RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
    v8._0_8_ = v25 as u64;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10072c5ef,&mut v31,0x10075f140);
    v55 = v80;
// label_1000242d0:
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v31,0x10067c8f2 as *mut u8,5);
    __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067c8f2 as *mut u8,5,&mut v32);
    v49 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut *mut i64;
    if v49 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
      v71 = v198;
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v31,0x10067d6a5 as *mut u8,6);
      __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v42,0x10067d6a5 as *mut u8,6,&mut v32);
      v203 = ((v199 as u64) >> 8) as [u8; 7];
      v202 = v199 as u8;
    }
    else {
      v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,0x10067d66e as *mut u8,0x37) as *mut *mut *mut *mut *mut *mut *mut i64;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
    if v28 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v196,v28,1);
    }
    if v49 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
      /* kuna: unstructured goto to label_100023e30 */ panic!("kuna: unstructured goto to label_100023e30");
    }
    v108 = ((v204 as [u8; 7]) >> 0x28) as u16;
    v107 = ((v204 as [u8; 7]) >> 8) as u32;
    v106 = v204 as u8;
    v105 = v42;
    v104 = v203;
    v103 = v202;
    v110 = v206;
    v109 = v205;
    v112 = v208;
    v111 = v207;
    v26._0_8_ = 0x8000000000000019;
// label_100024e0c:
    v41 = v49 as *mut *const ();
    v102 = ((v71 as u64) >> 8) as [u8; 7];
    v101 = v71 as u8;
    v63 = v26._0_8_ as u64;
// label_100022bfc:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v30);
    if v36 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v181,v36,1);
    }
    v51 = v41 as *mut *mut *mut *mut *mut *mut *mut i64;
    if v63 == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_100024fe0 */ panic!("kuna: unstructured goto to label_100024fe0");
    }
    v148 = v118;
    v149 = v119;
    v150 = v120;
    v151 = v121;
    v152 = v122;
    v153 = v123;
    v154 = v124;
    v25._1_7_ = v102;
    v25[0] = v101;
    v25._9_7_ = v104;
    v25[8] = v103;
    v35 = CONCAT71(v110,v109) as *mut *mut *mut *mut *mut *mut *mut i64;
    v139 = (CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8) as [u8; 7];
    v39 = v105;
    v6._1_7_ = v112;
    v6[0] = v111;
    v6._8_2_ = v113;
    v6[10] = v114;
    v6._11_5_ = v115;
    v142 = SUB168(v6._0_16_,8);
    v141 = v112;
    v140 = v111;
    v144 = ((v116 as u64) >> 8) as [u8; 7];
    v143 = v116 as u8;
    v147 = ((v117 as u64) >> 0x18) as [u8; 5];
    v146 = ((v117 as u64) >> 0x10) as u8;
    v145 = v117 as u16;
    v58 = v41 as *mut *mut *mut *mut *mut *mut *mut i64;
    v98 = v64;
  }
  else {
    v66 = v41 as *mut *mut *mut *mut *mut *mut i64;
    v65 = CONCAT71(v102,v101) as *mut *mut *mut *mut *mut *mut *mut i64;
    v47 = CONCAT71(v104,v103);
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&mut v27,0x10067c626 as *mut u8,0xb);
    v29 = 0x10067c626 as *mut u8;
    v165 = 0xb as *mut *const ();
    if v26._0_8_ != 2 {
      /* kuna: unstructured goto to label_100023ccc */ panic!("kuna: unstructured goto to label_100023ccc");
    }
    v64 = v41 as u8;
    v84 = v65;
    if v41 as u8 == 0x2 {
      v54 = _the_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
      v47 = 0x3d;
// label_100024f5c:
      v51 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47) as *mut *mut *mut *mut *mut *mut *mut i64;
      /* kuna: unstructured goto to label_100024f64 */ panic!("kuna: unstructured goto to label_100024f64");
    }
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&mut v27,_jsonstubListNodeRootseed_,4);
    v29 = _jsonstubListNodeRootseed_;
    v165 = 0x4 as *mut *const ();
    if v26._0_8_ != 2 {
      /* kuna: unstructured goto to label_100023ccc */ panic!("kuna: unstructured goto to label_100023ccc");
    }
    v73 = v41 as u8;
    if v41 as u8 == 2 {
      v54 = _the_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
      v47 = 0x36;
      /* kuna: unstructured goto to label_100024f5c */ panic!("kuna: unstructured goto to label_100024f5c");
    }
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&mut v27,_devtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,3);
    v29 = _devtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
    v165 = 0x3 as *mut *const ();
    if v26._0_8_ != 2 {
      /* kuna: unstructured goto to label_100023ccc */ panic!("kuna: unstructured goto to label_100023ccc");
    }
    v55 = v41 as u8;
    if v41 as u8 == 2 {
      v54 = 0x10067c6d1 as *mut u8;
      v47 = 0x35;
      /* kuna: unstructured goto to label_100024f5c */ panic!("kuna: unstructured goto to label_100024f5c");
    }
    v67 = _trunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&mut v27,_trunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,5);
    v29 = _trunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
    v165 = 0x5 as *mut *const ();
    if v26._0_8_ != 2 {
      /* kuna: unstructured goto to label_100023ccc */ panic!("kuna: unstructured goto to label_100023ccc");
    }
    v74 = v41 as u8;
    if v41 as u8 == 2 {
      v54 = 0x10067c706 as *mut u8;
      v47 = 0x37;
      /* kuna: unstructured goto to label_100024f5c */ panic!("kuna: unstructured goto to label_100024f5c");
    }
    v67 = _stable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&mut v27,_stable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,6);
    v29 = _stable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
    v165 = 0x6 as *mut *const ();
    if v26._0_8_ != 2 {
      /* kuna: unstructured goto to label_100023ccc */ panic!("kuna: unstructured goto to label_100023ccc");
    }
    v72 = v41 as u8;
    if v41 as u8 == 2 {
      v54 = 0x10067c73d as *mut u8;
      v47 = 0x38;
      /* kuna: unstructured goto to label_100024f5c */ panic!("kuna: unstructured goto to label_100024f5c");
    }
    v67 = 0x10067c775 as *mut u8;
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(v26,&mut v27,0x10067c775 as *mut u8,0xc);
    v29 = 0x10067c775 as *mut u8;
    v165 = 0xc as *mut *const ();
    if v26._0_8_ != 2 {
// label_100023ccc:
      v4._1_7_ = v102;
      v4[0] = v101;
      v4[8] = v103;
      v4._9_7_ = v104;
      v25._0_16_ = v26._0_16_;
      v35 = SUB168(v4._0_16_,8);
      v139 = v102;
      v39 = v101;
      v141 = (CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8) as [u8; 7];
      v140 = v105;
      v31 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
      v85 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v8._8_8_ = __RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
      v8._0_8_ = v25 as u64;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10072c5ef,&mut v31,0x10075f140);
      v69 = v65;
// label_100023d14:
      v68 = v69 as u8;
      v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(10,0x10067c911 as *mut u8,0x31) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_10002472c:
      v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
      if (v59 != -1 && (v59 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v59,1);
      }
      v55 = v80;
// label_10002474c:
      v41 = v71 as *mut *const ();
      v63 = 0xffffffffffffffff;
      /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
    }
    v67 = v41 as *mut u8;
    v51 = CONCAT71(v102,v101) as *mut *mut *mut *mut *mut *mut *mut i64;
    v81 = CONCAT71(v104,v103);
    v49 = 0x10067c781 as *mut *mut *mut *mut *mut *mut *mut i64;
    v71 = 0x10067c781 as *mut *mut *mut *mut *mut *mut *mut i64;
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&mut v27,0x10067c781 as *mut u8,9);
    v29 = 0x10067c781 as *mut u8;
    v165 = 0x9 as *mut *const ();
    v82 = v47;
    v83 = v51;
    if v26._0_8_ != 2 {
      /* kuna: unstructured goto to label_100023ccc */ panic!("kuna: unstructured goto to label_100023ccc");
    }
    v68 = v41 as u8;
    v69 = ((v41 as u8) as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
    if v41 as u8 == 2 {
      /* kuna: unstructured goto to label_100024f94 */ panic!("kuna: unstructured goto to label_100024f94");
    }
    if v67 == 0xfffffffffffffffe as *mut u8 {
      /* kuna: unstructured goto to label_100024f64 */ panic!("kuna: unstructured goto to label_100024f64");
    }
    v48 = &mut v28;
    v98 = v64;
    if v138 != 0 {
      v1 = *((v138 + 8) as *mut *mut i64);
      v59 = *((v138 + 0x10) as *mut i64);
      v63 = 0xffffffffffffffff;
      v58 = v49;
      if 4 <= v59 {
        if v59 != 4 { // branch-flip
          if v59 != 8 { // branch-flip
            if (v59 == 6 && ((*(v1 as *mut i32) == 0x6d656164 && *((v1 as i64 + 4) as *mut i16) == 0x6e6f || (*(v1 as *mut i32) == 0x65726874 && *((v1 as i64 + 4) as *mut i16) == 0x6461)))) {
              /* kuna: unstructured goto to label_100022774 */ panic!("kuna: unstructured goto to label_100022774");
            }
          }
          else if *v1 == 0x656572746b726f77 {
            /* kuna: unstructured goto to label_100022774 */ panic!("kuna: unstructured goto to label_100022774");
          }
        }
        else if (*(v1 as *mut i32) == 0x68747561 || (*(v1 as *mut i32) == 0x6e65706f)) {
          /* kuna: unstructured goto to label_100022774 */ panic!("kuna: unstructured goto to label_100022774");
        }
        /* kuna: unstructured goto to label_100022c50 */ panic!("kuna: unstructured goto to label_100022c50");
      }
      if v59 == 2 {
        if *(v1 as *mut i16) == 0x6264 {
          /* kuna: unstructured goto to label_100022774 */ panic!("kuna: unstructured goto to label_100022774");
        }
        /* kuna: unstructured goto to label_100022c50 */ panic!("kuna: unstructured goto to label_100022c50");
      }
      v58 = v71;
      if (v59 != 3 || (((*(v1 as *mut i16) != 0x726f || *((v1 as i64 + 2) as *mut u8) != b'g' && (*(v1 as *mut i16) != 0x636d || *((v1 as i64 + 2) as *mut u8) != b'p')) && (v58 = v49, *(v1 as *mut i16) != 0x6c63 || *((v1 as i64 + 2) as *mut u8) != b'i')))) {
        /* kuna: unstructured goto to label_100022c50 */ panic!("kuna: unstructured goto to label_100022c50");
      }
// label_100022774:
      __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(&mut v29,&mut v27);
      if v29 as *mut *mut *mut *mut *mut *mut *mut i64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_100024fc8 */ panic!("kuna: unstructured goto to label_100024fc8");
      }
      v36 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
      v181 = v165 as *mut *mut *mut *mut *mut *mut *mut i64;
      v182 = CONCAT71(v167,v166);
      v30 = CONCAT71(v169,v168);
      v183 = CONCAT71(v171,v170);
      v184 = CONCAT71(v173,v172);
      v10[8] = v174;
      v10._0_8_ = v184;
      v10._9_7_ = v175;
      v186 = ((v175 as [u8; 7]) >> 0x30) as u8;
      v185 = SUB167(v10._0_16_,8);
      v11[1] = v177;
      v11[0] = v176;
      v11[2] = v178;
      v11._3_13_ = v179._0_13_;
      v188 = SUB139(v179._0_13_,4);
      v187 = SUB167(v11._0_16_,0);
      v189 = v180;
      v59 = v182;
      if v182 == 6 {
        v58 = v165 as *mut *mut *mut *mut *mut *mut *mut i64;
        if *(v165 as *mut i32) == 0x6d656164 && *((v165 as i64 + 4) as *mut i16) == 0x6e6f {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) != 0 {
            v59 = v182;
            /* kuna: unstructured goto to label_100022844 */ panic!("kuna: unstructured goto to label_100022844");
          }
          __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&mut v30);
          if v25._0_8_ as *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 { // branch-flip
            v32 = v25._0_8_ as *mut *mut *mut *mut *mut *mut i64;
            v43 = v25._8_8_ as *mut *const ();
            v59 = CONCAT71(v139,v39);
            v14._0_8_ = v59;
            v85 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut i64;
            v8[8] = v143;
            v8._0_8_ = v142;
            v8._9_7_ = v144;
            v31 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
            v13._0_8_ = v149;
            if v59 != 5 { // branch-flip
// label_1000229a0:
              if v59 == 4 {
                if *(v43 as *mut i32) != 0x706f7473 {
                  /* kuna: unstructured goto to label_100022a1c */ panic!("kuna: unstructured goto to label_100022a1c");
                }
                v70 = 1;
                if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) == 0 {
                  /* kuna: unstructured goto to label_100024210 */ panic!("kuna: unstructured goto to label_100024210");
                }
                v59 = v14._0_8_;
              }
              if ((v59 == 6 && (*(v43 as *mut i32) == 0x74617473 && *((v43 as i64 + 4) as *mut i16) == 0x7375)) && (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 == 0)) {
                v70 = 2;
// label_100024210:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v35);
                if v32 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v32,1);
                }
                v63 = 0x8000000000000016;
                v41._0_1_ = v70;
                v26._0_8_ = 0x8000000000000016;
                /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
              }
            }
            else if *(v25._8_8_ as *mut i32) == 0x72617473 && *((v25._8_8_ + 4) as *mut u8) == b't' {
              if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
                v59 = v14._0_8_;
                /* kuna: unstructured goto to label_1000229a0 */ panic!("kuna: unstructured goto to label_1000229a0");
              }
              v70 = 0;
              /* kuna: unstructured goto to label_100024210 */ panic!("kuna: unstructured goto to label_100024210");
            }
// label_100022a1c:
            v34 = &mut v32;
            v38 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,0x10072c4f5,&mut v34);
            v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&mut v33) as *mut *mut *mut *mut *mut *mut *mut i64;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v35);
            if v32 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_100023e30 */ panic!("kuna: unstructured goto to label_100023e30");
            }
            v49 = v43 as *mut *mut *mut *mut *mut *mut *mut i64;
            v52 = v32;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1); // crossjump-dupe
          }
          else {
// label_1000237bc:
            v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(10,0x10067c911 as *mut u8,0x31) as *mut *mut *mut *mut *mut *mut *mut i64;
          }
// label_100023e30:
          v41 = v71 as *mut *const ();
          v63 = 0xffffffffffffffff;
          /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
        }
// label_1000227f0:
        if *(v58 as *mut i32) != 0x65726874 || *((v58 as i64 + 4) as *mut i16) != 0x6461 {
          /* kuna: unstructured goto to label_100022bc0 */ panic!("kuna: unstructured goto to label_100022bc0");
        }
        if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) == 0 {
          __RNvXsB_Cs40CL2fjZNU_5deltaNtB5_13ThreadCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(v25,&mut v30);
          if v25._0_8_ != 0xffffffffffffffff {
            v118 = v150;
            v119 = v151;
            v120 = v152;
            v121 = v153;
            v122 = v154;
            v123 = v155;
            v124 = v156;
            v102 = v139;
            v101 = v39;
            v104 = ((v35 as u64) >> 8) as [u8; 7];
            v103 = v35 as u8;
            v108 = ((v141 as [u8; 7]) >> 0x28) as u16;
            v107 = ((v141 as [u8; 7]) >> 8) as u32;
            v106 = v141 as u8;
            v105 = v140;
            v110 = ((v142 as u64) >> 8) as [u8; 7];
            v109 = v142 as u8;
            v115 = v147;
            v114 = v146;
            v113 = v145;
            v112 = v144;
            v111 = v143;
            v116 = v148;
            v117 = v149 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          v26._0_16_ = v25._0_16_;
          v63 = v25._0_8_;
          /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
        }
        v59 = v182;
// label_100022b20:
        if v59 != 8 {
// label_100022b60:
          if v59 != 4 {
            /* kuna: unstructured goto to label_100022b84 */ panic!("kuna: unstructured goto to label_100022b84");
          }
          if *(v181 as *mut i32) == 0x6e65706f {
            /* kuna: unstructured goto to label_100022878 */ panic!("kuna: unstructured goto to label_100022878");
          }
          /* kuna: unstructured goto to label_100022bc0 */ panic!("kuna: unstructured goto to label_100022bc0");
        }
        if *v181 != 0x656572746b726f77 as *mut *mut *mut *mut *mut *mut i64 {
          /* kuna: unstructured goto to label_100022bc0 */ panic!("kuna: unstructured goto to label_100022bc0");
        }
        if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) != 0 {
          v59 = v182;
          /* kuna: unstructured goto to label_100022b60 */ panic!("kuna: unstructured goto to label_100022b60");
        }
        __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&mut v30);
        if v25._0_8_ as *mut *mut *mut *mut *mut *mut i64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
          /* kuna: unstructured goto to label_100023c9c */ panic!("kuna: unstructured goto to label_100023c9c");
        }
        v28 = v25._0_8_ as *mut *mut *mut *mut *mut *mut i64;
        v196 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
        v197 = CONCAT71(v139,v39);
        v201 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut i64;
        v33 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
        v204 = v144;
        v42 = v143;
        v203 = ((v142 as u64) >> 8) as [u8; 7];
        v202 = v142 as u8;
        v208 = ((v148 as u64) >> 8) as [u8; 7];
        v207 = v148 as u8;
        v206 = (CONCAT53(v147,CONCAT12(v146,v145)) >> 8) as [u8; 7];
        v205 = v145 as u8;
        v210 = ((v149 as u64) >> 8) as [u8; 7];
        v209 = v149 as u8;
        v63 = v197;
        if v197 != 6 {
// label_100023afc:
          if v63 != 5 { // branch-flip
// label_100023b40:
            if v63 == 6 {
              v49 = v196;
              /* kuna: unstructured goto to label_100023b4c */ panic!("kuna: unstructured goto to label_100023b4c");
            }
// label_100023b84:
            if v63 == 4 {
              if *(v196 as *mut i32) != 0x7473696c {
                /* kuna: unstructured goto to label_100023c44 */ panic!("kuna: unstructured goto to label_100023c44");
              }
              if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v33,1,0) == 0 {
                v49 = 0x8000000000000003 as *mut *mut *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
              }
              v63 = v197;
            }
            if v63 != 5 { // branch-flip
// label_100023c00:
              if ((v63 != 7 || (*(v196 as *mut i32) != 0x6f6d6e75 || *((v196 as i64 + 3) as *mut i32) != 0x746e756f)) || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v33,1,0) & 1 != 0)) {
                /* kuna: unstructured goto to label_100023c44 */ panic!("kuna: unstructured goto to label_100023c44");
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067d80b as *mut u8,9);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067d80b as *mut u8,9,&mut v32);
              v49 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut *mut i64;
              v71 = v49;
              if v49 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v53 = v199;
                v79 = v198;
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067ba0f,9);
                __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067ba0f,9,&mut v32);
                v23 = v199;
                v58 = v198;
                v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
                if v59 != -1 { // branch-flip
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,_threaddb_,6);
                  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,_threaddb_,6,&mut v32);
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067c86d as *mut u8,5);
                  v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(0x10067c86d as *mut u8,5,&mut v32);
                  if v46 & 0xff != 2 {
                    v13[1] = v40._1_1_;
                    v13[0] = v40 as u8;
                    v13._2_6_ = v40._2_6_;
                    v13._8_8_ = v198 as u64;
                    v86 = v199 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v8._8_8_ = v59;
                    v8._0_8_ = v53;
                    v44._8_8_ = v23;
                    v44._0_8_ = v58 as u64;
                    v87 = CONCAT71(v87._1_7_,v46 as u8) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v71 = v79;
                    v31 = v49;
                    v85 = v79 as *mut *const ();
                    /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
                  }
                  v69 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,_the_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0x37) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v85 = v69 as *mut *const ();
                  v53 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
                  v17 = v85 as *mut *mut *mut *mut *mut *mut *mut i64;
                  if 1 <= v53 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v53,1);
                    v17 = v85 as *mut *mut *mut *mut *mut *mut *mut i64;
                  }
// label_100024a5c:
                  v71 = v49;
                  v49 = v17;
                  if v59 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v59,1);
                    v17 = v85 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v49 = v85 as *mut *mut *mut *mut *mut *mut *mut i64;
                  }
                }
                else {
// label_100024d88:
                  v69 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,0x10067d73b as *mut u8,0x3b) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v85 = v69 as *mut *const ();
                  v17 = v69;
                  v49 = v85 as *mut *mut *mut *mut *mut *mut *mut i64;
                }
                v85 = v49 as *mut *const ();
                if v71 != core::ptr::null_mut__ {
                  v85 = v17 as *mut *const ();
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v71,1); // crossjump-dupe
                }
                /* kuna: unstructured goto to label_100024db8 */ panic!("kuna: unstructured goto to label_100024db8");
              }
            }
            else {
// label_100023bc8:
              if *(v196 as *mut i32) != 0x6e756f6d || *((v196 as i64 + 4) as *mut u8) != b't' {
                /* kuna: unstructured goto to label_100023c44 */ panic!("kuna: unstructured goto to label_100023c44");
              }
              if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v33,1,0) != 0 {
                v63 = v197;
                /* kuna: unstructured goto to label_100023c00 */ panic!("kuna: unstructured goto to label_100023c00");
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067d80b as *mut u8,9);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067d80b as *mut u8,9,&mut v32);
              v71 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v71 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                v53 = v199;
                v79 = v198;
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067ba0f,9);
                __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067ba0f,9,&mut v32);
                v58 = v198;
                v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
                if v59 == -1 {
                  /* kuna: unstructured goto to label_100024d88 */ panic!("kuna: unstructured goto to label_100024d88");
                }
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067d84f as *mut u8,0x11);
                v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(0x10067d84f as *mut u8,0x11,&mut v32);
                if v46 & 0xff != 2 {
                  v8._8_8_ = v53;
                  v8._0_8_ = v79 as u64;
                  v44._8_8_ = v58 as u64;
                  v44._0_8_ = v59;
                  v49 = 0x8000000000000004 as *mut *mut *mut *mut *mut *mut *mut i64;
                  v13[8] = v46 as u8;
                  v13._0_8_ = v199;
                  v85 = v71 as *mut *const ();
                  /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
                }
                v69 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,0x10067d860 as *mut u8,0x43) as *mut *mut *mut *mut *mut *mut *mut i64;
                v85 = v69 as *mut *const ();
                v17 = v85 as *mut *mut *mut *mut *mut *mut *mut i64;
                v49 = v71;
                /* kuna: unstructured goto to label_100024a5c */ panic!("kuna: unstructured goto to label_100024a5c");
              }
            }
            v54 = 0x10067d814 as *mut u8;
            v47 = 0x3b;
            v49 = v71;
          }
          else {
            if *(v196 as *mut i32) != 0x6772656d || *((v196 as i64 + 4) as *mut u8) != b'e' {
              /* kuna: unstructured goto to label_100023bc8 */ panic!("kuna: unstructured goto to label_100023bc8");
            }
            if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v33,1,0) != 0 {
              v63 = v197;
              /* kuna: unstructured goto to label_100023b40 */ panic!("kuna: unstructured goto to label_100023b40");
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067c7d9 as *mut u8,6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067c7d9 as *mut u8,6,&mut v32);
            v71 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut *mut i64;
            if v71 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
              v53 = v199;
              v49 = v198;
              v79 = v198;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067d776 as *mut u8,0xb);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067d776 as *mut u8,0xb,&mut v32);
              v69 = v198;
              v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
              if v59 == -1 {
                v69 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,0x10067d781 as *mut u8,0x3d) as *mut *mut *mut *mut *mut *mut *mut i64;
                v85 = v69 as *mut *const ();
                if v71 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100024db0 */ panic!("kuna: unstructured goto to label_100024db0");
                }
                /* kuna: unstructured goto to label_100024db8 */ panic!("kuna: unstructured goto to label_100024db8");
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067d7be as *mut u8,7);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v13[8],0x10067d7be as *mut u8,7,&mut v32);
              v8._8_8_ = v53;
              v8._0_8_ = v49 as u64;
              v49 = 0x8000000000000001 as *mut *mut *mut *mut *mut *mut *mut i64;
              v44._8_8_ = v69 as u64;
              v44._0_8_ = v59;
              v13._0_8_ = v199;
              v85 = v71 as *mut *const ();
              /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
            }
            v54 = _the_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
            v47 = 0x38;
            v49 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47) as *mut *mut *mut *mut *mut *mut *mut i64;
          v85 = v71 as *mut *const ();
// label_100024dbc:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v33);
          if v28 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v196,v28,1);
          }
          if v49 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
            v104 = SUB167(v8._0_16_,1);
            v103 = SUB161(v8._0_16_,0);
            v108 = SUB162(v8._0_16_,0xe);
            v107 = SUB164(v8._0_16_,10);
            v106 = SUB161(v8._0_16_,9);
            v105 = SUB161(v8._0_16_,8);
            v110 = SUB167(v44._0_16_,1);
            v109 = SUB161(v44._0_16_,0);
            v112 = SUB167(v44._0_16_,9);
            v111 = SUB161(v44._0_16_,8);
            v116 = SUB168(v13._0_16_,8);
            v115 = SUB165(v13._0_16_,3);
            v114 = SUB161(v13._0_16_,2);
            v113 = SUB162(v13._0_16_,0);
            v117 = v86;
            v118 = v87;
            v26._0_8_ = 0x800000000000001c;
            /* kuna: unstructured goto to label_100024e0c */ panic!("kuna: unstructured goto to label_100024e0c");
          }
          /* kuna: unstructured goto to label_100023cb4 */ panic!("kuna: unstructured goto to label_100023cb4");
        }
        v49 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
        if *(v25._8_8_ as *mut i32) == 0x61747461 && *((v25._8_8_ + 4) as *mut i16) == 0x6863 {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v33,1,0) != 0 {
            v63 = v197;
            /* kuna: unstructured goto to label_100023afc */ panic!("kuna: unstructured goto to label_100023afc");
          }
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067ba0f,9);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067ba0f,9,&mut v32);
          v71 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v71 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
            v53 = v199;
            v49 = v198;
            v79 = v198;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,_threaddb_,6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,_threaddb_,6,&mut v32);
            v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
            if v59 == -1 {
              v69 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,_the_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0x38) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v71 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_100024db8 */ panic!("kuna: unstructured goto to label_100024db8");
              }
// label_100024db0:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v71,1);
              /* kuna: unstructured goto to label_100024db8 */ panic!("kuna: unstructured goto to label_100024db8");
            }
            v8._8_8_ = v53;
            v8._0_8_ = v49 as u64;
            v44._8_8_ = v198 as u64;
            v44._0_8_ = v59;
            v13._0_8_ = v199;
            v49 = 0x8000000000000000 as *mut *mut *mut *mut *mut *mut *mut i64;
            v85 = v71 as *mut *const ();
          }
          else {
            v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,0x10067d73b as *mut u8,0x3b) as *mut *mut *mut *mut *mut *mut *mut i64;
            v49 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
        }
// label_100023b4c:
        if *(v49 as *mut i32) == 0x61657263 && *((v49 as i64 + 4) as *mut i16) == 0x6574 {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v33,1,0) != 0 {
            v63 = v197;
            /* kuna: unstructured goto to label_100023b84 */ panic!("kuna: unstructured goto to label_100023b84");
          }
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&mut v32,&mut v33,0x10067d7c5 as *mut u8,10);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,0x10067d7c5 as *mut u8,10,&mut v32);
          v71 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v71 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
            v49 = v198;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32,&mut v33,_revisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(v44,_revisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8,&mut v32);
            v8._8_8_ = v199;
            v8._0_8_ = v49 as u64;
            v49 = 0x8000000000000002 as *mut *mut *mut *mut *mut *mut *mut i64;
            v85 = v71 as *mut *const ();
            /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
          }
          v69 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,0x10067d7cf as *mut u8,0x3c) as *mut *mut *mut *mut *mut *mut *mut i64;
          v85 = v69 as *mut *const ();
// label_100024db8:
          v49 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          v71 = v69;
          /* kuna: unstructured goto to label_100024dbc */ panic!("kuna: unstructured goto to label_100024dbc");
        }
// label_100023c44:
        v32 = &mut v28 as *mut *mut *mut *mut *mut *mut i64;
        v43 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v34,0x10072c4f5,&mut v32);
        v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&mut v34) as *mut *mut *mut *mut *mut *mut *mut i64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v33);
        if v28 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100023cb4 */ panic!("kuna: unstructured goto to label_100023cb4");
        }
        v49 = v196;
        v52 = v28;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1); // crossjump-dupe
// label_100023cb4:
        v41 = v71 as *mut *const ();
        v26._0_8_ = 0xffffffffffffffff;
        v63 = 0xffffffffffffffff;
        /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
      }
// label_100022844:
      if v59 == 4 {
        if *(v181 as *mut i32) == 0x68747561 {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) != 0 {
            v59 = v182;
            /* kuna: unstructured goto to label_1000228ac */ panic!("kuna: unstructured goto to label_1000228ac");
          }
          __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&mut v30);
          if v25._0_8_ == -1 {
            /* kuna: unstructured goto to label_1000237bc */ panic!("kuna: unstructured goto to label_1000237bc");
          }
          v40._2_6_ = SUB166(v25._0_16_,2);
          v40._1_1_ = SUB161(v25._0_16_,1);
          v40._0_1_ = SUB161(v25._0_16_,0);
          v198 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
          v199 = CONCAT71(v139,v39);
          v85 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut i64;
          v8[8] = v143;
          v8._0_8_ = v142;
          v8._9_7_ = v144;
          v31 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
          v13._0_8_ = v149;
          v59 = v199;
          if v199 != 6 { // branch-flip
// label_1000234bc:
            if v59 != 5 {
// label_100023500:
              if v59 == 4 {
                if *(v198 as *mut i32) != 0x74696177 {
                  /* kuna: unstructured goto to label_100023de0 */ panic!("kuna: unstructured goto to label_100023de0");
                }
                if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
                  v59 = v199;
                  /* kuna: unstructured goto to label_100023538 */ panic!("kuna: unstructured goto to label_100023538");
                }
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v33,&mut v31,_login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8);
                __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v34,_login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8,&mut v33);
                if v34 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                  /* kuna: unstructured goto to label_1000243ec */ panic!("kuna: unstructured goto to label_1000243ec");
                }
                v57 = 2;
// label_1000243e4:
                v45 = 0;
                v48 = v200;
                v71 = v34;
                v78 = v38 as *mut *mut *mut *mut *mut i64;
                /* kuna: unstructured goto to label_1000247b8 */ panic!("kuna: unstructured goto to label_1000247b8");
              }
// label_100023538:
              if v59 == 6 {
                v71 = v198;
                /* kuna: unstructured goto to label_100023544 */ panic!("kuna: unstructured goto to label_100023544");
              }
// label_100023de0:
              v33 = &mut v40 as *mut *mut *mut *mut *mut *mut *mut i64;
              v201 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v32,0x10072c4f5,&mut v33);
              v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&mut v32) as *mut *mut *mut *mut *mut *mut *mut i64;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
              v52 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut i64;
              if v52 != core::ptr::null_mut__ {
                v49 = v198;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
              }
              /* kuna: unstructured goto to label_100023e30 */ panic!("kuna: unstructured goto to label_100023e30");
            }
            if *(v198 as *mut i32) != 0x69676f6c || *((v198 as i64 + 4) as *mut u8) != b'n' {
              /* kuna: unstructured goto to label_100023de0 */ panic!("kuna: unstructured goto to label_100023de0");
            }
            if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
              v59 = v199;
              /* kuna: unstructured goto to label_100023500 */ panic!("kuna: unstructured goto to label_100023500");
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&mut v33,&mut v31,0x10067ead0,0x10);
            v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(0x10067ead0,0x10,&mut v33);
            if v46 & 0xff == 2 {
              v54 = 0x10067dbf1 as *mut u8;
              v47 = 0x42;
// label_1000247a4:
              v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47) as *mut *mut *mut *mut *mut *mut *mut i64;
              v57 = 0xff;
              v45 = 1;
              /* kuna: unstructured goto to label_1000247b8 */ panic!("kuna: unstructured goto to label_1000247b8");
            }
            v77 = v46 as u64 & 0xffffffff000000ff;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&mut v33,&mut v31,0x10067dc33 as *mut u8,10);
            v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(0x10067dc33 as *mut u8,10,&mut v33);
            if v46 & 0xff == 2 {
              v54 = 0x10067dc3d as *mut u8;
              v47 = 0x3c;
              /* kuna: unstructured goto to label_1000247a4 */ panic!("kuna: unstructured goto to label_1000247a4");
            }
            v76 = v46 as u8;
            v71 = 0x10067dc79 as *mut *mut *mut *mut *mut *mut *mut i64;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&mut v33,&mut v31,0x10067dc79 as *mut u8,7);
            v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(0x10067dc79 as *mut u8,7,&mut v33);
            if v46 & 0xff == 2 {
              v54 = 0x10067dc80 as *mut u8;
              v47 = 0x39;
              /* kuna: unstructured goto to label_1000247a4 */ panic!("kuna: unstructured goto to label_1000247a4");
            }
            v75 = v46 as u8;
            v45 = 0;
            v57 = 1;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
            v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
            v70 = v75;
            v16 = 1;
          }
          else {
            v71 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64; // branch-flip
            if *(v25._8_8_ as *mut i32) != 0x74617473 || *((v25._8_8_ + 4) as *mut i16) != 0x7375 {
// label_100023544:
              if *(v71 as *mut i32) == 0x636e6163 && *((v71 as i64 + 4) as *mut i16) == 0x6c65 {
                if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 == 0 {
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v33,&mut v31,_login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8);
                  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v34,_login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed_,8,&mut v33);
                  if v34 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
// label_1000243ec:
                    v54 = 0x10067dcb9 as *mut u8;
                    v47 = 0x3a;
                    /* kuna: unstructured goto to label_1000247a4 */ panic!("kuna: unstructured goto to label_1000247a4");
                  }
                  v57 = 3;
                  /* kuna: unstructured goto to label_1000243e4 */ panic!("kuna: unstructured goto to label_1000243e4");
                }
                if v199 != 6 {
                  /* kuna: unstructured goto to label_100023de0 */ panic!("kuna: unstructured goto to label_100023de0");
                }
                v71 = v198;
              }
              if (*(v71 as *mut i32) != 0x6f676f6c || *((v71 as i64 + 4) as *mut i16) != 0x7475 || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 != 0)) {
                /* kuna: unstructured goto to label_100023de0 */ panic!("kuna: unstructured goto to label_100023de0");
              }
              v57 = 4;
            }
            else {
              if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
                v59 = v199;
                /* kuna: unstructured goto to label_1000234bc */ panic!("kuna: unstructured goto to label_1000234bc");
              }
              v57 = 0;
            }
            v45 = 0;
            v71 = v49;
// label_1000247b8:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
            v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
            v16 = v57;
          }
          if v59 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v59,1);
            v75 = v70;
            v57 = v16;
          }
          v5._0_16_ = v26._0_16_;
          if v45 {
            /* kuna: unstructured goto to label_100023e30 */ panic!("kuna: unstructured goto to label_100023e30");
          }
          v63 = 0x8000000000000017;
          v41._0_1_ = v57;
          v26._0_8_ = 0x8000000000000017;
          v41._1_1_ = v77 as u8;
          v41._2_1_ = v76;
          v41._4_4_ = SUB164(v5._0_16_,0xc);
          v41._3_1_ = v75;
          v102 = ((v71 as u64) >> 8) as [u8; 7];
          v101 = v71 as u8;
          v104 = ((v78 as u64) >> 8) as [u8; 7];
          v103 = v78 as u8;
          v108 = ((v48 as u64) >> 0x30) as u16;
          v107 = ((v48 as u64) >> 0x10) as u32;
          v106 = ((v48 as u64) >> 8) as u8;
          v105 = v48 as u8;
          /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
        }
        if *(v181 as *mut i32) != 0x6e65706f {
          /* kuna: unstructured goto to label_100022bc0 */ panic!("kuna: unstructured goto to label_100022bc0");
        }
// label_100022878:
        if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) == 0 {
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs40CL2fjZNU_5delta(v25,&mut v30,s_10067c620,6);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v41,s_10067c620,6,v25);
          v26._0_8_ = 0x800000000000001d;
          v63 = 0x800000000000001d;
          /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
        }
        v59 = v182;
// label_100022b84:
        if v59 != 3 {
          /* kuna: unstructured goto to label_100022bc0 */ panic!("kuna: unstructured goto to label_100022bc0");
        }
        v49 = v181;
// label_100022b90:
        if (*(v49 as *mut i16) != 0x6c63 || *((v49 as i64 + 2) as *mut u8) != b'i' || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) & 1 != 0)) {
// label_100022bc0:
          v25._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
          v25._0_8_ = &mut v36 as u64;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v37,0x10072c4f5,v25);
          v41 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,v37) as *mut *const ();
          v26._0_8_ = 0xffffffffffffffff;
          v63 = 0xffffffffffffffff;
          /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
        }
        __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&mut v30);
        if v25._0_8_ != -1 { // branch-flip
          v40._2_6_ = SUB166(v25._0_16_,2);
          v40._1_1_ = SUB161(v25._0_16_,1);
          v40._0_1_ = SUB161(v25._0_16_,0);
          v198 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
          v199 = CONCAT71(v139,v39);
          v85 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut i64;
          v8[8] = v143;
          v8._0_8_ = v142;
          v8._9_7_ = v144;
          v31 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
          v13._0_8_ = v149;
          if v199 != 4 { // branch-flip
// label_100023858:
            if ((v199 == 3 && (*(v198 as *mut i16) == 0x726f && *((v198 as i64 + 2) as *mut u8) == b'g')) && (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 == 0)) {
              __RNvXsl_Cs40CL2fjZNU_5deltaNtB5_10OrgCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(&mut v33,&mut v31);
              v71 = v201 as *mut *mut *mut *mut *mut *mut *mut i64;
              if v33 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                v14._1_7_ = v203;
                v14[0] = v202;
                v14[8] = v42;
                v14._9_7_ = v204;
                v192 = CONCAT71(v206,v205);
                v193 = CONCAT71(v208,v207);
                v49 = v33;
              }
              else {
                v49 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
              }
// label_100024a7c:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
              v59 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8));
              if v59 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v59,1);
              }
              if v49 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                v108 = SUB162(v14._0_16_,0xe);
                v107 = SUB164(v14._0_16_,10);
                v106 = SUB161(v14._0_16_,9);
                v105 = SUB161(v14._0_16_,8);
                v104 = SUB167(v14._0_16_,1);
                v103 = SUB161(v14._0_16_,0);
                v110 = ((v192 as u64) >> 8) as [u8; 7];
                v109 = v192 as u8;
                v112 = ((v193 as u64) >> 8) as [u8; 7];
                v111 = v193 as u8;
                v26._0_8_ = 0x800000000000001e;
                /* kuna: unstructured goto to label_100024e0c */ panic!("kuna: unstructured goto to label_100024e0c");
              }
              /* kuna: unstructured goto to label_100023cb4 */ panic!("kuna: unstructured goto to label_100023cb4");
            }
          }
          else if *(v25._8_8_ as *mut i32) == 0x6e65706f {
            if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
              /* kuna: unstructured goto to label_100023858 */ panic!("kuna: unstructured goto to label_100023858");
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs40CL2fjZNU_5delta(&mut v33,&mut v31,s_10067c620,6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v43,s_10067c620,6,&mut v33);
            v49 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
            v71 = v43 as *mut *mut *mut *mut *mut *mut *mut i64;
            /* kuna: unstructured goto to label_100024a7c */ panic!("kuna: unstructured goto to label_100024a7c");
          }
          v33 = &mut v40 as *mut *mut *mut *mut *mut *mut *mut i64;
          v201 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v34,0x10072c4f5,&mut v33);
          v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&mut v34) as *mut *mut *mut *mut *mut *mut *mut i64;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
          v52 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as *mut *mut *mut *mut *mut *mut i64;
          if v52 != core::ptr::null_mut__ {
            v49 = v198;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
          }
        }
        else {
// label_100023c9c:
          v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(10,0x10067c911 as *mut u8,0x31) as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        /* kuna: unstructured goto to label_100023cb4 */ panic!("kuna: unstructured goto to label_100023cb4");
      }
// label_1000228ac:
      if v59 == 3 {
        if *(v181 as *mut i16) == 0x726f && *((v181 as i64 + 2) as *mut u8) == b'g' {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) & 1 == 0 {
            __RNvXsl_Cs40CL2fjZNU_5deltaNtB5_10OrgCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(v25,&mut v30);
            if v25._0_8_ != -1 { // branch-flip
              v108 = ((v35 as u64) >> 0x30) as u16;
              v107 = ((v35 as u64) >> 0x10) as u32;
              v106 = ((v35 as u64) >> 8) as u8;
              v105 = v35 as u8;
              v104 = v139;
              v103 = v39;
              v110 = v141;
              v109 = v140;
              v112 = ((v142 as u64) >> 8) as [u8; 7];
              v111 = v142 as u8;
              v63 = 0x8000000000000018;
              v41 = v25._0_8_ as *mut *const ();
              v102 = SUB167(v25._0_16_,9);
              v101 = SUB161(v25._0_16_,8);
            }
            else {
              v63 = 0xffffffffffffffff;
              v41 = v25._8_8_ as *mut *const ();
            }
            /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
          }
          v59 = v182;
          if v182 != 3 {
            /* kuna: unstructured goto to label_100022adc */ panic!("kuna: unstructured goto to label_100022adc");
          }
        }
        v49 = v181;
        if *(v181 as *mut i16) == 0x636d && *((v181 as i64 + 2) as *mut u8) == b'p' {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) == 0 {
            __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&mut v30);
            if v25._0_8_ as *mut *mut *mut *mut *mut *mut i64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
              /* kuna: unstructured goto to label_1000237bc */ panic!("kuna: unstructured goto to label_1000237bc");
            }
            v28 = v25._0_8_ as *mut *mut *mut *mut *mut *mut i64;
            v196 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
            v85 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut i64;
            v8[8] = v143;
            v8._0_8_ = v142;
            v8._9_7_ = v144;
            v31 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
            v13._0_8_ = v149;
            if (CONCAT71(v139,v39) == 6 && (*(v25._8_8_ as *mut i32) == 0x72616573 && *((v25._8_8_ + 4) as *mut i16) == 0x6863)) {
              if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 == 0 {
                /* kuna: unstructured goto to label_1000242d0 */ panic!("kuna: unstructured goto to label_1000242d0");
              }
            }
            v32 = &mut v28 as *mut *mut *mut *mut *mut *mut i64;
            v43 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v34,0x10072c4f5,&mut v32);
            v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&mut v34) as *mut *mut *mut *mut *mut *mut *mut i64;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
            if v28 != core::ptr::null_mut__ {
              v49 = v196;
              v52 = v28;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
            }
            /* kuna: unstructured goto to label_100023e30 */ panic!("kuna: unstructured goto to label_100023e30");
          }
          v59 = v182;
          /* kuna: unstructured goto to label_100022adc */ panic!("kuna: unstructured goto to label_100022adc");
        }
        /* kuna: unstructured goto to label_100022b90 */ panic!("kuna: unstructured goto to label_100022b90");
      }
// label_100022adc:
      if v59 != 2 {
// label_100022b10:
        if v59 == 6 {
          v58 = v181;
          /* kuna: unstructured goto to label_1000227f0 */ panic!("kuna: unstructured goto to label_1000227f0");
        }
        /* kuna: unstructured goto to label_100022b20 */ panic!("kuna: unstructured goto to label_100022b20");
      }
      if *(v181 as *mut i16) != 0x6264 {
        /* kuna: unstructured goto to label_100022bc0 */ panic!("kuna: unstructured goto to label_100022bc0");
      }
      if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v30,1,0) != 0 {
        v59 = v182;
        /* kuna: unstructured goto to label_100022b10 */ panic!("kuna: unstructured goto to label_100022b10");
      }
      v49 = 0x10067eba0 as *mut *mut *mut *mut *mut *mut *mut i64;
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(v25,&mut v30,_databaseDATABASEcode_r_,8);
      __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v40,_databaseDATABASEcode_r_,8,v25);
      __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&mut v30);
      v80 = v55;
      if v25._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_100023d14 */ panic!("kuna: unstructured goto to label_100023d14");
      }
      v34 = v25._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      v38 = v25._8_8_ as *mut *const ();
      v200 = CONCAT71(v139,v39) as *mut u64;
      v85 = CONCAT71(v141,v140) as *mut *mut *mut *mut *mut *mut *mut i64;
      v8[8] = v143;
      v8._0_8_ = v142;
      v8._9_7_ = v144;
      v31 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
      v13._0_8_ = v149;
      v48 = v200;
      if v200 != 0x5 as *mut u64 {
// label_1000240a4:
        if v48 != 0x9 as *mut u64 {
// label_1000240f0:
          if v48 != 0xe as *mut u64 { // branch-flip
// label_100024148:
            if v48 != 0x4 as *mut u64 {
              /* kuna: unstructured goto to label_1000246dc */ panic!("kuna: unstructured goto to label_1000246dc");
            }
            if *(v38 as *mut i32) != 0x65646f6e {
              v2 = *(v38 as *mut i32);
// label_1000246d8:
              if (v2 != 0x746f6f72 || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 != 0)) {
                /* kuna: unstructured goto to label_1000246dc */ panic!("kuna: unstructured goto to label_1000246dc");
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtCsghpBqRFaYSg_4uuid4UuidECs40CL2fjZNU_5delta(&mut v33,&mut v31,0x10067d4ba as *mut u8,2);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsghpBqRFaYSg_4uuid4UuidEECs40CL2fjZNU_5delta(&mut v28,0x10067d4ba as *mut u8,2,&mut v33);
              v49 = v196;
              if v28 as u8 == 0x1 {
                v78 = ((v28 as u64) >> 8 & 0xff) as *mut *mut *mut *mut *mut i64;
                v194 = v28._2_4_;
                v195 = v28._6_2_;
                v77 = v197 & 0xff;
                v62 = 0x5;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
                /* kuna: unstructured goto to label_100024548 */ panic!("kuna: unstructured goto to label_100024548");
              }
// label_100024b68:
              v54 = 0x10067d4bc as *mut u8;
              v47 = 0x34;
              /* kuna: unstructured goto to label_100024b8c */ panic!("kuna: unstructured goto to label_100024b8c");
            }
            if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 != 0 {
              if v200 != 0x4 as *mut u64 {
                /* kuna: unstructured goto to label_1000246dc */ panic!("kuna: unstructured goto to label_1000246dc");
              }
              v2 = *(v38 as *mut i32);
              /* kuna: unstructured goto to label_1000246d8 */ panic!("kuna: unstructured goto to label_1000246d8");
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneyECs40CL2fjZNU_5delta(&mut v33,&mut v31,0x10067d4ba as *mut u8,2);
            v5._0_16_ = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionjEECs40CL2fjZNU_5delta(0x10067d4ba as *mut u8,2,&mut v33);
            v49 = SUB168(v5._0_16_,8);
            if SUB168(v5._0_16_,0) != 1 {
              /* kuna: unstructured goto to label_100024b68 */ panic!("kuna: unstructured goto to label_100024b68");
            }
            v45 = 0;
            v62 = 0x4;
          }
          else {
            if *(v38 as *mut *mut *mut *mut *mut i64) != 0x656572746b726f77 as *mut *mut *mut *mut i64 || *((v38 as i64 + 6) as *mut i64) != 0x73656c69662d6565 {
              /* kuna: unstructured goto to label_1000246dc */ panic!("kuna: unstructured goto to label_1000246dc");
            }
            if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
              v48 = v200;
              /* kuna: unstructured goto to label_100024148 */ panic!("kuna: unstructured goto to label_100024148");
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onejECs40CL2fjZNU_5delta(&mut v33,&mut v31,_topthe_following_required_argument_was_not_provided__topdigeststhe_following_required_argument_was_not_provided__digestsList_local_account_stores_and_the_current_account_markerPrint_streaming_size_statistics_as_JSONAttribute_nodes_to_roots_and_report_shared_or_unreachable_bytesWorktreeFilesTOPDIGESTSReport_the_largest_worktree_file_paths_by_stored_content_bytesDecode_one_node_s_blob_to_JSON_using_the_registered_schemasDecode_one_root_s_blob_to_JSON_using_the_registered_schemasthe_following_required_argument_was_not_provided__external_idProducerArgsdescription___is_deprecated__use_Display_,3);
            v5._0_16_ = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionjEECs40CL2fjZNU_5delta(_topthe_following_required_argument_was_not_provided__topdigeststhe_following_required_argument_was_not_provided__digestsList_local_account_stores_and_the_current_account_markerPrint_streaming_size_statistics_as_JSONAttribute_nodes_to_roots_and_report_shared_or_unreachable_bytesWorktreeFilesTOPDIGESTSReport_the_largest_worktree_file_paths_by_stored_content_bytesDecode_one_node_s_blob_to_JSON_using_the_registered_schemasDecode_one_root_s_blob_to_JSON_using_the_registered_schemasthe_following_required_argument_was_not_provided__external_idProducerArgsdescription___is_deprecated__use_Display_,3,&mut v33);
            v49 = SUB168(v5._0_16_,8);
            if SUB168(v5._0_16_,0) != 1 { // branch-flip
              v54 = _the_following_required_argument_was_not_provided__topdigeststhe_following_required_argument_was_not_provided__digestsList_local_account_stores_and_the_current_account_markerPrint_streaming_size_statistics_as_JSONAttribute_nodes_to_roots_and_report_shared_or_unreachable_bytesWorktreeFilesTOPDIGESTSReport_the_largest_worktree_file_paths_by_stored_content_bytesDecode_one_node_s_blob_to_JSON_using_the_registered_schemasDecode_one_root_s_blob_to_JSON_using_the_registered_schemasthe_following_required_argument_was_not_provided__external_idProducerArgsdescription___is_deprecated__use_Display_;
              v47 = 0x35;
            }
            else {
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&mut v33,&mut v31,_digeststhe_following_required_argument_was_not_provided__digestsList_local_account_stores_and_the_current_account_markerPrint_streaming_size_statistics_as_JSONAttribute_nodes_to_roots_and_report_shared_or_unreachable_bytesWorktreeFilesTOPDIGESTSReport_the_largest_worktree_file_paths_by_stored_content_bytesDecode_one_node_s_blob_to_JSON_using_the_registered_schemasDecode_one_root_s_blob_to_JSON_using_the_registered_schemasthe_following_required_argument_was_not_provided__external_idProducerArgsdescription___is_deprecated__use_Display_,7);
              v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(_digeststhe_following_required_argument_was_not_provided__digestsList_local_account_stores_and_the_current_account_markerPrint_streaming_size_statistics_as_JSONAttribute_nodes_to_roots_and_report_shared_or_unreachable_bytesWorktreeFilesTOPDIGESTSReport_the_largest_worktree_file_paths_by_stored_content_bytesDecode_one_node_s_blob_to_JSON_using_the_registered_schemasDecode_one_root_s_blob_to_JSON_using_the_registered_schemasthe_following_required_argument_was_not_provided__external_idProducerArgsdescription___is_deprecated__use_Display_,7,&mut v33);
              v78 = (v46 as u64 & 0xffffffff000000ff) as *mut *mut *mut *mut *mut i64;
              if v46 & 0xff != 2 {
                v45 = 0;
                v62 = 0x3;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
                v18 = 0;
                /* kuna: unstructured goto to label_100024548 */ panic!("kuna: unstructured goto to label_100024548");
              }
              v54 = _the_following_required_argument_was_not_provided__digestsList_local_account_stores_and_the_current_account_markerPrint_streaming_size_statistics_as_JSONAttribute_nodes_to_roots_and_report_shared_or_unreachable_bytesWorktreeFilesTOPDIGESTSReport_the_largest_worktree_file_paths_by_stored_content_bytesDecode_one_node_s_blob_to_JSON_using_the_registered_schemasDecode_one_root_s_blob_to_JSON_using_the_registered_schemasthe_following_required_argument_was_not_provided__external_idProducerArgsdescription___is_deprecated__use_Display_;
              v47 = 0x39;
            }
// label_100024b8c:
            v49 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47) as *mut *mut *mut *mut *mut *mut *mut i64;
            v62 = 0xff;
            v45 = 1;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
          v18 = v45;
          /* kuna: unstructured goto to label_100024548 */ panic!("kuna: unstructured goto to label_100024548");
        }
        if *(v38 as *mut *mut *mut *mut *mut i64) == 0x7475626972747461 as *mut *mut *mut *mut i64 && *((v38 as i64 + 8) as *mut u8) == b'e' {
          if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) == 0 {
            v62 = 0x2;
            /* kuna: unstructured goto to label_10002453c */ panic!("kuna: unstructured goto to label_10002453c");
          }
          v48 = v200;
          /* kuna: unstructured goto to label_1000240f0 */ panic!("kuna: unstructured goto to label_1000240f0");
        }
// label_1000246dc:
        v33 = &mut v34 as *mut *mut *mut *mut *mut *mut *mut i64;
        v201 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v32,0x10072c4f5,&mut v33);
        v71 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&mut v32) as *mut *mut *mut *mut *mut *mut *mut i64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
        if v34 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v34,1);
        }
        /* kuna: unstructured goto to label_10002472c */ panic!("kuna: unstructured goto to label_10002472c");
      }
      v49 = 0x73 as *mut *mut *mut *mut *mut *mut *mut i64;
      v60 = v25._8_8_ as *mut *mut *mut *mut *mut i64;
      if *(v25._8_8_ as *mut i32) != 0x72657375 || *((v25._8_8_ + 4) as *mut u8) != b's' { // branch-flip
// label_100023984:
        if *(v60 as *mut i32) != 0x74617473 || *((v60 as i64 + 4) as *mut u8) != b's' {
          /* kuna: unstructured goto to label_1000246dc */ panic!("kuna: unstructured goto to label_1000246dc");
        }
        if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) != 0 {
          v48 = v200;
          /* kuna: unstructured goto to label_1000240a4 */ panic!("kuna: unstructured goto to label_1000240a4");
        }
        v45 = 0;
        v62 = 0x1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
        v18 = 0;
      }
      else {
        if __RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&mut v31,1,0) & 1 != 0 {
          v48 = v200;
          if v200 != 0x5 as *mut u64 {
            /* kuna: unstructured goto to label_1000240a4 */ panic!("kuna: unstructured goto to label_1000240a4");
          }
          v60 = v38 as *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_100023984 */ panic!("kuna: unstructured goto to label_100023984");
        }
        v62 = b'\0';
// label_10002453c:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v31);
// label_100024548:
        v45 = 0;
        v18 = 0;
      }
// label_100024548:
      if v34 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v34,1);
        v45 = v18;
      }
      v71 = v49;
      if v45 {
        /* kuna: unstructured goto to label_10002472c */ panic!("kuna: unstructured goto to label_10002472c");
      }
      v190 = v194;
      v191 = v195;
      v41 = CONCAT62(v40._2_6_,CONCAT11(v40._1_1_,v40 as u8)) as i64;
      v71 = v198;
      if v41 != 0xfffffffffffffffe as *mut *const () {
        v107 = v194;
        v108 = v195;
        v63 = 0x800000000000001a;
        v26._0_8_ = 0x800000000000001a;
        v102 = ((v198 as u64) >> 8) as [u8; 7];
        v101 = v198 as u8;
        v104 = ((v199 as u64) >> 8) as [u8; 7];
        v103 = v199 as u8;
        v110 = ((v49 as u64) >> 8) as [u8; 7];
        v109 = v49 as u8;
        v112 = (v77 >> 8) as [u8; 7];
        v111 = v77 as u8;
        v105 = v62;
        v106 = v78 as u8;
        /* kuna: unstructured goto to label_100022bfc */ panic!("kuna: unstructured goto to label_100022bfc");
      }
      /* kuna: unstructured goto to label_10002474c */ panic!("kuna: unstructured goto to label_10002474c");
    }
    v63 = 0xffffffffffffffff;
    v58 = v71;
  }
// label_100022c50:
  if v66 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut i64 {
    v66 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut i64;
    v51 = v84;
    loop {
      v47 = __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtCs40CL2fjZNU_5delta7OptionsEBT_(v51);
      v26._0_8_ = v47 as [u8; 8];
      __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs40CL2fjZNU_5delta(v26);
// label_100024fc8:
      v54 = 0x10067c911 as *mut u8;
      v47 = 10;
      v56 = 0x31;
      loop {
        v51 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(v47,v54,v56) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_100024fe0:
        if &mut v67[-1] <= (0xfffffffffffffffd as *mut u8) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v67,1);
        }
// label_100024f64:
        if (v66 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 || (v66 == core::ptr::null_mut__)) {
          break;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v66,1);
        v47 = __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtCs40CL2fjZNU_5delta7OptionsEBT_(v51);
        v26._0_8_ = v47 as [u8; 8];
        __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs40CL2fjZNU_5delta(v26);
// label_100024f94:
        v54 = 0x10067c78a as *mut u8;
        v47 = 9;
        v56 = 0x3b;
      }
    }
  }
  v91 = v148;
  v92 = v149;
  v93 = v150;
  v94 = v151;
  v95 = v152;
  v96 = v153;
  v89 = CONCAT71(v139,v39);
  v87 = v25._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
  v88 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
  v90 = v35 as *mut *mut *mut *mut *mut *mut *mut i64;
  v7._1_7_ = v141;
  v7[0] = v140;
  v7._8_8_ = v142;
  v9._1_7_ = v144;
  v9[0] = v143;
  v9._8_2_ = v145;
  v9[10] = v146;
  v9._11_5_ = v147;
  v85 = v84 as *mut *const ();
  v8._8_8_ = v67 as u64;
  v8._0_8_ = v82;
  v44._8_8_ = v81;
  v44._0_8_ = v83 as u64;
  v13[1] = v74;
  v13[0] = v55;
  v13[2] = v72;
  v13[3] = v68;
  v13._8_8_ = v63;
  v97 = v154;
  v31 = v66 as *mut *mut *mut *mut *mut *mut *mut i64;
  v86 = v58;
  v99 = v73;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&mut v27);
  if v63 != 0xffffffffffffffff { // branch-flip
    v61 = v63 + 0x7fffffffffffffea;
    if v63 <= 0x8000000000000015 {
      v61 = 5;
    }
    if 4 <= (v61 as i64) { // branch-flip
      if (v61 as i64) <= 5 {
        if v61 != 4 { // branch-flip
          v61 = v63 ^ 0x8000000000000000;
          if 0 <= (v63 as i64) {
            v61 = 0x14;
          }
          if 7 <= (v61 as i64) { // branch-flip
            if v61 - 7 <= 1 {
              /* kuna: unstructured goto to label_100023360 */ panic!("kuna: unstructured goto to label_100023360");
            }
            if v61 == 9 {
              /* kuna: unstructured goto to label_100022e5c */ panic!("kuna: unstructured goto to label_100022e5c");
            }
            if (v61 != 0xf || (v89 == -1)) {
              /* kuna: unstructured goto to label_1000231c4 */ panic!("kuna: unstructured goto to label_1000231c4");
            }
          }
          else if 3 <= v61 {
            if v61 - 3 <= 1 {
              v65 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
              v34 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
              v52 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *mut *mut *mut *mut *mut i64;
              v51 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
              /* kuna: unstructured goto to label_10002336c */ panic!("kuna: unstructured goto to label_10002336c");
            }
            /* kuna: unstructured goto to label_1000231c4 */ panic!("kuna: unstructured goto to label_1000231c4");
          }
          v65 = 0x3 as *mut *mut *mut *mut *mut *mut *mut i64;
          v34 = 0x3 as *mut *mut *mut *mut *mut *mut *mut i64;
          v52 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *mut *mut *mut *mut *mut i64;
          v51 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        else {
          if v89 as u8 == b'\0' {
            v38 = 0x10067b342 as *mut *const ();
// label_1000232f8:
            v200 = 0xe as *mut u64;
            /* kuna: unstructured goto to label_100022dd0 */ panic!("kuna: unstructured goto to label_100022dd0");
          }
// label_1000231c4:
          v65 = 0x4 as *mut *mut *mut *mut *mut *mut *mut i64;
          v34 = 0x4 as *mut *mut *mut *mut *mut *mut *mut i64;
          v52 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *mut *mut *mut *mut *mut i64;
          v51 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        /* kuna: unstructured goto to label_10002336c */ panic!("kuna: unstructured goto to label_10002336c");
      }
      if v61 != 6 { // branch-flip
        if v61 == 7 {
          v38 = 0x10067b350 as *mut *const ();
          v200 = 0xa as *mut u64;
          /* kuna: unstructured goto to label_100022dd0 */ panic!("kuna: unstructured goto to label_100022dd0");
        }
        if v58 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
          v38 = 0x10067b35a as *mut *const ();
          /* kuna: unstructured goto to label_1000232f8 */ panic!("kuna: unstructured goto to label_1000232f8");
        }
      }
      else if v58 == 0x8000000000000000 as *mut *mut *mut *mut *mut *mut *mut i64 {
// label_100023360:
        v65 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
        v34 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
        v52 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *mut *mut *mut *mut *mut i64;
        v51 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_10002336c */ panic!("kuna: unstructured goto to label_10002336c");
      }
    }
    else if 3 <= v61 {
      /* kuna: unstructured goto to label_1000231c4 */ panic!("kuna: unstructured goto to label_1000231c4");
    }
// label_100022e5c:
    v65 = core::ptr::null_mut__;
    v34 = core::ptr::null_mut__;
    v52 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *mut *mut *mut *mut *mut i64;
    v51 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
  }
  else {
    v38 = 0x10067b368 as *mut *const ();
    v200 = 0x5 as *mut u64;
// label_100022dd0:
    if v73 & 1 != 0 {
      v34 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
      v29 = &mut v38 as *mut *mut *mut *mut *mut *mut i64;
      v26._0_8_ = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
      v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v39,0x10072bffe,v26);
      v144 = 0;
      v143 = 0x10;
      v145 = 0xf00;
      v142 = 0x10067ea10;
      v15._8_8_ = 0;
      v15._0_8_ = v25._8_8_;
      v25._0_16_ = v15._0_16_ << 0x40;
      v29 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v25) as *mut u8;
      v47 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
      v25._0_8_ = v47;
      v26._0_8_ = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v25) as [u8; 8];
      v55 = 1;
      v65 = v34;
      /* kuna: unstructured goto to label_1000233d4 */ panic!("kuna: unstructured goto to label_1000233d4");
    }
    v34 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
    v65 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
    v73 = 0;
    v52 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *mut *mut *mut *mut *mut i64;
    v51 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
  }
// label_10002336c:
  v29 = v52 as *mut u8;
  if v29 as *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
    v47 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
    v25._0_8_ = v47;
    v47 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v25);
    v26._0_8_ = v47 as [u8; 8];
    v55 = v73 & 1;
// label_1000233d4:
    v63 = __RINvCs40CL2fjZNU_5delta14report_failureNtNtNtCs82bWklYMk3w_3std2io5stdio10StdoutLockEB2_(&mut v29,v65,v55,v26);
    v2 = *((v26._0_8_ as i64 + 0x10) as *mut i32);
    *((v26._0_8_ as i64 + 0x10) as *mut i32) = v2 + -1;
    if v2 + -1 == 0 {
      *((v26._0_8_ as i64 + 8) as *mut u64) = 0;
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(v26._0_8_ as *mut u64));
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v29);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta7OptionsEBD_(&mut v31);
    return v63;
  }
  v29 = v51 as *mut u8; // branch-flip
  if v55 & 1 != 0 {
    v47 = 0;
    __RNvCs40CL2fjZNU_5delta22current_cli_executable(v25);
    v59 = v25._0_8_;
    v51 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
// label_100022eb0:
    if v59 != -1 { // branch-flip
      v49 = CONCAT71(v139,v39) as *mut *mut *mut *mut *mut *mut *mut i64;
      v45 = v55 & 1 == 0;
      v27 = 0x10067b833;
      if v45 {
        v27 = 0x10067b83c;
      }
      v133 = 9;
      if v45 {
        v133 = 0xb;
      }
      v25._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta as u64;
      v25._0_8_ = &mut v27 as u64;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v30,0x10072c1bd,v25);
      v22 = v184;
      v56 = v183;
      v33 = core::ptr::null_mut__;
      v201 = 0x8 as *mut *const ();
      v203 = 0;
      v202 = b'\0';
      v5._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v51,v49);
      if SUB168(v5._0_16_,0) != 0 {
        v5._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(SUB168(v5._0_16_,0),SUB168(v5._0_16_,8));
        if SUB168(v5._0_16_,0) != 0 {
          v5._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(SUB168(v5._0_16_,0),SUB168(v5._0_16_,8));
          if SUB168(v5._0_16_,0) != 0 {
            v5._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(SUB168(v5._0_16_,0),SUB168(v5._0_16_,8));
            v53 = SUB168(v5._0_16_,0);
            if v53 != 0 {
              __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v53,SUB168(v5._0_16_,8));
              __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v25,v53,SUB168(v5._0_16_,8),v56,v22);
              v71 = CONCAT71(v203,v202) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v71 == v33 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v33);
              }
              *((v201 as i64 + v71 as i64 * 3 * 8) as *mut [u8; 16]) = v25._0_16_;
              *(((v201 as i64 + v71 as i64 * 3 * 8) as *mut [u8; 16])[1] as *mut *mut *mut *mut *mut *mut *mut i64) = CONCAT71(v139,v39) as *mut *mut *mut *mut *mut *mut i64;
              v203 = ((((v71 as i64 + 1) as *mut u8) as u64) >> 8) as [u8; 7];
              v202 = ((v71 as i64 + 1) as *mut u8) as u8;
            }
          }
        }
      }
      __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v29);
      v71 = v29 as *mut *mut *mut *mut *mut *mut *mut i64;
      if v29 as *mut *mut *mut *mut *mut *mut *mut i64 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        v58 = v165 as *mut *mut *mut *mut *mut *mut *mut i64;
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v25,v165,CONCAT71(v167,v166),0x10067b847,0xc);
        v21 = v25._8_8_;
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v26,v25._8_8_,CONCAT71(v139,v39),v56,v22);
        v69 = CONCAT71(v203,v202) as *mut *mut *mut *mut *mut *mut *mut i64;
        if v69 == v33 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v33);
        }
        *((v201 as i64 + v69 as i64 * 3 * 8) as *mut [u8; 16]) = v26._0_16_;
        *(((v201 as i64 + v69 as i64 * 3 * 8) as *mut [u8; 16])[1] as *mut *mut *mut *mut *mut *mut *mut i64) = CONCAT71(v102,v101) as *mut *mut *mut *mut *mut *mut i64;
        v203 = ((((v69 as i64 + 1) as *mut u8) as u64) >> 8) as [u8; 7];
        v202 = ((v69 as i64 + 1) as *mut u8) as u8;
        if v25._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v25._0_8_,1);
        }
        if v71 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v71,1);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
      if v48 == core::ptr::null_mut__ {
        v52 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd) as *mut *mut *mut *mut *mut *mut i64;
// label_10002500c:
        v25._8_8_ = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtCs82bWklYMk3w_3std3ffi6os_str5OsStrNtB6_5Debug3fmtCs40CL2fjZNU_5delta as u64;
        v25._0_8_ = v26 as u64;
        v139 = ((&mut v29 as u64) >> 8) as [u8; 7];
        v39 = &mut v29 as u8;
        v35 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
        v29 = v52 as *mut u8;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10072c7e3,v25,0x100760020); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v48 = CONCAT35(dat_10067b858,dat_10067b853);
      *((v48 as i64 + 5) as *mut u64) = CONCAT53(dat_10067b85b,dat_10067b858);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v25,v48,0xd,v56,v22);
      if v30 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v30,1);
      }
      v71 = CONCAT71(v203,v202) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v71 == v33 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v33);
      }
      *((v201 as i64 + v71 as i64 * 3 * 8) as *mut [u8; 16]) = v25._0_16_;
      *(((v201 as i64 + v71 as i64 * 3 * 8) as *mut [u8; 16])[1] as *mut *mut *mut *mut *mut *mut *mut i64) = CONCAT71(v139,v39) as *mut *mut *mut *mut *mut *mut i64;
      v203 = ((((v71 as i64 + 1) as *mut u8) as u64) >> 8) as [u8; 7];
      v202 = ((v71 as i64 + 1) as *mut u8) as u8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,0xd,1);
      v26._0_8_ = v201 as [u8; 8];
      v41 = v201;
      v102 = ((v33 as u64) >> 8) as [u8; 7];
      v101 = v33 as u8;
      v104 = ((((v201 as i64 + CONCAT71(v203,v202) * 3 * 8) as *mut *mut *mut *mut *mut *mut *mut i64) as u64) >> 8) as [u8; 7];
      v103 = ((v201 as i64 + CONCAT71(v203,v202) * 3 * 8) as *mut *mut *mut *mut *mut *mut *mut i64) as u8;
      __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCs82bWklYMk3w_3std4path7PathBufENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvB1x_4find5checkBX_NCNvCs40CL2fjZNU_5delta16delegate_channel0E0INtNtNtB1F_3ops12control_flow11ControlFlowBX_EEB35_(v25,v26);
      v53 = v25._0_8_;
      if v25._0_8_ != -1 { // branch-flip
        v50 = v25._8_8_ as [u8; 8];
        v71 = CONCAT71(v139,v39) as *mut *mut *mut *mut *mut *mut *mut i64;
        v63 = CONCAT71(v104,v103) - v41 as i64;
        if v63 != 0 {
          v63 /= 0x18;
          v69 = (v41 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut i64;
          loop {
            if v69[-1] != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v69,v69[-1],1);
            }
            v69 = &mut v69[3];
            v63 -= 1;
            if !(v63 != 0) {
              break;
            }
          }
        }
        if CONCAT71(v102,v101) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26._0_8_,CONCAT71(v102,v101) * 0x18,8);
        }
        __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(v26,v50,v71);
        v69 = v41 as *mut *mut *mut *mut *mut *mut *mut i64;
        v19 = v26._0_8_;
        if v26._0_8_ != 0xffffffffffffffff { // branch-flip
          v47 = CONCAT71(v102,v101);
          __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(v26,v51,v49);
          v58 = v41 as *mut *mut *mut *mut *mut *mut *mut i64;
          v20 = v26._0_8_;
          if v26._0_8_ != 0xffffffffffffffff { // branch-flip
            v56 = CONCAT71(v102,v101);
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v33,v69,v47);
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v29,v58,v56);
            v24 = v201 as *mut *mut *mut *mut *mut *mut *mut i64;
            v17 = v33;
            v49 = v165 as *mut *mut *mut *mut *mut *mut *mut i64;
            if (((v201 != v165 || (v211 as u8 != v176)) || (v211._1_1_ != 0x2)) || ((v177 != 0x2 || (memcmp(v33,v29,v201 as u64) != 0)))) {
              if v202 != 0xff {
                v27 = CONCAT17(v42,v203);
                v133 = CONCAT17(v205,v204);
                v134 = CONCAT17(v207,v206);
                v135 = v208;
                v137 = v210;
                v136 = v209;
              }
              v103 = ((v27 as u64) >> 0x38) as u8;
              v102 = v27 as [u8; 7];
              v105 = ((v133 as u64) >> 0x38) as u8;
              v104 = v133 as [u8; 7];
              v26._0_8_ = v17 as [u8; 8];
              v41 = v24 as *mut *const ();
              v101 = v202;
              v109 = ((v134 as u64) >> 0x38) as u8;
              v108 = ((v134 as u64) >> 0x28) as u16;
              v107 = ((v134 as u64) >> 8) as u32;
              v106 = v134 as u8;
              v110 = v135;
              v112 = v137;
              v111 = v136;
              v113 = v211;
              v114 = v212;
              if v166 != 0xff {
                v30 = CONCAT17(v168,v167);
                v183 = CONCAT17(v170,v169);
                v184 = CONCAT17(v172,v171);
                v185 = v173;
                v187 = v175;
                v186 = v174;
              }
              v145 = CONCAT11(v177,v176);
              v25._8_8_ = v49 as u64;
              v25._0_8_ = v29 as u64;
              v39 = v166;
              v12._8_8_ = v183;
              v12._0_8_ = v30;
              v140 = ((v183 as u64) >> 0x38) as u8;
              v35 = SUB168(v12._0_16_,7);
              v139 = v30 as [u8; 7];
              v142 = CONCAT71(v185,((v184 as u64) >> 0x38) as u8);
              v141 = v184 as [u8; 7];
              v144 = v187;
              v143 = v186;
              v146 = v178;
              if __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECs40CL2fjZNU_5delta(v26,v25) & 1 == 0 {
                if v20 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v20,1);
                }
                if v19 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v19,1);
                }
                __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(v25,v50,v71);
                __RNvNtCs82bWklYMk3w_3std3env7args_os(v26);
                v108 = 0;
                v107 = 0;
                v106 = 0;
                v105 = 0x1;
                __RINvMsi_NtCs82bWklYMk3w_3std7processNtB6_7Command4argsINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters4skip4SkipNtNtB8_3env6ArgsOsENtNtNtB8_3ffi6os_str8OsStringECs40CL2fjZNU_5delta(v25,v26);
                v47 = __RNvXNtNtNtCs82bWklYMk3w_3std2os4unix7processNtNtB8_7process7CommandNtB2_10CommandExt4exec(v25);
                v33 = v50 as *mut *mut *mut *mut *mut *mut *mut i64;
                v29 = &mut v33 as *mut *mut *mut *mut *mut *mut *mut i64;
                v165 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                v201 = v71 as *mut *const ();
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v26,0x10072c89e,&mut v29);
                v49 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v47,v26) as *mut *mut *mut *mut *mut *mut *mut i64;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v25);
                /* kuna: unstructured goto to label_100023fbc */ panic!("kuna: unstructured goto to label_100023fbc");
              }
            }
            if v20 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v20,1);
            }
            if v19 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v19,1);
            }
            v45 = v55 & 1 == 0;
            v26._0_8_ = (0x10067b3e1 as *mut *mut *mut *mut *mut *mut *mut i64) as [u8; 8];
            if v45 {
              v26._0_8_ = (0x10067b3e4 as *mut *mut *mut *mut *mut *mut *mut i64) as [u8; 8];
            }
            v41 = 0x3 as *mut *const ();
            if v45 {
              v41 = 0x5 as *mut *const ();
            }
            v25._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta as u64;
            v25._0_8_ = v26 as u64;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v32,0x10072bf23,v25);
            v49 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v32) as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          else {
            v29 = &mut v33 as *mut *mut *mut *mut *mut *mut *mut i64;
            v165 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v33 = v51;
            v201 = v49 as *mut *const ();
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x10072c8af,&mut v29);
            v49 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v58,v25) as *mut *mut *mut *mut *mut *mut *mut i64;
            if v19 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v19,1);
            }
          }
        }
        else {
          v33 = v50 as *mut *mut *mut *mut *mut *mut *mut i64;
          v29 = &mut v33 as *mut *mut *mut *mut *mut *mut *mut i64;
          v165 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v201 = v71 as *mut *const ();
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x10072c8af,&mut v29);
          v49 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v69,v25) as *mut *mut *mut *mut *mut *mut *mut i64;
        }
// label_100023fbc:
        if v53 != 0 {
          v47 = 1;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v53,v47); // crossjump-dupe
        }
      }
      else {
        __RNCNvCs40CL2fjZNU_5delta16delegate_channels_0B3_(&mut v29,v47);
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v25);
        v49 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&mut v29,v25) as *mut *mut *mut *mut *mut *mut *mut i64;
        v63 = CONCAT71(v104,v103) - v41 as i64;
        if v63 != 0 {
          v63 /= 0x18;
          v71 = (v41 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut i64;
          loop {
            if v71[-1] != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v71,v71[-1],1);
            }
            v71 = &mut v71[3];
            v63 -= 1;
            if !(v63 != 0) {
              break;
            }
          }
        }
        if CONCAT71(v102,v101) != 0 {
          v53 = CONCAT71(v102,v101) * 0x18;
          v47 = 8;
          v50 = v26._0_8_;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v53,v47);
        }
      }
      if v59 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v59,1);
      }
      v132 = CONCAT62(v100,CONCAT11(v99,v98));
      v121 = v7._0_8_;
      v122 = v7._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      v123 = v9._0_8_;
      v124 = v9._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      v108 = SUB162(v44._0_16_,6);
      v107 = SUB164(v44._0_16_,2);
      v106 = SUB161(v44._0_16_,1);
      v105 = SUB161(v44._0_16_,0);
      v110 = SUB167(v44._0_16_,9);
      v109 = SUB161(v44._0_16_,8);
      v112 = SUB167(v13._0_16_,1);
      v111 = SUB161(v13._0_16_,0);
      v115 = SUB165(v13._0_16_,0xb);
      v114 = SUB161(v13._0_16_,10);
      v113 = SUB162(v13._0_16_,8);
      v41 = v85;
      v26._0_8_ = v31 as [u8; 8];
      v104 = SUB167(v8._0_16_,9);
      v103 = SUB161(v8._0_16_,8);
      v102 = SUB167(v8._0_16_,1);
      v101 = SUB161(v8._0_16_,0);
    }
    else {
      v132 = CONCAT62(v100,CONCAT11(v99,v98));
      v121 = v7._0_8_;
      v122 = v7._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      v123 = v9._0_8_;
      v124 = v9._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      v108 = SUB162(v44._0_16_,6);
      v107 = SUB164(v44._0_16_,2);
      v106 = SUB161(v44._0_16_,1);
      v105 = SUB161(v44._0_16_,0);
      v110 = SUB167(v44._0_16_,9);
      v109 = SUB161(v44._0_16_,8);
      v112 = SUB167(v13._0_16_,1);
      v111 = SUB161(v13._0_16_,0);
      v115 = SUB165(v13._0_16_,0xb);
      v114 = SUB161(v13._0_16_,10);
      v113 = SUB162(v13._0_16_,8);
      v41 = v85;
      v26._0_8_ = v31 as [u8; 8];
      v104 = SUB167(v8._0_16_,9);
      v103 = SUB161(v8._0_16_,8);
      v102 = SUB167(v8._0_16_,1);
      v101 = SUB161(v8._0_16_,0);
      v49 = v51;
      if v51 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100023210 */ panic!("kuna: unstructured goto to label_100023210");
      }
    }
    v40._0_1_ = 0x1;
    v116 = v86;
    v117 = v87;
    v118 = v88;
    v119 = v89;
    v120 = v90;
    v125 = v91;
    v126 = v92;
    v127 = v93;
    v128 = v94;
    v129 = v95;
    v130 = v96;
    v131 = v97;
    v198 = v49;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta7OptionsEBD_(v26);
    v29 = v49 as *mut u8;
  }
  else {
    if (v74 | v72) & 1 != 0 {
      v41 = 0x10 as *mut *const ();
      v26._0_8_ = 0x10067ea30;
      v52 = __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix8unsetenv(0x10067ea30,0x10) as *mut *mut *mut *mut *mut *mut i64;
      if v52 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10002500c */ panic!("kuna: unstructured goto to label_10002500c");
      }
    }
    if v74 & 1 != 0 {
      v47 = 1;
      __RNvCs40CL2fjZNU_5delta22current_cli_executable(v25);
      v59 = v25._0_8_;
      v51 = v25._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      /* kuna: unstructured goto to label_100022eb0 */ panic!("kuna: unstructured goto to label_100022eb0");
    }
    v132 = CONCAT62(v100,CONCAT11(v99,v98));
    v121 = v7._0_8_;
    v122 = v7._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
    v123 = v9._0_8_;
    v124 = v9._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
    v108 = SUB162(v44._0_16_,6);
    v107 = SUB164(v44._0_16_,2);
    v106 = SUB161(v44._0_16_,1);
    v105 = SUB161(v44._0_16_,0);
    v110 = SUB167(v44._0_16_,9);
    v109 = SUB161(v44._0_16_,8);
    v112 = SUB167(v13._0_16_,1);
    v111 = SUB161(v13._0_16_,0);
    v115 = SUB165(v13._0_16_,0xb);
    v114 = SUB161(v13._0_16_,10);
    v113 = SUB162(v13._0_16_,8);
    v41 = v85;
    v26._0_8_ = v31 as [u8; 8];
    v102 = SUB167(v8._0_16_,1);
    v101 = SUB161(v8._0_16_,0);
    v104 = SUB167(v8._0_16_,9);
    v103 = SUB161(v8._0_16_,8);
// label_100023210:
    v160 = v94;
    v161 = v95;
    v162 = v96;
    v163 = v97;
    v164 = v132;
    v152 = v90;
    v153 = v121;
    v154 = v122;
    v155 = v123;
    v156 = v124;
    v157 = v91;
    v158 = v92;
    v159 = v93;
    v142 = CONCAT71(v110,v109);
    v141 = (CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8) as [u8; 7];
    v140 = v105;
    v144 = v112;
    v143 = v111;
    v147 = v115;
    v146 = v114;
    v145 = v113;
    v148 = v86;
    v149 = v87 as i64;
    v150 = v88;
    v151 = v89;
    v3._1_7_ = v102;
    v3[0] = v101;
    v3[8] = v103;
    v3._9_7_ = v104;
    v25._0_16_ = v26._0_16_;
    v35 = SUB168(v3._0_16_,8);
    v139 = v102;
    v39 = v101;
    v116 = v86;
    v117 = v87;
    v118 = v88;
    v119 = v89;
    v120 = v90;
    v125 = v91;
    v126 = v92;
    v127 = v93;
    v128 = v94;
    v129 = v95;
    v130 = v96;
    v131 = v97;
    __RNvCs40CL2fjZNU_5delta3run(&mut v40,v25);
    if v40 as u8 != 0x1 {
      return v40._1_1_ as u64;
    }
    v29 = v198 as *mut u8;
  }
  v47 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
  v25._0_8_ = v47;
  v47 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v25);
  v26._0_8_ = v47 as [u8; 8];
  v63 = __RINvCs40CL2fjZNU_5delta14report_failureNtNtNtCs82bWklYMk3w_3std2io5stdio10StdoutLockEB2_(&mut v29,v65,v73 & 1,v26);
  v2 = *((v26._0_8_ as i64 + 0x10) as *mut i32);
  *((v26._0_8_ as i64 + 0x10) as *mut i32) = v2 + -1;
  if v2 + -1 == 0 {
    *((v26._0_8_ as i64 + 8) as *mut u64) = 0;
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(v26._0_8_ as *mut u64));
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v29);
  return v63;
}
